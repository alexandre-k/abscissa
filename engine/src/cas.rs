//! Computer algebra: exact symbolic expressions with the ClassPad-style Action commands.
use crate::num::{Err, Res};
use std::collections::BTreeMap;

#[derive(Clone, Debug, PartialEq)]
pub enum E {
    Q(i128, i128),
    F(f64),
    S(String),
    Add(Vec<E>),
    Mul(Vec<E>),
    Pow(Box<E>, Box<E>),
    Fn(String, Vec<E>),
    Rel(&'static str, Box<E>, Box<E>),
    L(Vec<E>),
    M(Vec<Vec<E>>),
}
use E::*;
pub fn n(k: i128) -> E { Q(k, 1) }
pub fn s(x: &str) -> E { S(x.into()) }
fn gcd(a: i128, b: i128) -> i128 { if b == 0 { a.abs() } else { gcd(b, a % b) } }
fn q(a: i128, b: i128) -> E { if b == 0 { return F(f64::NAN); } let g = gcd(a, b).max(1); let k = if b < 0 { -1 } else { 1 }; Q(k * a / g, k * b / g) }
fn f64_of(e: &E) -> Option<f64> { match e { Q(a, b) => Some(*a as f64 / *b as f64), F(x) => Some(*x), _ => None } }
fn nadd(a: &E, b: &E) -> E {
    if let (Q(a1, b1), Q(a2, b2)) = (a, b) { if let Some(r) = (|| Some(q(a1.checked_mul(*b2)?.checked_add(a2.checked_mul(*b1)?)?, b1.checked_mul(*b2)?)))() { return r; } }
    F(f64_of(a).unwrap() + f64_of(b).unwrap())
}
fn nmul(a: &E, b: &E) -> E {
    if let (Q(a1, b1), Q(a2, b2)) = (a, b) { if let Some(r) = (|| Some(q(a1.checked_mul(*a2)?, b1.checked_mul(*b2)?)))() { return r; } }
    F(f64_of(a).unwrap() * f64_of(b).unwrap())
}
fn is_num(e: &E) -> bool { matches!(e, Q(..) | F(_)) }
fn zero(e: &E) -> bool { matches!(e, Q(0, _)) || matches!(e, F(x) if *x == 0.0) }
fn one(e: &E) -> bool { matches!(e, Q(1, 1)) }
fn isn(e: &E, k: i128) -> bool { *e == Q(k, 1) }
fn neg_num(e: &E) -> bool { matches!(e, Q(a, _) if *a < 0) || matches!(e, F(x) if *x < 0.0) }
fn key(e: &E) -> String { match e { S(x) => format!("b{x}"), Pow(b, x) => format!("{}^{:?}", key(b), x), Fn(f, a) => format!("c{f}{:?}", a), x => format!("d{:?}", x) } }

pub fn add(v: Vec<E>) -> E {
    let mut c = n(0);
    let mut m: BTreeMap<String, (E, E)> = BTreeMap::new();
    let mut stack: Vec<E> = v.into_iter().rev().collect();
    while let Some(e) = stack.pop() {
        match e {
            Add(w) => stack.extend(w.into_iter().rev()),
            e if is_num(&e) => c = nadd(&c, &e),
            e => {
                let (k, rest) = split_coef(e);
                let id = key(&rest);
                let old = m.remove(&id).map(|p| p.0).unwrap_or(n(0));
                m.insert(id, (nadd(&old, &k), rest));
            }
        }
    }
    let mut out: Vec<(i32, String, E)> = m.into_iter().filter(|(_, p)| !zero(&p.0)).map(|(id, (k, r))| (-degree(&r), id, mul(vec![k, r]))).collect();
    out.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.cmp(&b.1)));
    let mut out: Vec<E> = out.into_iter().map(|t| t.2).collect();
    if out.iter().any(|t| *t == s("∞")) && out.iter().any(|t| *t == mul(vec![n(-1), s("∞")])) { return s("undefined"); }
    if out.iter().any(|t| *t == s("∞")) { return s("∞"); }
    if !zero(&c) { let k = if out.iter().all(|t| *t == s("i") || matches!(t, Mul(v) if v.contains(&s("i")))) { 0 } else { out.len() }; out.insert(k, c); }
    match out.len() { 0 => n(0), 1 => out.pop().unwrap(), _ => Add(out) }
}
fn degree(e: &E) -> i32 { match e { S(x) if x.len() == 1 && x != "e" && x != "i" => 1, Pow(b, x) => match (&**b, &**x) { (b, Q(k, 1)) => degree(b) * (*k).clamp(-99, 99) as i32, _ => 0 }, Mul(v) => v.iter().map(degree).sum(), _ => 0 } }
fn split_coef(e: E) -> (E, E) { match e { Mul(mut v) if is_num(&v[0]) => { let k = v.remove(0); (k, if v.len() == 1 { v.pop().unwrap() } else { Mul(v) }) } e => (n(1), e) } }
pub fn mul(v: Vec<E>) -> E {
    let mut c = n(1);
    let mut b: Vec<(String, E, Vec<E>)> = vec![];
    let mut stack: Vec<E> = v.into_iter().rev().collect();
    while let Some(e) = stack.pop() {
        match e {
            Mul(w) => stack.extend(w.into_iter().rev()),
            M(m) if stack.is_empty() && b.is_empty() => return M(m.into_iter().map(|r| r.into_iter().map(|x| mul(vec![c.clone(), x])).collect()).collect()),
            e if is_num(&e) => c = nmul(&c, &e),
            e => {
                let (base, ex) = match e { Pow(b, x) => (*b, *x), e => (e, n(1)) };
                let id = key(&base);
                match b.iter_mut().find(|p| p.0 == id) { Some(p) => p.2.push(ex), None => b.push((id, base, vec![ex])) }
            }
        }
    }
    if zero(&c) { return if b.iter().any(|p| p.0 == "bundefined" || p.0 == "b∞") { s("undefined") } else { n(0) }; }
    let mut out = vec![];
    let mut again = false;
    for (_, base, ex) in b {
        let single = ex.len() == 1;
        let ex = add(ex);
        if zero(&ex) { continue; }
        let p = if single && !is_num(&base) { if one(&ex) { base } else { Pow(Box::new(base), Box::new(ex)) } } else { pow(base, ex) };
        match p { p if is_num(&p) => c = nmul(&c, &p), Mul(w) => { for x in w { if is_num(&x) { c = nmul(&c, &x) } else { again = true; out.push(x) } } } p => out.push(p) }
    }
    if again { out.push(c); return mul(out); }
    out.sort_by_key(key);
    // Numeric square roots combine: √2·√3 = √6
    let rad: Vec<usize> = out.iter().enumerate().filter(|(_, x)| matches!(x, Pow(b, e) if matches!(**b, Q(_, 1)) && **e == Q(1, 2))).map(|p| p.0).collect();
    if rad.len() > 1 {
        let mut k = 1i128;
        for i in rad.iter().rev() { if let Pow(b, _) = out.remove(*i) { if let Q(a, _) = *b { k *= a; } } }
        out.push(c); out.push(pow(n(k), Q(1, 2)));
        return mul(out);
    }
    if out.is_empty() { return c; }
    if out.contains(&s("∞")) && out.len() == 1 { return if neg_num(&c) { Mul(vec![n(-1), s("∞")]) } else { s("∞") }; }
    // A lone numeric factor distributes over a sum.
    if out.len() == 1 && !one(&c) { if let Add(w) = &out[0] { return add(w.iter().map(|t| mul(vec![c.clone(), t.clone()])).collect()); } }
    if !one(&c) { out.insert(0, c); }
    if out.len() == 1 { out.pop().unwrap() } else { Mul(out) }
}
pub fn sub(a: E, b: E) -> E { add(vec![a, neg(b)]) }
pub fn neg(a: E) -> E { mul(vec![n(-1), a]) }
pub fn div(a: E, b: E) -> E { mul(vec![a, pow(b, n(-1))]) }
fn ipow(a: i128, k: u32) -> Option<i128> { let mut r = 1i128; for _ in 0..k { r = r.checked_mul(a)?; } Some(r) }
pub fn sqrt(a: E) -> E { pow(a, Q(1, 2)) }
pub fn pow(b: E, x: E) -> E {
    if zero(&x) { return n(1); }
    if one(&x) { return b; }
    if one(&b) { return n(1); }
    if zero(&b) { return if neg_num(&x) { s("undefined") } else { n(0) }; }
    if let (Some(p), Some(e)) = (f64_of(&b), f64_of(&x)) { if matches!(b, F(_)) || matches!(x, F(_)) { if p > 0.0 || e.fract() == 0.0 { return F(p.powf(e)); } } }
    match (&b, &x) {
        (Q(a, d), Q(k, 1)) if k.abs() < 400 => { let (a, d) = if *k < 0 { (*d, *a) } else { (*a, *d) }; if let (Some(p), Some(r)) = (ipow(a, k.unsigned_abs() as u32), ipow(d, k.unsigned_abs() as u32)) { return q(p, r); } F(f64_of(&b).unwrap().powi(*k as i32)) }
        (Q(a, d), Q(p, r)) => {
            // Rational power: pull out perfect r-th powers and rationalise the denominator.
            if *a < 0 && r % 2 == 0 { return mul(vec![pow(s("i"), q(*p * 2, *r)), pow(Q(-a, *d), x.clone())]); }
            if *a < 0 { return mul(vec![if p % 2 == 0 { n(1) } else { n(-1) }, pow(Q(-a, *d), x.clone())]); }
            let whole = p.div_euclid(*r);
            if whole != 0 { return mul(vec![pow(b.clone(), n(whole)), pow(b.clone(), q(p - whole * r, *r))]); }
            if *d != 1 { return mul(vec![pow(n(*a), x.clone()), pow(n(*d), q(r - p, *r)), Q(1, *d)]); }
            let (mut out, mut rest, mut m, mut f) = (1i128, 1i128, *a, 2i128);
            while f * f <= m && f < 100_000 { let mut c = 0; while m % f == 0 { m /= f; c += 1; } if c > 0 { let t = c * *p; out *= ipow(f, (t / r) as u32).unwrap_or(1); let g = t % r; if g % p == 0 { rest *= ipow(f, (g / p) as u32).unwrap_or(1); } else { return Pow(Box::new(b), Box::new(x)); } } f += 1; }
            rest *= m;
            if rest == 1 { return n(out); }
            let root = Pow(Box::new(n(rest)), Box::new(x));
            if out == 1 { root } else { Mul(vec![n(out), root]) }
        }
        (S(i), Q(k, 1)) if i == "i" => match k.rem_euclid(4) { 0 => n(1), 1 => s("i"), 2 => n(-1), _ => Mul(vec![n(-1), s("i")]) },
        (S(i), Q(k, _)) if i == "∞" => if *k < 0 { n(0) } else { s("∞") },
        (S(e), _) if e == "e" => {
            if let Fn(f, a) = &x { if f == "ln" { return a[0].clone(); } }
            if x == s("∞") { return s("∞"); }
            if x == Mul(vec![n(-1), s("∞")]) { return n(0); }
            if let Mul(v) = &x {
                if let Some(i) = v.iter().position(|t| matches!(t, Fn(f, _) if f == "ln")) { let Fn(_, a) = v[i].clone() else { unreachable!() }; let mut r = v.clone(); r.remove(i); return pow(a[0].clone(), mul(r)); }
                if v.contains(&s("i")) && v.contains(&s("π")) && v.len() <= 3 && v.iter().all(|t| is_num(t) || matches!(t, S(_))) { let th = mul(v.iter().filter(|t| **t != s("i")).cloned().collect()); let (c, si) = (func("cos", vec![th.clone()]), func("sin", vec![th])); if !matches!(c, Fn(..)) { return add(vec![c, mul(vec![s("i"), si])]); } }
            }
            Pow(Box::new(b), Box::new(x))
        }
        (Pow(b2, y), Q(_, 1)) => pow((**b2).clone(), mul(vec![(**y).clone(), x])),
        (Pow(b2, y), Q(a, d)) if **y == n(2) && *a == 1 && *d == 2 => func("abs", vec![(**b2).clone()]),
        (Pow(b2, y), _) if **b2 == s("e") => pow(s("e"), mul(vec![(**y).clone(), x])),
        (Mul(v), Q(_, 1)) => mul(v.iter().map(|t| pow(t.clone(), x.clone())).collect()),
        (Mul(v), Q(..)) if is_num(&v[0]) && !neg_num(&v[0]) => { let mut r = v.clone(); let k = r.remove(0); mul(vec![pow(k, x.clone()), pow(mul(r), x)]) }
        _ => Pow(Box::new(b), Box::new(x)),
    }
}
/// π multiples with exact sine values.
fn trig_exact(f: &str, a: &E) -> Option<E> {
    let k = if zero(a) { n(0) } else if *a == s("π") { n(1) } else if let Mul(v) = a { if v.len() == 2 && v[1] == s("π") { v[0].clone() } else { return None } } else { return None };
    let Q(p, r) = k else { return None };
    if 12 % r != 0 && r != 12 { return None; }
    let t = (p * 12 / r).rem_euclid(24);
    let sine = |t: i128| -> E {
        let t = t.rem_euclid(24);
        let (sg, t) = if t >= 12 { (-1, t - 12) } else { (1, t) };
        let t = if t > 6 { 12 - t } else { t };
        let v = match t { 0 => n(0), 1 => add(vec![mul(vec![Q(1, 4), sqrt(n(6))]), mul(vec![Q(-1, 4), sqrt(n(2))])]), 2 => Q(1, 2), 3 => mul(vec![Q(1, 2), sqrt(n(2))]), 4 => mul(vec![Q(1, 2), sqrt(n(3))]), 5 => add(vec![mul(vec![Q(1, 4), sqrt(n(6))]), mul(vec![Q(1, 4), sqrt(n(2))])]), _ => n(1) };
        mul(vec![n(sg), v])
    };
    Some(match f { "sin" => sine(t), "cos" => sine(t + 6), _ => { let c = sine(t + 6); if zero(&c) { return Some(s("undefined")); } match t % 12 { 1 => sub(n(2), sqrt(n(3))), 5 => add(vec![n(2), sqrt(n(3))]), 7 => neg(add(vec![n(2), sqrt(n(3))])), 11 => sub(sqrt(n(3)), n(2)), _ => div(sine(t), c) } } })
}
fn leading_neg(e: &E) -> bool { match e { Mul(v) => neg_num(&v[0]), Add(v) => leading_neg(&v[0]), e => neg_num(e) } }
pub fn func(f: &str, a: Vec<E>) -> E {
    let x = a[0].clone();
    if let F(v) = x { if a.len() == 1 { if let Some(y) = nfun(f, v) { return F(y); } } }
    match f {
        "sin" | "cos" | "tan" => {
            if let Some(v) = trig_exact(f, &x) { return v; }
            if leading_neg(&x) { let y = Fn(f.into(), vec![neg(x)]); return if f == "cos" { y } else { neg(y) }; }
            if let Fn(g, b) = &x { let b = b[0].clone(); match (f, g.as_str()) { ("sin", "asin") | ("cos", "acos") | ("tan", "atan") => return b, ("sin", "acos") | ("cos", "asin") => return sqrt(sub(n(1), pow(b, n(2)))), _ => {} } }
        }
        "asin" | "acos" | "atan" => {
            if leading_neg(&x) { let y = func(f, vec![neg(x)]); return if f == "acos" { sub(s("π"), y) } else { neg(y) }; }
            for (k, d) in [(0, 1), (1, 12), (1, 6), (1, 4), (1, 3), (5, 12), (1, 2)] { let th = mul(vec![Q(k, d), s("π")]); let g = &f[1..]; let th = if f == "acos" { sub(mul(vec![Q(1, 2), s("π")]), th) } else { th }; if trig_exact(g, &th).map_or(false, |v| v == x) { return th; } }
            if f == "atan" && x == s("∞") { return mul(vec![Q(1, 2), s("π")]); }
        }
        "ln" => {
            if one(&x) { return n(0); }
            if x == s("e") { return n(1); }
            if x == s("∞") { return x; }
            if zero(&x) { return neg(s("∞")); }
            if x == s("i") { return mul(vec![Q(1, 2), s("π"), s("i")]); }
            if neg_num(&x) { return add(vec![func("ln", vec![neg(x)]), mul(vec![s("π"), s("i")])]); }
            if let Pow(b, k) = &x { if **b == s("e") || (is_num(b) && is_num(k)) { return mul(vec![(**k).clone(), func("ln", vec![(**b).clone()])]); } }
            if let Q(a, b) = x { if b != 1 { return sub(func("ln", vec![n(a)]), func("ln", vec![n(b)])); } let mut r = 2u32; while r < 40 { let k = (a as f64).powf(1.0 / r as f64).round() as i128; if k > 1 && ipow(k, r) == Some(a) { return mul(vec![n(r as i128), func("ln", vec![n(k)])]); } r += 1; } }
        }
        "log" => { let b = a.get(1).cloned().unwrap_or(n(10)); return div(func("ln", vec![x]), func("ln", vec![b])); }
        "abs" => { if is_num(&x) { return if neg_num(&x) { neg(x) } else { x }; } if let Some((re, im)) = complex(&x) { if !zero(&im) && free_syms(&x).is_empty() { return sqrt(add(vec![pow(re, n(2)), pow(im, n(2))])); } } if free_syms(&x).is_empty() { if let Some(v) = approx(&x) { return if v < 0.0 { neg(x) } else { x }; } } if leading_neg(&x) { return func("abs", vec![neg(x)]); } if let Fn(g, _) = &x { if g == "abs" { return x; } } }
        "sinh" | "tanh" | "asinh" | "atanh" => { if zero(&x) { return n(0); } if leading_neg(&x) { return neg(func(f, vec![neg(x)])); } }
        "cosh" => { if zero(&x) { return n(1); } if leading_neg(&x) { return func(f, vec![neg(x)]); } }
        "fact" => if let Q(k, 1) = x { if (0..=33).contains(&k) { return n((1..=k).product()); } },
        "sign" => if let Some(v) = f64_of(&x) { return n(if v > 0.0 { 1 } else if v < 0.0 { -1 } else { 0 }); },
        _ => {}
    }
    Fn(f.into(), a)
}
fn nfun(f: &str, x: f64) -> Option<f64> {
    Some(match f { "sin" => x.sin(), "cos" => x.cos(), "tan" => x.tan(), "asin" => x.asin(), "acos" => x.acos(), "atan" => x.atan(), "ln" => x.ln(), "abs" => x.abs(), "sinh" => x.sinh(), "cosh" => x.cosh(), "tanh" => x.tanh(), "asinh" => x.asinh(), "acosh" => x.acosh(), "atanh" => x.atanh(), "sign" => x.signum(), "floor" => x.floor(), "erf" => 2.0 * crate::special::norm_cdf(x * 2f64.sqrt()) - 1.0, "fact" => (crate::special::lgamma(x + 1.0)).exp(), _ => return None })
}
pub fn approx(e: &E) -> Option<f64> {
    Some(match e {
        Q(..) | F(_) => f64_of(e)?,
        S(x) => match x.as_str() { "π" => std::f64::consts::PI, "e" => std::f64::consts::E, "∞" => f64::INFINITY, _ => return None },
        Add(v) => v.iter().map(approx).sum::<Option<f64>>()?,
        Mul(v) => v.iter().map(approx).product::<Option<f64>>()?,
        Pow(b, x) => { let (b, k) = (approx(b)?, approx(x)?); if b < 0.0 { if let Q(p, r) = **x { if r % 2 == 1 { let m = (-b).powf(k); return Some(if p % 2 == 0 { m } else { -m }); } } } let v = b.powf(k); if v.is_nan() { return None; } v }
        Fn(f, a) => nfun(f, approx(&a[0])?).filter(|v| !v.is_nan())?,
        _ => return None,
    })
}
/// Rebuilds bottom-up through a mapping.
pub fn rebuild(e: &E, f: &dyn std::ops::Fn(E) -> E) -> E {
    let g = |x: &E| rebuild(x, f);
    f(match e { Add(v) => add(v.iter().map(g).collect()), Mul(v) => mul(v.iter().map(g).collect()), Pow(b, x) => pow(g(b), g(x)), Fn(k, a) => func(k, a.iter().map(g).collect()), Rel(o, a, b) => Rel(o, Box::new(g(a)), Box::new(g(b))), L(v) => L(v.iter().map(g).collect()), M(m) => M(m.iter().map(|r| r.iter().map(g).collect()).collect()), x => x.clone() })
}
pub fn subst(e: &E, v: &str, x: &E) -> E { rebuild(e, &|t| if matches!(&t, S(k) if k == v) { x.clone() } else { t }) }
pub fn has(e: &E, v: &str) -> bool { match e { S(k) => k == v, Add(w) | Mul(w) | Fn(_, w) | L(w) => w.iter().any(|t| has(t, v)), Pow(a, b) | Rel(_, a, b) => has(a, v) || has(b, v), M(m) => m.iter().flatten().any(|t| has(t, v)), _ => false } }
pub fn free_syms(e: &E) -> Vec<String> {
    fn go(e: &E, o: &mut Vec<String>) { match e { S(k) => if !matches!(k.as_str(), "π" | "e" | "i" | "∞" | "undefined") && !o.contains(k) { o.push(k.clone()) }, Add(w) | Mul(w) | Fn(_, w) | L(w) => w.iter().for_each(|t| go(t, o)), Pow(a, b) | Rel(_, a, b) => { go(a, o); go(b, o) } M(m) => m.iter().flatten().for_each(|t| go(t, o)), _ => {} } }
    let mut o = vec![]; go(e, &mut o); o.sort_by_key(|k| (k != "x", k.clone())); o
}
pub fn expand(e: &E) -> E {
    rebuild(e, &|t| match t {
        Mul(v) => {
            if !v.iter().any(|x| matches!(x, Add(_))) { return Mul(v); }
            let mut acc = vec![n(1)];
            for f in v { let ts = match f { Add(w) => w, x => vec![x] }; if acc.len() * ts.len() > 4000 { return s("undefined"); } let w: Vec<E> = acc.iter().flat_map(|a| ts.iter().map(move |b| mul(vec![a.clone(), b.clone()]))).collect(); acc = match add(w) { Add(w) => w, x => vec![x] }; }
            add(acc)
        }
        Pow(b, x) => match (*b, *x) { (Add(w), Q(k, 1)) if k > 1 && k < 40 => { let mut acc = Add(w.clone()); for _ in 1..k { acc = expand_mul(&acc, &w); } acc } (Add(w), Q(k, 1)) if k < -1 && k > -40 => { let mut acc = Add(w.clone()); for _ in 1..-k { acc = expand_mul(&acc, &w); } pow(acc, n(-1)) } (b, x) => Pow(Box::new(b), Box::new(x)) },
        x => x,
    })
}
fn expand_mul(a: &E, w: &[E]) -> E { let ts = match a { Add(t) => t.clone(), x => vec![x.clone()] }; add(ts.iter().flat_map(|p| w.iter().map(move |r| mul(vec![p.clone(), r.clone()]))).collect()) }
/// Coefficients, lowest power first, when `e` is a polynomial in `v`.
pub fn poly(e: &E, v: &str) -> Option<Vec<E>> {
    let e = expand(e);
    let mut c: Vec<Vec<E>> = vec![];
    for t in match e { Add(w) => w, x => vec![x] } {
        let (mut d, mut k) = (0usize, vec![]);
        for f in match t { Mul(w) => w, x => vec![x] } { match &f { S(x) if x == v => d += 1, Pow(b, x) if **b == s(v) => match **x { Q(p, 1) if p > 0 && p < 200 => d += p as usize, _ => return None }, f if has(f, v) => return None, _ => k.push(f) } }
        while c.len() <= d { c.push(vec![]); }
        c[d].push(mul(k));
    }
    let mut c: Vec<E> = c.into_iter().map(add).collect();
    while c.len() > 1 && zero(c.last().unwrap()) { c.pop(); }
    if c.is_empty() { c.push(n(0)); }
    Some(c)
}
fn unpoly(c: &[E], v: &str) -> E { add(c.iter().enumerate().map(|(i, k)| mul(vec![k.clone(), pow(s(v), n(i as i128))])).collect()) }
type P = Vec<(i128, i128)>;
fn rpoly(e: &E, v: &str) -> Option<P> { poly(e, v)?.into_iter().map(|c| if let Q(a, b) = c { Some((a, b)) } else { None }).collect() }
fn ep(p: &P) -> Vec<E> { p.iter().map(|c| Q(c.0, c.1)).collect() }
fn pe(v: Vec<E>) -> Option<P> { let mut p: P = v.into_iter().map(|c| if let Q(a, b) = c { Some((a, b)) } else { None }).collect::<Option<_>>()?; while p.len() > 1 && p.last().unwrap().0 == 0 { p.pop(); } Some(p) }
fn pdiv(a: &P, b: &P) -> Option<(P, P)> {
    let (mut r, b) = (ep(a), ep(b));
    let lead = pow(b.last()?.clone(), n(-1));
    let mut quo = vec![n(0); (a.len() + 1).saturating_sub(b.len()).max(1)];
    while r.len() >= b.len() && !(r.len() == 1 && zero(&r[0])) { let k = nmul(r.last().unwrap(), &lead); let d = r.len() - b.len(); for i in 0..b.len() { r[d + i] = nadd(&r[d + i], &nmul(&nmul(&k, &b[i]), &n(-1))); } quo[d] = k; r.pop(); if r.is_empty() { r.push(n(0)); break; } while r.len() > 1 && zero(r.last().unwrap()) { r.pop(); } }
    Some((pe(quo)?, pe(r)?))
}
fn pzero(p: &P) -> bool { p.iter().all(|c| c.0 == 0) }
fn monic(p: &P) -> Option<P> { let l = pow(ep(p).pop()?, n(-1)); pe(ep(p).iter().map(|c| nmul(c, &l)).collect()) }
fn pgcd(a: &P, b: &P) -> Option<P> { let (mut a, mut b) = (a.clone(), b.clone()); while !pzero(&b) { let r = pdiv(&a, &b)?.1; a = b; b = if pzero(&r) { r } else { monic(&r)? }; } monic(&a) }
/// Integer-coefficient primitive part and content.
fn primitive(p: &P) -> Option<(E, Vec<i128>)> { let l = p.iter().try_fold(1i128, |l, c| (l / gcd(l, c.1)).checked_mul(c.1))?; let v: Vec<i128> = p.iter().map(|c| c.0.checked_mul(l / c.1)).collect::<Option<_>>()?; let mut g = v.iter().fold(0, |g, c| gcd(g, *c)).max(1); if *v.last()? < 0 { g = -g; } Some((q(g, l), v.iter().map(|c| c / g).collect())) }
fn divisors(k: i128) -> Vec<i128> { let k = k.abs(); let mut v = vec![]; let mut i = 1; while i * i <= k && i < 50_000 { if k % i == 0 { v.push(i); if i != k / i { v.push(k / i); } } i += 1; } v }
fn ev(p: &[i128], x: i128) -> Option<i128> { p.iter().rev().try_fold(0i128, |s, c| s.checked_mul(x)?.checked_add(*c)) }
/// Factors over the rationals: (content, [(factor, multiplicity)]).
fn pfactor(p: &P) -> Option<(E, Vec<(Vec<i128>, i128)>)> {
    let (c, mut v) = primitive(p)?;
    let mut out: Vec<(Vec<i128>, i128)> = vec![];
    let mut push = |f: Vec<i128>| match out.iter_mut().find(|o| o.0 == f) { Some(o) => o.1 += 1, None => out.push((f, 1)) };
    let quo = |v: &Vec<i128>, f: &Vec<i128>| -> Option<Vec<i128>> { let (q, r) = pdiv(&v.iter().map(|c| (*c, 1)).collect(), &f.iter().map(|c| (*c, 1)).collect())?; if pzero(&r) && q.iter().all(|c| c.1 == 1) { Some(q.iter().map(|c| c.0).collect()) } else { None } };
    while v.len() > 1 && v[0] == 0 { v.remove(0); push(vec![0, 1]); }
    'lin: while v.len() > 2 {
        for b in divisors(*v.last()?) { for a in divisors(v[0]) { for a in [a, -a] { if gcd(a, b) == 1 { let f = vec![-a, b]; if let Some(w) = quo(&v, &f) { v = w; push(f); continue 'lin; } } } } }
        break;
    }
    // Kronecker's method for quadratic factors.
    'quad: while v.len() > 4 {
        let (y0, y1, y2) = (ev(&v, 0)?, ev(&v, 1)?, ev(&v, -1)?);
        let (d0, d1, d2) = (divisors(y0), divisors(y1), divisors(y2));
        if d0.len() * d1.len() * d2.len() > 60_000 { break; }
        for a in &d0 { for b in &d1 { for b in [*b, -*b] { for e in &d2 { for e in [*e, -*e] {
            let (sum, dif) = (b + e, b - e);
            if sum % 2 != 0 || dif % 2 != 0 { continue; }
            let mut f = vec![*a, dif / 2, sum / 2 - a];
            if f[2] == 0 { continue; }
            if f[2] < 0 { f = f.iter().map(|x| -x).collect(); }
            if v.last()? % f[2] != 0 { continue; }
            if let Some(w) = quo(&v, &f) { v = w; push(f); continue 'quad; }
        } } } } }
        break;
    }
    if v.len() > 1 { push(v); }
    Some((c, out))
}
fn ipoly(f: &[i128], v: &str) -> E { unpoly(&f.iter().map(|c| n(*c)).collect::<Vec<_>>(), v) }
fn raw_mul(mut v: Vec<E>) -> E { v.retain(|x| !one(x)); if v.iter().any(zero) { return n(0); } match v.len() { 0 => n(1), 1 => v.pop().unwrap(), _ => Mul(v) } }
fn raw_pow(b: E, k: i128) -> E { if k == 1 { b } else { Pow(Box::new(b), Box::new(n(k))) } }
fn split(e: &E) -> (E, E) { // numerator, denominator
    let (mut a, mut b) = (vec![], vec![]);
    for f in match e { Mul(v) => v.clone(), x => vec![x.clone()] } { match &f { Q(p, r) => { a.push(n(*p)); b.push(n(*r)); } Pow(x, k) if leading_neg(k) => b.push(pow((**x).clone(), neg((**k).clone()))), _ => a.push(f) } }
    (mul(a), mul(b))
}
/// Single fraction in lowest terms.
pub fn combine(e: &E) -> E {
    let e = rebuild(e, &|t| match t { Add(v) => {
        let parts: Vec<(E, E)> = v.iter().map(split).collect();
        if parts.iter().all(|p| is_num(&p.1)) { return Add(v); }
        let mut den = n(1);
        for (_, d) in &parts { let g = cancel(&den, d); den = mul(vec![den.clone(), g.1]); }
        let num = add(parts.iter().map(|(a, d)| { let (p, _) = cancel(&den, d); mul(vec![a.clone(), p]) }).collect());
        let (a, b) = cancel(&expand(&num), &den);
        div(a, b)
    } x => x });
    let (a, b) = split(&e);
    if one(&b) { return e; }
    let (a, b) = cancel(&a, &b);
    div(a, b)
}
fn cancel(a: &E, b: &E) -> (E, E) {
    let r = div(a.clone(), b.clone());
    let (a, b) = split(&r);
    let v = free_syms(&b);
    if v.len() == 1 { if let (Some(p), Some(q)) = (rpoly(&a, &v[0]), rpoly(&b, &v[0])) { if let Some(g) = pgcd(&p, &q) { if g.len() > 1 { if let (Some(x), Some(y)) = (pdiv(&p, &g), pdiv(&q, &g)) { if let (Some((c1, p1)), Some((c2, p2))) = (primitive(&x.0), primitive(&y.0)) { let c = nmul(&c1, &pow(c2, n(-1))); let Q(k, m) = c else { return (a, b) }; return (mul(vec![n(k), ipoly(&p1, &v[0])]), mul(vec![n(m), ipoly(&p2, &v[0])])); } } } } } }
    (a, b)
}
pub fn factor(e: &E, roots: bool) -> E {
    match e { Rel(o, a, b) => return Rel(o, Box::new(factor(a, roots)), Box::new(factor(b, roots))), L(v) => return L(v.iter().map(|x| factor(x, roots)).collect()), Q(k, 1) if k.abs() > 3 && k.abs() < 1i128 << 50 => {
        let (mut k, mut v, mut d) = (*k, vec![], 2i128); if k < 0 { v.push(n(-1)); k = -k; }
        while d * d <= k { let mut c = 0; while k % d == 0 { k /= d; c += 1; } if c > 0 { v.push(raw_pow(n(d), c)); } d += 1; } if k > 1 { v.push(n(k)); } return raw_mul(v);
    } _ => {} }
    let c = combine(e);
    let (a, b) = split(&c);
    if !one(&b) { return raw_mul(vec![factor(&a, roots), Pow(Box::new(factor(&b, roots)), Box::new(n(-1)))]); }
    let vars = free_syms(&a);
    if vars.len() == 1 {
        let v = &vars[0];
        if let Some(p) = rpoly(&a, v) { if let Some((c, fs)) = pfactor(&p) {
            let mut out = vec![c];
            for (f, k) in fs {
                if roots && f.len() == 3 { let (x0, x1, x2) = (f[0], f[1], f[2]); let d = x1 * x1 - 4 * x0 * x2; if d >= 0 { let rt = sqrt(n(d)); out.push(raw_pow(n(x2), k)); for sg in [1, -1] { let r = expand(&div(add(vec![n(-x1), mul(vec![n(sg), rt.clone()])]), n(2 * x2))); out.push(raw_pow(sub(s(v), r), k)); } continue; } }
                out.push(raw_pow(ipoly(&f, v), k));
            }
            return raw_mul(out);
        } }
        return c;
    }
    let ex = expand(&a);
    let Add(ts) = &ex else { return ex };
    // Common monomial factor.
    let fac = |t: &E| match t { Mul(v) => v.clone(), x => vec![x.clone()] };
    let mut common: Vec<E> = vec![];
    for v in &vars { let k = ts.iter().map(|t| fac(t).iter().map(|f| match f { S(x) if x == v => 1, Pow(b, x) if **b == s(v) => if let Q(k, 1) = **x { k } else { 0 }, _ => 0 }).sum::<i128>()).min().unwrap_or(0); if k > 0 { common.push(raw_pow(s(v), k)); } }
    let g = ts.iter().map(|t| match &fac(t)[0] { Q(k, 1) => *k, F(_) | Q(..) => 1, _ => 1 }).fold(0, gcd).max(1);
    let g = if leading_neg(&ts[0]) { -g } else { g };
    if !common.is_empty() || g != 1 { let rest = expand(&div(ex.clone(), mul([vec![n(g)], common.clone()].concat()))); let mut o = vec![n(g)]; o.extend(common); match factor(&rest, roots) { Mul(w) => o.extend(w), x => o.push(x) } return raw_mul(o); }
    for v in &vars {
        let Some(p) = poly(&ex, v) else { continue };
        if p.len() == 3 {
            let d = expand(&sub(pow(p[1].clone(), n(2)), mul(vec![n(4), p[0].clone(), p[2].clone()])));
            if let Some(rt) = perfect_sqrt(&d) {
                let r: Vec<E> = [1, -1].iter().map(|k| combine(&div(add(vec![neg(p[1].clone()), mul(vec![n(*k), rt.clone()])]), mul(vec![n(2), p[2].clone()])))).collect();
                let mut lead = p[2].clone();
                let mut o = vec![];
                for x in r { let (a, b) = split(&expand(&x)); let (a, b) = if matches!(a, Add(_)) { let (a2, b2) = split(&combine(&x)); (a2, b2) } else { (a, b) }; o.push(expand(&sub(mul(vec![b.clone(), s(v)]), a))); lead = combine(&div(lead, b)); }
                if o[0] == o[1] { o = vec![raw_pow(o[0].clone(), 2)]; }
                o.insert(0, lead);
                return raw_mul(o);
            }
        } else if p.len() == 2 { let (a, b) = (factor(&p[1], roots), factor(&p[0], roots)); let fa = fac(&a); let fb = fac(&b); let cm: Vec<E> = fa.iter().filter(|x| !is_num(x) && fb.contains(x)).cloned().collect(); if !cm.is_empty() { let g = mul(cm); let rest = expand(&add(vec![mul(vec![combine(&div(p[1].clone(), g.clone())), s(v)]), combine(&div(p[0].clone(), g.clone()))])); return raw_mul(vec![g, rest]); } }
    }
    ex
}
fn perfect_sqrt(d: &E) -> Option<E> {
    if let Q(a, b) = d { if *a < 0 { return None; } let r = sqrt(Q(*a, *b)); return if is_num(&r) { Some(r) } else { None }; }
    let vars = free_syms(d);
    let v = vars.first()?;
    let p = poly(d, v)?;
    match p.len() { 1 => None, 3 => { let (a, c) = (perfect_sqrt(&p[2])?, perfect_sqrt(&p[0])?); for k in [1, -1] { let t = add(vec![mul(vec![a.clone(), s(v)]), mul(vec![n(k), c.clone()])]); if expand(&pow(t.clone(), n(2))) == *d { return Some(t); } } None } l if l % 2 == 1 && p[..l - 1].iter().all(zero) => Some(mul(vec![perfect_sqrt(&p[l - 1])?, pow(s(v), n(l as i128 / 2))])), _ => None }
}
fn weight(e: &E) -> usize { match e { Q(a, b) => 1 + (*b != 1) as usize + (a.abs() > 999) as usize, F(_) | S(_) => 1, Add(v) | Mul(v) | L(v) => 1 + v.iter().map(weight).sum::<usize>(), Pow(a, b) => 1 + weight(a) + weight(b), Fn(_, v) => 2 + v.iter().map(weight).sum::<usize>(), Rel(_, a, b) => weight(a) + weight(b), M(m) => m.iter().flatten().map(weight).sum() } }
pub fn simplify(e: &E) -> E {
    match e { Rel(o, a, b) => return Rel(o, Box::new(simplify(a)), Box::new(simplify(b))), L(v) => return L(v.iter().map(simplify).collect()), M(m) => return M(m.iter().map(|r| r.iter().map(simplify).collect()).collect()), _ => {} }
    // sin² + cos² = 1, by rewriting even powers of cos through sin and vice versa.
    let trig = |to: &str, from: &str, e: &E| { let (to, from) = (to.to_string(), from.to_string()); expand(&rebuild(e, &|t| match &t { Pow(b, x) => match (&**b, &**x) { (Fn(f, a), Q(k, 1)) if *f == from && *k >= 2 => mul(vec![pow(sub(n(1), pow(Fn(to.clone(), a.clone()), n(2))), n(k / 2)), pow(Fn(from.clone(), a.clone()), n(k % 2))]), _ => t }, _ => t })) };
    let tan = rebuild(e, &|t| match &t { Fn(f, a) if f == "tan" => div(Fn("sin".into(), a.clone()), Fn("cos".into(), a.clone())), _ => t });
    let x = expand(e);
    let c = combine(e);
    let mut v = vec![e.clone(), x.clone(), c.clone(), trig("sin", "cos", e), trig("cos", "sin", e), combine(&trig("sin", "cos", &combine(&tan))), combine(&trig("cos", "sin", &combine(&tan))), denest(&x)];
    let rat = rationalize(&c);
    v.push(rat);
    v.into_iter().filter(|x| !has(x, "undefined") || has(e, "undefined")).min_by_key(weight).unwrap_or_else(|| s("undefined"))
}
fn rationalize(e: &E) -> E { // multiply through by the conjugate of a two-term surd denominator
    let (a, b) = split(e);
    if let Add(v) = &b { if v.len() == 2 && free_syms(&b).is_empty() { let conj = add(vec![v[0].clone(), neg(v[1].clone())]); let d = expand(&mul(vec![b.clone(), conj.clone()])); if is_num(&d) && !zero(&d) { return expand(&div(expand(&mul(vec![a, conj])), d)); } } }
    e.clone()
}
fn denest(e: &E) -> E { // √(a+b√c) = √p ± √q, and ⁿ√(a+b√c) = p + q√c
    rebuild(e, &|t| { if let Pow(b, x) = &t { if let (Q(1, k), Add(v)) = (&**x, &**b) { if *k > 2 && v.len() == 2 { if let (Some(sv), Q(a, 1)) = (approx(&v[0]), &v[1]) {
            let surd = match &v[0] { Mul(w) if w.len() == 2 => w[1].clone(), y => y.clone() };
            let root = |x: f64| x.signum() * x.abs().powf(1.0 / *k as f64);
            let (p, m) = (root(*a as f64 + sv), root(*a as f64 - sv));
            let rat = |x: f64| { let y = (x * 12.0).round(); if (x * 12.0 - y).abs() < 1e-7 { Some(q(y as i128, 12)) } else { None } };
            if let (Some(sq), true) = (approx(&surd), matches!(&surd, Pow(_, h) if **h == Q(1, 2))) { if let (Some(p), Some(m)) = (rat((p + m) / 2.0), rat((p - m) / 2.0 / sq)) { let c = add(vec![mul(vec![m, surd]), p]); if expand(&pow(c.clone(), n(*k))) == **b { return c; } } }
        } } } } if let Pow(b, x) = &t { if **x == Q(1, 2) { if let Add(v) = &**b { if v.len() == 2 { if let (surd, Q(a, 1)) = (&v[0], &v[1]) { let sq = expand(&pow(surd.clone(), n(2))); if let Q(m, 1) = sq { let d = a * a - m; if d >= 0 { if let Q(k, 1) = sqrt(n(d)) { let sg = if leading_neg(surd) { -1 } else { 1 }; return add(vec![sqrt(q(a + k, 2)), mul(vec![n(sg), sqrt(q(a - k, 2))])]); } } } } } } } } t })
}
/// Real and imaginary parts when every symbol is treated as real.
pub fn complex(e: &E) -> Option<(E, E)> {
    if !has(e, "i") { return Some((e.clone(), n(0))); }
    let e = expand(&rebuild(e, &|t| match &t {
        Pow(b, k) if **k == n(-1) && has(b, "i") => match complex(b) { Some((r, i)) => { let d = expand(&add(vec![pow(r.clone(), n(2)), pow(i.clone(), n(2))])); mul(vec![add(vec![r, neg(mul(vec![i, s("i")]))]), pow(d, n(-1))]) } None => t.clone() },
        Pow(b, k) if **b == s("e") && has(k, "i") => match complex(k) { Some((r, i)) => mul(vec![pow(s("e"), r), add(vec![func("cos", vec![i.clone()]), mul(vec![s("i"), func("sin", vec![i])])])]), None => t.clone() },
        _ => t }));
    let (mut re, mut im) = (vec![], vec![]);
    for t in match e { Add(v) => v, x => vec![x] } { if !has(&t, "i") { re.push(t); continue; } let v = match t { Mul(v) => v, x => vec![x] }; let r: Vec<E> = v.iter().filter(|x| **x != s("i")).cloned().collect(); if r.len() + 1 != v.len() || r.iter().any(|x| has(x, "i")) { return None; } im.push(mul(r)); }
    Some((add(re), add(im)))
}

pub fn diff(e: &E, v: &str) -> E {
    if !has(e, v) { return n(0); }
    match e {
        S(_) => n(1),
        Add(w) => add(w.iter().map(|t| diff(t, v)).collect()),
        Mul(w) => add((0..w.len()).map(|i| { let mut p = w.clone(); p[i] = diff(&w[i], v); mul(p) }).collect()),
        Pow(b, x) => if !has(x, v) { mul(vec![(**x).clone(), pow((**b).clone(), sub((**x).clone(), n(1))), diff(b, v)]) } else if !has(b, v) { mul(vec![e.clone(), func("ln", vec![(**b).clone()]), diff(x, v)]) } else { mul(vec![e.clone(), diff(&mul(vec![(**x).clone(), func("ln", vec![(**b).clone()])]), v)]) },
        Fn(f, a) => {
            let u = a[0].clone();
            let d = match f.as_str() {
                "sin" => func("cos", vec![u.clone()]), "cos" => neg(func("sin", vec![u.clone()])), "tan" => pow(func("cos", vec![u.clone()]), n(-2)),
                "asin" => pow(sub(n(1), pow(u.clone(), n(2))), Q(-1, 2)), "acos" => neg(pow(sub(n(1), pow(u.clone(), n(2))), Q(-1, 2))), "atan" => pow(add(vec![n(1), pow(u.clone(), n(2))]), n(-1)),
                "ln" => pow(u.clone(), n(-1)), "sinh" => func("cosh", vec![u.clone()]), "cosh" => func("sinh", vec![u.clone()]), "tanh" => pow(func("cosh", vec![u.clone()]), n(-2)),
                "asinh" => pow(add(vec![pow(u.clone(), n(2)), n(1)]), Q(-1, 2)), "acosh" => pow(sub(pow(u.clone(), n(2)), n(1)), Q(-1, 2)), "atanh" => pow(sub(n(1), pow(u.clone(), n(2))), n(-1)),
                "abs" => func("sign", vec![u.clone()]), "sign" => n(0), "erf" => mul(vec![n(2), pow(s("π"), Q(-1, 2)), pow(s("e"), neg(pow(u.clone(), n(2))))]),
                _ => return Fn("diff".into(), vec![e.clone(), s(v)]),
            };
            mul(vec![d, diff(&u, v)])
        }
        Rel(o, a, b) => Rel(o, Box::new(diff(a, v)), Box::new(diff(b, v))),
        L(w) => L(w.iter().map(|t| diff(t, v)).collect()),
        M(m) => M(m.iter().map(|r| r.iter().map(|t| diff(t, v)).collect()).collect()),
        _ => n(0),
    }
}
/// u = a·v + b → (a, b)
fn linear(u: &E, v: &str) -> Option<(E, E)> { let p = poly(u, v)?; if p.len() == 2 { Some((p[1].clone(), p[0].clone())) } else { None } }
pub fn integrate(e: &E, v: &str) -> Option<E> { integ(&expand(e), v, 0).or_else(|| integ(e, v, 0)) }
fn integ(e: &E, v: &str, depth: u32) -> Option<E> {
    if depth > 7 { return None; }
    let x = s(v);
    if !has(e, v) { return Some(mul(vec![e.clone(), x])); }
    let go = |t: &E| integ(t, v, depth + 1);
    if let Add(w) = e { if let Some(r) = w.iter().map(|t| integ(t, v, depth)).collect::<Option<Vec<_>>>() { return Some(add(r)); } }
    if let Mul(w) = e { let (c, r): (Vec<E>, Vec<E>) = w.iter().cloned().partition(|t| !has(t, v)); if !c.is_empty() { return Some(expand(&mul(vec![mul(c), integ(&mul(r), v, depth)?]))); } }
    match e {
        S(_) => return Some(mul(vec![Q(1, 2), pow(x, n(2))])),
        Pow(b, k) if !has(k, v) => {
            if let Some((a, _)) = linear(b, v) { return Some(if isn(k, -1) { mul(vec![pow(a, n(-1)), func("ln", vec![func("abs", vec![(**b).clone()])])]) } else { let k1 = add(vec![(**k).clone(), n(1)]); mul(vec![pow((**b).clone(), k1.clone()), pow(mul(vec![a, k1]), n(-1))]) }); }
            if let Fn(f, a) = &**b { if let Some((c, _)) = linear(&a[0], v) { let u = a[0].clone(); let ic = pow(c, n(-1)); let two = mul(vec![n(2), u.clone()]);
                match (f.as_str(), &**k) {
                    ("sin", Q(2, 1)) => return Some(mul(vec![ic, sub(mul(vec![Q(1, 2), u]), mul(vec![Q(1, 4), func("sin", vec![two])]))]).pipe(|r| expand(&r))),
                    ("cos", Q(2, 1)) => return Some(mul(vec![ic, add(vec![mul(vec![Q(1, 2), u]), mul(vec![Q(1, 4), func("sin", vec![two])])])]).pipe(|r| expand(&r))),
                    ("tan", Q(2, 1)) => return Some(add(vec![mul(vec![ic, func("tan", vec![u])]), neg(x)])),
                    ("cos", Q(-2, 1)) => return Some(mul(vec![ic, func("tan", vec![u])])),
                    ("sin", Q(-2, 1)) => return Some(neg(mul(vec![ic, pow(func("tan", vec![u]), n(-1))]))),
                    ("cos", Q(-1, 1)) => return Some(mul(vec![ic, func("ln", vec![func("abs", vec![add(vec![pow(func("cos", vec![u.clone()]), n(-1)), func("tan", vec![u])])])])])),
                    ("sin", Q(-1, 1)) => return Some(mul(vec![ic, func("ln", vec![func("abs", vec![func("tan", vec![mul(vec![Q(1, 2), u])])])])])),
                    ("sin" | "cos", Q(m, 1)) if *m > 2 => { // reduction formula
                        let (sn, cs) = (func("sin", vec![u.clone()]), func("cos", vec![u.clone()]));
                        let first = if f == "sin" { neg(mul(vec![pow(sn.clone(), n(m - 1)), cs])) } else { mul(vec![pow(cs, n(m - 1)), sn]) };
                        return Some(expand(&add(vec![mul(vec![Q(1, *m), ic, first]), mul(vec![q(m - 1, *m), go(&pow((**b).clone(), n(m - 2)))?])]))); }
                    ("ln", Q(m, 1)) if *m > 1 => { return Some(expand(&add(vec![mul(vec![ic, u, e.clone()]), neg(mul(vec![n(*m), go(&pow((**b).clone(), n(m - 1)))?]))]))); }
                    _ => {}
                } } }
            if let Some(p) = poly(b, v) { if p.len() == 3 { let (c, bb, a) = (p[0].clone(), p[1].clone(), p[2].clone());
                let h = div(bb.clone(), mul(vec![n(2), a.clone()]));
                let m = expand(&sub(c, mul(vec![a.clone(), pow(h.clone(), n(2))]))); // a(x+h)² + m
                let t = add(vec![x.clone(), h]);
                let sign = |e: &E| approx(e).map(|v| v > 0.0).unwrap_or(!leading_neg(e));
                match &**k {
                    Q(-1, 1) if !zero(&m) => { let rt = sqrt(div(m.clone(), a.clone())); if sign(&div(m.clone(), a.clone())) { return Some(mul(vec![pow(mul(vec![a, rt.clone()]), n(-1)), func("atan", vec![simplify(&div(t, rt))])])); } }
                    Q(-1, 2) => { if sign(&a) { return Some(mul(vec![pow(a.clone(), Q(-1, 2)), func("ln", vec![func("abs", vec![add(vec![mul(vec![sqrt(a), t]), pow((**b).clone(), Q(1, 2))])])])])); } else if sign(&m) { let na = neg(a); return Some(mul(vec![pow(na.clone(), Q(-1, 2)), func("asin", vec![simplify(&mul(vec![t, sqrt(div(na, m))]))])])); } }
                    Q(1, 2) => { let i = go(&pow((**b).clone(), Q(-1, 2)))?; return Some(expand(&add(vec![mul(vec![Q(1, 2), t, e.clone()]), mul(vec![Q(1, 2), m, i])]))); }
                    _ => {}
                } } }
        }
        Pow(b, k) if !has(b, v) => { if let Some((a, _)) = linear(k, v) { return Some(mul(vec![e.clone(), pow(mul(vec![a, func("ln", vec![(**b).clone()])]), n(-1))])); }
            if **b == s("e") { if let Some(p) = poly(k, v) { if p.len() == 3 && leading_neg(&p[2]) && zero(&p[1]) { let a = sqrt(neg(p[2].clone())); return Some(mul(vec![Q(1, 2), sqrt(s("π")), pow(a.clone(), n(-1)), pow(s("e"), p[0].clone()), func("erf", vec![mul(vec![a, x])])])); } } } }
        Fn(f, a) => if let Some((c, _)) = linear(&a[0], v) {
            let u = a[0].clone(); let ic = pow(c, n(-1)); let lnabs = |t: E| func("ln", vec![func("abs", vec![t])]); let sq = |k: i128, sg: i128| sqrt(add(vec![n(k), mul(vec![n(sg), pow(u.clone(), n(2))])]));
            let r = match f.as_str() {
                "sin" => neg(func("cos", vec![u.clone()])), "cos" => func("sin", vec![u.clone()]), "tan" => neg(lnabs(func("cos", vec![u.clone()]))), "ln" => sub(mul(vec![u.clone(), e.clone()]), u.clone()),
                "sinh" => func("cosh", vec![u.clone()]), "cosh" => func("sinh", vec![u.clone()]), "tanh" => func("ln", vec![func("cosh", vec![u.clone()])]),
                "asin" => add(vec![mul(vec![u.clone(), e.clone()]), sq(1, -1)]), "acos" => sub(mul(vec![u.clone(), e.clone()]), sq(1, -1)), "atan" => sub(mul(vec![u.clone(), e.clone()]), mul(vec![Q(1, 2), func("ln", vec![add(vec![n(1), pow(u.clone(), n(2))])])])),
                "abs" => mul(vec![Q(1, 2), u.clone(), e.clone()]), _ => return None };
            return Some(expand(&mul(vec![ic, r])));
        },
        _ => {}
    }
    // Rational functions by partial fractions.
    let (a, b) = split(&combine(e));
    if let (Some(p), Some(qq)) = (rpoly(&a, v), rpoly(&b, v)) { if qq.len() > 1 { if let Some(r) = ratint(&p, &qq, v, depth) { return Some(r); } } }
    let fs = match e { Mul(w) => w.clone(), x => vec![x.clone()] };
    // f(u)·u′ substitutions.
    let mut cands: Vec<E> = vec![];
    fn inner(e: &E, v: &str, o: &mut Vec<E>) { match e { Fn(_, a) => { if !matches!(a[0], S(_)) { o.push(a[0].clone()); } o.push(e.clone()); inner(&a[0], v, o); } Pow(b, k) => { if has(b, v) { o.push((**b).clone()); inner(b, v, o); } if has(k, v) { o.push((**k).clone()); o.push(e.clone()); inner(k, v, o); } } Add(w) | Mul(w) => w.iter().for_each(|t| inner(t, v, o)), _ => {} } }
    fs.iter().for_each(|t| inner(t, v, &mut cands));
    cands.retain(|u| has(u, v) && *u != x); cands.sort_by_key(|u| std::cmp::Reverse(weight(u))); cands.dedup();
    for u in cands { let du = diff(&u, v); if zero(&du) { continue; } let r = simplify_quot(&div(e.clone(), du)); let t = replace(&r, &u, &s("𝑢")); if !has(&t, v) { if let Some(i) = integ(&expand(&t), "𝑢", depth + 1) { return Some(subst(&i, "𝑢", &u)); } } }
    if fs.len() >= 2 {
        // Products of sines and cosines become sums.
        if fs.iter().all(|t| matches!(t, Fn(f, _) if f == "sin" || f == "cos")) { let t = expand(&tcollect(e)); if t != *e { return integ(&t, v, depth + 1); } }
        // Integration by parts with a polynomial factor, or a logarithm / inverse function.
        let pi: Vec<usize> = (0..fs.len()).filter(|i| poly(&fs[*i], v).is_some()).collect();
        let li = (0..fs.len()).find(|i| matches!(&fs[*i], Fn(f, _) if matches!(f.as_str(), "ln" | "asin" | "acos" | "atan")) || matches!(&fs[*i], Pow(b, k) if matches!(&**b, Fn(f, _) if f == "ln") && matches!(**k, Q(m, 1) if m > 0)));
        let split_at = |ix: &[usize]| -> (E, E) { (mul(ix.iter().map(|i| fs[*i].clone()).collect()), mul((0..fs.len()).filter(|i| !ix.contains(i)).map(|i| fs[i].clone()).collect())) };
        let (u, dv) = if let Some(i) = li { split_at(&[i]) } else if !pi.is_empty() && pi.len() < fs.len() { split_at(&pi) } else {
            // eᵃˣ·sin(bx), eᵃˣ·cos(bx)
            if fs.len() == 2 { let (ex, tr) = if matches!(&fs[0], Fn(..)) { (&fs[1], &fs[0]) } else { (&fs[0], &fs[1]) }; if let (Pow(b, k), Fn(f, a)) = (ex, tr) { if let (true, Some((p, _)), Some((w, _))) = (!has(b, v), linear(k, v), linear(&a[0], v)) { let p = mul(vec![p, func("ln", vec![(**b).clone()])]); let d = add(vec![pow(p.clone(), n(2)), pow(w.clone(), n(2))]); let (sn, cs) = (func("sin", a.clone()), func("cos", a.clone())); let m = match f.as_str() { "sin" => sub(mul(vec![p, sn]), mul(vec![w, cs])), "cos" => add(vec![mul(vec![p, cs]), mul(vec![w, sn])]), _ => return None }; return Some(mul(vec![ex.clone(), m, pow(d, n(-1))])); } } }
            return None; };
        let w = integ(&dv, v, depth + 1)?;
        let rest = integ(&expand(&mul(vec![w.clone(), diff(&u, v)])), v, depth + 1)?;
        return Some(expand(&sub(mul(vec![u, w]), rest)));
    }
    None
}
trait Pipe: Sized { fn pipe<T>(self, f: impl FnOnce(Self) -> T) -> T { f(self) } }
impl Pipe for E {}
fn simplify_quot(e: &E) -> E { let c = combine(e); if weight(&c) <= weight(e) { c } else { e.clone() } }
fn replace(e: &E, a: &E, b: &E) -> E { rebuild(e, &|t| if t == *a { b.clone() } else if let (Pow(x, k), Pow(y, m)) = (&t, a) { if x == y { let r = div((**k).clone(), (**m).clone()); if is_num(&r) && !one(&r) { return pow(b.clone(), r); } } t } else { t }) }
fn ratint(p: &P, d: &P, v: &str, depth: u32) -> Option<E> {
    let (quo, rem) = pdiv(p, d)?;
    let mut out = vec![integ(&unpoly(&ep(&quo), v), v, depth + 1)?];
    if pzero(&rem) { return Some(out.pop().unwrap()); }
    let (c, fs) = pfactor(d)?;
    if fs.iter().any(|f| f.0.len() > 3 || (f.0.len() == 3 && f.1 > 1)) { return None; }
    // Solve for the partial-fraction numerators.
    let deg = d.len() - 1;
    let mut cols: Vec<(E, Vec<E>)> = vec![];
    for (f, k) in &fs { for j in 1..=*k { let co = pdiv(d, &fs_pow(f, j)?)?.0; for t in 0..f.len() - 1 { let mut w = vec![n(0); t]; w.extend(ep(&co)); w.resize(deg, n(0)); cols.push((mul(vec![pow(s(v), n(t as i128)), pow(ipoly(f, v), n(-j))]), w)); } } }
    let mut m: Vec<Vec<E>> = (0..deg).map(|i| { let mut r: Vec<E> = cols.iter().map(|c| c.1[i].clone()).collect(); r.push(ep(&rem).get(i).cloned().unwrap_or(n(0))); r }).collect();
    let sol = linsolve(&mut m)?;
    let _ = c;
    let mut i = 0;
    for (f, k) in &fs { for _ in 1..=*k {
        if f.len() == 2 { let t = mul(vec![sol[i].clone(), cols[i].0.clone()]); if !zero(&sol[i]) { out.push(integ(&t, v, depth + 1)?); } i += 1; }
        else { let (b0, b1) = (sol[i].clone(), sol[i + 1].clone()); i += 2; let qd = ipoly(f, v); let half = div(b1, n(2 * f[2])); if !zero(&half) { let disc = f[1] * f[1] - 4 * f[0] * f[2]; out.push(mul(vec![half.clone(), func("ln", vec![if disc < 0 { qd.clone() } else { func("abs", vec![qd.clone()]) }])])); } let rest = sub(b0, mul(vec![half, n(f[1])])); if !zero(&rest) { let disc = f[1] * f[1] - 4 * f[0] * f[2]; out.push(if disc < 0 { mul(vec![rest, integ(&pow(qd, n(-1)), v, depth + 1)?]) } else { let rt = sqrt(n(disc)); let t = add(vec![mul(vec![n(2 * f[2]), s(v)]), n(f[1])]); mul(vec![rest, pow(rt.clone(), n(-1)), func("ln", vec![func("abs", vec![div(sub(t.clone(), rt.clone()), add(vec![t, rt]))])])]) }); } }
    } }
    Some(add(out))
}
fn fs_pow(f: &[i128], k: i128) -> Option<P> { let mut r: P = vec![(1, 1)]; for _ in 0..k { let mut o = vec![n(0); r.len() + f.len() - 1]; for (i, a) in r.iter().enumerate() { for (j, b) in f.iter().enumerate() { o[i + j] = nadd(&o[i + j], &nmul(&Q(a.0, a.1), &n(*b))); } } r = pe(o)?; } Some(r) }
/// Gauss–Jordan on an augmented symbolic matrix.
fn linsolve(m: &mut Vec<Vec<E>>) -> Option<Vec<E>> {
    let k = m.first()?.len() - 1;
    for c in 0..k { let p = (c..m.len()).find(|i| !zero(&m[*i][c]))?; m.swap(c, p); let iv = pow(m[c][c].clone(), n(-1)); for j in 0..=k { m[c][j] = simp0(&mul(vec![m[c][j].clone(), iv.clone()])); } for i in 0..m.len() { if i != c && !zero(&m[i][c]) { let f = m[i][c].clone(); for j in 0..=k { m[i][j] = simp0(&sub(m[i][j].clone(), mul(vec![f.clone(), m[c][j].clone()]))); } } } }
    if m[k..].iter().any(|r| !zero(&r[k])) { return None; }
    Some((0..k).map(|i| m[i][k].clone()).collect())
}
fn simp0(e: &E) -> E { if is_num(e) { e.clone() } else { let c = combine(e); let x = expand(&c); if weight(&x) < weight(&c) { x } else { c } } }

pub fn limit(e: &E, v: &str, a: &E, dir: i32) -> Option<E> {
    fn go(e: &E, v: &str, a: &E, d: u32) -> Option<E> {
        let inf = *a == s("∞");
        let ninf = *a == neg(s("∞"));
        let e = &combine(e);
        if !has(e, v) { return Some(e.clone()); }
        if inf || ninf {
            let (p, r) = split(e);
            if let (Some(p), Some(r)) = (poly(&p, v), poly(&r, v)) { let (i, j) = (p.len(), r.len()); if i < j { return Some(n(0)); } let l = combine(&div(p[i - 1].clone(), r[j - 1].clone())); if i == j { return Some(l); } let sg = if ninf && (i - j) % 2 == 1 { -1 } else { 1 }; return Some(mul(vec![n(sg), l, s("∞")])).map(|m| match &m { Mul(w) if approx(&w[0]).is_some() => if leading_neg(&m) { neg(s("∞")) } else { s("∞") }, _ => m }); }
        } else { let y = subst(e, v, a); if !has(&y, "undefined") && !has(&y, "∞") { return Some(y); } }
        if d > 6 { return None; }
        // (1 + f)^g and similar: go through the logarithm.
        if let Pow(b, k) = e { if has(k, v) && has(b, v) { let l = go(&mul(vec![(**k).clone(), func("ln", vec![(**b).clone()])]), v, a, d + 1)?; return Some(pow(s("e"), l)); } if has(k, v) { let l = go(k, v, a, d + 1)?; return Some(pow((**b).clone(), l)); } }
        let ends = |t: &E| -> Option<E> { if inf || ninf { go(t, v, a, d + 1) } else { let y = subst(t, v, a); if has(&y, "undefined") { if let Pow(b, k) = t { if leading_neg(k) && zero(&subst(b, v, a)) { return Some(s("∞")); } } None } else { Some(y) } } };
        if let Fn(f, u) = e { if let Some(l) = go(&u[0], v, a, d + 1) { let y = func(f, vec![l]); if !has(&y, "∞") || matches!(y, S(_)) { return Some(y); } } }
        let (mut p, mut r) = split(e);
        if one(&r) { if let Mul(w) = &p { // 0·∞ → quotient
            for i in 0..w.len() { let o: Vec<E> = w.iter().enumerate().filter(|x| x.0 != i).map(|x| x.1.clone()).collect(); let rest = mul(o); if let Some(l) = ends(&w[i]) { if zero(&l) || (l == s("∞") && matches!(ends(&rest), Some(z) if zero(&z))) { let (zf, other) = if zero(&l) { (w[i].clone(), rest.clone()) } else { (rest.clone(), w[i].clone()) }; let expo = matches!(&zf, Pow(b, k) if !has(b, v) && has(k, v)); let logy = matches!(&other, Fn(f, _) if f == "ln") || matches!(&other, Pow(b, _) if matches!(&**b, Fn(f, _) if f == "ln")); let (np, nr) = if expo || logy { (other, pow(zf, n(-1))) } else { (zf, pow(other, n(-1))) }; p = np; r = nr; break; } } } }
            else if let Add(w) = &p { let ls: Option<Vec<E>> = w.iter().map(|t| go(t, v, a, d + 1)).collect(); let l = add(ls?); if !has(&l, "undefined") { return Some(l); } return None; } }
        let (lp, lr) = (ends(&p)?, ends(&r)?);
        let big = |t: &E| *t == s("∞") || *t == neg(s("∞"));
        if (zero(&lp) && zero(&lr)) || (big(&lp) && big(&lr)) { return go(&div(diff(&p, v), diff(&r, v)), v, a, d + 1); }
        if big(&lr) && !big(&lp) { return Some(n(0)); }
        if zero(&lr) { return None; }
        Some(mul(vec![lp, pow(lr, n(-1))])).filter(|x| !has(x, "undefined"))
    }
    if let Some(l) = go(e, v, a, 0) { return Some(simplify(&l)); }
    // One-sided numeric probe decides infinite limits.
    let x0 = approx(a)?;
    let side = |k: f64| -> Option<f64> { approx(&subst(e, v, &F(if x0.is_infinite() { 1e7 * x0.signum() } else { x0 + k * 1e-7 }))) };
    let (l, r) = (side(-1.0), side(1.0));
    let to = |x: f64| if x.abs() > 1e5 { Some(if x > 0.0 { s("∞") } else { neg(s("∞")) }) } else { None };
    match dir { -1 => to(l?), 1 => to(r?), _ => { let (l, r) = (to(l?)?, to(r?)?); if l == r { Some(l) } else { Some(s("undefined")) } } }
}

pub fn solve(e: &E, v: &str) -> Res<Vec<E>> {
    let f = match e { Rel("=", a, b) => sub((**a).clone(), (**b).clone()), Rel(..) => return Err(Err::Type), x => x.clone() };
    let mut out = solve0(&f, v, 0).ok_or(Err::NoSolution)?;
    let mut seen = vec![];
    out.retain(|x| { let k = key(x); if seen.contains(&k) { false } else { seen.push(k); true } });
    out.sort_by(|a, b| match (approx(a), approx(b)) { (Some(x), Some(y)) => x.total_cmp(&y), _ => std::cmp::Ordering::Equal });
    Ok(out)
}
fn solve0(f: &E, v: &str, d: u32) -> Option<Vec<E>> {
    if d > 8 { return None; }
    let (a, b) = split(&combine(f));
    if has(&b, v) { let r = solve0(&a, v, d + 1)?; return Some(r.into_iter().filter(|x| !zero(&simplify(&subst(&b, v, x)))).collect()); }
    if !has(&a, v) { return if zero(&expand(&a)) { None } else { Some(vec![]) }; }
    if let Some(p) = poly(&a, v) {
        if p.len() == 2 { return Some(vec![simp0(&neg(div(p[0].clone(), p[1].clone())))]); }
        if p.len() == 3 { return Some(quad(&p)); }
        if let Some(rp) = p.iter().map(|c| if let Q(x, y) = c { Some((*x, *y)) } else { None }).collect::<Option<P>>() {
            let (_, fs) = pfactor(&rp)?;
            let mut o = vec![];
            for (g, _) in fs { let c: Vec<E> = g.iter().map(|k| n(*k)).collect(); let l = c.len();
                if l == 2 { o.push(q(-g[0], g[1])) } else if l == 3 { o.extend(quad(&c)) }
                else if g[1..l - 1].iter().all(|k| *k == 0) { let m = (l - 1) as i128; let r = q(-g[0], g[l - 1]); if m % 2 == 1 { o.push(pow(r, Q(1, m))) } else if !neg_num(&r) { let t = pow(r, Q(1, m)); o.push(neg(t.clone())); o.push(t); } }
                else if l == 5 && g[1] == 0 && g[3] == 0 { for y in quad(&[c[0].clone(), c[2].clone(), c[4].clone()]) { if approx(&y).map_or(false, |k| k >= 0.0) { let t = denest(&sqrt(y)); o.push(neg(t.clone())); o.push(t); } } }
                else { let k: Vec<crate::num::C> = g.iter().rev().map(|k| crate::num::r(*k as f64)).collect(); for z in crate::equa::poly_roots(&k).ok()? { if z.im == 0.0 { o.push(F(z.re)); } } } }
            return Some(o);
        }
        let l = p.len(); if p[1..l - 1].iter().all(zero) { let m = l as i128 - 1; let r = combine(&neg(div(p[0].clone(), p[l - 1].clone()))); let t = pow(r, Q(1, m)); return Some(if m % 2 == 0 { vec![neg(t.clone()), t] } else { vec![t] }); }
    }
    if let Mul(w) = factor(&a, false) { let mut o = vec![]; let mut any = false; for t in &w { if has(t, v) { any = true; let t = if let Pow(b, k) = t { if is_num(k) { (**b).clone() } else { t.clone() } } else { t.clone() }; if t == a { any = false; break; } match solve0(&t, v, d + 1) { Some(r) => o.extend(r), None => { any = false; break; } } } } if any { return Some(o); } }
    // Isolate a single occurrence by inverting functions.
    let ts = match &a { Add(w) => w.clone(), x => vec![x.clone()] };
    let (dep, con): (Vec<E>, Vec<E>) = ts.into_iter().partition(|t| has(t, v));
    let rhs = neg(add(con));
    if dep.len() == 1 {
        let (k, t) = match &dep[0] { Mul(w) => { let (c, r): (Vec<E>, Vec<E>) = w.iter().cloned().partition(|t| !has(t, v)); (mul(c), mul(r)) } x => (n(1), x.clone()) };
        let y = simp0(&div(rhs.clone(), k));
        let back = |u: &E, val: E| solve0(&sub(u.clone(), val), v, d + 1);
        let c1 = |k: i128| mul(vec![n(k), s("π"), s("constn(1)")]);
        match &t {
            Pow(b, x) if !has(x, v) => { if let Q(p, r) = **x { let z = pow(y.clone(), q(r, p)); if r % 2 == 0 && approx(&y).map_or(false, |k| k < 0.0) { return Some(vec![]); } let mut o = back(b, z.clone())?; if p % 2 == 0 { o.extend(back(b, neg(z))?); } if r != 1 { o.retain(|x| match approx(&subst(&a, v, x)) { Some(k) => k.abs() < 1e-7, None => true }); } return Some(o); } }
            Pow(b, x) if !has(b, v) => { if approx(&y).map_or(false, |k| k <= 0.0) { return Some(vec![]); } return back(x, simp0(&div(func("ln", vec![y]), func("ln", vec![(**b).clone()])))); }
            Fn(g, u) => { let u = &u[0]; let inv = |f: &str| func(f, vec![y.clone()]); if matches!(g.as_str(), "sin" | "cos") && approx(&y).map_or(false, |k| k.abs() > 1.0) { return Some(vec![]); } match g.as_str() {
                "ln" => return back(u, pow(s("e"), y)), "tan" => return back(u, add(vec![inv("atan"), c1(1)])),
                "sin" => { let t = inv("asin"); let mut o = back(u, add(vec![t.clone(), c1(2)]))?; o.extend(back(u, add(vec![s("π"), neg(t), c1(2)]))?); return Some(o); }
                "cos" => { let t = inv("acos"); let mut o = back(u, add(vec![neg(t.clone()), c1(2)]))?; o.extend(back(u, add(vec![t, c1(2)]))?); return Some(o); }
                "asin" => return back(u, inv("sin")), "acos" => return back(u, inv("cos")), "atan" => return back(u, inv("tan")), "sinh" => return back(u, inv("asinh")),
                "abs" => { if approx(&y).map_or(false, |k| k < 0.0) { return Some(vec![]); } let mut o = back(u, neg(y.clone()))?; o.extend(back(u, y)?); return Some(o); } _ => {} } }
            _ => {}
        }
        if let Mul(_) = &t { }
    }
    // Polynomial in some function of the unknown, such as e^x or sin(x).
    let mut us: Vec<E> = vec![];
    fn subs(e: &E, v: &str, o: &mut Vec<E>) { match e { Fn(_, _) => if has(e, v) { o.push(e.clone()) }, Pow(b, k) => { if has(k, v) { o.push(if **b == s("e") { pow(s("e"), s(v)) } else { e.clone() }) } else { if has(b, v) && !matches!(**k, Q(_, 1)) { o.push(pow((**b).clone(), if let Q(_, r) = **k { Q(1, r) } else { n(1) })); } subs(b, v, o) } } Add(w) | Mul(w) => w.iter().for_each(|t| subs(t, v, o)), _ => {} } }
    subs(&a, v, &mut us); us.dedup();
    for u in us { let t = replace(&expand(&a), &u, &s("𝑢")); if !has(&t, v) && t != s("𝑢") { let mut o = vec![]; for y in solve0(&t, "𝑢", d + 1)? { if u == t { continue; } o.extend(solve0(&sub(u.clone(), y), v, d + 1)?); } o.retain(|x| approx(&subst(&a, v, x)).map_or(true, |k| k.abs() < 1e-6)); return Some(o); } }
    // Radical equation: isolate and square.
    if let Some(rad) = dep.iter().find(|t| match t { Pow(_, k) => **k == Q(1, 2), Mul(w) => w.iter().any(|x| matches!(x, Pow(b, k) if **k == Q(1, 2) && has(b, v))), _ => false }) { let rest = sub(a.clone(), rad.clone()); let sq = expand(&sub(pow(rad.clone(), n(2)), pow(rest, n(2)))); let mut o = solve0(&sq, v, d + 2)?; o.retain(|x| approx(&subst(&a, v, x)).map_or(true, |k| k.abs() < 1e-7)); return Some(o); }
    // Numeric fallback, roots on [-100, 100].
    let mut g = |x: f64| approx(&subst(&a, v, &F(x))).ok_or(Err::Math);
    if free_syms(&a).len() == 1 { let r = crate::special::roots(&mut g, -100.0, 100.0, 2000); if r.is_empty() { return None; } return Some(r.into_iter().take(10).map(F).collect()); }
    None
}
fn quad(p: &[E]) -> Vec<E> {
    let (c, b, a) = (p[0].clone(), p[1].clone(), p[2].clone());
    let d = simp0(&expand(&sub(pow(b.clone(), n(2)), mul(vec![n(4), a.clone(), c]))));
    if approx(&d).map_or(false, |k| k < 0.0) && !ALLOW_I.with(|c| c.get()) { return vec![]; }
    let d = match factor(&d, false) { Mul(w) if !w.iter().any(|x| matches!(x, Pow(b, _) if is_num(b))) => mul(w), _ => d };
    let rt = sqrt(d.clone());
    let den = mul(vec![n(2), a]);
    let f = |k: i128| { let t = div(add(vec![neg(b.clone()), mul(vec![n(k), rt.clone()])]), den.clone()); let x = expand(&t); if free_syms(&t).is_empty() { x } else { simp0(&t) } };
    if zero(&d) { vec![f(1)] } else { vec![f(-1), f(1)] }
}
thread_local! { pub static ALLOW_I: std::cell::Cell<bool> = const { std::cell::Cell::new(false) }; }
pub fn solve_ineq(e: &E, v: &str) -> Res<E> {
    let Rel(o, a, b) = e else { return Err(Err::Type) };
    let f = sub((**a).clone(), (**b).clone());
    let (p, d) = split(&combine(&f));
    let mut pts: Vec<(f64, E, bool)> = vec![];
    for (g, pole) in [(&p, false), (&d, true)] { if has(g, v) { for r in solve0(g, v, 0).ok_or(Err::NoSolution)? { pts.push((approx(&r).ok_or(Err::NoSolution)?, r, pole)); } } }
    pts.sort_by(|a, b| a.0.total_cmp(&b.0)); pts.dedup_by(|a, b| (a.0 - b.0).abs() < 1e-12);
    let test = |x: f64| approx(&subst(&f, v, &F(x))).map(|y| match *o { "<" | "≤" => y < 0.0, _ => y > 0.0 }).unwrap_or(false);
    let inc = matches!(*o, "≤" | "≥");
    let k = pts.len();
    if k == 0 { return Ok(if test(0.123) { Rel("=", Box::new(s(v)), Box::new(s(v))) } else { s("No Solution") }); }
    let on: Vec<bool> = (0..=k).map(|i| test(if i == 0 { pts[0].0 - 1.0 } else if i == k { pts[k - 1].0 + 1.0 } else { (pts[i - 1].0 + pts[i].0) / 2.0 })).collect();
    let rel = |o, a: E, b: E| Rel(o, Box::new(a), Box::new(b));
    let mut out = vec![];
    let mut i = 0;
    while i <= k {
        if on[i] { let st = i; while i < k && on[i + 1] && inc && !pts[i].2 { i += 1; } let lo = if st > 0 { Some(&pts[st - 1]) } else { None }; let hi = if i < k { Some(&pts[i]) } else { None };
            let cmp = |p: &(f64, E, bool)| if inc && !p.2 { "≤" } else { "<" };
            out.push(match (lo, hi) { (None, None) => return Ok(rel("=", s(v), s(v))), (None, Some(h)) => rel(cmp(h), s(v), h.1.clone()), (Some(l), None) => rel(cmp(l), l.1.clone(), s(v)), (Some(l), Some(h)) => rel(cmp(h), rel(cmp(l), l.1.clone(), s(v)), h.1.clone()) });
        } else if inc && i < k && !on[i + 1] && !pts[i].2 { out.push(rel("=", s(v), pts[i].1.clone())); }
        i += 1;
    }
    Ok(match out.len() { 0 => s("No Solution"), 1 => out.pop().unwrap(), _ => L(out) })
}
pub fn solve_system(eqs: &[E], vars: &[String]) -> Res<E> {
    let fs: Vec<E> = eqs.iter().map(|e| match e { Rel(_, a, b) => sub((**a).clone(), (**b).clone()), x => x.clone() }).collect();
    let ans = |v: Vec<E>| L(vars.iter().zip(v).map(|(k, x)| Rel("=", Box::new(s(k)), Box::new(x))).collect());
    // Linear case.
    let rows: Option<Vec<Vec<E>>> = fs.iter().map(|f| { let mut r = vec![]; let mut rest = expand(f); for v in vars { let p = poly(&rest, v)?; if p.len() > 2 { return None; } let c = p.get(1).cloned().unwrap_or(n(0)); if vars.iter().any(|w| has(&c, w)) { return None; } r.push(c); rest = p[0].clone(); } r.push(neg(rest)); Some(r) }).collect();
    if let Some(mut m) = rows { return linsolve(&mut m).map(ans).ok_or(Err::NoSolution); }
    fn go(fs: Vec<E>, vars: &[String], d: u32) -> Option<Vec<Vec<E>>> {
        if vars.is_empty() { return if fs.iter().all(|f| approx(&expand(f)).map_or(zero(&simplify(f)), |k| k.abs() < 1e-8)) { Some(vec![vec![]]) } else { Some(vec![]) }; }
        if d > 6 { return None; }
        let mut pick = vec![];
        for (i, f) in fs.iter().enumerate() { for (j, v) in vars.iter().enumerate() { if has(f, v) { pick.push((poly(f, v).map_or(9, |p| p.len()) + free_syms(f).len(), i, j)); } } }
        pick.sort();
        let &(_, i, j) = pick.first()?;
        let mut out = vec![];
        for x in solve0(&fs[i], &vars[j], 0)? { let g: Vec<E> = fs.iter().enumerate().filter(|p| p.0 != i).map(|p| expand(&subst(p.1, &vars[j], &x))).collect(); let mut w = vars.to_vec(); w.remove(j); for mut sol in go(g, &w, d + 1)? { let mut y = x.clone(); for (k, z) in w.iter().zip(&sol) { y = subst(&y, k, z); } sol.insert(j, simplify(&y)); out.push(sol); } }
        Some(out)
    }
    let mut r: Vec<E> = go(fs, vars, 0).ok_or(Err::NoSolution)?.into_iter().map(ans).collect();
    match r.len() { 0 => Err(Err::NoSolution), 1 => Ok(r.pop().unwrap()), _ => Ok(L(r)) }
}

pub fn texpand(e: &E) -> E {
    rebuild(e, &|t| { let Fn(f, a) = &t else { return t }; let two = |x: E, y: E| { let (sx, cx, sy, cy) = (texpand(&func("sin", vec![x.clone()])), texpand(&func("cos", vec![x])), texpand(&func("sin", vec![y.clone()])), texpand(&func("cos", vec![y]))); match f.as_str() { "sin" => add(vec![mul(vec![sx, cy]), mul(vec![cx, sy])]), "cos" => sub(mul(vec![cx, cy]), mul(vec![sx, sy])), _ => { let (p, r) = (div(sx, cx), div(sy, cy)); div(add(vec![p.clone(), r.clone()]), sub(n(1), mul(vec![p, r]))) } } };
        if !matches!(f.as_str(), "sin" | "cos" | "tan") { return t; }
        match &a[0] { Add(v) => { let r = add(v[1..].to_vec()); expand(&two(v[0].clone(), r)) } Mul(v) => if let Q(k, 1) = v[0] { if k > 1 && k < 12 { let u = mul(v[1..].to_vec()); return expand(&two(mul(vec![n(k - 1), u.clone()]), u)); } t.clone() } else { t.clone() }, _ => t.clone() } })
}
pub fn tcollect(e: &E) -> E {
    let mut cur = expand(e);
    for _ in 0..24 {
        let next = expand(&rebuild(&cur, &|t| { let fs: Vec<E> = match &t { Mul(v) => v.clone(), Pow(..) => vec![t.clone()], _ => return t }; let mut tr: Vec<(String, E)> = vec![]; let mut rest = vec![]; for f in fs { match &f { Fn(g, a) if g == "sin" || g == "cos" => tr.push((g.clone(), a[0].clone())), Pow(b, k) => match (&**b, &**k) { (Fn(g, a), Q(m, 1)) if (g == "sin" || g == "cos") && *m > 1 && *m < 20 => for _ in 0..*m { tr.push((g.clone(), a[0].clone())) }, _ => rest.push(f) }, _ => rest.push(f) } } if tr.len() < 2 { return t; }
            let (b, a) = (tr.pop().unwrap(), tr.pop().unwrap()); let (p, m) = (add(vec![a.1.clone(), b.1.clone()]), sub(a.1.clone(), b.1.clone())); let h = Q(1, 2);
            let r = match (a.0.as_str(), b.0.as_str()) { ("cos", "cos") => add(vec![func("cos", vec![m]), func("cos", vec![p])]), ("sin", "sin") => sub(func("cos", vec![m]), func("cos", vec![p])), ("sin", "cos") => add(vec![func("sin", vec![p]), func("sin", vec![m])]), _ => sub(func("sin", vec![p]), func("sin", vec![m])) };
            rest.extend(tr.into_iter().map(|(g, u)| func(&g, vec![u]))); rest.push(h); rest.push(r); mul(rest) }));
        if next == cur { break; } cur = next;
    }
    cur
}
/// Laplace transform by table and linearity.
fn laplace(e: &E, t: &str, sv: &str) -> Option<E> {
    let e = expand(&tcollect(e));
    let ss = s(sv);
    if let Add(v) = &e { return Some(add(v.iter().map(|x| laplace(x, t, sv)).collect::<Option<_>>()?)); }
    let (c, r): (Vec<E>, Vec<E>) = match e.clone() { Mul(v) => v.into_iter().partition(|x| !has(x, t)), x => if has(&x, t) { (vec![], vec![x]) } else { (vec![x], vec![]) } };
    let c = mul(c);
    let mut shift = n(0); let mut pw = 0i128; let mut core = None;
    for f in r { match &f { S(_) => pw += 1, Pow(b, k) if **b == s(t) => if let Q(m, 1) = **k { if m < 0 { return None; } pw += m } else { return None }, Pow(b, k) if !has(b, t) => { let (a, k0) = linear(k, t)?; if !zero(&k0) { return laplace(&mul(vec![pow((**b).clone(), k0), c, expand(&div(e.clone(), f))]), t, sv); } shift = mul(vec![a, func("ln", vec![(**b).clone()])]); } Fn(g, a) if core.is_none() => { let (w, k0) = linear(&a[0], t)?; if !zero(&k0) { return None; } core = Some((g.clone(), w)); } _ => return None } }
    let mut f = match core { None => pow(ss.clone(), n(-1)), Some((g, w)) => { let w2 = pow(w.clone(), n(2)); let s2 = pow(ss.clone(), n(2)); match g.as_str() { "sin" => div(w, add(vec![s2, w2])), "cos" => div(ss.clone(), add(vec![s2, w2])), "sinh" => div(w, sub(s2, w2)), "cosh" => div(ss.clone(), sub(s2, w2)), _ => return None } } };
    for _ in 0..pw { f = combine(&neg(diff(&f, sv))); }
    Some(mul(vec![c, subst(&f, sv, &sub(ss, shift))]))
}
fn inv_laplace(e: &E, sv: &str, t: &str) -> Option<E> {
    let (a, b) = split(&combine(e));
    let (p, d) = (rpoly(&a, sv)?, rpoly(&b, sv)?);
    if p.len() >= d.len() { return None; }
    let (_, fs) = pfactor(&d)?;
    let deg = d.len() - 1;
    let mut cols: Vec<(Vec<i128>, i128, usize, Vec<E>)> = vec![];
    for (f, k) in &fs { if f.len() > 3 || (f.len() == 3 && *k > 1) { return None; } for j in 1..=*k { let co = pdiv(&d, &fs_pow(f, j)?)?.0; for u in 0..f.len() - 1 { let mut w = vec![n(0); u]; w.extend(ep(&co)); w.resize(deg, n(0)); cols.push((f.clone(), j, u, w)); } } }
    let mut m: Vec<Vec<E>> = (0..deg).map(|i| { let mut r: Vec<E> = cols.iter().map(|c| c.3[i].clone()).collect(); r.push(ep(&p).get(i).cloned().unwrap_or(n(0))); r }).collect();
    let sol = linsolve(&mut m)?;
    let tt = s(t);
    let ex = |a: E| pow(s("e"), mul(vec![a, tt.clone()]));
    let mut out = vec![]; let mut i = 0;
    while i < cols.len() { let (f, j, _, _) = &cols[i];
        if f.len() == 2 { let r = q(-f[0], f[1]); out.push(mul(vec![sol[i].clone(), pow(n(f[1]), n(-j)), pow(tt.clone(), n(j - 1)), pow(n((1..*j).product()), n(-1)), ex(r)])); i += 1; }
        else { let (b0, b1) = (div(sol[i].clone(), n(f[2])), div(sol[i + 1].clone(), n(f[2]))); i += 2; let al = q(-f[1], 2 * f[2]); let w2 = sub(q(f[0], f[2]), mul(vec![al.clone(), al.clone()])); let hyp = neg_num(&w2); let w = sqrt(if hyp { neg(w2) } else { w2 }); let wt = mul(vec![w.clone(), tt.clone()]); let (cc, sn) = if hyp { ("cosh", "sinh") } else { ("cos", "sin") }; out.push(mul(vec![ex(al.clone()), add(vec![mul(vec![b1.clone(), func(cc, vec![wt.clone()])]), mul(vec![add(vec![b0, mul(vec![b1, al])]), pow(w, n(-1)), func(sn, vec![wt])])])])); } }
    Some(add(out))
}
/// First-order linear/separable and constant-coefficient second-order equations. y′ is written y' and y″ y''.
fn dsolve(eq: &E, x: &str, y: &str, init: &[E]) -> Res<E> {
    let f = match eq { Rel(_, a, b) => sub((**a).clone(), (**b).clone()), e => e.clone() };
    let (d1, d2) = (format!("{y}'"), format!("{y}''"));
    let (c1, c2) = (s("const(1)"), s("const(2)"));
    let no = Err::NoSolution;
    let gen = if has(&f, &d2) {
        let p = poly(&f, &d2).ok_or(no)?; let a = p[1].clone(); let q1 = poly(&p[0], &d1).ok_or(no)?; let b = q1.get(1).cloned().unwrap_or(n(0)); let q0 = poly(&q1[0], y).ok_or(no)?; let c = q0.get(1).cloned().unwrap_or(n(0)); let g = neg(q0[0].clone());
        if p.len() != 2 || q1.len() > 2 || q0.len() > 2 || [&a, &b, &c].iter().any(|t| has(t, x)) { return Err(no); }
        let disc = expand(&sub(pow(b.clone(), n(2)), mul(vec![n(4), a.clone(), c.clone()]))); let al = simp0(&div(neg(b), mul(vec![n(2), a.clone()]))); let xx = s(x); let e = |k: E| pow(s("e"), mul(vec![k, xx.clone()]));
        let dn = approx(&disc).ok_or(no)?;
        let (u, v) = if dn == 0.0 { (e(al.clone()), mul(vec![xx.clone(), e(al)])) } else if dn > 0.0 { let r = simp0(&div(sqrt(disc), mul(vec![n(2), a.clone()]))); (e(expand(&add(vec![al.clone(), r.clone()]))), e(expand(&sub(al, r)))) } else { let w = simp0(&div(sqrt(neg(disc)), mul(vec![n(2), a.clone()]))); let th = mul(vec![w, xx.clone()]); (mul(vec![e(al.clone()), func("cos", vec![th.clone()])]), mul(vec![e(al), func("sin", vec![th])])) };
        let mut part = n(0);
        if !zero(&g) { let wr = simplify(&expand(&sub(mul(vec![u.clone(), diff(&v, x)]), mul(vec![v.clone(), diff(&u, x)])))); let h = div(g, mul(vec![a, wr])); let i1 = integrate(&expand(&mul(vec![v.clone(), h.clone()])), x).ok_or(no)?; let i2 = integrate(&expand(&mul(vec![u.clone(), h])), x).ok_or(no)?; part = simplify(&expand(&sub(mul(vec![v.clone(), i2]), mul(vec![u.clone(), i1])))); }
        add(vec![mul(vec![c1.clone(), u]), mul(vec![c2.clone(), v]), part])
    } else {
        let p = poly(&f, &d1).ok_or(no)?; if p.len() != 2 { return Err(no); }
        let r = simp0(&neg(div(p[0].clone(), p[1].clone()))); // y' = r(x,y)
        match poly(&r, y) { Some(l) if l.len() <= 2 => { let b = l.get(1).cloned().unwrap_or(n(0)); let ib = integrate(&b, x).ok_or(no)?; let clean = rebuild(&ib, &|t| if let Fn(f, a) = &t { if f == "abs" { a[0].clone() } else { t } } else { t }); let m = pow(s("e"), clean.clone()); let i = integrate(&simp0(&mul(vec![l[0].clone(), pow(s("e"), neg(clean))])), x).ok_or(no)?; add(vec![mul(vec![c1.clone(), m.clone()]), expand(&mul(vec![m, i]))]) }
            _ => { let (mut gx, mut gy) = (vec![], vec![]); for t in match factor(&r, false) { Mul(v) => v, t => vec![t] } { match (has(&t, x), has(&t, y)) { (true, true) => return Err(no), (_, true) => gy.push(t), _ => gx.push(t) } } let l = integrate(&pow(mul(gy), n(-1)), y).ok_or(no)?; let rr = add(vec![integrate(&mul(gx), x).ok_or(no)?, c1.clone()]); return finish(Rel("=", Box::new(l.clone()), Box::new(rr.clone())), sub(l, rr), x, y, init, true); } }
    };
    return finish(Rel("=", Box::new(s(y)), Box::new(gen.clone())), gen, x, y, init, false);
    fn finish(shown: E, g: E, x: &str, y: &str, init: &[E], implicit: bool) -> Res<E> {
        let val = |e: &E| if let Rel(_, a, b) = e { if let S(k) = &**a { Some((k.clone(), (**b).clone())) } else { None } } else { None };
        let mut eqs = vec![]; let mut x0 = None;
        for i in init { let (k, v) = val(i).ok_or(Err::Arg)?; if k == x { x0 = Some(v) } else { let x0 = x0.clone().ok_or(Err::Arg)?; let d = k.matches('\'').count(); let mut h = g.clone(); for _ in 0..d { h = diff(&h, x); } eqs.push(if implicit { subst(&subst(&h, x, &x0), y, &v) } else { sub(subst(&h, x, &x0), v) }); } }
        if eqs.is_empty() { return Ok(shown); }
        let vars: Vec<String> = ["const(1)", "const(2)"].iter().filter(|c| has(&g, c)).map(|c| c.to_string()).collect();
        let L(sol) = solve_system(&eqs, &vars)? else { return Err(Err::NoSolution) };
        let mut o = shown; for r in sol { if let Rel(_, a, b) = r { if let S(k) = *a { o = subst(&o, &k, &b); } } }
        Ok(if let Rel(r, a, b) = o { Rel(r, a, Box::new(expand(&b))) } else { o })
    }
}

// ───────────── Parsing ─────────────
pub const FUNCS: &[&str] = &["sinh⁻¹", "cosh⁻¹", "tanh⁻¹", "sin⁻¹", "cos⁻¹", "tan⁻¹", "asinh", "acosh", "atanh", "asin", "acos", "atan", "sinh", "cosh", "tanh", "sin", "cos", "tan", "ln", "log", "abs", "sign", "erf", "√"];
pub const COMMANDS: &[(&str, &[&str])] = &[
    ("Transformation", &["approx(", "standard(", "simplify(", "expand(", "factor(", "rFactor(", "factorOut(", "combine(", "collect(", "tExpand(", "tCollect(", "expToTrig(", "trigToExp(", "toFrac(", "propFrac(", "toDMS("]),
    ("Advanced", &["solve(", "dSolve(", "taylor(", "laplace(", "invLaplace(", "FFT(", "IFFT("]),
    ("Calculation", &["diff(", "impDiff(", "∫(", "lim(", "Σ(", "Π(", "mod(", "tanLine(", "normal(", "arcLen(", "fMin(", "fMax(", "gcd(", "lcm(", "denominator(", "numerator("]),
    ("Complex", &["arg(", "conjg(", "re(", "im(", "cExpand(", "compToPol(", "compToRect("]),
    ("List", &["seq(", "augment(", "fill(", "subList(", "sortA(", "sortD(", "min(", "max(", "mean(", "median(", "stdDev(", "variance(", "dim(", "sum(", "prod(", "cuml("]),
    ("Matrix", &["trn(", "det(", "inv(", "rref(", "ident(", "eigVl(", "dotP(", "crossP(", "norm("]),
    ("Equation/Inequality", &["solve(", "dSolve(", "rewrite(", "exchange(", "eliminate(", "getRight(", "getLeft("]),
];
struct Ps<'a> { t: Vec<char>, p: usize, env: &'a BTreeMap<String, E> }
impl Ps<'_> {
    fn ws(&mut self) { while self.t.get(self.p) == Some(&' ') { self.p += 1; } }
    fn peek(&mut self) -> char { self.ws(); self.t.get(self.p).copied().unwrap_or('\0') }
    fn eat(&mut self, c: char) -> bool { if self.peek() == c { self.p += 1; true } else { false } }
    fn word(&mut self, w: &str) -> bool { self.ws(); let k: Vec<char> = w.chars().collect(); if self.t[self.p..].starts_with(&k) { self.p += k.len(); true } else { false } }
    fn rel(&mut self) -> Res<E> {
        let mut a = self.sum()?;
        loop { let o = match self.peek() { '=' => "=", '<' => "<", '>' => ">", '≤' => "≤", '≥' => "≥", '≠' => "≠", _ => break }; self.p += 1; let b = self.sum()?; a = Rel(o, Box::new(a), Box::new(b)); }
        Ok(a)
    }
    fn sum(&mut self) -> Res<E> {
        let mut v = vec![self.term()?];
        loop { match self.peek() { '+' => { self.p += 1; v.push(self.term()?) } '-' | '⁻' => { self.p += 1; v.push(neg(self.term()?)) } _ => return Ok(if v.len() == 1 { v.pop().unwrap() } else if v.iter().any(|x| matches!(x, M(_))) { let mut it = v.into_iter(); let f = it.next().unwrap(); it.try_fold(f, madd)? } else { add(v) }) } }
    }
    fn term(&mut self) -> Res<E> {
        let mut a = self.un()?;
        loop { match self.peek() { '×' | '*' | '·' => { self.p += 1; let b = self.un()?; a = mmul(a, b)?; } '÷' | '/' => { self.p += 1; let b = self.un()?; a = div(a, b); } _ => return Ok(a) } }
    }
    fn un(&mut self) -> Res<E> { if self.eat('-') || self.eat('⁻') { return Ok(neg(self.un()?)); } if self.eat('+') { return self.un(); }
        let mut a = self.pw()?;
        while matches!(self.peek(), c if c.is_alphanumeric() || matches!(c, '(' | '√' | '∫' | 'Σ' | '[' | 'π' | 'θ')) && !self.t[self.p..].starts_with(&['a', 'n', 'd']) { let b = self.pw()?; a = mmul(a, b)?; }
        Ok(a) }
    fn pw(&mut self) -> Res<E> { let b = self.post()?; if self.word("ˣ√") { let r = self.pw()?; return mpow(r, pow(b, n(-1))); } if self.eat('^') { let k = if self.eat('-') || self.eat('⁻') { neg(self.pw()?) } else { self.pw()? }; return mpow(b, k); } Ok(b) }
    fn post(&mut self) -> Res<E> { let mut a = self.prim()?; loop { a = match self.peek() { '²' => { self.p += 1; mpow(a, n(2))? } '³' => { self.p += 1; mpow(a, n(3))? } '⁻' if self.t.get(self.p + 1) == Some(&'¹') => { self.p += 2; mpow(a, n(-1))? } '!' => { self.p += 1; func("fact", vec![a]) } '°' => { self.p += 1; mul(vec![a, Q(1, 180), s("π")]) } _ => return Ok(a) } } }
    fn args(&mut self, end: char) -> Res<Vec<E>> { let mut v = vec![]; if self.eat(end) { return Ok(v); } loop { v.push(self.rel()?); if self.eat(',') { continue; } if self.eat(end) || self.p >= self.t.len() { return Ok(v); } return Err(Err::Syntax); } }
    fn prim(&mut self) -> Res<E> {
        let c = self.peek();
        if c.is_ascii_digit() || c == '.' { let st = self.p; while self.t.get(self.p).map_or(false, |c| c.is_ascii_digit() || *c == '.') { self.p += 1; } let t: String = self.t[st..self.p].iter().collect(); let mut e10 = 0i32; if self.t.get(self.p) == Some(&'ᴇ') { self.p += 1; let ng = self.eat('-') || self.eat('⁻'); let st = self.p; while self.t.get(self.p).map_or(false, |c| c.is_ascii_digit()) { self.p += 1; } e10 = self.t[st..self.p].iter().collect::<String>().parse().map_err(|_| Err::Syntax)?; if ng { e10 = -e10; } }
            let (i, f) = t.split_once('.').unwrap_or((&t, "")); let ex = e10 - f.len() as i32; let k: Option<i128> = format!("{i}{f}").parse().ok(); return Ok(match k { Some(k) if ex.abs() < 20 && t.len() < 25 => if ex < 0 { q(k, 10i128.pow(-ex as u32)) } else { k.checked_mul(10i128.pow(ex as u32)).map(n).unwrap_or(F(k as f64 * 10f64.powi(ex))) }, _ => F(format!("{t}e{e10}").parse().map_err(|_| Err::Syntax)?) }); }
        if self.eat('(') { let e = self.rel()?; if self.eat(')') || self.p >= self.t.len() { return Ok(e); } return Err(Err::Syntax); }
        if self.eat('{') { return Ok(L(self.args('}')?)); }
        if self.eat('[') { let mut m = vec![]; if self.peek() != '[' { return Ok(M(vec![self.args(']')?])); } while self.eat('[') { m.push(self.args(']')?); } if !self.eat(']') && self.p < self.t.len() { return Err(Err::Syntax); } if m.iter().any(|r| r.len() != m[0].len()) { return Err(Err::Dim); } return Ok(M(m)); }
        for (_, cs) in COMMANDS { for k in *cs { if self.word(k) { let a = self.args(')')?; return command(&k[..k.len() - 1], a); } } }
        if self.word("logab(") { let a = self.args(')')?; if a.len() != 2 { return Err(Err::Syntax); } return Ok(func("log", vec![a[1].clone(), a[0].clone()])); }
        if self.word("d/dx(") { let a = self.args(')')?; let d = diff(&a[0], "x"); return Ok(if a.len() > 1 { subst(&d, "x", &a[1]) } else { d }); }
        if self.word("Abs") { return Ok(func("abs", vec![self.pw()?])); }
        for f in FUNCS { if self.word(f) { let k = match *f { "sin⁻¹" => "asin", "cos⁻¹" => "acos", "tan⁻¹" => "atan", "sinh⁻¹" => "asinh", "cosh⁻¹" => "acosh", "tanh⁻¹" => "atanh", x => x }; let a = if self.eat('(') { self.args(')')? } else { vec![self.un()?] }; if a.is_empty() { return Err(Err::Syntax); } if k == "√" { return Ok(sqrt(a[0].clone())); } if let L(v) = &a[0] { return Ok(L(v.iter().map(|x| func(k, vec![x.clone()])).collect())); } return Ok(func(k, a)); } }
        if self.word("ans") || self.word("Ans") { return Ok(self.env.get("ans").cloned().unwrap_or(n(0))); }
        if self.word("const(") { let a = self.args(')')?; return Ok(s(&format!("const({})", show(&a[0])))); }
        if c == 'π' || c == '∞' || c == 'θ' || c.is_alphabetic() { self.p += 1; let mut k = if c.is_ascii_uppercase() { c.to_ascii_lowercase().to_string() } else { c.to_string() }; while self.t.get(self.p) == Some(&'\'') { k.push('\''); self.p += 1; } return Ok(self.env.get(&k).cloned().unwrap_or(s(&k))); }
        Err(Err::Syntax)
    }
}
fn madd(a: E, b: E) -> Res<E> { if let (M(x), M(y)) = (&a, &b) { if x.len() != y.len() || x[0].len() != y[0].len() { return Err(Err::Dim); } return Ok(M(x.iter().zip(y).map(|(p, r)| p.iter().zip(r).map(|(u, v)| add(vec![u.clone(), v.clone()])).collect()).collect())); } if matches!(a, M(_)) || matches!(b, M(_)) { return Err(Err::Type); } Ok(add(vec![a, b])) }
fn mmul(a: E, b: E) -> Res<E> {
    match (a, b) {
        (M(x), M(y)) => { if x[0].len() != y.len() { return Err(Err::Dim); } Ok(M(x.iter().map(|r| (0..y[0].len()).map(|j| expand(&add((0..y.len()).map(|k| mul(vec![r[k].clone(), y[k][j].clone()])).collect()))).collect()).collect())) }
        (M(x), k) | (k, M(x)) => Ok(M(x.iter().map(|r| r.iter().map(|t| mul(vec![k.clone(), t.clone()])).collect()).collect())),
        (L(x), L(y)) => { if x.len() != y.len() { return Err(Err::Dim); } Ok(L(x.into_iter().zip(y).map(|(p, r)| mul(vec![p, r])).collect())) }
        (L(x), k) | (k, L(x)) => Ok(L(x.into_iter().map(|t| mul(vec![k.clone(), t])).collect())),
        (Rel(o, a, b), k) | (k, Rel(o, a, b)) => { let o = if neg_num(&k) { match o { "<" => ">", ">" => "<", "≤" => "≥", "≥" => "≤", x => x } } else { o }; Ok(Rel(o, Box::new(expand(&mul(vec![*a, k.clone()]))), Box::new(expand(&mul(vec![*b, k]))))) }
        (a, b) => Ok(mul(vec![a, b])),
    }
}
fn mpow(b: E, k: E) -> Res<E> { match (b, k) { (M(m), Q(p, 1)) => { if m.len() != m[0].len() || p.abs() > 200 { return Err(Err::Dim); } let base = if p < 0 { minv(&m)? } else { m.clone() }; let mut r = M(ident(m.len())); for _ in 0..p.abs() { r = mmul(r, M(base.clone()))?; } Ok(r) } (L(v), k) => Ok(L(v.into_iter().map(|x| pow(x, k.clone())).collect())), (b, k) => Ok(pow(b, k)) } }
fn ident(k: usize) -> Vec<Vec<E>> { (0..k).map(|i| (0..k).map(|j| n((i == j) as i128)).collect()).collect() }
fn minv(m: &[Vec<E>]) -> Res<Vec<Vec<E>>> { let k = m.len(); let mut cols = vec![]; for c in 0..k { let mut a: Vec<Vec<E>> = m.iter().enumerate().map(|(i, r)| { let mut r = r.clone(); r.push(n((i == c) as i128)); r }).collect(); cols.push(linsolve(&mut a).ok_or(Err::Math)?); } Ok((0..k).map(|i| (0..k).map(|j| cols[j][i].clone()).collect()).collect()) }
fn det(m: &[Vec<E>]) -> E { if m.len() == 1 { return m[0][0].clone(); } expand(&add((0..m.len()).filter(|j| !zero(&m[0][*j])).map(|j| { let sub: Vec<Vec<E>> = m[1..].iter().map(|r| r.iter().enumerate().filter(|p| p.0 != j).map(|p| p.1.clone()).collect()).collect(); mul(vec![n(if j % 2 == 0 { 1 } else { -1 }), m[0][j].clone(), det(&sub)]) }).collect())) }
fn over(e: &E, f: &dyn std::ops::Fn(&E) -> Res<E>) -> Res<E> { Ok(match e { L(v) => L(v.iter().map(|x| over(x, f)).collect::<Res<_>>()?), M(m) => M(m.iter().map(|r| r.iter().map(f).collect::<Res<Vec<_>>>()).collect::<Res<_>>()?), Rel(o, a, b) => Rel(o, Box::new(over(a, f)?), Box::new(over(b, f)?)), x => f(x)? }) }
pub fn numeric(e: &E) -> E { rebuild(e, &|t| if let Rel(..) | L(_) | M(_) = t { t } else { match approx(&t) { Some(v) => F(v), None => match complex(&t) { Some((a, b)) if !zero(&b) => match (approx(&a), approx(&b)) { (Some(a), Some(b)) => { let i = if b == 1.0 { s("i") } else { Mul(vec![F(b), s("i")]) }; if a == 0.0 { i } else { Add(vec![F(a), i]) } } _ => t }, _ => t } } }) }

fn command(k: &str, a: Vec<E>) -> Res<E> {
    let mut a = a;
    if k == "∫" && a.len() == 3 { a.insert(1, s("x")); }
    let a0 = a.first().cloned().ok_or(Err::Syntax)?;
    let var = |i: usize| -> Res<String> { match a.get(i) { Some(S(v)) => Ok(v.clone()), None => Ok(free_syms(&a[0]).first().cloned().unwrap_or("x".into())), _ => Err(Err::NoVar) } };
    let arg = |i: usize| a.get(i).cloned().ok_or(Err::Syntax);
    let list = |e: &E| if let L(v) = e { Ok(v.clone()) } else { Err(Err::Type) };
    let mat = |e: &E| if let M(m) = e { Ok(m.clone()) } else { Err(Err::Type) };
    let each = |f: &dyn std::ops::Fn(&E) -> Res<E>| over(&a0, f);
    let nums = |e: &E| -> Res<Vec<f64>> { list(e)?.iter().map(|x| approx(x).ok_or(Err::Type)).collect() };
    let small = |f: f64| crate::format::rational(f, 100_000).map(|(p, r)| Q(p as i128, r as i128)).unwrap_or(F(f));
    Ok(match k {
        "approx" => numeric(&a0), "standard" => a0,
        "simplify" => simplify(&a0),
        "expand" => if a.len() > 1 { let v = var(1)?; let (p, d) = split(&combine(&a0)); match apart(&p, &d, &v) { Some(x) => x, None => expand(&a0) } } else { each(&|e| Ok(expand(e)))? },
        "factor" => each(&|e| Ok(factor(e, false)))?, "rFactor" => each(&|e| Ok(factor(e, true)))?,
        "factorOut" => { let g = arg(1)?; let r = match expand(&a0) { Add(v) => add(v.into_iter().map(|t| div(t, g.clone())).collect()), x => div(x, g.clone()) }; Mul(vec![g, r]) }
        "combine" => each(&|e| Ok(combine(e)))?,
        "collect" => { let v = var(1)?; let p = poly(&a0, &v).ok_or(Err::Arg)?; let t: Vec<E> = p.iter().enumerate().rev().filter(|x| !zero(x.1)).map(|(i, c)| raw_mul(vec![c.clone(), if i == 0 { n(1) } else { raw_pow(s(&v), i as i128) }])).collect(); if t.len() == 1 { t[0].clone() } else { Add(t) } }
        "tExpand" => each(&|e| Ok(texpand(e)))?, "tCollect" => each(&|e| Ok(tcollect(e)))?,
        "expToTrig" => each(&|e| Ok(expand(&rebuild(e, &|t| if let Pow(b, x) = &t { if **b == s("e") { if has(x, "i") { if let Some((r, i)) = complex(x) { return mul(vec![pow(s("e"), r), add(vec![func("cos", vec![i.clone()]), mul(vec![s("i"), func("sin", vec![i])])])]); } } return add(vec![func("cosh", vec![(**x).clone()]), func("sinh", vec![(**x).clone()])]); } t } else { t }))))?,
        "trigToExp" => each(&|e| Ok(expand(&rebuild(e, &|t| { let Fn(f, u) = &t else { return t }; let u = u[0].clone(); let iu = mul(vec![s("i"), u.clone()]); let ex = |x: E| pow(s("e"), x); match f.as_str() { "sin" => mul(vec![Q(-1, 2), s("i"), sub(ex(iu.clone()), ex(neg(iu)))]), "cos" => mul(vec![Q(1, 2), add(vec![ex(iu.clone()), ex(neg(iu))])]), "sinh" => mul(vec![Q(1, 2), sub(ex(u.clone()), ex(neg(u)))]), "cosh" => mul(vec![Q(1, 2), add(vec![ex(u.clone()), ex(neg(u))])]), "tanh" => div(sub(ex(u.clone()), ex(neg(u.clone()))), add(vec![ex(u.clone()), ex(neg(u))])), _ => t.clone() } }))))?,
        "toFrac" => each(&|e| Ok(rebuild(e, &|t| if let F(x) = t { small(x) } else { t })))?,
        "propFrac" => each(&|e| Ok(match e { Q(p, r) if *r != 1 && p.abs() > *r => Add(vec![n(p / r), Q(p % r, *r)]), F(x) => small(*x), x => { let v = free_syms(x); if v.len() == 1 { let (p, d) = split(&combine(x)); if let (Some(p), Some(d)) = (rpoly(&p, &v[0]), rpoly(&d, &v[0])) { if let Some((q1, r1)) = pdiv(&p, &d) { return Ok(add(vec![unpoly(&ep(&q1), &v[0]), div(unpoly(&ep(&r1), &v[0]), unpoly(&ep(&d), &v[0]))])); } } } x.clone() } }))?,
        "toDMS" => s(&crate::format::dms(approx(&a0).ok_or(Err::Type)?)),
        "solve" => {
            if let (L(e), Some(L(v))) = (&a0, a.get(1)) { let v: Vec<String> = v.iter().map(|x| if let S(k) = x { Ok(k.clone()) } else { Err(Err::NoVar) }).collect::<Res<_>>()?; return solve_system(e, &v); }
            let v = var(1)?;
            if a.len() > 2 { let f = match &a0 { Rel("=", p, r) => sub((**p).clone(), (**r).clone()), x => x.clone() }; let g = approx(&a[2]).ok_or(Err::Arg)?; let b = |i: usize, d: f64| a.get(i).and_then(approx).unwrap_or(d).clamp(-1e300, 1e300); let x = crate::special::solve(&mut |x| approx(&subst(&f, &v, &F(x))).ok_or(Err::Math), g, b(3, -1e300), b(4, 1e300))?; return Ok(L(vec![Rel("=", Box::new(s(&v)), Box::new(F(x)))])); }
            if matches!(&a0, Rel(o, ..) if *o != "=") { return Ok(match solve_ineq(&a0, &v)? { L(x) => L(x), S(x) => S(x), x => L(vec![x]) }); }
            let r = solve(&a0, &v)?; if r.is_empty() { return Ok(s("No Solution")); } L(r.into_iter().map(|x| Rel("=", Box::new(s(&v)), Box::new(x))).collect()) }
        "dSolve" => dsolve(&a0, &var(1)?, &var(2)?, &a[3..])?,
        "taylor" => { let v = var(1)?; let Q(o, 1) = arg(2)? else { return Err(Err::Arg) }; if !(0..=30).contains(&o) { return Err(Err::Arg); } let c = a.get(3).cloned().unwrap_or(n(0)); let (mut d, mut t, mut f) = (a0, vec![], 1i128); for i in 0..=o { if i > 0 { f *= i; } let y = simplify(&subst(&d, &v, &c)); if has(&y, "undefined") || has(&y, "∞") { return Err(Err::Math); } t.push(mul(vec![y, Q(1, f), pow(sub(s(&v), c.clone()), n(i))])); d = diff(&d, &v); if weight(&d) > 4000 { return Err(Err::Range); } } add(t) }
        "laplace" => laplace(&a0, &var(1)?, &var(2)?).ok_or(Err::NoSolution)?, "invLaplace" => inv_laplace(&a0, &var(1)?, &var(2)?).ok_or(Err::NoSolution)?,
        "FFT" | "IFFT" => { let v: Vec<(f64, f64)> = list(&a0)?.iter().map(|x| { let (r, i) = complex(x).ok_or(Err::Type)?; Ok((approx(&r).ok_or(Err::Type)?, approx(&i).ok_or(Err::Type)?)) }).collect::<Res<_>>()?; let m = v.len(); let sg = if k == "FFT" { -1.0 } else { 1.0 }; L((0..m).map(|j| { let (mut re, mut im) = (0.0, 0.0); for (t, (x, y)) in v.iter().enumerate() { let (si, co) = (sg * 2.0 * std::f64::consts::PI * (j * t % m) as f64 / m as f64).sin_cos(); re += x * co - y * si; im += x * si + y * co; } let c = |x: f64| { let x = if sg > 0.0 { x / m as f64 } else { x }; let t = crate::special::tidy(x, 1e-12); if t.fract() == 0.0 { n(t as i128) } else { F(t) } }; add(vec![c(re), mul(vec![c(im), s("i")])]) }).collect()) }
        "diff" => { let v = var(1)?; let mut o = a.get(2).map_or(1, |x| if let Q(k, 1) = x { *k } else { 1 }); let mut e = a0; while o > 0 { e = diff(&e, &v); o -= 1; } let r = tidy_diff(&e); if let Some(p) = a.get(3) { simplify(&subst(&r, &v, p)) } else { r } }
        "impDiff" => { let f = match &a0 { Rel(_, p, r) => sub((**p).clone(), (**r).clone()), x => x.clone() }; let (x, y) = (var(1)?, var(2)?); Rel("=", Box::new(s(&format!("{y}'"))), Box::new(combine(&neg(div(diff(&f, &x), diff(&f, &y)))))) }
        "∫" => { let v = var(1)?; let i = integrate(&a0, &v); if a.len() > 3 {
                let (lo, hi) = (arg(2)?, arg(3)?);
                let numint = || -> Res<E> { let f = &a0; let (p, r) = (approx(&lo).ok_or(Err::NoSolution)?, approx(&hi).ok_or(Err::NoSolution)?); let mut g = |x: f64| approx(&subst(f, &v, &F(x))).ok_or(Err::Math); let y = if r.is_infinite() || p.is_infinite() { crate::special::integrate(&mut |t| { let d = 1.0 - t * t; let x = if p.is_infinite() && r.is_infinite() { t / d } else if r.is_infinite() { p + (1.0 + t) / (1.0 - t) } else { r - (1.0 + t) / (1.0 - t) }; let j = if p.is_infinite() && r.is_infinite() { (1.0 + t * t) / (d * d) } else { 2.0 / (1.0 - t).powi(2) }; Ok(g(x)? * j) }, -1.0, 1.0, 1e-10)? } else { crate::special::integrate(&mut g, p, r, 1e-11)? }; Ok(F(y)) };
                match i { Some(i) => { let l = |p: &E, d| { let y = subst(&i, &v, p); if has(&y, "undefined") || has(&y, "∞") { limit(&i, &v, p, d) } else { Some(y) } }; match (l(&hi, -1), l(&lo, 1)) { (Some(p), Some(r)) => { let y = simplify(&sub(p, r)); if let (Some(e), Ok(F(q))) = (approx(&y), numint()) { if e.is_finite() && (e - q).abs() > 1e-5 * e.abs().max(1.0) { return Ok(F(q)); } } y } _ => numint()? } } None => numint()? }
            } else { i.map(|i| { let c = simplify(&i); if weight(&c) < weight(&i) { c } else { i } }).ok_or(Err::NoSolution)? } }
        "lim" => { let v = var(1)?; let p = arg(2)?; let d = a.get(3).and_then(approx).unwrap_or(0.0) as i32; limit(&a0, &v, &p, d).ok_or(Err::NoSolution)? }
        "Σ" | "Π" => { let v = var(1)?; let (lo, hi) = (arg(2)?, arg(3)?); if let (Q(p, 1), Q(r, 1)) = (&lo, &hi) { if r - p > 20_000 { return Err(Err::Range); } let t: Vec<E> = (*p..=*r).map(|i| subst(&a0, &v, &n(i))).collect(); return Ok(if k == "Σ" { add(t) } else { mul(t) }); }
            if k == "Π" { return Err(Err::NoSolution); }
            if hi == s("∞") { // geometric series
                let r = simplify(&div(subst(&a0, &v, &add(vec![s(&v), n(1)])), a0.clone())); if !has(&r, &v) && approx(&r).map_or(false, |x| x.abs() < 1.0) { return Ok(simplify(&div(subst(&a0, &v, &lo), sub(n(1), r)))); } return Err(Err::NoSolution); }
            // Closed form by undetermined coefficients (polynomial summand).
            let p = poly(&a0, &v).ok_or(Err::NoSolution)?; let d = p.len() + 1; let mut m: Vec<Vec<E>> = vec![]; let mut acc = n(0); for i in 0..d as i128 { if i > 0 { acc = add(vec![acc, subst(&a0, &v, &n(i))]); } let mut r: Vec<E> = (0..d as u32).map(|j| n(if i == 0 && j == 0 { 1 } else { i.pow(j) })).collect(); r.push(acc.clone()); m.push(r); } let c = linsolve(&mut m).ok_or(Err::NoSolution)?; let g = |x: &E| add(c.iter().enumerate().map(|(i, c)| mul(vec![c.clone(), pow(x.clone(), n(i as i128))])).collect()); factor(&expand(&sub(g(&hi), g(&sub(lo, n(1))))), false) }
        "mod" => match (&a0, &arg(1)?) { (Q(p, 1), Q(r, 1)) if *r != 0 => n(p.rem_euclid(*r)), _ => return Err(Err::Type) },
        "tanLine" | "normal" => { let v = var(1)?; let p = arg(2)?; let m = simplify(&subst(&diff(&a0, &v), &v, &p)); let m = if k == "normal" { neg(pow(m, n(-1))) } else { m }; expand(&add(vec![mul(vec![m, sub(s(&v), p.clone())]), subst(&a0, &v, &p)])) }
        "arcLen" => { let v = var(1)?; return command("∫", vec![simplify(&sqrt(expand(&add(vec![n(1), pow(diff(&a0, &v), n(2))])))), s(&v), arg(2)?, arg(3)?]); }
        "fMin" | "fMax" => { let v = var(1)?; let d = simplify(&diff(&a0, &v)); let mut c = solve(&d, &v)?; for i in [2, 3] { if let Some(x) = a.get(i) { c.push(x.clone()); } } if a.len() > 3 { let (p, r) = (approx(&a[2]).ok_or(Err::Arg)?, approx(&a[3]).ok_or(Err::Arg)?); c.retain(|x| approx(x).map_or(false, |x| x >= p && x <= r)); } let sg = if k == "fMin" { 1.0 } else { -1.0 }; let w = |x: &E| approx(&subst(&a0, &v, x)).map_or(f64::MAX, |y| y * sg); if a.len() <= 3 { let dd = diff(&d, &v); c.retain(|x| approx(&subst(&dd, &v, x)).map_or(true, |y| y * sg >= 0.0)); } let b = c.iter().map(w).fold(f64::MAX, f64::min); let at: Vec<E> = c.iter().filter(|x| (w(x) - b).abs() < 1e-10).map(|x| Rel("=", Box::new(s(&v)), Box::new(x.clone()))).collect(); if at.is_empty() { return Err(Err::NoSolution); } L(vec![Rel("=", Box::new(s(if k == "fMin" { "MinValue" } else { "MaxValue" })), Box::new(simplify(&subst(&a0, &v, &c[c.iter().position(|x| (w(x) - b).abs() < 1e-10).unwrap()])))), L(at)]) }
        "gcd" | "lcm" => { let b = arg(1)?; if let (Q(p, 1), Q(r, 1)) = (&a0, &b) { let g = gcd(*p, *r); return Ok(n(if k == "gcd" { g } else { p / g.max(1) * r })); } let v = var(9)?; let (p, r) = (rpoly(&a0, &v).ok_or(Err::Type)?, rpoly(&b, &v).ok_or(Err::Type)?); let g = pgcd(&p, &r).ok_or(Err::Math)?; if k == "gcd" { let (_, g) = primitive(&g).ok_or(Err::Math)?; ipoly(&g, &v) } else { let o = pdiv(&p, &g).ok_or(Err::Math)?.0; factor(&mul(vec![unpoly(&ep(&o), &v), b]), false) } }
        "denominator" => split(&combine(&a0)).1, "numerator" => split(&combine(&a0)).0,
        "arg" | "conjg" | "re" | "im" | "cExpand" | "compToRect" | "compToPol" => each(&|e| { let (x, y) = complex(e).ok_or(Err::Type)?; let at = || -> E { let (p, r) = (approx(&x).unwrap_or(1.0), approx(&y).unwrap_or(0.0)); if p == 0.0 { mul(vec![q(r.signum() as i128, 2), s("π")]) } else { let t = func("atan", vec![simplify(&div(y.clone(), x.clone()))]); if p < 0.0 { if r < 0.0 { sub(t, s("π")) } else { add(vec![t, s("π")]) } } else { t } } }; Ok(match k { "re" => x, "im" => y, "conjg" => sub(x, mul(vec![y, s("i")])), "arg" => at(), "compToPol" => { let t = at(); mul(vec![simplify(&sqrt(add(vec![pow(x, n(2)), pow(y, n(2))]))), Pow(Box::new(s("e")), Box::new(mul(vec![t, s("i")])))]) } _ => add(vec![x, mul(vec![y, s("i")])]) }) })?,
        "seq" => { let v = var(1)?; let (lo, hi) = (approx(&arg(2)?).ok_or(Err::Arg)?, approx(&arg(3)?).ok_or(Err::Arg)?); let st = a.get(4).cloned().unwrap_or(n(1)); let k = ((hi - lo) / approx(&st).ok_or(Err::Arg)?).floor(); if !(0.0..=5000.0).contains(&k) { return Err(Err::Arg); } L((0..=k as i128).map(|i| subst(&a0, &v, &add(vec![a[2].clone(), mul(vec![n(i), st.clone()])]))).collect()) }
        "augment" => match (&a0, arg(1)?) { (L(x), L(y)) => L([x.clone(), y].concat()), (M(x), M(y)) if x.len() == y.len() => M(x.iter().zip(y).map(|(p, r)| [p.clone(), r].concat()).collect()), _ => return Err(Err::Type) },
        "fill" => { let Q(c, 1) = arg(1)? else { return Err(Err::Arg) }; if !(1..=5000).contains(&c) { return Err(Err::Arg); } L(vec![a0; c as usize]) }
        "subList" => { let v = list(&a0)?; let i = |k: usize, d: usize| a.get(k).and_then(approx).map_or(d, |x| x.max(1.0) as usize); let (p, r) = (i(1, 1), i(2, v.len()).min(v.len())); L(v.get(p - 1..r).ok_or(Err::Arg)?.to_vec()) }
        "sortA" | "sortD" => { let mut v = list(&a0)?; v.sort_by(|p, r| approx(p).unwrap_or(0.0).total_cmp(&approx(r).unwrap_or(0.0))); if k == "sortD" { v.reverse(); } L(v) }
        "min" | "max" => { let v = if a.len() > 1 { a.clone() } else { list(&a0)? }; let f = |p: &&E, r: &&E| approx(p).unwrap_or(0.0).total_cmp(&approx(r).unwrap_or(0.0)); (if k == "min" { v.iter().min_by(f) } else { v.iter().max_by(f) }).cloned().ok_or(Err::Arg)? }
        "mean" => { let v = list(&a0)?; let c = v.len() as i128; div(add(v), n(c)) }, "sum" => add(list(&a0)?), "prod" => mul(list(&a0)?),
        "median" => small(crate::stats::quartiles(&nums(&a0)?, None)?[2]),
        "variance" | "stdDev" => { let v = list(&a0)?; let c = v.len() as i128; if c < 2 { return Err(Err::Math); } let m = div(add(v.clone()), n(c)); let r = expand(&div(add(v.into_iter().map(|x| pow(sub(x, m.clone()), n(2))).collect()), n(c - 1))); if k == "variance" { r } else { sqrt(r) } }
        "cuml" => { let mut t = n(0); L(list(&a0)?.into_iter().map(|x| { t = add(vec![t.clone(), x]); t.clone() }).collect()) }
        "dim" => match &a0 { L(v) => n(v.len() as i128), M(m) => L(vec![n(m.len() as i128), n(m[0].len() as i128)]), _ => return Err(Err::Type) },
        "trn" => { let m = mat(&a0)?; M((0..m[0].len()).map(|j| m.iter().map(|r| r[j].clone()).collect()).collect()) }
        "det" => { let m = mat(&a0)?; if m.len() != m[0].len() || m.len() > 7 { return Err(Err::Dim); } det(&m) }
        "inv" => { let m = mat(&a0)?; if m.len() != m[0].len() { return Err(Err::Dim); } M(minv(&m)?) }
        "ident" => { let Q(c, 1) = a0 else { return Err(Err::Arg) }; if !(1..=20).contains(&c) { return Err(Err::Arg); } M(ident(c as usize)) }
        "rref" => { let mut m = mat(&a0)?; let (r, c) = (m.len(), m[0].len()); let mut row = 0; for j in 0..c { let Some(p) = (row..r).find(|i| !zero(&m[*i][j])) else { continue }; m.swap(row, p); let iv = pow(m[row][j].clone(), n(-1)); for x in 0..c { m[row][x] = simp0(&mul(vec![m[row][x].clone(), iv.clone()])); } for i in 0..r { if i != row && !zero(&m[i][j]) { let f = m[i][j].clone(); for x in 0..c { m[i][x] = simp0(&sub(m[i][x].clone(), mul(vec![f.clone(), m[row][x].clone()]))); } } } row += 1; if row == r { break; } } M(m) }
        "eigVl" => { let mut m = mat(&a0)?; for i in 0..m.len() { m[i][i] = sub(m[i][i].clone(), s("λ")); } L(solve(&det(&m), "λ")?) }
        "dotP" | "crossP" => { let (x, y): (Vec<E>, Vec<E>) = (mat(&a0)?.concat(), mat(&arg(1)?)?.concat()); if x.len() != y.len() { return Err(Err::Dim); } if k == "dotP" { add(x.into_iter().zip(y).map(|(p, r)| mul(vec![p, r])).collect()) } else { if x.len() != 3 { return Err(Err::Dim); } let g = |i: usize, j: usize| expand(&sub(mul(vec![x[i].clone(), y[j].clone()]), mul(vec![x[j].clone(), y[i].clone()]))); M(vec![vec![g(1, 2), g(2, 0), g(0, 1)]]) } }
        "norm" => sqrt(add(mat(&a0)?.concat().into_iter().map(|x| pow(x, n(2))).collect())),
        "rewrite" => match &a0 { Rel(o, p, r) => Rel(o, Box::new(expand(&sub((**p).clone(), (**r).clone()))), Box::new(n(0))), _ => return Err(Err::Type) },
        "exchange" => match a0 { Rel(o, p, r) => Rel(match o { "<" => ">", ">" => "<", "≤" => "≥", "≥" => "≤", x => x }, r, p), _ => return Err(Err::Type) },
        "eliminate" => { let v = var(1)?; let r = solve(&a0, &v)?; let e = arg(2)?; let o: Vec<E> = r.iter().map(|x| rebuild(&subst(&e, &v, x), &|t| if let Rel(..) = t { t } else { expand(&t) })).collect(); if o.len() == 1 { o[0].clone() } else { L(o) } }
        "getRight" | "getLeft" => match a0 { Rel(_, p, r) => if k == "getRight" { *r } else { *p }, L(v) => L(v.into_iter().map(|x| match x { Rel(_, p, r) => if k == "getRight" { *r } else { *p }, x => x }).collect()), _ => return Err(Err::Type) },
        _ => return Err(Err::Syntax),
    })
}
fn tidy_diff(e: &E) -> E { let c = simplify(e); if weight(&c) < weight(e) { c } else { e.clone() } }
fn apart(p: &E, d: &E, v: &str) -> Option<E> { let (pp, dd) = (rpoly(p, v)?, rpoly(d, v)?); if dd.len() < 2 { return None; } let (quo, rem) = pdiv(&pp, &dd)?; let (_, fs) = pfactor(&dd)?; let deg = dd.len() - 1; let mut cols: Vec<(E, Vec<E>)> = vec![]; for (f, k) in &fs { for j in 1..=*k { let co = pdiv(&dd, &fs_pow(f, j)?)?.0; for t in 0..f.len() - 1 { let mut w = vec![n(0); t]; w.extend(ep(&co)); w.resize(deg, n(0)); cols.push((mul(vec![pow(s(v), n(t as i128)), pow(ipoly(f, v), n(-j))]), w)); } } } let mut m: Vec<Vec<E>> = (0..deg).map(|i| { let mut r: Vec<E> = cols.iter().map(|c| c.1[i].clone()).collect(); r.push(ep(&rem).get(i).cloned().unwrap_or(n(0))); r }).collect(); let sol = linsolve(&mut m)?; let mut o = vec![unpoly(&ep(&quo), v)]; o.extend(sol.into_iter().zip(cols).map(|(c, (t, _))| mul(vec![c, t]))); Some(add(o)) }

/// Parses and evaluates one Main-application line. `⇒`/`→` stores into a variable; `| x=3` substitutes.
pub fn run(src: &str, env: &mut BTreeMap<String, E>, complex_mode: bool) -> Res<E> {
    ALLOW_I.with(|c| c.set(complex_mode));
    let src = src.replace('⇒', "→").replace(",,)", ")").replace(",)", ")");
    let mut it = src.split('→');
    let body = it.next().unwrap();
    let (body, with) = match body.split_once('|') { Some((b, w)) => (b, Some(w)), None => (body, None) };
    let parse = |t: &str, env: &BTreeMap<String, E>| -> Res<E> { let mut p = Ps { t: t.chars().collect(), p: 0, env }; let e = p.rel()?; p.ws(); if p.p < p.t.len() { return Err(Err::Syntax); } Ok(e) };
    let mut e = parse(body, env)?;
    if let Some(w) = with { for part in crate::parser::split_top(w, ',') { let Rel("=", a, b) = parse(part, env)? else { return Err(Err::Syntax) }; let S(v) = *a else { return Err(Err::NoVar) }; e = subst(&e, &v, &b); } }
    if has(&e, "undefined") { return Err(Err::Math); }
    for t in it { let t = t.trim().to_lowercase(); if t.is_empty() || t.chars().count() > 8 { return Err(Err::Syntax); } env.insert(t, e.clone()); }
    env.insert("ans".into(), e.clone());
    Ok(e)
}
pub fn show(e: &E) -> String {
    let p = |x: &E, lvl: i32| { let t = show(x); let k = match x { Add(_) => 1, Mul(_) => 2, Q(a, b) => if *b != 1 { 2 } else if *a < 0 { 1 } else { 9 }, F(v) if *v < 0.0 => 1, Pow(..) => 3, Rel(..) => 0, _ => 9 }; if k < lvl { format!("({t})") } else { t } };
    match e {
        Q(a, 1) => a.to_string(), Q(a, b) => format!("{a}/{b}"), F(x) => crate::format::num_n(*x, crate::ctx::Disp::Norm1, 10), S(x) => x.clone(),
        Add(v) => { let mut o = String::new(); for (i, t) in v.iter().enumerate() { let x = p(t, 1); if i > 0 && !x.starts_with('-') { o.push('+'); } o += &x; } o }
        Mul(v) => { if neg_num(&v[0]) { let mut w = v.clone(); w[0] = nmul(&v[0], &n(-1)); return format!("-{}", p(&raw_mul(w), 2)); } let (mut a, mut b) = (vec![], vec![]); for t in v { match t { Q(x, y) if *y != 1 => { if x.abs() != 1 { a.push(n(*x)) } else if *x < 0 { a.push(n(-1)) } b.push(n(*y)) } Pow(x, k) if leading_neg(k) => b.push(pow((**x).clone(), neg((**k).clone()))), t => a.push(t.clone()) } } let j = |v: &[E]| { let mut o = String::new(); for (i, t) in v.iter().enumerate() { if i == 0 && isn(t, -1) && v.len() > 1 { o.push('-'); continue; } let x = p(t, 3); if o.chars().last().map_or(false, |c| c.is_alphanumeric() || c == ')') && x.starts_with(|c: char| c.is_ascii_digit() || (c.is_alphabetic() && !o.chars().last().unwrap().is_ascii_digit())) { o.push('*'); } o += &x; } if o.is_empty() { "1".into() } else { o } }; if b.is_empty() { j(&a) } else { format!("{}/{}", j(&a), if b.len() == 1 { p(&b[0], 3) } else { format!("({})", j(&b)) }) } }
        Pow(b, x) => if **x == Q(1, 2) { format!("√({})", show(b)) } else if leading_neg(x) { format!("1/{}", p(&pow((**b).clone(), neg((**x).clone())), 3)) } else { format!("{}^{}", p(b, 4), p(x, 3)) },
        Fn(f, a) => format!("{}({})", match f.as_str() { "asin" => "sin⁻¹", "acos" => "cos⁻¹", "atan" => "tan⁻¹", "asinh" => "sinh⁻¹", "acosh" => "cosh⁻¹", "atanh" => "tanh⁻¹", x => x }, a.iter().map(show).collect::<Vec<_>>().join(",")),
        Rel(o, a, b) => format!("{}{}{}", show(a), o, show(b)), L(v) => format!("{{{}}}", v.iter().map(show).collect::<Vec<_>>().join(",")),
        M(m) => format!("[{}]", m.iter().map(|r| format!("[{}]", r.iter().map(show).collect::<Vec<_>>().join(","))).collect::<String>()),
    }
}
/// Natural layout of a result.
pub fn row(e: &E) -> crate::cell::Row {
    use crate::cell::{Item, Row, Tm};
    let t = |x: &str| Item::T(x.to_string());
    let par = |x: &E, need: bool| -> Vec<Item> { let mut v = row(x).0; if need { v.insert(0, t("(")); v.push(t(")")); } v };
    Row(match e {
        Q(a, b) if *b != 1 => { let mut v = if *a < 0 { vec![t("-")] } else { vec![] }; v.push(Item::X(Tm::Frac, vec![Row::text(&a.abs().to_string()), Row::text(&b.to_string())])); v }
        Add(v) => { let mut o = vec![]; for (i, x) in v.iter().enumerate() { let r = row(x).0; if i > 0 && !matches!(r.first(), Some(Item::T(k)) if k.starts_with('-')) { o.push(t("+")); } o.extend(r); } o }
        Mul(v) => { let mut o = vec![]; let (mut a, mut b): (Vec<E>, Vec<E>) = (vec![], vec![]); for x in v { match x { Q(p, r) => { if *p < 0 { o.push(t("-")); } if p.abs() != 1 { a.push(n(p.abs())); } if *r != 1 { b.push(n(*r)); } } Pow(x, k) if leading_neg(k) => b.push(pow((**x).clone(), neg((**k).clone()))), x => a.push(x.clone()) } }
            let j = |v: &[E], solo: bool| { let mut o: Vec<Item> = vec![]; for (i, x) in v.iter().enumerate() { if i > 0 && is_num(x) { o.push(t("·")); } else if let (true, Some(Item::T(l)), S(_) | Fn(..)) = (i > 0, o.last(), x) { if l.len() > 1 && l.ends_with(|c: char| c.is_alphabetic()) { o.push(t("·")); } } o.extend(par(x, matches!(x, Add(_)) && !(solo && v.len() == 1))); } if o.is_empty() { o.push(t("1")); } o };
            if b.is_empty() { o.extend(j(&a, false)) } else { o.push(Item::X(Tm::Frac, vec![Row(j(&a, true)), Row(j(&b, true))])) } o }
        Pow(b, x) => if **x == Q(1, 2) { vec![Item::X(Tm::Sqrt, vec![row(b)])] } else if leading_neg(x) { vec![Item::X(Tm::Frac, vec![Row::text("1"), row(&pow((**b).clone(), neg((**x).clone())))])] } else if let (Q(1, r), true) = (&**x, true) { vec![Item::X(Tm::Root, vec![Row::text(&r.to_string()), row(b)])] } else { let mut v = par(b, !matches!(**b, S(_) | Fn(..)) && !matches!(**b, Q(a, 1) if a >= 0)); v.push(Item::X(Tm::Pow, vec![row(x)])); v },
        Fn(f, a) if f == "abs" => vec![Item::X(Tm::Abs, vec![row(&a[0])])],
        Fn(f, a) => { let nm = show(&Fn(f.clone(), vec![s("x")])); let mut v = vec![t(&nm[..nm.len() - 2])]; for (i, x) in a.iter().enumerate() { if i > 0 { v.push(t(",")); } v.extend(row(x).0); } v.push(t(")")); v }
        Rel(o, a, b) => { let mut v = row(a).0; v.push(t(o)); v.extend(row(b).0); v }
        L(w) => { let mut v = vec![t("{")]; for (i, x) in w.iter().enumerate() { if i > 0 { v.push(t(",")); } v.extend(row(x).0); } v.push(t("}")); v }
        M(m) => vec![Item::X(Tm::Mat(m.len() as u8, m[0].len() as u8), m.iter().flatten().map(row).collect())],
        x => vec![t(&show(x))],
    })
}
