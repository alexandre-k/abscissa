//! Special functions, probability distributions and general numerical methods.
use crate::num::{Err, Res};
use std::f64::consts::PI;

pub fn lgamma(x: f64) -> f64 {
    if x < 0.5 { return (PI / (PI * x).sin().abs()).ln() - lgamma(1.0 - x); }
    const G: [f64; 9] = [0.999_999_999_999_809_9, 676.520_368_121_885_1, -1259.139_216_722_402_8, 771.323_428_777_653_1,
        -176.615_029_162_140_6, 12.507_343_278_686_905, -0.138_571_095_265_720_12, 9.984_369_578_019_572e-6, 1.505_632_735_149_311_6e-7];
    let x = x - 1.0;
    let mut a = G[0];
    let t = x + 7.5;
    for (i, g) in G.iter().enumerate().skip(1) { a += g / (x + i as f64); }
    0.5 * (2.0 * PI).ln() + (x + 0.5) * t.ln() - t + a.ln()
}
/// Regularised lower incomplete gamma.
pub fn gamma_p(a: f64, x: f64) -> f64 {
    if x <= 0.0 { return 0.0; }
    let pre = (-x + a * x.ln() - lgamma(a)).exp();
    if x < a + 1.0 {
        let (mut ap, mut d, mut s) = (a, 1.0 / a, 1.0 / a);
        for _ in 0..1000 { ap += 1.0; d *= x / ap; s += d; if d.abs() < s.abs() * 1e-17 { break; } }
        s * pre
    } else { 1.0 - gamma_q_cf(a, x) * pre }
}
pub fn gamma_q(a: f64, x: f64) -> f64 {
    if x <= 0.0 { return 1.0; }
    if x < a + 1.0 { 1.0 - gamma_p(a, x) } else { gamma_q_cf(a, x) * (-x + a * x.ln() - lgamma(a)).exp() }
}
fn gamma_q_cf(a: f64, x: f64) -> f64 {
    let mut b = x + 1.0 - a;
    let mut cc = 1e300;
    let mut d = 1.0 / b;
    let mut h = d;
    for i in 1..1000 {
        let an = -(i as f64) * (i as f64 - a);
        b += 2.0;
        d = an * d + b; if d.abs() < 1e-300 { d = 1e-300; }
        cc = b + an / cc; if cc.abs() < 1e-300 { cc = 1e-300; }
        d = 1.0 / d;
        let del = d * cc;
        h *= del;
        if (del - 1.0).abs() < 1e-16 { break; }
    }
    h
}
/// Regularised incomplete beta.
pub fn beta_i(a: f64, b: f64, x: f64) -> f64 {
    if x <= 0.0 { return 0.0; }
    if x >= 1.0 { return 1.0; }
    let bt = (lgamma(a + b) - lgamma(a) - lgamma(b) + a * x.ln() + b * (1.0 - x).ln()).exp();
    if x < (a + 1.0) / (a + b + 2.0) { bt * beta_cf(a, b, x) / a } else { 1.0 - bt * beta_cf(b, a, 1.0 - x) / b }
}
fn beta_cf(a: f64, b: f64, x: f64) -> f64 {
    let fix = |v: f64| if v.abs() < 1e-300 { 1e-300 } else { v };
    let (qab, qap, qam) = (a + b, a + 1.0, a - 1.0);
    let mut cc = 1.0;
    let mut d = 1.0 / fix(1.0 - qab * x / qap);
    let mut h = d;
    for m in 1..2000 {
        let m = m as f64;
        let aa = m * (b - m) * x / ((qam + 2.0 * m) * (a + 2.0 * m));
        d = 1.0 / fix(1.0 + aa * d); cc = fix(1.0 + aa / cc); h *= d * cc;
        let aa = -(a + m) * (qab + m) * x / ((a + 2.0 * m) * (qap + 2.0 * m));
        d = 1.0 / fix(1.0 + aa * d); cc = fix(1.0 + aa / cc);
        let del = d * cc;
        h *= del;
        if (del - 1.0).abs() < 1e-16 { break; }
    }
    h
}
pub fn norm_pdf(z: f64) -> f64 { (-z * z / 2.0).exp() / (2.0 * PI).sqrt() }
pub fn norm_cdf(z: f64) -> f64 {
    if z == 0.0 { 0.5 } else if z < 0.0 { 0.5 * gamma_q(0.5, z * z / 2.0) } else { 0.5 + 0.5 * gamma_p(0.5, z * z / 2.0) }
}
/// P(a<=Z<=b), accurate in the tails.
pub fn norm_between(a: f64, b: f64) -> f64 { if a > 0.0 { norm_cdf(-a) - norm_cdf(-b) } else { norm_cdf(b) - norm_cdf(a) } }
pub fn t_pdf(t: f64, v: f64) -> f64 { (lgamma((v + 1.0) / 2.0) - lgamma(v / 2.0) - (v + 1.0) / 2.0 * (1.0 + t * t / v).ln()).exp() / (v * PI).sqrt() }
pub fn t_cdf(t: f64, v: f64) -> f64 { let p = 0.5 * beta_i(v / 2.0, 0.5, v / (v + t * t)); if t < 0.0 { p } else { 1.0 - p } }
pub fn t_between(a: f64, b: f64, v: f64) -> f64 { if a > 0.0 { t_cdf(-a, v) - t_cdf(-b, v) } else { t_cdf(b, v) - t_cdf(a, v) } }
pub fn chi_pdf(x: f64, k: f64) -> f64 { if x < 0.0 { 0.0 } else { ((k / 2.0 - 1.0) * x.ln() - x / 2.0 - k / 2.0 * 2f64.ln() - lgamma(k / 2.0)).exp() } }
pub fn chi_cdf(x: f64, k: f64) -> f64 { gamma_p(k / 2.0, x / 2.0) }
pub fn chi_sf(x: f64, k: f64) -> f64 { gamma_q(k / 2.0, x / 2.0) }
pub fn f_pdf(x: f64, a: f64, b: f64) -> f64 {
    if x < 0.0 { return 0.0; }
    (lgamma((a + b) / 2.0) - lgamma(a / 2.0) - lgamma(b / 2.0) + a / 2.0 * (a / b).ln() + (a / 2.0 - 1.0) * x.ln() - (a + b) / 2.0 * (1.0 + a * x / b).ln()).exp()
}
pub fn f_cdf(x: f64, a: f64, b: f64) -> f64 { if x <= 0.0 { 0.0 } else { beta_i(a / 2.0, b / 2.0, a * x / (a * x + b)) } }
pub fn f_sf(x: f64, a: f64, b: f64) -> f64 { if x <= 0.0 { 1.0 } else { beta_i(b / 2.0, a / 2.0, b / (a * x + b)) } }
fn lchoose(n: f64, k: f64) -> f64 { lgamma(n + 1.0) - lgamma(k + 1.0) - lgamma(n - k + 1.0) }
pub fn binom_pdf(k: f64, n: f64, p: f64) -> f64 {
    if k < 0.0 || k > n || k.fract() != 0.0 { return 0.0; }
    if p == 0.0 { return (k == 0.0) as u8 as f64; }
    if p == 1.0 { return (k == n) as u8 as f64; }
    if n <= 60.0 { return crate::eval::ncr(n, k) * p.powf(k) * (1.0 - p).powf(n - k); }
    (lchoose(n, k) + k * p.ln() + (n - k) * (1.0 - p).ln()).exp()
}
pub fn poisson_pdf(k: f64, l: f64) -> f64 { if k < 0.0 || k.fract() != 0.0 { 0.0 } else { (k * l.ln() - l - lgamma(k + 1.0)).exp() } }
pub fn geo_pdf(k: f64, p: f64) -> f64 { if k < 1.0 || k.fract() != 0.0 { 0.0 } else { p * (1.0 - p).powf(k - 1.0) } }
pub fn hyper_pdf(k: f64, n: f64, m: f64, nn: f64) -> f64 {
    if k < 0.0 || k > n || k > m || n - k > nn - m || k.fract() != 0.0 { return 0.0; }
    (lchoose(m, k) + lchoose(nn - m, n - k) - lchoose(nn, n)).exp()
}
pub fn sum_pdf(a: f64, b: f64, f: impl Fn(f64) -> f64) -> f64 {
    let (mut k, mut s) = (a.max(0.0).ceil(), 0.0);
    let mut n = 0;
    while k <= b && n < 2_000_000 { s += f(k); k += 1.0; n += 1; }
    s.min(1.0)
}
/// Smallest integer k whose cumulative probability reaches `area`.
pub fn inv_discrete(area: f64, start: f64, f: impl Fn(f64) -> f64) -> Res<f64> {
    if !(0.0..=1.0).contains(&area) { return Err(Err::Math); }
    let (mut k, mut s) = (start, f(start));
    while s < area - 1e-12 { k += 1.0; s += f(k); if k > 2e6 { return Err(Err::Math); } }
    Ok(k)
}
/// Inverse of an increasing cdf by bracketing and bisection.
pub fn inv_cdf(p: f64, lo: f64, f: impl Fn(f64) -> f64) -> Res<f64> {
    if p <= 0.0 || p >= 1.0 { return Err(Err::Math); }
    let (mut a, mut b) = (lo, 1.0);
    if lo == f64::NEG_INFINITY { a = -1.0; while f(a) > p { a *= 2.0; if a < -1e90 { return Err(Err::Math); } } }
    while f(b) < p { b *= 2.0; if b > 1e90 { return Err(Err::Math); } }
    for _ in 0..200 { let m = 0.5 * (a + b); if f(m) < p { a = m } else { b = m } if (b - a).abs() <= 1e-15 * b.abs() { break; } }
    Ok(0.5 * (a + b))
}

