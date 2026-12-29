//! Time value of money, cash flow, depreciation, bonds and dates.
use crate::num::{Err, Res};
use crate::special::bisect;

#[derive(Clone, Copy, Debug)]
pub struct Tvm { pub n: f64, pub i: f64, pub pv: f64, pub pmt: f64, pub fv: f64, pub py: f64, pub cy: f64, pub begin: bool }
impl Tvm {
    pub fn rate(&self) -> f64 { (1.0 + self.i / (100.0 * self.cy)).powf(self.cy / self.py) - 1.0 }
    fn ab(&self, i: f64) -> (f64, f64) {
        if i == 0.0 { return (self.n, 1.0); }
        let b = (1.0 + i).powf(-self.n);
        ((1.0 + if self.begin { i } else { 0.0 }) * (1.0 - b) / i, b)
    }
    pub fn solve_pv(&self) -> f64 { let (a, b) = self.ab(self.rate()); -a * self.pmt - b * self.fv }
    pub fn solve_pmt(&self) -> f64 { let (a, b) = self.ab(self.rate()); (-self.pv - b * self.fv) / a }
    pub fn solve_fv(&self) -> f64 { let (a, b) = self.ab(self.rate()); (-self.pv - a * self.pmt) / b }
    pub fn solve_n(&self) -> Res<f64> {
        let i = self.rate();
        if i == 0.0 { return if self.pmt == 0.0 { Err(Err::Math) } else { Ok(-(self.pv + self.fv) / self.pmt) }; }
        let s = (1.0 + if self.begin { i } else { 0.0 }) * self.pmt;
        let q = (s - self.fv * i) / (s + self.pv * i);
        if q <= 0.0 { return Err(Err::Math); }
        Ok(q.ln() / (1.0 + i).ln())
    }
    pub fn solve_i(&self) -> Res<f64> {
        let mut f = |i: f64| { let (a, b) = self.ab(i); Ok(self.pv + a * self.pmt + b * self.fv) };
        let grid = [-0.99, -0.5, -0.2, -0.1, -0.05, -0.01, -0.001, -1e-9, 1e-9, 0.0005, 0.001, 0.005, 0.01, 0.02, 0.05, 0.1, 0.2, 0.5, 1.0, 5.0, 100.0];
        // Positive rates first: that is the root a user means when two exist.
        for w in grid[8..].windows(2).chain(grid[..9].windows(2)) {
            let (a, b): (f64, f64) = (f(w[0])?, f(w[1])?);
            if a.is_finite() && b.is_finite() && a * b <= 0.0 {
                let i = bisect(&mut f, w[0], w[1])?;
                return Ok(((1.0 + i).powf(self.py / self.cy) - 1.0) * self.cy * 100.0);
            }
        }
        Err(Err::NoSolution)
    }
    /// (balance, interest, principal, Σ interest, Σ principal) for payments pm1..=pm2.
    pub fn amort(&self, pm1: usize, pm2: usize) -> Res<[f64; 5]> {
        if pm1 < 1 || pm2 < pm1 || pm2 > 9999 { return Err(Err::Arg); }
        let i = self.rate();
        let sign = if self.pmt < 0.0 { -1.0 } else { 1.0 };
        let mut bal = self.pv;
        let (mut out, mut si, mut sp) = ([0.0; 5], 0.0, 0.0);
        for k in 1..=pm2 {
            let int = if k == 1 && self.begin { 0.0 } else { (bal * i).abs() * sign };
            let prn = self.pmt - int;
            bal += prn;
            if k == pm1 { out[1] = int; out[2] = prn; }
            if k >= pm1 { si += int; sp += prn; }
        }
        out[0] = bal; out[3] = si; out[4] = sp;
        Ok(out)
    }
}
pub fn npv(i: f64, cf: &[f64]) -> f64 { let q = 1.0 + i / 100.0; cf.iter().enumerate().map(|(k, x)| x / q.powi(k as i32)).sum() }
pub fn nfv(i: f64, cf: &[f64]) -> f64 { npv(i, cf) * (1.0 + i / 100.0).powi(cf.len() as i32 - 1) }
pub fn irr(cf: &[f64]) -> Res<f64> {
    let mut f = |i: f64| Ok(npv(i, cf));
    let g = [0.0, 1.0, 2.0, 5.0, 10.0, 20.0, 50.0, 100.0, 500.0, 5000.0];
    for w in g.windows(2) { if f(w[0])? * f(w[1])? <= 0.0 { return bisect(&mut f, w[0], w[1]); } }
    let g = [0.0, -1.0, -5.0, -20.0, -50.0, -90.0, -99.0];
    for w in g.windows(2) { if f(w[0])? * f(w[1])? <= 0.0 { return bisect(&mut f, w[1], w[0]); } }
    Err(Err::NoSolution)
}
pub fn pbp(i: f64, cf: &[f64]) -> Res<f64> {
    let mut prev = f64::NAN;
    for k in 0..cf.len() {
        let v = npv(i, &cf[..=k]);
        if v >= 0.0 { return Ok(if k == 0 { 0.0 } else { k as f64 - v / (v - prev) }); }
        prev = v;
    }
    Err(Err::Math)
}
pub fn eff(n: f64, apr: f64) -> f64 { ((1.0 + apr / 100.0 / n).powf(n) - 1.0) * 100.0 }
pub fn apr(n: f64, eff: f64) -> f64 { ((1.0 + eff / 100.0).powf(1.0 / n) - 1.0) * n * 100.0 }
/// Day number of a proleptic Gregorian date.
pub fn day_num(y: i64, m: i64, d: i64) -> Res<i64> {
    let leap = y % 4 == 0 && (y % 100 != 0 || y % 400 == 0);
    let len = [31, if leap { 29 } else { 28 }, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
    if !(1..=12).contains(&m) || d < 1 || d > len[(m - 1) as usize] { return Err(Err::Arg); }
    let (y2, m2) = if m <= 2 { (y - 1, m + 12) } else { (y, m) };
    Ok(365 * y2 + y2.div_euclid(4) - y2.div_euclid(100) + y2.div_euclid(400) + (153 * (m2 - 3) + 2) / 5 + d)
}
pub fn date_of(n: i64) -> (i64, i64, i64) {
    let mut y = (n as f64 / 365.2425) as i64 + 1;
    while day_num(y, 1, 1).unwrap() > n { y -= 1; }
    let mut m = 12;
    while day_num(y, m, 1).unwrap() > n { m -= 1; }
    (y, m, n - day_num(y, m, 1).unwrap() + 1)
}
pub fn days(a: (i64, i64, i64), b: (i64, i64, i64), d360: bool) -> Res<i64> {
    let (p, q) = (day_num(a.0, a.1, a.2)?, day_num(b.0, b.1, b.2)?);
    if !d360 { return Ok(q - p); }
    let d1 = a.2.min(30);
    let d2 = if b.2 == 31 && d1 == 30 { 30 } else { b.2 };
    Ok((b.0 - a.0) * 360 + (b.1 - a.1) * 30 + d2 - d1)
}
/// Depreciation for year `j`: methods 0 straight line, 1 fixed %, 2 sum of digits, 3 declining balance.
/// `yr1` is the number of months in the first year. Returns (depreciation, remaining depreciable value).
pub fn depreciation(m: u8, n: f64, i: f64, pv: f64, fv: f64, j: usize, yr1: f64) -> Res<(f64, f64)> {
    if j < 1 || n <= 0.0 || !(1.0..=12.0).contains(&yr1) { return Err(Err::Arg); }
    let base = pv - fv;
    let years = if yr1 < 12.0 { n as usize + 1 } else { n as usize };
    if j > years { return Err(Err::Arg); }
    let mut rem = base;
    let mut dep = 0.0;
    let z = n * (n + 1.0) / 2.0;
    for k in 1..=j {
        let part = if k == 1 { yr1 / 12.0 } else { 1.0 };
        let kf = k as f64;
        dep = match m {
            0 => if k == years && yr1 < 12.0 { base / n * (12.0 - yr1) / 12.0 } else { base / n * part },
            1 => (rem + fv) * i / 100.0 * part,
            2 => if k == 1 { n / z * base * yr1 / 12.0 } else {
                let np = n - yr1 / 12.0;
                let zp = (np.floor() + 1.0) * (np.floor() + 2.0 * np.fract()) / 2.0;
                (np - kf + 2.0) / zp * (base - n / z * base * yr1 / 12.0)
            },
            _ => (rem + fv) * i / 100.0 / n * part,
        };
        if k == years && m != 0 || dep > rem { dep = rem; }
        rem -= dep;
    }
    Ok((dep, rem))
}
/// Bond price per 100 and accrued interest, `n` coupons left and `frac` = fraction of the period already elapsed.
pub fn bond_price(rdv: f64, cpn: f64, yld: f64, freq: f64, n: f64, frac: f64) -> (f64, f64) {
    let (cp, y) = (cpn / freq, yld / 100.0 / freq);
    let mut p = rdv / (1.0 + y).powf(n - 1.0 + 1.0 - frac);
    for k in 1..=(n as i64) { p += cp / (1.0 + y).powf(k as f64 - frac); }
    (p - cp * frac, cp * frac)
}
/// (coupons left, elapsed fraction) between settlement d1 and redemption d2.
pub fn coupons(d1: (i64, i64, i64), d2: (i64, i64, i64), freq: i64, d360: bool) -> Res<(f64, f64)> {
    let step = 12 / freq;
    let shift = |k: i64| { let t = d2.0 * 12 + d2.1 - 1 - k * step; let (y, m) = (t.div_euclid(12), t.rem_euclid(12) + 1); let mut d = d2.2; while day_num(y, m, d).is_err() { d -= 1; } (y, m, d) };
    if day_num(d1.0, d1.1, d1.2)? >= day_num(d2.0, d2.1, d2.2)? { return Err(Err::Arg); }
    let mut k = 0;
    while days(d1, shift(k), false)? > 0 { k += 1; }
    let (prev, next) = (shift(k), shift(k - 1));
    Ok((k as f64, days(prev, d1, d360)? as f64 / days(prev, next, d360)? as f64))
}
