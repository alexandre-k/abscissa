//! Descriptive statistics, regressions, hypothesis tests and confidence intervals.
use crate::num::{r, Err, Mat, Res};
use crate::special::*;

pub type Out = Vec<(&'static str, f64)>;

fn expand(x: &[f64], f: Option<&[f64]>) -> Res<Vec<(f64, f64)>> {
    if let Some(f) = f { if f.len() != x.len() { return Err(Err::Dim); } if f.iter().any(|w| *w < 0.0) { return Err(Err::Math); } }
    Ok(x.iter().enumerate().map(|(i, v)| (*v, f.map_or(1.0, |f| f[i]))).filter(|p| p.1 > 0.0).collect())
}
/// Median of sorted weighted data over cumulative positions [from, to).
fn med(d: &[(f64, f64)], from: f64, to: f64) -> f64 {
    let at = |pos: f64| { let mut c = 0.0; for (v, w) in d { c += w; if pos < c - 1e-9 { return *v; } } d.last().unwrap().0 };
    let m = (from + to) / 2.0;
    if (to - from) % 2.0 == 0.0 { (at(m - 1.0) + at(m)) / 2.0 } else { at(m.floor()) }
}
pub fn quartiles(x: &[f64], f: Option<&[f64]>) -> Res<[f64; 5]> {
    let mut d = expand(x, f)?;
    if d.is_empty() { return Err(Err::Undefined); }
    d.sort_by(|a, b| a.0.total_cmp(&b.0));
    let n: f64 = d.iter().map(|p| p.1).sum();
    let half = (n / 2.0).floor();
    let m = med(&d, 0.0, n);
    let (q1, q3) = if half < 1.0 { (m, m) } else { (med(&d, 0.0, half), med(&d, n - half, n)) };
    Ok([d[0].0, q1, m, q3, d[d.len() - 1].0])
}
pub fn one_var(x: &[f64], f: Option<&[f64]>) -> Res<Out> {
    let d = expand(x, f)?;
    if d.is_empty() { return Err(Err::Undefined); }
    let n: f64 = d.iter().map(|p| p.1).sum();
    let s: f64 = d.iter().map(|p| p.0 * p.1).sum();
    let s2: f64 = d.iter().map(|p| p.0 * p.0 * p.1).sum();
    let m = s / n;
    let ss: f64 = d.iter().map(|p| (p.0 - m).powi(2) * p.1).sum();
    let q = quartiles(x, f)?;
    let mut o = vec![("x̄", m), ("Σx", s), ("Σx²", s2), ("σx", (ss / n).sqrt()), ("sx", if n > 1.0 { (ss / (n - 1.0)).sqrt() } else { f64::NAN }), ("n", n),
        ("minX", q[0]), ("Q₁", q[1]), ("Med", q[2]), ("Q₃", q[3]), ("maxX", q[4])];
    for (v, _) in modes(&d) { o.push(("Mod", v)); }
    Ok(o)
}
pub fn modes(d: &[(f64, f64)]) -> Vec<(f64, f64)> {
    let mut u: Vec<(f64, f64)> = vec![];
    let mut s = d.to_vec();
    s.sort_by(|a, b| a.0.total_cmp(&b.0));
    for (v, w) in s { match u.last_mut() { Some(l) if l.0 == v => l.1 += w, _ => u.push((v, w)) } }
    let m = u.iter().map(|p| p.1).fold(0.0, f64::max);
    u.into_iter().filter(|p| p.1 == m).collect()
}
pub fn two_var(x: &[f64], y: &[f64], f: Option<&[f64]>) -> Res<Out> {
    if x.len() != y.len() { return Err(Err::Dim); }
    let (a, b) = (one_var(x, f)?, one_var(y, f)?);
    let sxy: f64 = (0..x.len()).map(|i| x[i] * y[i] * f.map_or(1.0, |f| f[i])).sum();
    let g = |o: &Out, k: &str| o.iter().find(|p| p.0 == k).unwrap().1;
    Ok(vec![("x̄", g(&a, "x̄")), ("Σx", g(&a, "Σx")), ("Σx²", g(&a, "Σx²")), ("σx", g(&a, "σx")), ("sx", g(&a, "sx")), ("n", g(&a, "n")),
        ("ȳ", g(&b, "x̄")), ("Σy", g(&b, "Σx")), ("Σy²", g(&b, "Σx²")), ("σy", g(&b, "σx")), ("sy", g(&b, "sx")), ("Σxy", sxy),
        ("minX", g(&a, "minX")), ("maxX", g(&a, "maxX")), ("minY", g(&b, "minX")), ("maxY", g(&b, "maxX"))])
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reg { Linear, LinearAB, MedMed, Quad, Cubic, Quart, Log, ExpE, ExpAB, Power, Sin, Logistic }
impl Reg {
    pub const ALL: [Reg; 12] = [Reg::Linear, Reg::LinearAB, Reg::MedMed, Reg::Quad, Reg::Cubic, Reg::Quart, Reg::Log, Reg::ExpE, Reg::ExpAB, Reg::Power, Reg::Sin, Reg::Logistic];
    pub fn label(self) -> &'static str { ["Linear ax+b", "Linear a+bx", "Med-Med", "Quadratic", "Cubic", "Quartic", "Logarithmic", "Exp a·e^bx", "Exp a·b^x", "Power", "Sinusoidal", "Logistic"][self as usize] }
    pub fn formula(self) -> &'static str { ["y=ax+b", "y=a+bx", "y=ax+b", "y=ax²+bx+c", "y=ax³+bx²+cx+d", "y=ax⁴+…+dx+e", "y=a+b·ln x", "y=a·e^bx", "y=a·b^x", "y=a·x^b", "y=a·sin(bx+c)+d", "y=c÷(1+a·e^⁻bx)"][self as usize] }
    pub fn at(self, k: &[f64], x: f64) -> f64 {
        match self {
            Reg::Linear | Reg::MedMed | Reg::Quad | Reg::Cubic | Reg::Quart => k.iter().fold(0.0, |s, c| s * x + c),
            Reg::LinearAB => k[0] + k[1] * x,
            Reg::Log => k[0] + k[1] * x.ln(),
            Reg::ExpE => k[0] * (k[1] * x).exp(),
            Reg::ExpAB => k[0] * k[1].powf(x),
            Reg::Power => k[0] * x.powf(k[1]),
            Reg::Sin => k[0] * (k[1] * x + k[2]).sin() + k[3],
            Reg::Logistic => k[2] / (1.0 + k[0] * (-k[1] * x).exp()),
        }
    }
    /// Expression text for copying the fit into a graph.
    pub fn expr(self, k: &[f64]) -> String {
        let n = |x: f64| crate::format::plain(x);
        match self {
            Reg::Linear | Reg::MedMed => format!("({})X+({})", n(k[0]), n(k[1])),
            Reg::LinearAB => format!("({})+({})X", n(k[0]), n(k[1])),
            Reg::Quad | Reg::Cubic | Reg::Quart => { let d = k.len() - 1; k.iter().enumerate().map(|(i, c)| if i == d { format!("({})", n(*c)) } else { format!("({})X^({})", n(*c), d - i) }).collect::<Vec<_>>().join("+") }
            Reg::Log => format!("({})+({})ln X", n(k[0]), n(k[1])),
            Reg::ExpE => format!("({})e^(({})X)", n(k[0]), n(k[1])),
            Reg::ExpAB => format!("({})({})^(X)", n(k[0]), n(k[1])),
            Reg::Power => format!("({})X^({})", n(k[0]), n(k[1])),
            Reg::Sin => format!("({})sin (({})X+({}))+({})", n(k[0]), n(k[1]), n(k[2]), n(k[3])),
            Reg::Logistic => format!("({})÷(1+({})e^(⁻({})X))", n(k[2]), n(k[0]), n(k[1])),
        }
    }
}
pub fn lsq(rows: &[Vec<f64>], y: &[f64], w: &[f64]) -> Res<Vec<f64>> {
    let m = rows.first().ok_or(Err::Undefined)?.len();
    if rows.len() < m { return Err(Err::Math); }
    // Householder-free QR via modified Gram-Schmidt keeps high-degree fits stable.
    let n = rows.len();
    let mut q: Vec<Vec<f64>> = (0..m).map(|j| (0..n).map(|i| rows[i][j] * w[i].sqrt()).collect()).collect();
    let mut rr = vec![vec![0.0; m]; m];
    let mut b: Vec<f64> = (0..n).map(|i| y[i] * w[i].sqrt()).collect();
    let mut z = vec![0.0; m];
    for j in 0..m {
        let orig = q[j].iter().map(|v| v * v).sum::<f64>().sqrt();
        for pass in 0..2 { for k in 0..j { let d: f64 = (0..n).map(|i| q[k][i] * q[j][i]).sum(); if pass == 0 { rr[k][j] = d } else { rr[k][j] += d } for i in 0..n { let t = q[k][i]; q[j][i] -= d * t; } } }
        let norm = q[j].iter().map(|v| v * v).sum::<f64>().sqrt();
        if norm <= 1e-11 * orig || norm == 0.0 { return Err(Err::Math); }
        rr[j][j] = norm;
        q[j].iter_mut().for_each(|v| *v /= norm);
        z[j] = (0..n).map(|i| q[j][i] * b[i]).sum();
        for i in 0..n { b[i] -= z[j] * q[j][i]; }
    }
    let mut k = vec![0.0; m];
    for j in (0..m).rev() { k[j] = (z[j] - (j + 1..m).map(|c| rr[j][c] * k[c]).sum::<f64>()) / rr[j][j]; }
    Ok(k)
}
fn levmar(f: &dyn Fn(&[f64], f64) -> f64, mut k: Vec<f64>, x: &[f64], y: &[f64]) -> Option<(Vec<f64>, f64)> {
    let sse = |k: &[f64]| x.iter().zip(y).map(|(a, b)| (f(k, *a) - b).powi(2)).sum::<f64>();
    let (mut lam, mut s) = (1e-3, sse(&k));
    if !s.is_finite() { return None; }
    let m = k.len();
    for _ in 0..500 {
        let mut a = Mat::new(m, m + 1);
        for (xi, yi) in x.iter().zip(y) {
            let base = f(&k, *xi);
            let j: Vec<f64> = (0..m).map(|p| { let h = 1e-6 * k[p].abs().max(1e-3); let mut kk = k.clone(); kk[p] += h; (f(&kk, *xi) - base) / h }).collect();
            for p in 0..m { for q in 0..m { let v = a.at(p, q).re + j[p] * j[q]; a.set(p, q, r(v)); } let v = a.at(p, m).re + j[p] * (yi - base); a.set(p, m, r(v)); }
        }
        for p in 0..m { let v = a.at(p, p).re * (1.0 + lam) + 1e-300; a.set(p, p, r(v)); }
        let e = a.echelon(true).0;
        let kk: Vec<f64> = (0..m).map(|p| k[p] + e.at(p, m).re).collect();
        let s2 = sse(&kk);
        if s2.is_finite() && s2 < s { let done = (s - s2) <= 1e-15 * s; k = kk; s = s2; lam = (lam / 5.0f64).max(1e-14); if done { break; } } else { lam *= 4.0; if lam > 1e14 { break; } }
    }
    Some((k, s))
}
/// Coefficients in formula order plus r, r² and MSe where they apply.
pub fn regress(kind: Reg, x: &[f64], y: &[f64], f: Option<&[f64]>) -> Res<(Vec<f64>, Out)> {
    if x.len() != y.len() { return Err(Err::Dim); }
    if x.len() < 2 { return Err(Err::Undefined); }
    let w: Vec<f64> = (0..x.len()).map(|i| f.map_or(1.0, |f| f[i])).collect();
    let lin = |u: &[f64], v: &[f64]| -> Res<(f64, f64, f64)> {
        let n: f64 = w.iter().sum();
        let (mu, mv) = (u.iter().zip(&w).map(|(a, b)| a * b).sum::<f64>() / n, v.iter().zip(&w).map(|(a, b)| a * b).sum::<f64>() / n);
        let (mut suu, mut svv, mut suv) = (0.0, 0.0, 0.0);
        for i in 0..u.len() { let (a, b) = (u[i] - mu, v[i] - mv); suu += w[i] * a * a; svv += w[i] * b * b; suv += w[i] * a * b; }
        if suu == 0.0 || !suv.is_finite() { return Err(Err::Math); }
        Ok((tidy(suv / suu, 1e-14), tidy(mv - suv / suu * mu, 1e-13), if svv == 0.0 { 1.0 } else { suv / (suu * svv).sqrt() }))
    };
    let ln = |v: &[f64]| -> Res<Vec<f64>> { v.iter().map(|a| if *a > 0.0 { Ok(a.ln()) } else { Err(Err::Math) }).collect() };
    let mut rr = None;
    let k = match kind {
        Reg::Linear => { let (a, b, q) = lin(x, y)?; rr = Some(q); vec![a, b] }
        Reg::LinearAB => { let (a, b, q) = lin(x, y)?; rr = Some(q); vec![b, a] }
        Reg::Log => { let (a, b, q) = lin(&ln(x)?, y)?; rr = Some(q); vec![b, a] }
        Reg::ExpE => { let (a, b, q) = lin(x, &ln(y)?)?; rr = Some(q); vec![b.exp(), a] }
        Reg::ExpAB => { let (a, b, q) = lin(x, &ln(y)?)?; rr = Some(q); vec![b.exp(), a.exp()] }
        Reg::Power => { let (a, b, q) = lin(&ln(x)?, &ln(y)?)?; rr = Some(q); vec![b.exp(), a] }
        Reg::Quad | Reg::Cubic | Reg::Quart => {
            let d = kind as i32 - 1;
            let rows: Vec<Vec<f64>> = x.iter().map(|a| (0..=d).map(|p| a.powi(d - p)).collect()).collect();
            lsq(&rows, y, &w)?.into_iter().map(|v| tidy(v, 1e-11)).collect()
        }
        Reg::MedMed => {
            let mut p: Vec<(f64, f64)> = vec![];
            for i in 0..x.len() { for _ in 0..w[i] as usize { p.push((x[i], y[i])); } }
            if p.len() < 3 { return Err(Err::Undefined); }
            p.sort_by(|a, b| a.0.total_cmp(&b.0));
            let n = p.len();
            let t = if n % 3 == 2 { n / 3 + 1 } else { n / 3 };
            let m = |s: &[(f64, f64)]| { let q = |mut v: Vec<f64>| { v.sort_by(f64::total_cmp); let h = v.len() / 2; if v.len() % 2 == 1 { v[h] } else { (v[h - 1] + v[h]) / 2.0 } }; (q(s.iter().map(|a| a.0).collect()), q(s.iter().map(|a| a.1).collect())) };
            let (a, b, c) = (m(&p[..t]), m(&p[t..n - t]), m(&p[n - t..]));
            if a.0 == c.0 { return Err(Err::Math); }
            let s = (c.1 - a.1) / (c.0 - a.0);
            vec![s, (a.1 + b.1 + c.1 - s * (a.0 + b.0 + c.0)) / 3.0]
        }
        Reg::Sin => {
            if x.len() < 4 { return Err(Err::Undefined); }
            let (lo, hi) = (x.iter().cloned().fold(f64::MAX, f64::min), x.iter().cloned().fold(f64::MIN, f64::max));
            let one = vec![1.0; x.len()];
            let mut best: Option<(f64, f64, Vec<f64>)> = None;
            let gap = (hi - lo) / (x.len() - 1) as f64;
            for s in 1..=300 {
                let b = std::f64::consts::PI / gap * s as f64 / 300.0;
                let rows: Vec<Vec<f64>> = x.iter().map(|a| vec![(b * a).sin(), (b * a).cos(), 1.0]).collect();
                if let Ok(k) = lsq(&rows, y, &one) {
                    let e: f64 = rows.iter().zip(y).map(|(q, yi)| (q[0] * k[0] + q[1] * k[1] + k[2] - yi).powi(2)).sum();
                    if best.as_ref().map_or(true, |o| e < o.0 * 0.999) { best = Some((e, b, k)); }
                }
            }
            let (_, b, k) = best.ok_or(Err::Math)?;
            levmar(&|k, x| k[0] * (k[1] * x + k[2]).sin() + k[3], vec![k[0].hypot(k[1]), b, k[1].atan2(k[0]), k[2]], x, y).ok_or(Err::Math)?.0
        }
        Reg::Logistic => {
            let top = y.iter().cloned().fold(f64::MIN, f64::max);
            let mut best: Option<(Vec<f64>, f64)> = None;
            for m in [1.01, 1.1, 1.5, 3.0] {
                let cc = top * m;
                let v: Vec<f64> = y.iter().map(|q| (cc / q - 1.0).ln()).collect();
                if v.iter().any(|q| !q.is_finite()) { continue; }
                if let Ok((s, i, _)) = lin(x, &v) { if let Some(o) = levmar(&|k, x| k[2] / (1.0 + k[0] * (-k[1] * x).exp()), vec![i.exp(), -s, cc], x, y) { if best.as_ref().map_or(true, |b| o.1 < b.1) { best = Some(o); } } }
            }
            best.ok_or(Err::Math)?.0
        }
    };
    if k.iter().any(|v| !v.is_finite()) { return Err(Err::Math); }
    let mut o: Out = k.iter().zip(["a", "b", "c", "d", "e"]).map(|(v, n)| (n, *v)).collect();
    let n: f64 = w.iter().sum();
    let tr = |v: f64| if matches!(kind, Reg::ExpE | Reg::ExpAB | Reg::Power) { v.ln() } else { v };
    let sse: f64 = (0..x.len()).map(|i| w[i] * (tr(y[i]) - tr(kind.at(&k, x[i]))).powi(2)).sum();
    if let Some(q) = rr { o.push(("r", q)); o.push(("r²", q * q)); } else if matches!(kind, Reg::Quad | Reg::Cubic | Reg::Quart) {
        let m = y.iter().zip(&w).map(|(a, b)| a * b).sum::<f64>() / n;
        let sst: f64 = (0..x.len()).map(|i| w[i] * (y[i] - m).powi(2)).sum();
        o.push(("r²", if sst == 0.0 { 1.0 } else { 1.0 - sse / sst }));
    }
    if kind != Reg::MedMed { let df = n - k.len() as f64; o.push(("MSe", if df > 0.0 { sse / df } else { f64::NAN })); }
    Ok((k, o))
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Tail { Ne, Lt, Gt }
fn ptail(t: Tail, up: f64, lo: f64) -> f64 { match t { Tail::Ne => (2.0 * up.min(lo)).min(1.0), Tail::Lt => lo, Tail::Gt => up } }
pub fn z1(t: Tail, mu: f64, s: f64, m: f64, n: f64) -> Out { let z = (m - mu) / (s / n.sqrt()); vec![("z", z), ("p", ptail(t, norm_cdf(-z), norm_cdf(z))), ("x̄", m), ("n", n)] }
pub fn z2(t: Tail, s1: f64, s2: f64, m1: f64, n1: f64, m2: f64, n2: f64) -> Out { let z = (m1 - m2) / (s1 * s1 / n1 + s2 * s2 / n2).sqrt(); vec![("z", z), ("p", ptail(t, norm_cdf(-z), norm_cdf(z))), ("x̄₁", m1), ("x̄₂", m2), ("n₁", n1), ("n₂", n2)] }
pub fn p1(t: Tail, p0: f64, x: f64, n: f64) -> Out { let p = x / n; let z = (p - p0) / (p0 * (1.0 - p0) / n).sqrt(); vec![("z", z), ("p", ptail(t, norm_cdf(-z), norm_cdf(z))), ("p̂", p), ("n", n)] }
pub fn p2(t: Tail, x1: f64, n1: f64, x2: f64, n2: f64) -> Out { let (a, b, p) = (x1 / n1, x2 / n2, (x1 + x2) / (n1 + n2)); let z = (a - b) / (p * (1.0 - p) * (1.0 / n1 + 1.0 / n2)).sqrt(); vec![("z", z), ("p", ptail(t, norm_cdf(-z), norm_cdf(z))), ("p̂₁", a), ("p̂₂", b), ("p̂", p)] }
pub fn t1(t: Tail, mu: f64, m: f64, s: f64, n: f64) -> Out { let q = (m - mu) / (s / n.sqrt()); let d = n - 1.0; vec![("t", q), ("p", ptail(t, t_cdf(-q, d), t_cdf(q, d))), ("x̄", m), ("sx", s), ("n", n)] }
fn pool(s1: f64, n1: f64, s2: f64, n2: f64, pooled: bool) -> (f64, f64, f64) {
    let (a, b) = (s1 * s1 / n1, s2 * s2 / n2);
    if pooled { let df = n1 + n2 - 2.0; let sp = (((n1 - 1.0) * s1 * s1 + (n2 - 1.0) * s2 * s2) / df).sqrt(); (sp * (1.0 / n1 + 1.0 / n2).sqrt(), df, sp) } else { ((a + b).sqrt(), (a + b).powi(2) / (a * a / (n1 - 1.0) + b * b / (n2 - 1.0)), f64::NAN) }
}
pub fn t2(t: Tail, m1: f64, s1: f64, n1: f64, m2: f64, s2: f64, n2: f64, pooled: bool) -> Out {
    let (se, df, sp) = pool(s1, n1, s2, n2, pooled);
    let q = (m1 - m2) / se;
    let mut o = vec![("t", q), ("p", ptail(t, t_cdf(-q, df), t_cdf(q, df))), ("df", df), ("x̄₁", m1), ("x̄₂", m2)];
    if pooled { o.push(("sp", sp)); }
    o
}
pub fn t_reg(t: Tail, x: &[f64], y: &[f64]) -> Res<Out> {
    let (k, o) = regress(Reg::LinearAB, x, y, None)?;
    let q = o.iter().find(|p| p.0 == "r").unwrap().1;
    let df = x.len() as f64 - 2.0;
    if df < 1.0 { return Err(Err::Math); }
    let v = q * (df / (1.0 - q * q)).sqrt();
    let sse: f64 = x.iter().zip(y).map(|(a, b)| (b - k[0] - k[1] * a).powi(2)).sum();
    let sxx = { let m = x.iter().sum::<f64>() / x.len() as f64; x.iter().map(|a| (a - m).powi(2)).sum::<f64>() };
    let s = (sse / df).sqrt();
    Ok(vec![("t", v), ("p", ptail(t, t_cdf(-v, df), t_cdf(v, df))), ("df", df), ("a", k[0]), ("b", k[1]), ("s", s), ("SEb", s / sxx.sqrt()), ("r", q), ("r²", q * q)])
}
pub fn chi_gof(o: &[f64], e: &[f64], df: f64) -> Res<Out> { if o.len() != e.len() { return Err(Err::Dim); } let x: f64 = o.iter().zip(e).map(|(a, b)| (a - b).powi(2) / b).sum(); Ok(vec![("χ²", x), ("p", chi_sf(x, df)), ("df", df)]) }
pub fn chi_2way(m: &Mat) -> Res<(Out, Mat)> {
    if m.rows < 2 || m.cols < 2 { return Err(Err::Dim); }
    let t: f64 = m.d.iter().map(|v| v.re).sum();
    let mut e = Mat::new(m.rows, m.cols);
    let mut x = 0.0;
    for i in 0..m.rows { for j in 0..m.cols {
        let a: f64 = (0..m.cols).map(|k| m.at(i, k).re).sum::<f64>() * (0..m.rows).map(|k| m.at(k, j).re).sum::<f64>() / t;
        e.set(i, j, r(a));
        x += (m.at(i, j).re - a).powi(2) / a;
    } }
    let df = ((m.rows - 1) * (m.cols - 1)) as f64;
    Ok((vec![("χ²", x), ("p", chi_sf(x, df)), ("df", df)], e))
}
pub fn f2(t: Tail, s1: f64, n1: f64, s2: f64, n2: f64) -> Out { let f = (s1 / s2).powi(2); let (a, b) = (n1 - 1.0, n2 - 1.0); vec![("F", f), ("p", ptail(t, f_sf(f, a, b), f_cdf(f, a, b))), ("sx₁", s1), ("sx₂", s2)] }
fn frow(ss: f64, df: f64, e: (f64, f64)) -> [f64; 5] { let f = ss / df / (e.0 / e.1); [df, ss, ss / df, f, f_sf(f, df, e.1)] }
/// One-way ANOVA rows: [df, SS, MS, F, p].
pub fn anova1(fac: &[f64], y: &[f64]) -> Res<Vec<(&'static str, [f64; 5])>> {
    if fac.len() != y.len() { return Err(Err::Dim); }
    let mut lv = fac.to_vec(); lv.sort_by(f64::total_cmp); lv.dedup();
    let g = y.iter().sum::<f64>() / y.len() as f64;
    let (mut sa, mut se) = (0.0, 0.0);
    for l in &lv { let v: Vec<f64> = fac.iter().zip(y).filter(|p| p.0 == l).map(|p| *p.1).collect(); let m = v.iter().sum::<f64>() / v.len() as f64; sa += v.len() as f64 * (m - g).powi(2); se += v.iter().map(|a| (a - m).powi(2)).sum::<f64>(); }
    let (da, de) = (lv.len() as f64 - 1.0, (y.len() - lv.len()) as f64);
    if da < 1.0 || de < 1.0 { return Err(Err::Math); }
    Ok(vec![("A", frow(sa, da, (se, de))), ("ERR", [de, se, se / de, f64::NAN, f64::NAN])])
}
pub fn anova2(fa: &[f64], fb: &[f64], y: &[f64]) -> Res<Vec<(&'static str, [f64; 5])>> {
    if fa.len() != y.len() || fb.len() != y.len() { return Err(Err::Dim); }
    let u = |v: &[f64]| { let mut l = v.to_vec(); l.sort_by(f64::total_cmp); l.dedup(); l };
    let (la, lb) = (u(fa), u(fb));
    let n = y.len() as f64;
    let g = y.iter().sum::<f64>() / n;
    let mean = |p: &dyn Fn(usize) -> bool| { let v: Vec<f64> = (0..y.len()).filter(|i| p(*i)).map(|i| y[i]).collect(); (v.iter().sum::<f64>() / v.len() as f64, v.len() as f64) };
    let ss = |l: &[f64], f: &[f64]| l.iter().map(|k| { let (m, c) = mean(&|i| f[i] == *k); c * (m - g).powi(2) }).sum::<f64>();
    let (sa, sb) = (ss(&la, fa), ss(&lb, fb));
    let (mut sc, mut se) = (0.0, 0.0);
    for a in &la { for b in &lb { let (m, c) = mean(&|i| fa[i] == *a && fb[i] == *b); if c < 1.0 { return Err(Err::Dim); } sc += c * (m - g).powi(2); se += (0..y.len()).filter(|i| fa[*i] == *a && fb[*i] == *b).map(|i| (y[i] - m).powi(2)).sum::<f64>(); } }
    let (da, db) = (la.len() as f64 - 1.0, lb.len() as f64 - 1.0);
    let de = n - (la.len() * lb.len()) as f64;
    let sab = sc - sa - sb;
    if de < 1.0 { // one observation per cell: interaction serves as error
        let d = da * db;
        return Ok(vec![("A", frow(sa, da, (sab, d))), ("B", frow(sb, db, (sab, d))), ("ERR", [d, sab, sab / d, f64::NAN, f64::NAN])]);
    }
    Ok(vec![("A", frow(sa, da, (se, de))), ("B", frow(sb, db, (se, de))), ("AB", frow(sab, da * db, (se, de))), ("ERR", [de, se, se / de, f64::NAN, f64::NAN])])
}
pub fn zcrit(c: f64) -> Res<f64> { inv_cdf(0.5 + c / 2.0, f64::NEG_INFINITY, norm_cdf) }
pub fn tcrit(c: f64, df: f64) -> Res<f64> { inv_cdf(0.5 + c / 2.0, f64::NEG_INFINITY, |t| t_cdf(t, df)) }
fn iv(m: f64, h: f64) -> Out { vec![("Lower", m - h), ("Upper", m + h), ("est", m)] }
pub fn ci_z1(c: f64, s: f64, m: f64, n: f64) -> Res<Out> { Ok(iv(m, zcrit(c)? * s / n.sqrt())) }
pub fn ci_z2(c: f64, s1: f64, s2: f64, m1: f64, n1: f64, m2: f64, n2: f64) -> Res<Out> { Ok(iv(m1 - m2, zcrit(c)? * (s1 * s1 / n1 + s2 * s2 / n2).sqrt())) }
pub fn ci_p1(c: f64, x: f64, n: f64) -> Res<Out> { let p = x / n; Ok(iv(p, zcrit(c)? * (p * (1.0 - p) / n).sqrt())) }
pub fn ci_p2(c: f64, x1: f64, n1: f64, x2: f64, n2: f64) -> Res<Out> { let (a, b) = (x1 / n1, x2 / n2); Ok(iv(a - b, zcrit(c)? * (a * (1.0 - a) / n1 + b * (1.0 - b) / n2).sqrt())) }
pub fn ci_t1(c: f64, m: f64, s: f64, n: f64) -> Res<Out> { Ok(iv(m, tcrit(c, n - 1.0)? * s / n.sqrt())) }
pub fn ci_t2(c: f64, m1: f64, s1: f64, n1: f64, m2: f64, s2: f64, n2: f64, pooled: bool) -> Res<Out> { let (se, df, _) = pool(s1, n1, s2, n2, pooled); let mut o = iv(m1 - m2, tcrit(c, df)? * se); o.push(("df", df)); Ok(o) }
