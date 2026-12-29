//! Evaluates parsed expressions against the calculator's memory.
use crate::ctx::{Angle, Cplx, Ctx};
use crate::finance::{self, Tvm};
use crate::num::*;
use crate::parser::*;
use crate::special::*;
use std::f64::consts::PI;

pub fn ncr(n: f64, k: f64) -> f64 { let k = k.min(n - k); let mut v = 1.0; let mut i = 0.0; while i < k { v = v * (n - i) / (i + 1.0); i += 1.0; } if v < 9e15 { v.round() } else { v } }
fn fact(x: f64) -> Res<f64> { if x < 0.0 || x.fract() != 0.0 || x > 69.0 { return Err(Err::Math); } Ok((1..=x as u32).fold(1.0, |a, b| a * b as f64)) }
fn chk(z: C) -> Res<C> { if z.re.is_nan() || z.im.is_nan() || z.re.abs() >= 1e100 || z.im.abs() >= 1e100 { Err(Err::Math) } else { Ok(z) } }
fn b2(x: bool) -> f64 { x as u8 as f64 }

/// Applies a scalar function through lists and matrices.
fn map1(v: Value, f: impl Fn(C) -> Res<C>) -> Res<Value> {
    let g = |z| f(z).and_then(chk);
    Ok(match v { Value::N(z) => Value::N(g(z)?), Value::L(l) => Value::L(l.into_iter().map(g).collect::<Res<_>>()?), Value::M(m) => Value::M(m.map(g)?), Value::S(_) => return Err(Err::Type) })
}
fn map2(a: Value, b: Value, f: impl Fn(C, C) -> Res<C>) -> Res<Value> {
    let g = |x, y| f(x, y).and_then(chk);
    Ok(match (a, b) {
        (Value::N(x), Value::N(y)) => Value::N(g(x, y)?),
        (Value::L(x), Value::N(y)) => Value::L(x.into_iter().map(|q| g(q, y)).collect::<Res<_>>()?),
        (Value::N(x), Value::L(y)) => Value::L(y.into_iter().map(|q| g(x, q)).collect::<Res<_>>()?),
        (Value::L(x), Value::L(y)) => { if x.len() != y.len() { return Err(Err::Dim); } Value::L(x.into_iter().zip(y).map(|(p, q)| g(p, q)).collect::<Res<_>>()?) }
        _ => return Err(Err::Type),
    })
}
fn re(z: C) -> Res<f64> { if z.im != 0.0 { Err(Err::NonReal) } else { Ok(z.re) } }

pub fn add(a: Value, b: Value, neg: bool) -> Res<Value> {
    match (&a, &b) {
        (Value::M(x), Value::M(y)) => Ok(Value::M(x.zip(y, |p, q| if neg { p - q } else { p + q })?)),
        (Value::S(x), Value::S(y)) if !neg => Ok(Value::S(format!("{x}{y}"))),
        _ => map2(a, b, |p, q| Ok(if neg { p - q } else { p + q })),
    }
}
pub fn mul(a: Value, b: Value) -> Res<Value> {
    match (a, b) {
        (Value::M(x), Value::M(y)) => Ok(Value::M(x.mul(&y)?)),
        (Value::M(m), Value::N(k)) | (Value::N(k), Value::M(m)) => Ok(Value::M(m.map(|z| chk(z * k))?)),
        (a, b) => map2(a, b, |p, q| Ok(p * q)),
    }
}
pub fn div(a: Value, b: Value) -> Res<Value> {
    if let (Value::M(m), Value::N(k)) = (&a, &b) { if k.is_zero() { return Err(Err::Math); } return Ok(Value::M(m.map(|z| chk(z / *k))?)); }
    map2(a, b, |p, q| if q.is_zero() { Err(Err::Math) } else { Ok(p / q) })
}

impl Ctx {
    pub fn eval_str(&mut self, s: &str) -> Res<Value> { let e = parse(s)?; self.eval(&e) }
    pub fn real_str(&mut self, s: &str) -> Res<f64> { self.eval_str(s)?.real() }
    pub fn num(&mut self, e: &Ex) -> Res<C> { self.eval(e)?.num() }
    pub fn real(&mut self, e: &Ex) -> Res<f64> { self.eval(e)?.real() }
    /// Evaluates `e` with a variable temporarily set.
    pub fn with(&mut self, v: u8, x: f64, e: &Ex) -> Res<f64> {
        let old = self.vars[v as usize];
        self.vars[v as usize] = r(x);
        let y = self.real(e);
        self.vars[v as usize] = old;
        y
    }
    fn trig(&self, k: &str, z: C) -> Res<C> {
        let x = re(z)?;
        let t = x * self.unit();
        let clean = |v: f64| if v.abs() < 1e-15 * t.abs().max(1.0) && t.abs() > 0.5 { 0.0 } else { v };
        let (s, co) = (clean(t.sin()), clean(t.cos()));
        Ok(r(match k { "sin" => s, "cos" => co, _ => { if co == 0.0 { return Err(Err::Math); } if s == 0.0 { 0.0 } else { clean(t.tan()) } } }))
    }
    fn atrig(&self, k: &str, z: C) -> Res<C> {
        let x = re(z)?;
        if k != "tan⁻¹" && x.abs() > 1.0 { return Err(Err::Math); }
        let v = match k { "sin⁻¹" => x.asin(), "cos⁻¹" => x.acos(), _ => x.atan() } / self.unit();
        Ok(r(if self.set.angle == Angle::Rad { v } else { tidy(v, 1e-14) }))
    }
    pub fn real_mode(&self, z: C) -> Res<C> { if self.set.cplx == Cplx::Real && z.im != 0.0 { Err(Err::NonReal) } else { Ok(z) } }