const GX: [f64; 8] = [0.991455371120812639, 0.949107912342758525, 0.864864423359769073, 0.741531185599394440, 0.586087235467691130, 0.405845151377397167, 0.207784955007898468, 0.0];
const GK: [f64; 8] = [0.022935322010529225, 0.063092092629978553, 0.104790010322250184, 0.140653259715525919, 0.169004726639267903, 0.190350578064785410, 0.204432940075298892, 0.209482141084727828];
const GG: [f64; 4] = [0.129484966168869693, 0.279705391489276668, 0.381830050505118945, 0.417959183673469388];
fn gk(f: &mut dyn FnMut(f64) -> Res<f64>, a: f64, b: f64) -> Res<(f64, f64)> {
    let (m, h) = (0.5 * (a + b), 0.5 * (b - a));
    let (mut k, mut g) = (0.0, 0.0);
    for i in 0..8 {
        let v = if i == 7 { f(m)? } else { f(m - h * GX[i])? + f(m + h * GX[i])? };
        k += v * GK[i];
        if i % 2 == 1 { g += v * GG[i / 2]; }
    }
    Ok((k * h, ((k - g) * h).abs()))
}
pub fn integrate(f: &mut dyn FnMut(f64) -> Res<f64>, a: f64, b: f64, tol: f64) -> Res<f64> {
    fn go(f: &mut dyn FnMut(f64) -> Res<f64>, a: f64, b: f64, tol: f64, depth: u32) -> Res<f64> {
        let (v, e) = gk(f, a, b)?;
        if !v.is_finite() { return Err(Err::Math); }
        if e <= tol * v.abs().max(1.0) || depth == 0 { return Ok(v); }
        let m = 0.5 * (a + b);
        Ok(go(f, a, m, tol, depth - 1)? + go(f, m, b, tol, depth - 1)?)
    }
    let mut s = 0.0;
    let n = 4;
    for i in 0..n { let h = (b - a) / n as f64; s += go(f, a + h * i as f64, a + h * (i + 1) as f64, tol.max(1e-14), 12)?; }
    Ok(s)
}
pub fn derivative(f: &mut dyn FnMut(f64) -> Res<f64>, x: f64) -> Res<f64> {
    let mut best = (f64::MAX, 0.0);
    let mut t = [[0.0f64; 8]; 8];
    let mut h = 0.1 * x.abs().max(1.0).min(100.0);
    let mut had = None;
    for i in 0..8 {
        let v = match (f(x + h), f(x - h)) { (Ok(a), Ok(b)) if a.is_finite() && b.is_finite() => (a - b) / (2.0 * h), (Err(e), _) | (_, Err(e)) => { had = Some(e); f64::NAN } _ => f64::NAN };
        t[i][0] = v;
        let mut k = 4.0;
        for j in 1..=i {
            t[i][j] = t[i][j - 1] + (t[i][j - 1] - t[i - 1][j - 1]) / (k - 1.0);
            k *= 4.0;
            let e = (t[i][j] - t[i][j - 1]).abs().max((t[i][j] - t[i - 1][j - 1]).abs());
            if e < best.0 { best = (e, t[i][j]); }
        }
        h /= 2.0;
    }
    if best.0 == f64::MAX { return Err(had.unwrap_or(Err::Math)); }
    // A corner or jump never converges.
    if best.0 > 1e-3 * best.1.abs().max(1.0) { return Err(Err::Math); }
    Ok(tidy(best.1, 1e-11))
}
pub fn derivative2(f: &mut dyn FnMut(f64) -> Res<f64>, x: f64) -> Res<f64> {
    let mut t = [[0.0f64; 6]; 6];
    let mut best = (f64::MAX, 0.0);
    let mut h = 0.2 * x.abs().max(1.0).min(50.0);
    let f0 = f(x)?;
    for i in 0..6 {
        t[i][0] = match (f(x + h), f(x - h)) { (Ok(a), Ok(b)) => (a - 2.0 * f0 + b) / (h * h), _ => f64::NAN };
        let mut k = 4.0;
        for j in 1..=i {
            t[i][j] = t[i][j - 1] + (t[i][j - 1] - t[i - 1][j - 1]) / (k - 1.0);
            k *= 4.0;
            let e = (t[i][j] - t[i][j - 1]).abs().max((t[i][j] - t[i - 1][j - 1]).abs());
            if e < best.0 { best = (e, t[i][j]); }
        }
        h /= 2.0;
    }
    if best.0 == f64::MAX { return Err(Err::Math); }
    Ok(tidy(best.1, 1e-9))
}
/// Rounds away numerical-method noise when the value is within `tol` of a short decimal.
pub fn tidy(x: f64, tol: f64) -> f64 {
    let k = (x * 1e6).round() / 1e6;
    if (x - k).abs() < tol * x.abs().max(1.0) { k } else { x }
}
pub fn bisect(f: &mut dyn FnMut(f64) -> Res<f64>, mut a: f64, mut b: f64) -> Res<f64> {
    let fa = f(a)?;
    if fa == 0.0 { return Ok(a); }
    if f(b)? == 0.0 { return Ok(b); }
    for _ in 0..200 {
        let m = 0.5 * (a + b);
        if m == a || m == b { break; }
        let v = f(m)?;
        if v == 0.0 { return Ok(m); }
        if (v > 0.0) == (fa > 0.0) { a = m } else { b = m }
    }
    Ok(0.5 * (a + b))
}
/// Every root found on [lo, hi]: sign changes, plus tangent roots at local minima of |f|.
pub fn roots(f: &mut dyn FnMut(f64) -> Res<f64>, lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let mut out: Vec<f64> = vec![];
    let xs: Vec<f64> = (0..=n).map(|i| lo + (hi - lo) * i as f64 / n as f64).collect();
    let ys: Vec<f64> = xs.iter().map(|x| f(*x).ok().filter(|v| v.is_finite()).unwrap_or(f64::NAN)).collect();
    let scale = |i: usize| ys[i.saturating_sub(3)..(i + 4).min(ys.len())].iter().filter(|v| v.is_finite()).fold(1e-9, |a: f64, b| a.max(b.abs()));
    let mut push = |x: f64| { let x = tidy(x, 1e-12); if out.iter().all(|o| (o - x).abs() > 1e-6 * (hi - lo).abs()) { out.push(x) } };
    for i in 0..n {
        let (a, b) = (ys[i], ys[i + 1]);
        if a == 0.0 { push(xs[i]); continue; }
        if i == n - 1 && b == 0.0 { push(xs[n]); }
        if a * b < 0.0 {
            if let Ok(x) = bisect(f, xs[i], xs[i + 1]) {
                let ok = f(x).map(|v| v.abs() <= a.abs().max(b.abs())).unwrap_or(false);
                if ok { push(x); }
            }
        } else if i > 0 && a.abs() < ys[i - 1].abs() && a.abs() <= b.abs() && a * ys[i - 1] > 0.0 {
            let s = if a > 0.0 { 1.0 } else { -1.0 };
            let x = golden(&mut |x| Ok(-s * f(x)?), xs[i - 1], xs[i + 1]);
            if let Ok(x) = x { if f(x).map(|v| v.abs() < 1e-11 * scale(i)).unwrap_or(false) { push(tidy(x, 1e-6)); } }
        }
    }
    out.sort_by(f64::total_cmp);
    out
}
/// Location of the maximum on [a, b].
pub fn golden(f: &mut dyn FnMut(f64) -> Res<f64>, mut a: f64, mut b: f64) -> Res<f64> {
    let g = 0.618_033_988_749_894_9;
    let (mut x1, mut x2) = (b - g * (b - a), a + g * (b - a));
    let (mut f1, mut f2) = (f(x1)?, f(x2)?);
    for _ in 0..90 {
        if f1 > f2 { b = x2; x2 = x1; f2 = f1; x1 = b - g * (b - a); f1 = f(x1)?; } else { a = x1; x1 = x2; f1 = f2; x2 = a + g * (b - a); f2 = f(x2)?; }
    }
    Ok(tidy(0.5 * (a + b), 1e-7))
}
/// Locations of local maxima on [lo, hi].
pub fn maxima(f: &mut dyn FnMut(f64) -> Res<f64>, lo: f64, hi: f64, n: usize) -> Vec<f64> {
    let xs: Vec<f64> = (0..=n).map(|i| lo + (hi - lo) * i as f64 / n as f64).collect();
    let ys: Vec<f64> = xs.iter().map(|x| f(*x).ok().filter(|v| v.is_finite()).unwrap_or(f64::NAN)).collect();
    let mut out: Vec<f64> = vec![];
    for i in 1..n {
        if ys[i] >= ys[i - 1] && ys[i] >= ys[i + 1] && (ys[i] > ys[i - 1] || ys[i] > ys[i + 1]) {
            if let Ok(x) = golden(f, xs[i - 1], xs[i + 1]) {
                let jump = f(x).map(|v| v > ys[i] + 50.0 * (ys[i] - ys[i - 1].min(ys[i + 1])) + 1e-6).unwrap_or(true);
                if !jump && out.last().map_or(true, |l| (l - x).abs() > 1e-6 * (hi - lo)) { out.push(x); }
            }
        }
    }
    out
}
/// Newton's method with a bracketing search as fallback.
pub fn solve(f: &mut dyn FnMut(f64) -> Res<f64>, guess: f64, lo: f64, hi: f64) -> Res<f64> {
    let mut x = guess;
    for _ in 0..60 {
        let y = match f(x) { Ok(y) if y.is_finite() => y, _ => break };
        if y == 0.0 { return Ok(x); }
        let h = 1e-6 * x.abs().max(1e-2);
        let d = match (f(x + h), f(x - h)) { (Ok(a), Ok(b)) => (a - b) / (2.0 * h), _ => break };
        if d == 0.0 || !d.is_finite() { break; }
        let nx = x - y / d;
        if !nx.is_finite() || nx < lo || nx > hi { break; }
        if (nx - x).abs() <= 1e-14 * nx.abs().max(1e-14) {
            if f(nx).map(|v| v.abs() < 1e-7 * (d.abs() * nx.abs()).max(1.0)).unwrap_or(false) { return Ok(tidy(nx, 1e-13)); }
            break;
        }
        x = nx;
    }
    let mut span = guess.abs().max(1.0);
    for _ in 0..12 {
        let (a, b) = ((guess - span).max(lo), (guess + span).min(hi));
        let rs = roots(f, a, b, 400);
        if let Some(x) = rs.iter().min_by(|p, q| (*p - guess).abs().total_cmp(&(*q - guess).abs())) { return Ok(*x); }
        span *= 4.0;
    }
    Err(Err::NoSolution)
}
