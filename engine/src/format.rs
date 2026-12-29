//! Number formatting and recognition of exact results (fractions, roots, multiples of π).
use crate::cell::{Item, Row, Tm};
use crate::ctx::{Cplx, Disp, Settings};
use crate::num::{Value, C};

fn exp10(x: f64) -> i32 { let s = format!("{:e}", x.abs()); s.split('e').nth(1).unwrap().parse().unwrap() }
fn trim(s: String) -> String { if s.contains('.') { s.trim_end_matches('0').trim_end_matches('.').to_string() } else { s } }
fn sci(x: f64, digits: usize, keep: bool) -> String {
    let s = format!("{:.*e}", digits - 1, x);
    let (m, e) = s.split_once('e').unwrap();
    format!("{}ᴇ{}", if keep { m.to_string() } else { trim(m.to_string()) }, e)
}
/// Shortest round-trip text usable as calculator input.
pub fn plain(x: f64) -> String {
    let s = format!("{:?}", x);
    let s = s.strip_suffix(".0").map(|t| t.to_string()).unwrap_or(s);
    s.replace('-', "⁻").replacen('e', "ᴇ", 1)
}
pub fn num_n(x: f64, d: Disp, sig: usize) -> String {
    if x.is_nan() { return "ERROR".into(); }
    if x.is_infinite() { return if x > 0.0 { "∞".into() } else { "-∞".into() }; }
    if x == 0.0 { return match d { Disp::Fix(n) => format!("{:.*}", n as usize, 0.0), Disp::Sci(n) => sci(0.0, if n == 0 { 10 } else { n as usize }, true), _ => "0".into() }; }
    let e = exp10(x);
    match d {
        Disp::Fix(n) if e < sig as i32 => { let s = format!("{:.*}", n as usize, x); if s.trim_start_matches('-').parse::<f64>() == Ok(0.0) { s.trim_start_matches('-').to_string() } else { s } }
        Disp::Sci(n) => sci(x, if n == 0 { 10 } else { n as usize }, true),
        Disp::Eng => {
            let k = e.div_euclid(3) * 3;
            let names = [(-15, "f"), (-12, "p"), (-9, "n"), (-6, "μ"), (-3, "m"), (0, ""), (3, "k"), (6, "M"), (9, "G"), (12, "T"), (15, "P")];
            match names.iter().find(|n| n.0 == k) { Some((_, s)) => format!("{}{}", trim(format!("{:.*}", (sig as i32 - 1 - (e - k)).max(0) as usize, x / 10f64.powi(k))), s), None => sci(x, sig, false) }
        }
        _ => {
            let lo = if d == Disp::Norm1 { -2 } else { -9 };
            let r = format!("{:.*e}", sig - 1, x);
            let e = r.split('e').nth(1).unwrap().parse::<i32>().unwrap_or(e);
            if e >= sig as i32 || e < lo { return sci(x, sig, false); }
            let dec = (sig as i32 - 1 - e).max(0) as usize;
            let s = trim(format!("{:.*}", dec, x));
            // Norm 1 and 2 show at most ten characters of mantissa.
            if e < 0 { trim(format!("{:.*}", (sig as i32 - 1 - e.max(-1)).max(0) as usize + (-e - 1).max(0) as usize, x)) } else { s }
        }
    }
}
pub fn num(x: f64, s: &Settings) -> String { num_n(x, s.disp, 10) }
pub fn short(x: f64, s: &Settings, w: usize) -> String {
    let mut n = w.min(10);
    loop { let t = num_n(x, match s.disp { Disp::Fix(_) | Disp::Sci(_) => s.disp, _ => Disp::Norm2 }, n); if t.chars().count() <= w || n <= 1 { return t; } n -= 1; }
}
pub fn complex(z: C, s: &Settings, unit: f64) -> String {
    if z.im == 0.0 { return num(z.re, s); }
    if s.cplx == Cplx::Polar { return format!("{}∠{}", num(z.abs(), s), num(z.arg() / unit, s)); }
    let i = num(z.im.abs(), s);
    let i = if i == "1" { "i".into() } else { i + "i" };
    if z.re == 0.0 { return format!("{}{}", if z.im < 0.0 { "-" } else { "" }, i); }
    format!("{}{}{}", num(z.re, s), if z.im < 0.0 { "-" } else { "+" }, i)
}
pub fn value(v: &Value, s: &Settings, unit: f64) -> String {
    match v {
        Value::N(z) => complex(*z, s, unit),
        Value::L(l) => format!("{{{}}}", l.iter().map(|z| complex(*z, s, unit)).collect::<Vec<_>>().join(",")),
        Value::M(m) => format!("[{}×{}]", m.rows, m.cols),
        Value::S(t) => t.clone(),
    }
}
/// Best rational p/q with q <= maxq matching x to nearly full precision.
pub fn rational(x: f64, maxq: i64) -> Option<(i64, i64)> {
    if !x.is_finite() || x.abs() > 1e10 { return None; }
    if x == 0.0 { return Some((0, 1)); }
    let (mut h0, mut h1, mut k0, mut k1) = (0i64, 1i64, 1i64, 0i64);
    let mut y = x.abs();
    for _ in 0..30 {
        let a = y.floor();
        if a > 1e10 { break; }
        let a = a as i64;
        let (h, k) = (a.checked_mul(h1)?.checked_add(h0)?, a.checked_mul(k1)?.checked_add(k0)?);
        if k > maxq { return None; }
        if (h as f64 / k as f64 - x.abs()).abs() <= 2e-14 * x.abs() { return Some((if x < 0.0 { -h } else { h }, k)); }
        (h0, h1, k0, k1) = (h1, h, k1, k);
        let f = y - y.floor();
        if f < 1e-12 { return None; }
        y = 1.0 / f;
    }
    None
}
fn root_form(x: f64) -> Option<(i64, i64, i64)> { // x = a√b / c
    let (p, q) = rational(x * x, 10_000)?;
    if p > 100_000_000 { return None; }
    let mut n = p.checked_mul(q)?;
    let (mut a, c) = (1i64, q);
    let mut d = 2;
    while d * d <= n && d < 5000 { while n % (d * d) == 0 { n /= d * d; a *= d; } d += 1; }
    if n == 1 || n > 999 { return None; }
    let g = gcd(a, c);
    let v = a as f64 * (n as f64).sqrt() / c as f64;
    if (v - x.abs()).abs() > 1e-14 * x.abs() || a / g > 999 || c / g > 999 { return None; }
    Some((if x < 0.0 { -a / g } else { a / g }, n, c / g))
}
pub fn gcd(a: i64, b: i64) -> i64 { if b == 0 { a.abs().max(1) } else { gcd(b, a % b) } }
fn t(s: &str) -> Item { Item::T(s.to_string()) }
fn frac_row(neg: bool, top: Vec<Item>, den: i64) -> Row {
    let mut v = if neg { vec![t("-")] } else { vec![] };
    if den == 1 { v.extend(top); } else { v.push(Item::X(Tm::Frac, vec![Row(top), Row::text(&den.to_string())])); }
    Row(v)
}
fn coef(n: i64, tail: Item) -> Vec<Item> { if n == 1 { vec![tail] } else { vec![t(&n.to_string()), tail] } }
fn sqrt_item(n: i64) -> Item { Item::X(Tm::Sqrt, vec![Row::text(&n.to_string())]) }
/// Exact form of a real, or None when only a decimal makes sense.
pub fn exact(x: f64, mixed: bool) -> Option<Row> {
    if !x.is_finite() || x == 0.0 || (x.fract() == 0.0) { return None; }
    if let Some((p, q)) = rational(x, 99_999) {
        if p.abs().to_string().len() + q.to_string().len() > 10 { return None; }
        if mixed && p.abs() > q { let mut v = if p < 0 { vec![t("-")] } else { vec![] }; v.push(t(&(p.abs() / q).to_string())); v.push(Item::X(Tm::Frac, vec![Row::text(&(p.abs() % q).to_string()), Row::text(&q.to_string())])); return Some(Row(v)); }
        return Some(frac_row(p < 0, vec![t(&p.abs().to_string())], q));
    }
    if let Some((p, q)) = rational(x / std::f64::consts::PI, 360) { if p.abs() < 10_000 { return Some(frac_row(p < 0, coef(p.abs(), t("π")), q)); } }
    if let Some((a, b, c)) = root_form(x) { return Some(frac_row(a < 0, coef(a.abs(), sqrt_item(b)), c)); }
    // (a ± b√n) / d
    for n in [2i64, 3, 5, 6, 7, 10, 11, 13, 14, 15, 17, 19, 21, 22, 23, 26, 29, 33, 37, 41] {
        let s = (n as f64).sqrt();
        for d in 1..=12i64 { for b in (-12..=12i64).filter(|b| *b != 0) {
            let a = x * d as f64 - b as f64 * s;
            if a.abs() < 100.0 && (a - a.round()).abs() < 3e-14 * (x * d as f64).abs().max(1.0) && a.round() != 0.0 {
                let a = a.round() as i64;
                if gcd(gcd(a, b), d) != 1 { continue; }
                let mut top = vec![t(&a.to_string()), t(if b < 0 { "-" } else { "+" })];
                top.extend(coef(b.abs(), sqrt_item(n)));
                return Some(frac_row(false, top, d));
            }
        } }
    }
    None
}
/// Result laid out for the screen. `dec` forces decimals.
pub fn result(v: &Value, s: &Settings, unit: f64, dec: bool) -> Row {
    let one = |x: f64| -> Row { if dec || !s.math_io { None } else { exact(x, s.frac_mixed) }.unwrap_or_else(|| Row::text(&num(x, s))) };
    match v {
        Value::N(z) if z.im == 0.0 => one(z.re),
        Value::N(z) if s.cplx != Cplx::Polar => {
            let mut o = if z.re == 0.0 { vec![] } else { one(z.re).0 };
            if z.im < 0.0 { o.push(t("-")); } else if z.re != 0.0 { o.push(t("+")); }
            if z.im.abs() != 1.0 { o.extend(one(z.im.abs()).0); }
            o.push(t("i"));
            Row(o)
        }
        Value::M(m) if m.rows * m.cols <= 36 && m.rows > 0 => Row(vec![Item::X(Tm::Mat(m.rows as u8, m.cols as u8), m.d.iter().map(|z| if z.im == 0.0 { let e = one(z.re); if e.0.len() > 2 { Row::text(&short(z.re, s, 8)) } else { e } } else { Row::text(&complex(*z, s, unit)) }).collect())]),
        Value::S(x) => Row::text(&format!("\"{x}\"")),
        _ => Row::text(&value(v, s, unit)),
    }
}
/// Degrees-minutes-seconds text.
pub fn dms(x: f64) -> String {
    let t = (x.abs() * 360_000.0).round() / 100.0;
    let (d, m) = ((t / 3600.0).floor(), ((t % 3600.0) / 60.0).floor());
    format!("{}{}°{}'{}\"", if x < 0.0 { "-" } else { "" }, d, m, trim(format!("{:.2}", t - d * 3600.0 - m * 60.0)))
}