    pub fn eval(&mut self, e: &Ex) -> Res<Value> {
        self.depth += 1;
        let out = if self.depth > 180 { Err(Err::Circular) } else { self.eval_in(e) };
        self.depth -= 1;
        out
    }
    fn eval_in(&mut self, e: &Ex) -> Res<Value> {
        Ok(match e {
            Ex::N(x) => Value::N(r(*x)),
            Ex::I => Value::N(c(0.0, 1.0)),
            Ex::V(v) => Value::N(self.vars[*v as usize]),
            Ex::Ans => self.ans.clone(),
            Ex::S(s) => Value::S(s.clone()),
            Ex::Str(n) => { let i = self.eval(n)?.int()?; Value::S(self.strs.get((i - 1) as usize).ok_or(Err::Arg)?.clone()) }
            Ex::List(n) => { let i = self.list_index(n)?; if self.lists[i].is_empty() { return Err(Err::Undefined); } Value::L(self.lists[i].clone()) }
            Ex::ListEl(n, i) => { let (l, i) = (self.list_index(n)?, self.eval(i)?.int()?); Value::N(*self.lists[l].get((i - 1) as usize).ok_or(Err::Dim)?) }
            Ex::Mat(m) => { let m = &self.mats[*m as usize]; if m.rows == 0 { return Err(Err::Undefined); } Value::M(m.clone()) }
            Ex::MatEl(m, i, j) => { let (i, j) = (self.eval(i)?.int()?, self.eval(j)?.int()?); let m = &self.mats[*m as usize]; if i < 1 || j < 1 || i as usize > m.rows || j as usize > m.cols { return Err(Err::Dim); } Value::N(m.at(i as usize - 1, j as usize - 1)) }
            Ex::Vct(m) => { let m = &self.vcts[*m as usize]; if m.rows == 0 { return Err(Err::Undefined); } Value::M(m.clone()) }
            Ex::L(v) => Value::L(v.iter().map(|x| self.num(x)).collect::<Res<_>>()?),
            Ex::M(v) => Value::M(Mat { rows: v.len(), cols: v[0].len(), d: v.iter().flatten().map(|x| self.num(x)).collect::<Res<_>>()? }),
            Ex::Neg(a) => map1(self.eval(a)?, |z| Ok(-z))?,
            Ex::W(k) => {
                if *k == "Getkey" { return Ok(Value::N(r(self.key as f64))); }
                let w = &self.win;
                let v = match *k { "Xmin" => Some(w.xmin), "Xmax" => Some(w.xmax), "Xscl" => Some(w.xscl), "Ymin" => Some(w.ymin), "Ymax" => Some(w.ymax), "Yscl" => Some(w.yscl), "Tmin" => Some(w.tmin), "Tmax" => Some(w.tmax), "Tptch" => Some(w.tptch), k => self.tmp.get(k).copied().or_else(|| self.stat.get(k).copied()) };
                Value::N(r(v.ok_or(Err::Undefined)?))
            }
            Ex::Y(k, n, a) => {
                let f = self.funcs.get(n.wrapping_sub(1)).ok_or(Err::Arg)?.clone();
                let src = if *k == "𝐘t" { f.b.src() } else { f.a.src() };
                if src.is_empty() { return Err(Err::Undefined); }
                let v = match *k { "𝐘" => 23, "𝐫" => 27, _ => 19 };
                let ex = parse(&src)?;
                match a { Some(a) => { let x = self.num(a)?; let old = std::mem::replace(&mut self.vars[v], x); let y = self.eval(&ex); self.vars[v] = old; y? } None => self.eval(&ex)? }
            }
            Ex::Conv(a, p, q) => {
                let (u, w) = (UNITS[*p], UNITS[*q]);
                if u.0 != w.0 { return Err(Err::Conversion); }
                map1(self.eval(a)?, |z| Ok(r(tidy_unit((re(z)? * u.2 + u.3 - w.3) / w.2))))?
            }
            Ex::B(o, a, b) => {
                let (x, y) = (self.eval(a)?, self.eval(b)?);
                match *o {
                    "+" => add(x, y, false)?,
                    "-" => add(x, y, true)?,
                    "×" => mul(x, y)?,
                    "÷" => div(x, y)?,
                    "^" => match (x, y) {
                        (Value::M(m), Value::N(k)) => Value::M(m.pow(Value::N(k).int()?)?),
                        (x, y) => { let v = map2(x, y, |p, q| p.pow(q))?; if let Value::N(z) = &v { self.real_mode(*z)?; } v }
                    },
                    "ˣ√" => { let v = map2(x, y, |n, z| { if n.is_zero() { return Err(Err::Math); } let n1 = re(n)?; if z.is_real() && z.re < 0.0 && n1.fract() == 0.0 && n1 % 2.0 != 0.0 { return Ok(r(-root(-z.re, n1))); } if z.is_real() && z.re >= 0.0 { return Ok(r(root(z.re, n1))); } z.pow(r(1.0) / n) })?; if let Value::N(z) = &v { self.real_mode(*z)?; } v }
                    "∠" => { let u = self.unit(); map2(x, y, |m, t| Ok(C::polar(re(m)?, re(t)? * u)))? }
                    "nPr" | "nCr" => map2(x, y, |n, k| { let (n, k) = (re(n)?, re(k)?); if n < 0.0 || k < 0.0 || k > n || n.fract() != 0.0 || k.fract() != 0.0 || n >= 1e10 { return Err(Err::Math); } Ok(r(if *o == "nCr" { ncr(n, k) } else { let mut v = 1.0; let mut i = 0.0; while i < k && v < 1e100 { v *= n - i; i += 1.0; } v })) })?,
                    "Int÷" => map2(x, y, |p, q| { let (p, q) = (re(p)?, re(q)?); if q == 0.0 { Err(Err::Math) } else { Ok(r(p.div_euclid(q))) } })?,
                    "Rmdr" => map2(x, y, |p, q| { let (p, q) = (re(p)?, re(q)?); if q == 0.0 { Err(Err::Math) } else { Ok(r(p.rem_euclid(q))) } })?,
                    "And" => map2(x, y, |p, q| Ok(r(b2(!p.is_zero() && !q.is_zero()))))?,
                    "Or" => map2(x, y, |p, q| Ok(r(b2(!p.is_zero() || !q.is_zero()))))?,
                    "Xor" => map2(x, y, |p, q| Ok(r(b2(p.is_zero() != q.is_zero()))))?,
                    "=" | "≠" => { let eq = match (&x, &y) { (Value::N(p), Value::N(q)) => (*p - *q).is_zero(), _ => x == y }; Value::N(r(b2(eq == (*o == "=")))) }
                    _ => map2(x, y, |p, q| { let d = re(p - q)?; Ok(r(b2(match *o { "<" => d < 0.0, ">" => d > 0.0, "≤" => d <= 0.0, _ => d >= 0.0 }))) })?,
                }
            }
            Ex::F(k, a) => self.func(k, a)?,
        })
    }
    fn list_index(&mut self, n: &Ex) -> Res<usize> {
        match self.eval(n)? {
            Value::S(s) => self.list_names.iter().position(|x| *x == s).ok_or(Err::Undefined),
            v => { let i = v.int()?; if (1..=26).contains(&i) { Ok(i as usize - 1) } else { Err(Err::Arg) } }
        }
    }
    fn reals_of(&mut self, e: &Ex) -> Res<Vec<f64>> { self.eval(e)?.list()?.into_iter().map(re).collect() }

