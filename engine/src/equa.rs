//! Polynomial and simultaneous equations.
use crate::num::*;
use crate::special::tidy;

/// All roots of a polynomial (highest power first), polished and sorted, reals first.
pub fn poly_roots(k: &[C]) -> Res<Vec<C>> {
    if k.is_empty() || k[0].is_zero() { return Err(Err::Math); }
    let n = k.len() - 1;
    let a: Vec<C> = k.iter().map(|x| *x / k[0]).collect();
    let real = k.iter().all(|x| x.im == 0.0);
    let f = |z: C, d: &[C]| d.iter().fold(r(0.0), |s, x| C { re: s.re * z.re - s.im * z.im + x.re, im: s.re * z.im + s.im * z.re + x.im });
    let mut z: Vec<C> = if n == 2 {
        let (b, cc) = (a[1], a[2]);
        let d = (b * b - r(4.0) * cc).sqrt();
        let q = if (b.conj() * d).re >= 0.0 { (b + d) * r(-0.5) } else { (b - d) * r(-0.5) };
        if q.is_zero() { vec![q, q] } else { vec![q, cc / q] }
    } else {
        let rad = 1.0 + a[1..].iter().map(|x| x.abs()).fold(0.0, f64::max);
        let rad = rad.min(2.0 * (1..=n).map(|i| a[i].abs().powf(1.0 / i as f64)).fold(1e-9, f64::max));
        let mut z: Vec<C> = (0..n).map(|i| C::polar(rad * 0.7, 0.4 + 2.0 * std::f64::consts::PI * i as f64 / n as f64)).collect();
        for _ in 0..800 {
            let mut m: f64 = 0.0;
            for i in 0..n {
                let mut d = r(1.0);
                for j in 0..n { if i != j { let q = C { re: z[i].re - z[j].re, im: z[i].im - z[j].im }; d = if q.is_zero() { d * r(1e-12) } else { d * q }; } }
                let s = f(z[i], &a) / d;
                if !s.re.is_finite() || !s.im.is_finite() { continue; }
                z[i] = C { re: z[i].re - s.re, im: z[i].im - s.im };
                m = m.max(s.abs() / z[i].abs().max(1e-9));
            }
            if m < 1e-15 { break; }
        }
        z
    };
    // Repeated roots converge slowly as a cluster: replace each cluster by its mean when that fits better.
    let mut done = vec![false; n];
    for i in 0..n {
        if done[i] { continue; }
        let g: Vec<usize> = (0..n).filter(|j| !done[*j] && (z[i] - z[*j]).abs() < 3e-3 * z[i].abs().max(1e-3)).collect();
        if g.len() > 1 {
            let mut s = g.iter().fold(r(0.0), |s, j| s + z[*j]) / r(g.len() as f64);
            // An m-fold root is a simple root of the (m-1)th derivative.
            let der = |d: &[C]| -> Vec<C> { let k = d.len() - 1; d[..k].iter().enumerate().map(|(i, x)| *x * r((k - i) as f64)).collect() };
            let mut d = a.clone();
            for _ in 1..g.len() { d = der(&d); }
            let d1 = der(&d);
            for _ in 0..20 { let q = f(s, &d1); if q.is_zero() { break; } let h = f(s, &d) / q; if h.abs() > 0.1 * s.abs().max(1e-3) { break; } s = C { re: s.re - h.re, im: s.im - h.im }; }
            let worst = g.iter().map(|j| f(z[*j], &a).abs()).fold(0.0, f64::max);
            let size: f64 = a.iter().enumerate().map(|(i, x)| x.abs() * s.abs().powi((n - i) as i32)).sum();
            if f(s, &a).abs() <= worst.max(1e-14 * size) * 10.0 { for j in g { z[j] = s; done[j] = true; } }
        }
    }
    for q in z.iter_mut() {
        if real && q.im.abs() < 1e-8 * q.abs().max(1e-8) { let c = r(q.re); if f(c, &a).abs() <= f(*q, &a).abs() * 100.0 + 1e-12 { *q = c; } }
        *q = c(tidy(q.re, 1e-9), tidy(q.im, 1e-9));
        let k = c(tidy(q.re, 1e-6), tidy(q.im, 1e-6));
        if f(k, &a).is_zero() { *q = k; }
        if q.re.abs() < 1e-14 * q.im.abs() { q.re = 0.0; }
    }
    z.sort_by(|p, q| (p.im != 0.0).cmp(&(q.im != 0.0)).then(q.re.total_cmp(&p.re)).then(q.im.total_cmp(&p.im)));
    Ok(z)
}
pub enum Sim { One(Vec<C>), Infinite, None }
/// Solves an n×(n+1) augmented system.
pub fn simultaneous(m: &Mat) -> Sim {
    let n = m.rows;
    let mut co = Mat::new(n, n);
    for i in 0..n { for j in 0..n { co.set(i, j, m.at(i, j)); } }
    let (a, b) = (co.echelon(false).2, m.echelon(false).2);
    if a < b { return Sim::None; }
    if a < n { return Sim::Infinite; }
    let e = m.echelon(true).0;
    Sim::One((0..n).map(|i| { let v = e.at(i, n); c(tidy(v.re, 1e-13), tidy(v.im, 1e-13)) }).collect())
}
