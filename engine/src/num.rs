//! Complex numbers, matrices, values and errors.
use serde::{Deserialize, Serialize};
use std::ops::{Add, Div, Mul, Neg, Sub};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Err {
    Syntax, Math, Dim, Arg, Undefined, NoSolution, NoVar, Range, Type, Goto, Nesting, Conversion, Break, Circular, NonReal,
}
impl Err {
    pub fn text(self) -> &'static str {
        match self {
            Err::Syntax => "Syntax ERROR",
            Err::Math => "Math ERROR",
            Err::Dim => "Dimension ERROR",
            Err::Arg => "Argument ERROR",
            Err::Undefined => "Memory ERROR (undefined)",
            Err::NoSolution => "Can't Solve!",
            Err::NoVar => "No Variable",
            Err::Range => "Range ERROR",
            Err::Type => "Invalid Type",
            Err::Goto => "Go ERROR",
            Err::Nesting => "Nesting ERROR",
            Err::Conversion => "Conversion ERROR",
            Err::Break => "Break",
            Err::Circular => "Circular ERROR",
            Err::NonReal => "Non-Real ERROR",
        }
    }
}
pub type Res<T> = Result<T, Err>;

#[derive(Clone, Copy, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct C {
    pub re: f64,
    pub im: f64,
}
pub fn r(x: f64) -> C { C { re: x, im: 0.0 } }
pub fn c(re: f64, im: f64) -> C { C { re, im } }

/// Subtraction residue below 15 significant digits is treated as zero, as on a decimal calculator.
fn snap(v: f64, a: f64, b: f64) -> f64 {
    if v != 0.0 && v.abs() < 4e-15 * a.abs().max(b.abs()) { 0.0 } else { v }
}
impl Add for C { type Output = C; fn add(self, o: C) -> C { c(snap(self.re + o.re, self.re, o.re), snap(self.im + o.im, self.im, o.im)) } }
impl Neg for C { type Output = C; fn neg(self) -> C { c(0.0 - self.re, 0.0 - self.im) } }
impl Sub for C { type Output = C; fn sub(self, o: C) -> C { self + (-o) } }
impl Mul for C {
    type Output = C;
    fn mul(self, o: C) -> C {
        if self.im == 0.0 && o.im == 0.0 { return r(self.re * o.re); }
        let (p, q) = (self.re * o.re, self.im * o.im);
        let (s, t) = (self.re * o.im, self.im * o.re);
        c(snap(p - q, p, q), snap(s + t, s, t))
    }
}
impl Div for C {
    type Output = C;
    fn div(self, o: C) -> C {
        if self.im == 0.0 && o.im == 0.0 { return r(self.re / o.re); }
        let d = o.re * o.re + o.im * o.im;
        let n = self * o.conj();
        c(n.re / d, n.im / d)
    }
}
impl C {
    pub fn conj(self) -> C { c(self.re, -self.im) }
    pub fn abs(self) -> f64 { if self.im == 0.0 { self.re.abs() } else { self.re.hypot(self.im) } }
    pub fn arg(self) -> f64 { self.im.atan2(self.re) }
    pub fn is_zero(self) -> bool { self.re == 0.0 && self.im == 0.0 }
    pub fn is_real(self) -> bool { self.im == 0.0 }
    pub fn polar(m: f64, a: f64) -> C {
        let (s, k) = a.sin_cos();
        c(if k.abs() < 1e-15 { 0.0 } else { m * k }, if s.abs() < 2e-15 { 0.0 } else { m * s })
    }
    pub fn exp(self) -> C { if self.im == 0.0 { r(self.re.exp()) } else { C::polar(self.re.exp(), self.im) } }
    pub fn ln(self) -> C { if self.im == 0.0 && self.re > 0.0 { r(self.re.ln()) } else { c(self.abs().ln(), self.arg()) } }
    pub fn sqrt(self) -> C {
        if self.im == 0.0 { return if self.re >= 0.0 { r(self.re.sqrt()) } else { c(0.0, (-self.re).sqrt()) }; }
        let m = self.abs();
        let a = ((m + self.re) / 2.0).sqrt();
        let b = ((m - self.re) / 2.0).sqrt();
        c(a, if self.im < 0.0 { -b } else { b })
    }
    pub fn powi(self, n: i64) -> C {
        let (mut b, mut e, mut out) = (self, n.unsigned_abs(), r(1.0));
        while e > 0 { if e & 1 == 1 { out = out * b; } b = b * b; e >>= 1; }
        if n < 0 { r(1.0) / out } else { out }
    }
    pub fn pow(self, e: C) -> Res<C> {
        if self.is_zero() { return if e.re > 0.0 { Ok(r(0.0)) } else { Err(Err::Math) }; }
        if e.im == 0.0 {
            if e.re.fract() == 0.0 && e.re.abs() < 1e9 {
                return if self.im == 0.0 { Ok(r(self.re.powi(e.re as i32))) } else { Ok(self.powi(e.re as i64)) };
            }
            if self.im == 0.0 {
                if self.re > 0.0 { return Ok(r(self.re.powf(e.re))); }
                // Odd roots of negative reals stay real: (-8)^(1/3) = -2.
                for d in (3..=99).step_by(2) {
                    let n = e.re * d as f64;
                    if (n - n.round()).abs() < 1e-12 {
                        let m = (-self.re).powf(e.re);
                        return Ok(r(if n.round() as i64 % 2 == 0 { m } else { -m }));
                    }
                }
            }
        }
        Ok((self.ln() * e).exp())
    }
}