    fn func(&mut self, k: &'static str, a: &[Ex]) -> Res<Value> {
        let n = a.len();
        let need = |lo: usize, hi: usize| if n < lo || n > hi { Err(Err::Syntax) } else { Ok(()) };
        let num = |x: f64| -> Res<Value> { Ok(Value::N(chk(r(x))?)) };
        // Functions that evaluate their first argument repeatedly.
        match k {
            "∫(" | "d/dx(" | "d²/dx²(" | "Solve(" | "SolveN(" | "FMin(" | "FMax(" => {
                need(if k.starts_with("Solve") { 1 } else { 2 }, 4)?;
                let f = &a[0];
                // `lhs=rhs` inside Solve means lhs-rhs.
                let eq;
                let f = match f { Ex::B("=", l, q) if k.starts_with("Solve") => { eq = Ex::B("-", l.clone(), q.clone()); &eq } _ => f };
                let mut v: u8 = 23;
                let mut rest: Vec<f64> = vec![];
                for (i, x) in a[1..].iter().enumerate() { if i == 0 && k.starts_with("Solve") { if let Ex::V(q) = x { v = *q; continue; } } rest.push(self.real(x)?); }
                let depth_err = |e| e;
                let mut g = |x: f64| self.with(v, x, f);
                return match k {
                    "∫(" => { let (lo, hi) = (rest[0], *rest.get(1).ok_or(Err::Syntax)?); let y = integrate(&mut g, lo, hi, rest.get(2).copied().unwrap_or(1e-11)).map_err(depth_err)?; num(tidy(y, 1e-12)) }
                    "d/dx(" => num(derivative(&mut g, rest[0])?),
                    "d²/dx²(" => num(derivative2(&mut g, rest[0])?),
                    "Solve(" => { let gs = rest.first().copied().unwrap_or(0.0); num(solve(&mut g, gs, rest.get(1).copied().unwrap_or(f64::MIN / 4.0), rest.get(2).copied().unwrap_or(f64::MAX / 4.0))?) }
                    "SolveN(" => { let (lo, hi) = (rest.first().copied().unwrap_or(-50.0), rest.get(1).copied().unwrap_or(50.0)); let v = roots(&mut g, lo, hi, 4000); if v.is_empty() { Err(Err::NoSolution) } else { Ok(Value::L(v.into_iter().map(r).collect())) } }
                    _ => {
                        let (lo, hi) = (rest[0], *rest.get(1).ok_or(Err::Syntax)?);
                        let s = if k == "FMin(" { -1.0 } else { 1.0 };
                        let mut h = |x: f64| Ok(s * g(x)?);
                        let mut c = maxima(&mut h, lo, hi, 400); c.push(lo); c.push(hi);
                        let mut best = (f64::MIN, lo);
                        for x in c { let y = h(x)?; if y > best.0 { best = (y, x); } }
                        Ok(Value::L(vec![r(best.1), r(s * best.0)]))
                    }
                };
            }
            "Σ(" | "Π(" | "Seq(" => {
                need(4, 5)?;
                let Ex::V(v) = a[1] else { return Err(Err::Syntax) };
                let (lo, hi) = (self.real(&a[2])?, self.real(&a[3])?);
                let st = if n > 4 { self.real(&a[4])? } else { 1.0 };
                if st == 0.0 || (hi - lo) / st < 0.0 || (hi - lo) / st > if k == "Seq(" { 999.0 } else { 1e6 } { return Err(Err::Arg); }
                if k != "Seq(" && (lo.fract() != 0.0 || hi.fract() != 0.0) { return Err(Err::Arg); }
                let cnt = ((hi - lo) / st + 1e-9).floor() as i64;
                let old = self.vars[v as usize];
                let mut acc = r(if k == "Π(" { 1.0 } else { 0.0 });
                let mut out = vec![];
                for i in 0..=cnt {
                    self.vars[v as usize] = r(lo + st * i as f64);
                    match self.num(&a[0]) { Ok(y) => match k { "Σ(" => acc = acc + y, "Π(" => acc = acc * y, _ => out.push(y) }, Err(e) => { self.vars[v as usize] = old; return Err(e); } }
                }
                self.vars[v as usize] = old;
                return Ok(if k == "Seq(" { Value::L(out) } else { Value::N(chk(acc)?) });
            }
            _ => {}
        }
        if k == "Ran#" { return num(self.rand()); }
        if k.starts_with("Ran") {
            let p: Vec<f64> = a.iter().enumerate().map(|(i, x)| if k == "RanSamp#(" && i == 0 { Ok(0.0) } else { self.real(x) }).collect::<Res<_>>()?;
            let g = |i: usize| p.get(i).copied().ok_or(Err::Syntax);
            let count = |x: Option<&f64>| -> Res<Option<usize>> { match x { None => Ok(None), Some(x) if *x >= 1.0 && *x <= 999.0 => Ok(Some(*x as usize)), _ => Err(Err::Arg) } };
            let (cnt, kind) = match k { "RanInt#(" => (count(p.get(2))?, 0), "RanNorm#(" => (count(p.get(2))?, 1), "RanBin#(" => (count(p.get(2))?, 2), "RanList#(" => (count(p.first())?, 3), _ => (None, 4) };
            if kind == 4 {
                let l = self.eval(&a[0])?.list()?;
                let m = g(1)? as usize;
                let rep = p.get(2).copied().unwrap_or(0.0) != 0.0;
                if !rep && m > l.len() { return Err(Err::Arg); }
                let mut pool = l.clone();
                return Ok(Value::L((0..m).map(|_| { let i = (self.rand() * pool.len() as f64) as usize; if rep { pool[i] } else { pool.swap_remove(i) } }).collect()));
            }
            let mut one = || -> Res<C> { Ok(r(match kind { 0 => { let (x, y) = (g(0)?, g(1)?); if y < x { return Err(Err::Arg); } x + (self.rand() * (y - x + 1.0)).floor() } 1 => g(1)? + g(0)? * self.rand_norm(), 2 => { let (n, q) = (g(0)?, g(1)?); (0..n as u32).filter(|_| self.rand() < q).count() as f64 } _ => self.rand() })) };
            return Ok(match cnt { None => Value::N(one()?), Some(c) => Value::L((0..c).map(|_| one()).collect::<Res<_>>()?) });
        }
        // List functions with optional frequency list.
        match k {
            "Mean(" | "Median(" | "StdDev(" | "Variance(" | "Mode(" => {
                need(1, 2)?;
                let x = self.reals_of(&a[0])?;
                let f = if n > 1 { Some(self.reals_of(&a[1])?) } else { None };
                let o = crate::stats::one_var(&x, f.as_deref())?;
                let g = |k: &str| o.iter().find(|p| p.0 == k).unwrap().1;
                return match k { "Mean(" => num(g("x̄")), "Median(" => num(g("Med")), "StdDev(" => num(g("sx")), "Variance(" => num(g("sx").powi(2)), _ => Ok(Value::L(o.iter().filter(|p| p.0 == "Mod").map(|p| r(p.1)).collect())) };
            }
            _ => {}
        }
        let v: Vec<Value> = a.iter().map(|x| self.eval(x)).collect::<Res<_>>()?;
        let f = |i: usize| -> Res<f64> { v.get(i).ok_or(Err::Syntax)?.real() };
        let or = |i: usize, d: f64| -> Res<f64> { match v.get(i) { Some(x) => x.real(), None => Ok(d) } };
        let first = || v.first().cloned().ok_or(Err::Syntax);
        let real1 = |g: &dyn Fn(f64) -> Res<f64>| -> Res<Value> { map1(first()?, |z| Ok(r(g(re(z)?)?))) };
        let rm = self.set.cplx == Cplx::Real;
        let nonreal = |z: C| if rm && z.im != 0.0 { Err(Err::NonReal) } else { Ok(z) };
        let unit = self.unit();
        match k {
            "sin" | "cos" | "tan" => map1(first()?, |z| self.trig(k, z)),
            "sin⁻¹" | "cos⁻¹" | "tan⁻¹" => map1(first()?, |z| self.atrig(k, z)),
            "sinh" => real1(&|x| Ok(x.sinh())), "cosh" => real1(&|x| Ok(x.cosh())), "tanh" => real1(&|x| Ok(x.tanh())),
            "sinh⁻¹" => real1(&|x| Ok(x.asinh())), "cosh⁻¹" => real1(&|x| if x < 1.0 { Err(Err::Math) } else { Ok(x.acosh()) }), "tanh⁻¹" => real1(&|x| if x.abs() >= 1.0 { Err(Err::Math) } else { Ok(x.atanh()) }),
            "log" => map1(first()?, |z| if z.is_zero() { Err(Err::Math) } else if z.is_real() && z.re > 0.0 { Ok(r(z.re.log10())) } else { nonreal(z.ln() / r(std::f64::consts::LN_10)) }),
            "ln" => map1(first()?, |z| if z.is_zero() { Err(Err::Math) } else { nonreal(z.ln()) }),
            "√" => map1(first()?, |z| nonreal(z.sqrt())),
            "³√" => real1(&|x| Ok(x.cbrt())),
            "Abs" => match first()? { Value::M(m) if m.rows == 1 || m.cols == 1 => Ok(Value::M(m.map(|z| Ok(r(z.abs())))?)), x => map1(x, |z| Ok(r(z.abs()))) },
            "Int" => real1(&|x| Ok(x.trunc())), "Frac" | "Frac(" => real1(&|x| Ok(tidy(x.fract(), 1e-15))), "Intg" => real1(&|x| Ok(x.floor())), "Sign" => real1(&|x| Ok(if x == 0.0 { 0.0 } else { x.signum() })),
            "Rnd" => real1(&|x| Ok(crate::format::num_n(x, self.set.disp, 10).replace('ᴇ', "e").parse().unwrap_or(x))),
            "RndFix(" => { let d = f(1)?; real1(&|x| { let p = 10f64.powi(d as i32); Ok((x * p).round() / p) }) }
            "Arg" => map1(first()?, |z| Ok(r(z.arg() / unit))), "Conjg" => map1(first()?, |z| Ok(z.conj())), "ReP" => map1(first()?, |z| Ok(r(z.re))), "ImP" => map1(first()?, |z| Ok(r(z.im))),
            "Not" => map1(first()?, |z| Ok(r(b2(z.is_zero())))),
            "²" => { let x = first()?; mul(x.clone(), x) }
            "³" => { let x = first()?; mul(mul(x.clone(), x.clone())?, x) }
            "⁻¹" => match first()? { Value::M(m) => Ok(Value::M(m.inv()?)), x => map1(x, |z| if z.is_zero() { Err(Err::Math) } else { Ok(r(1.0) / z) }) },
            "!" => real1(&|x| fact(x)), "%" => real1(&|x| Ok(x / 100.0)),
            "°" => { let d = f(0)? + or(1, 0.0)? / 60.0 + or(2, 0.0)? / 3600.0; num(if n > 1 { d } else { d * PI / 180.0 / unit }) }
            "ʳ" => real1(&|x| Ok(x / unit)), "ᵍ" => real1(&|x| Ok(x * PI / 200.0 / unit)),
            "logab(" => { need(2, 2)?; map2(v[0].clone(), v[1].clone(), |b, x| { if b.is_zero() || x.is_zero() || b == r(1.0) { return Err(Err::Math); } let q = nonreal(x.ln() / b.ln())?; Ok(if q.im == 0.0 { r(tidy(q.re, 1e-14)) } else { q }) }) }
            "Pow(" => { need(2, 2)?; map2(v[0].clone(), v[1].clone(), |a, b| a.pow(b)) }
            "Det" => Ok(Value::N(first()?.mat()?.det()?)), "Trn" => Ok(Value::M(first()?.mat()?.trn())), "Ref" => Ok(Value::M(clean(first()?.mat()?.echelon(false).0))), "Rref" => Ok(Value::M(clean(first()?.mat()?.echelon(true).0))),
            "Identity" => { let q = f(0)?; if !(1.0..=99.0).contains(&q) { return Err(Err::Arg); } Ok(Value::M(Mat::ident(q as usize))) }
            "Norm" => { let m = first()?.mat()?; num(m.d.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt()) }
            "UnitV" => { let m = first()?.mat()?; let q = m.d.iter().map(|z| z.abs().powi(2)).sum::<f64>().sqrt(); div(Value::M(m), Value::N(r(q))) }
            "Eigval" => { let m = first()?.mat()?; if m.rows != m.cols || m.rows > 6 { return Err(Err::Dim); } let mut l = crate::equa::poly_roots(&charpoly(&m)?)?; if rm { l.retain(|z| z.im == 0.0); } if l.is_empty() { Err(Err::NonReal) } else { Ok(Value::L(l)) } }
            "Dim" => match first()? { Value::L(l) => num(l.len() as f64), Value::M(m) => Ok(Value::L(vec![r(m.rows as f64), r(m.cols as f64)])), _ => Err(Err::Type) },
            "DotP(" | "CrossP(" | "Angle(" => {
                need(2, 2)?;
                let (x, y) = (v[0].clone().mat()?, v[1].clone().mat()?);
                if x.d.len() != y.d.len() || x.rows != y.rows { return Err(Err::Dim); }
                let dot = |p: &Mat, q: &Mat| p.d.iter().zip(&q.d).map(|(a, b)| a.re * b.re).sum::<f64>();
                match k { "DotP(" => num(dot(&x, &y)), "Angle(" => num((dot(&x, &y) / (dot(&x, &x) * dot(&y, &y)).sqrt()).clamp(-1.0, 1.0).acos() / unit), _ => {
                    if x.d.len() > 3 || x.d.len() < 2 { return Err(Err::Dim); }
                    let g = |m: &Mat, i: usize| m.d.get(i).copied().unwrap_or_default();
                    let d = vec![g(&x, 1) * g(&y, 2) - g(&x, 2) * g(&y, 1), g(&x, 2) * g(&y, 0) - g(&x, 0) * g(&y, 2), g(&x, 0) * g(&y, 1) - g(&x, 1) * g(&y, 0)];
                    let (rr, cc) = if x.rows == 1 { (1, 3) } else { (3, 1) };
                    Ok(Value::M(Mat { rows: rr, cols: cc, d })) } }
            }
            "Sum" | "CellSum(" => Ok(Value::N(first()?.list()?.into_iter().fold(r(0.0), |a, b| a + b))), "Prod" | "CellProd(" => Ok(Value::N(first()?.list()?.into_iter().fold(r(1.0), |a, b| a * b))),
            "CellMean(" => { let l = first()?.list()?; num(l.iter().map(|z| z.re).sum::<f64>() / l.len() as f64) }
            "CellMedian(" => { let l: Vec<f64> = first()?.list()?.iter().map(|z| z.re).collect(); num(crate::stats::quartiles(&l, None)?[2]) }
            "CellIf(" => { need(3, 3)?; Ok(if f(0)? != 0.0 { v[1].clone() } else { v[2].clone() }) }
            "Cell(" => first(),
            "Cuml" => { let mut s = r(0.0); Ok(Value::L(first()?.list()?.into_iter().map(|x| { s = s + x; s }).collect())) }
            "Percent" => { let l = first()?.list()?; let s = l.iter().fold(r(0.0), |a, b| a + *b); if s.is_zero() { return Err(Err::Math); } Ok(Value::L(l.into_iter().map(|x| x / s * r(100.0)).collect())) }
            "ΔList" => { let l = first()?.list()?; if l.len() < 2 { return Err(Err::Dim); } Ok(Value::L(l.windows(2).map(|w| w[1] - w[0]).collect())) }
            "Max(" | "Min(" | "CellMax(" | "CellMin(" => {
                let up = k.contains("Max");
                if n == 1 { let l = first()?.list()?; let mut it = l.into_iter(); let mut m = re(it.next().ok_or(Err::Undefined)?)?; for x in it { let x = re(x)?; if (x > m) == up && x != m { m = x; } } return num(m); }
                need(2, 2)?;
                map2(v[0].clone(), v[1].clone(), |p, q| { let (p, q) = (re(p)?, re(q)?); Ok(r(if up { p.max(q) } else { p.min(q) })) })
            }
            "Fill(" => { need(2, 2)?; let (x, c) = (v[0].num()?, f(1)?); if !(1.0..=999.0).contains(&c) { return Err(Err::Arg); } Ok(Value::L(vec![x; c as usize])) }
            "Augment(" => { need(2, 2)?; match (v[0].clone(), v[1].clone()) { (Value::L(mut x), Value::L(y)) => { x.extend(y); Ok(Value::L(x)) } (Value::M(x), Value::M(y)) => { if x.rows != y.rows { return Err(Err::Dim); } let mut m = Mat::new(x.rows, x.cols + y.cols); for i in 0..m.rows { for j in 0..m.cols { m.set(i, j, if j < x.cols { x.at(i, j) } else { y.at(i, j - x.cols) }); } } Ok(Value::M(m)) } _ => Err(Err::Type) } }
            "List→Mat(" => { let ls: Vec<Vec<C>> = v.iter().map(|x| x.clone().list()).collect::<Res<_>>()?; if ls.is_empty() || ls.iter().any(|l| l.len() != ls[0].len()) { return Err(Err::Dim); } let mut m = Mat::new(ls[0].len(), ls.len()); for (j, l) in ls.iter().enumerate() { for (i, x) in l.iter().enumerate() { m.set(i, j, *x); } } Ok(Value::M(m)) }
            "Mat→List(" => { let m = first()?.mat()?; let c = f(1)? as usize; if c < 1 || c > m.cols { return Err(Err::Dim); } Ok(Value::L((0..m.rows).map(|i| m.at(i, c - 1)).collect())) }
            "GCD(" | "LCM(" => { need(1, 99)?; let mut it: Vec<i64> = vec![]; for x in &v { match x { Value::L(l) => for z in l { it.push(Value::N(*z).int()?); }, x => it.push(x.int()?) } } let g = crate::format::gcd; num(it.into_iter().reduce(|x, y| if k == "GCD(" { g(x, y) } else if x == 0 || y == 0 { 0 } else { (x / g(x, y)).saturating_mul(y).abs() }).unwrap() as f64) }
            "MOD(" => { need(2, 2)?; map2(v[0].clone(), v[1].clone(), |a, b| if b.is_zero() { Err(Err::Math) } else { Ok(r(re(a)?.rem_euclid(re(b)?))) }) }
            "MOD_Exp(" => { let (mut b, mut e, m) = (v[0].int()? as i128, v.get(1).ok_or(Err::Syntax)?.int()?, v.get(2).ok_or(Err::Syntax)?.int()? as i128); if m == 0 || e < 0 { return Err(Err::Arg); } let mut o = 1i128; b = b.rem_euclid(m); while e > 0 { if e & 1 == 1 { o = o * b % m; } b = b * b % m; e >>= 1; } num((o % m) as f64) }
            "Pol(" => { let (x, y) = (f(0)?, f(1)?); Ok(Value::L(vec![r(x.hypot(y)), r(tidy(y.atan2(x) / unit, 1e-14))])) }
            "Rec(" => { let z = C::polar(f(0)?, f(1)? * unit); Ok(Value::L(vec![r(tidy(z.re, 1e-15)), r(tidy(z.im, 1e-15))])) }
            "ProbP(" => real1(&|x| Ok(norm_cdf(x))), "ProbQ(" => real1(&|x| Ok(norm_between(0.0, x.abs()))), "ProbR(" => real1(&|x| Ok(norm_cdf(-x))),
            "Probt(" => { let g = |k: &str| self.stat.get(k).copied().ok_or(Err::Undefined); let (m, s) = (g("x̄")?, g("σx")?); real1(&|x| Ok((x - m) / s)) }
            "NormPD(" => { let (s, m) = (or(1, 1.0)?, or(2, 0.0)?); real1(&|x| Ok(norm_pdf((x - m) / s) / s)) }
            "NormCD(" => { let (s, m) = (or(2, 1.0)?, or(3, 0.0)?); if s <= 0.0 { return Err(Err::Math); } num(norm_between((f(0)? - m) / s, (f(1)? - m) / s)) }
            "InvNormCD(" => { // tail: -1 left (default), 1 right, 0 central
                let (tail, area, o) = if n >= 2 && matches!(v[0].real(), Ok(t) if t == -1.0 || t == 0.0 || t == 1.0) { (f(0)?, f(1)?, 1) } else { (-1.0, f(0)?, 0) };
                let (s, m) = (or(o + 1, 1.0)?, or(o + 2, 0.0)?);
                let z = |p: f64| inv_cdf(p, f64::NEG_INFINITY, norm_cdf).map(|z| tidy(z * s + m, 1e-13));
                if tail == 0.0 { Ok(Value::L(vec![r(z(0.5 - area / 2.0)?), r(z(0.5 + area / 2.0)?)])) } else { num(z(if tail < 0.0 { area } else { 1.0 - area })?) }
            }
            "tPD(" => { let d = f(1)?; real1(&|x| Ok(t_pdf(x, d))) } "tCD(" => num(t_between(f(0)?, f(1)?, f(2)?)), "InvTCD(" => { let d = f(1)?; num(-inv_cdf(f(0)?, f64::NEG_INFINITY, |t| t_cdf(t, d))?) }
            "ChiPD(" => { let d = f(1)?; real1(&|x| Ok(chi_pdf(x, d))) } "ChiCD(" => { let (l, u, d) = (f(0)?, f(1)?, f(2)?); num(chi_sf(l, d) - chi_sf(u, d)) } "InvChiCD(" => { let d = f(1)?; num(inv_cdf(1.0 - f(0)?, 0.0, |x| chi_cdf(x, d))?) }
            "FPD(" => { let (p, q) = (f(1)?, f(2)?); real1(&|x| Ok(f_pdf(x, p, q))) } "FCD(" => { let (l, u, p, q) = (f(0)?, f(1)?, f(2)?, f(3)?); num(f_sf(l, p, q) - f_sf(u, p, q)) } "InvFCD(" => { let (p, q) = (f(1)?, f(2)?); num(inv_cdf(1.0 - f(0)?, 0.0, |x| f_cdf(x, p, q))?) }
            "BinomialPD(" => { let (t, p) = (f(n - 2)?, f(n - 1)?); if n == 2 { return Ok(Value::L((0..=t as i64).map(|k| r(binom_pdf(k as f64, t, p))).collect())); } real1(&|x| Ok(binom_pdf(x, t, p))) }
            "BinomialCD(" => { let (t, p) = (f(n - 2)?, f(n - 1)?); if n == 4 { return num(sum_pdf(f(0)?, f(1)?, |k| binom_pdf(k, t, p))); } real1(&|x| Ok(sum_pdf(0.0, x, |k| binom_pdf(k, t, p)))) }
            "InvBinomialCD(" => { let (t, p) = (f(1)?, f(2)?); num(inv_discrete(f(0)?, 0.0, |k| binom_pdf(k, t, p))?) }
            "PoissonPD(" => { let l = f(1)?; real1(&|x| Ok(poisson_pdf(x, l))) } "PoissonCD(" => { let l = f(n - 1)?; if n == 3 { return num(sum_pdf(f(0)?, f(1)?, |k| poisson_pdf(k, l))); } real1(&|x| Ok(sum_pdf(0.0, x, |k| poisson_pdf(k, l)))) } "InvPoissonCD(" => { let l = f(1)?; num(inv_discrete(f(0)?, 0.0, |k| poisson_pdf(k, l))?) }
            "GeoPD(" => { let p = f(1)?; real1(&|x| Ok(geo_pdf(x, p))) } "GeoCD(" => { let p = f(n - 1)?; if n == 3 { return num(sum_pdf(f(0)?, f(1)?, |k| geo_pdf(k, p))); } real1(&|x| Ok(sum_pdf(1.0, x, |k| geo_pdf(k, p)))) } "InvGeoCD(" => { let p = f(1)?; num(inv_discrete(f(0)?, 1.0, |k| geo_pdf(k, p))?) }
            "HypergeoPD(" => { let (t, m, q) = (f(1)?, f(2)?, f(3)?); real1(&|x| Ok(hyper_pdf(x, t, m, q))) } "HypergeoCD(" => { let (t, m, q) = (f(n - 3)?, f(n - 2)?, f(n - 1)?); if n == 5 { return num(sum_pdf(f(0)?, f(1)?, |k| hyper_pdf(k, t, m, q))); } real1(&|x| Ok(sum_pdf(0.0, x, |k| hyper_pdf(k, t, m, q)))) } "InvHyperGeoCD(" => { let (t, m, q) = (f(1)?, f(2)?, f(3)?); num(inv_discrete(f(0)?, 0.0, |k| hyper_pdf(k, t, m, q))?) }
            _ if k.starts_with("Str") => {
                let s: Vec<char> = first()?.str()?.chars().collect();
                let st = |v: Vec<char>| Ok(Value::S(v.into_iter().collect()));
                let len = s.len();
                match k {
                    "StrLen(" => num(len as f64), "StrUpr(" => st(s.iter().flat_map(|c| c.to_uppercase()).collect()), "StrLwr(" => st(s.iter().flat_map(|c| c.to_lowercase()).collect()), "StrInv(" => st(s.into_iter().rev().collect()),
                    "StrLeft(" => st(s[..(f(1)? as usize).min(len)].to_vec()), "StrRight(" => st(s[len - (f(1)? as usize).min(len)..].to_vec()),
                    "StrMid(" => { let b = (f(1)? as usize).max(1) - 1; let e = b + or(2, 1e6)? as usize; st(s[b.min(len)..e.min(len).max(b.min(len))].to_vec()) }
                    "StrRotate(" | "StrShift(" => { if len == 0 { return st(s); } let d = or(1, 1.0)? as i64; st((0..len as i64).map(|i| { let j = i + d; if k == "StrShift(" && !(0..len as i64).contains(&j) { ' ' } else { s[j.rem_euclid(len as i64) as usize] } }).collect()) }
                    _ => { let o = v.get(1).ok_or(Err::Syntax)?.clone().str()?; let me: String = s.into_iter().collect(); match k { "StrCmp(" => num(match me.cmp(&o) { std::cmp::Ordering::Less => -1.0, std::cmp::Ordering::Equal => 0.0, _ => 1.0 }), "StrSrc(" => { let b = or(2, 1.0)? as usize - 1; let off = me.char_indices().nth(b).map_or(me.len(), |p| p.0); num(me[off..].find(&o).map_or(0.0, |i| (me[..off + i].chars().count() + 1) as f64)) } _ => Ok(Value::S(me + &o)) } }
                }
            }
            "Exp(" => { let s = first()?.str()?; self.eval_str(&s) }
            "Exp→Str(" => Ok(Value::S(crate::format::value(&first()?, &self.set, unit))),
            "Smpl_SI(" | "Smpl_SFV(" => { let (d, i, pv) = (f(0)?, f(1)?, f(2)?); let si = -d / if self.set.days360 { 360.0 } else { 365.0 } * pv * i / 100.0; num(if k == "Smpl_SI(" { si } else { si - pv }) }
            _ if k.starts_with("Cmpd_") => {
                let mut t = Tvm { n: 0.0, i: 0.0, pv: 0.0, pmt: 0.0, fv: 0.0, py: f(4)?, cy: f(5)?, begin: self.set.pay_begin };
                let g = [f(0)?, f(1)?, f(2)?, f(3)?];
                match k { "Cmpd_n(" => { (t.i, t.pv, t.pmt, t.fv) = (g[0], g[1], g[2], g[3]); num(t.solve_n()?) } "Cmpd_I%(" => { (t.n, t.pv, t.pmt, t.fv) = (g[0], g[1], g[2], g[3]); num(t.solve_i()?) } "Cmpd_PV(" => { (t.n, t.i, t.pmt, t.fv) = (g[0], g[1], g[2], g[3]); num(t.solve_pv()) } "Cmpd_PMT(" => { (t.n, t.i, t.pv, t.fv) = (g[0], g[1], g[2], g[3]); num(t.solve_pmt()) } _ => { (t.n, t.i, t.pv, t.pmt) = (g[0], g[1], g[2], g[3]); num(t.solve_fv()) } }
            }
            _ if k.starts_with("Amt_") => { let t = Tvm { n: 0.0, i: f(2)?, pv: f(3)?, pmt: f(4)?, fv: 0.0, py: f(5)?, cy: f(6)?, begin: self.set.pay_begin }; let o = t.amort(f(0)? as usize, f(1)? as usize)?; num(o[match k { "Amt_BAL(" => 0, "Amt_INT(" => 1, "Amt_PRN(" => 2, "Amt_ΣINT(" => 3, _ => 4 }]) }
            _ if k.starts_with("Cash_") => { let q = |e: Value| -> Res<Vec<f64>> { e.list()?.into_iter().map(re).collect() }; if k == "Cash_IRR(" { return num(finance::irr(&q(first()?)?)?); } let (i, cf) = (f(0)?, q(v.get(1).ok_or(Err::Syntax)?.clone())?); num(match k { "Cash_NPV(" => finance::npv(i, &cf), "Cash_NFV(" => finance::nfv(i, &cf), _ => finance::pbp(i, &cf)? }) }
            "Cnvt_EFF(" => num(finance::eff(f(0)?, f(1)?)), "Cnvt_APR(" => num(finance::apr(f(0)?, f(1)?)),
            "Cost(" => num(f(0)? * (1.0 - f(1)? / 100.0)), "Sell(" => num(f(0)? / (1.0 - f(1)? / 100.0)), "Margin(" => num((1.0 - f(0)? / f(1)?) * 100.0),
            "Days_Prd(" => num(finance::days((f(2)? as i64, f(0)? as i64, f(1)? as i64), (f(5)? as i64, f(3)? as i64, f(4)? as i64), self.set.days360)? as f64),
            "Bond_PRC(" | "Bond_YLD(" => {
                let (n, fr) = finance::coupons((f(2)? as i64, f(0)? as i64, f(1)? as i64), (f(5)? as i64, f(3)? as i64, f(4)? as i64), 2, self.set.days360)?;
                let (rdv, cpn, x) = (f(6)?, f(7)?, f(8)?);
                if k == "Bond_PRC(" { num(finance::bond_price(rdv, cpn, x, 2.0, n, fr).0) } else { num(solve(&mut |y| Ok(finance::bond_price(rdv, cpn, y, 2.0, n, fr).0 - x), cpn.max(1.0), -50.0, 1000.0)?) }
            }
            _ => Err(Err::Syntax),
        }
    }

    /// Runs one calculation line, including `→` assignment.
    pub fn exec(&mut self, s: &str) -> Res<Value> {
        let t = lex(s)?;
        let parts: Vec<&[T]> = t.split(|x| *x == T::K("→")).collect();
        let v = {
            let e = parse_tokens(parts[0])?;
            self.eval(&e)?
        };
        for p in &parts[1..] { self.assign(p, v.clone())?; }
        self.ans = v.clone();
        Ok(v)
    }
    pub fn assign(&mut self, t: &[T], v: Value) -> Res<()> {
        match t {
            [T::V(i)] => self.vars[*i as usize] = v.num()?,
            [T::V(a), T::K("~"), T::V(b)] => { let x = v.num()?; for i in *a..=*b { self.vars[i as usize] = x; } }
            [T::K("Ans")] => self.ans = v,
            [T::K("𝐘" | "𝐫"), T::Num(n)] => { let s = v.str()?; let f = self.funcs.get_mut((*n as usize).wrapping_sub(1)).ok_or(Err::Arg)?; f.a = crate::cell::Row::from_src(&s); f.on = true; }
            [T::K("Dim"), rest @ ..] => match (parse_tokens(rest)?, v) {
                (Ex::List(n), v) => { let (i, k) = (self.list_index(&n)?, v.int()?); if !(0..=999).contains(&k) { return Err(Err::Arg); } self.lists[i].resize(k as usize, C::default()); }
                (Ex::Mat(m), Value::L(d)) if d.len() == 2 => { let (a, b) = (d[0].re, d[1].re); if !(1.0..=99.0).contains(&a) || !(1.0..=99.0).contains(&b) { return Err(Err::Arg); } self.mats[m as usize].resize(a as usize, b as usize); }
                _ => return Err(Err::Syntax),
            },
            _ => match parse_tokens(t)? {
                Ex::Str(n) => { let i = self.eval(&n)?.int()?; *self.strs.get_mut((i - 1) as usize).ok_or(Err::Arg)? = v.str()?; }
                Ex::List(n) => { let i = match self.eval(&n)? { Value::S(s) => match self.list_names.iter().position(|x| *x == s) { Some(i) => i, None => { let i = (0..26).find(|i| self.lists[*i].is_empty()).ok_or(Err::Range)?; self.list_names[i] = s; i } }, _ => self.list_index(&n)? }; self.lists[i] = v.list()?; }
                Ex::ListEl(n, i) => { let (l, i, x) = (self.list_index(&n)?, self.eval(&i)?.int()?, v.num()?); let l = &mut self.lists[l]; if i < 1 || i as usize > l.len() + 1 { return Err(Err::Dim); } if i as usize == l.len() + 1 { l.push(x) } else { l[i as usize - 1] = x } }
                Ex::Mat(m) => self.mats[m as usize] = v.mat()?,
                Ex::Vct(m) => { let q = v.mat()?; if q.rows != 1 && q.cols != 1 { return Err(Err::Dim); } self.vcts[m as usize] = q; }
                Ex::MatEl(m, i, j) => { let (i, j, x) = (self.eval(&i)?.int()?, self.eval(&j)?.int()?, v.num()?); let m = &mut self.mats[m as usize]; if i < 1 || j < 1 || i as usize > m.rows || j as usize > m.cols { return Err(Err::Dim); } m.set(i as usize - 1, j as usize - 1, x); }
                Ex::W(k) => { let x = v.real()?; let w = &mut self.win; match k { "Xmin" => w.xmin = x, "Xmax" => w.xmax = x, "Xscl" => w.xscl = x, "Ymin" => w.ymin = x, "Ymax" => w.ymax = x, "Yscl" => w.yscl = x, "Tmin" => w.tmin = x, "Tmax" => w.tmax = x, "Tptch" => w.tptch = x, _ => return Err(Err::Syntax) } }
                _ => return Err(Err::Syntax),
            },
        }
        Ok(())
    }
}
fn root(x: f64, n: f64) -> f64 { if n == 2.0 { x.sqrt() } else if n == 3.0 { x.cbrt() } else { let y = x.powf(1.0 / n); let k = y.round(); if k.powf(n) == x { k } else { y } } }
fn tidy_unit(x: f64) -> f64 { let s = format!("{:.13e}", x); s.parse().unwrap_or(x) }
fn clean(m: Mat) -> Mat { Mat { d: m.d.iter().map(|z| c(tidy(z.re, 1e-13), tidy(z.im, 1e-13))).collect(), ..m } }
/// Characteristic polynomial by Faddeev–LeVerrier, highest power first.
pub fn charpoly(m: &Mat) -> Res<Vec<C>> {
    let n = m.rows;
    let mut co = vec![r(1.0)];
    let mut b = Mat::ident(n);
    for k in 1..=n {
        let ab = m.mul(&b)?;
        let t = (0..n).fold(r(0.0), |s, i| s + ab.at(i, i));
        let ck = -t / r(k as f64);
        co.push(ck);
        b = ab.zip(&Mat::ident(n), |x, i| x + i * ck)?;
    }
    Ok(co)
}