#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Mat {
    pub rows: usize,
    pub cols: usize,
    pub d: Vec<C>,
}
impl Mat {
    pub fn new(rows: usize, cols: usize) -> Mat { Mat { rows, cols, d: vec![C::default(); rows * cols] } }
    pub fn ident(n: usize) -> Mat { let mut m = Mat::new(n, n); for i in 0..n { m.set(i, i, r(1.0)); } m }
    pub fn at(&self, i: usize, j: usize) -> C { self.d[i * self.cols + j] }
    pub fn set(&mut self, i: usize, j: usize, v: C) { let k = i * self.cols + j; self.d[k] = v; }
    pub fn resize(&mut self, rows: usize, cols: usize) {
        let mut m = Mat::new(rows, cols);
        for i in 0..rows.min(self.rows) { for j in 0..cols.min(self.cols) { m.set(i, j, self.at(i, j)); } }
        *self = m;
    }
    pub fn map(&self, f: impl Fn(C) -> Res<C>) -> Res<Mat> {
        Ok(Mat { rows: self.rows, cols: self.cols, d: self.d.iter().map(|x| f(*x)).collect::<Res<_>>()? })
    }
    pub fn zip(&self, o: &Mat, f: impl Fn(C, C) -> C) -> Res<Mat> {
        if self.rows != o.rows || self.cols != o.cols { return Err(Err::Dim); }
        Ok(Mat { rows: self.rows, cols: self.cols, d: self.d.iter().zip(&o.d).map(|(a, b)| f(*a, *b)).collect() })
    }
    pub fn mul(&self, o: &Mat) -> Res<Mat> {
        if self.cols != o.rows { return Err(Err::Dim); }
        let mut m = Mat::new(self.rows, o.cols);
        for i in 0..self.rows { for j in 0..o.cols {
            let mut s = r(0.0);
            for k in 0..self.cols { s = s + self.at(i, k) * o.at(k, j); }
            m.set(i, j, s);
        } }
        Ok(m)
    }
    pub fn trn(&self) -> Mat {
        let mut m = Mat::new(self.cols, self.rows);
        for i in 0..self.rows { for j in 0..self.cols { m.set(j, i, self.at(i, j)); } }
        m
    }
    pub fn swap(&mut self, a: usize, b: usize) { if a != b { for j in 0..self.cols { self.d.swap(a * self.cols + j, b * self.cols + j); } } }
    /// Row echelon form; `full` gives the reduced form. Returns (matrix, determinant factor, rank).
    pub fn echelon(&self, full: bool) -> (Mat, C, usize) {
        let mut m = self.clone();
        let scale = m.d.iter().map(|x| x.abs()).fold(0.0, f64::max).max(1e-300);
        let (mut det, mut row) = (r(1.0), 0);
        for col in 0..m.cols {
            if row >= m.rows { break; }
            let p = (row..m.rows).max_by(|a, b| m.at(*a, col).abs().total_cmp(&m.at(*b, col).abs())).unwrap();
            if m.at(p, col).abs() < 1e-13 * scale { for i in row..m.rows { m.set(i, col, r(0.0)); } continue; }
            if p != row { m.swap(p, row); det = -det; }
            let pv = m.at(row, col);
            det = det * pv;
            for j in 0..m.cols { let v = m.at(row, j) / pv; m.set(row, j, v); }
            for i in (if full { 0 } else { row + 1 })..m.rows {
                if i == row { continue; }
                let f = m.at(i, col);
                if f.is_zero() { continue; }
                for j in 0..m.cols { let v = m.at(i, j) - f * m.at(row, j); m.set(i, j, v); }
            }
            row += 1;
        }
        (m, det, row)
    }
    pub fn det(&self) -> Res<C> {
        if self.rows != self.cols { return Err(Err::Dim); }
        let (_, d, rank) = self.echelon(false);
        if rank < self.rows { return Ok(r(0.0)); }
        // Integer matrices have integer determinants.
        if self.d.iter().all(|x| x.im == 0.0 && x.re.fract() == 0.0) && d.re.abs() < 1e12 { return Ok(r(d.re.round())); }
        Ok(d)
    }
    pub fn inv(&self) -> Res<Mat> {
        if self.rows != self.cols { return Err(Err::Dim); }
        let n = self.rows;
        let mut a = Mat::new(n, 2 * n);
        for i in 0..n { for j in 0..n { a.set(i, j, self.at(i, j)); } a.set(i, n + i, r(1.0)); }
        let left = self.echelon(false).2;
        if left < n { return Err(Err::Math); }
        let e = a.echelon(true).0;
        let mut m = Mat::new(n, n);
        for i in 0..n { for j in 0..n { m.set(i, j, e.at(i, n + j)); } }
        Ok(m)
    }
    pub fn pow(&self, n: i64) -> Res<Mat> {
        if self.rows != self.cols { return Err(Err::Dim); }
        let mut b = if n < 0 { self.inv()? } else { self.clone() };
        let (mut e, mut out) = (n.unsigned_abs(), Mat::ident(self.rows));
        while e > 0 { if e & 1 == 1 { out = out.mul(&b)?; } b = b.mul(&b)?; e >>= 1; }
        Ok(out)
    }
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Value {
    N(C),
    L(Vec<C>),
    M(Mat),
    S(String),
}
impl Value {
    pub fn num(&self) -> Res<C> { match self { Value::N(x) => Ok(*x), _ => Err(Err::Type) } }
    pub fn real(&self) -> Res<f64> { let v = self.num()?; if v.im != 0.0 { Err(Err::NonReal) } else { Ok(v.re) } }
    pub fn list(self) -> Res<Vec<C>> { match self { Value::L(x) => Ok(x), _ => Err(Err::Type) } }
    pub fn mat(self) -> Res<Mat> { match self { Value::M(x) => Ok(x), _ => Err(Err::Type) } }
    pub fn str(self) -> Res<String> { match self { Value::S(x) => Ok(x), _ => Err(Err::Type) } }
    pub fn int(&self) -> Res<i64> { let v = self.real()?; if v.fract() != 0.0 || v.abs() > 9e15 { Err(Err::Arg) } else { Ok(v as i64) } }
}
