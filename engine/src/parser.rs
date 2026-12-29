//! Tokeniser and expression parser. Source text is what the user sees, e.g. `2sin (30)+√(2)→A`.
use crate::num::{Err, Res};

/// Prefix functions: take the following term without needing brackets.
pub const PREFIX: &[&str] = &[
    "sin⁻¹", "cos⁻¹", "tan⁻¹", "sinh⁻¹", "cosh⁻¹", "tanh⁻¹", "sinh", "cosh", "tanh", "sin", "cos", "tan", "log", "ln", "√", "³√",
    "Abs", "Int", "Frac", "Intg", "Arg", "Conjg", "ReP", "ImP", "Det", "Trn", "Ref", "Rref", "Dim", "Sum", "Prod", "Cuml", "Percent",
    "ΔList", "Norm", "UnitV", "Identity", "Rnd", "Sign", "Eigval",
];
/// Functions written with an opening bracket.
pub const CALLS: &[&str] = &[
    "logab(", "∫(", "d/dx(", "d²/dx²(", "Σ(", "Π(", "Solve(", "SolveN(", "FMin(", "FMax(", "Max(", "Min(", "Mean(", "Median(", "Mode(", "Seq(", "Fill(",
    "Augment(", "List→Mat(", "Mat→List(", "RanInt#(", "RanNorm#(", "RanBin#(", "RanList#(", "RanSamp#(", "GCD(", "LCM(", "MOD(", "MOD_Exp(",
    "Pol(", "Rec(", "StdDev(", "Variance(", "DotP(", "CrossP(", "Angle(", "ProbP(", "ProbQ(", "ProbR(", "Probt(", "RndFix(", "Frac(", "Pow(", "Root(",
    "NormPD(", "NormCD(", "InvNormCD(", "tPD(", "tCD(", "InvTCD(", "ChiPD(", "ChiCD(", "InvChiCD(", "FPD(", "FCD(", "InvFCD(",
    "BinomialPD(", "BinomialCD(", "InvBinomialCD(", "PoissonPD(", "PoissonCD(", "InvPoissonCD(", "GeoPD(", "GeoCD(", "InvGeoCD(",
    "HypergeoPD(", "HypergeoCD(", "InvHyperGeoCD(",
    "StrLen(", "StrCmp(", "StrSrc(", "StrLeft(", "StrRight(", "StrMid(", "StrUpr(", "StrLwr(", "StrInv(", "StrJoin(", "StrRotate(", "StrShift(", "Exp(", "Exp→Str(",
    "Cmpd_n(", "Cmpd_I%(", "Cmpd_PV(", "Cmpd_PMT(", "Cmpd_FV(", "Smpl_SI(", "Smpl_SFV(", "Cash_NPV(", "Cash_IRR(", "Cash_PBP(", "Cash_NFV(",
    "Amt_BAL(", "Amt_INT(", "Amt_PRN(", "Amt_ΣINT(", "Amt_ΣPRN(", "Cnvt_EFF(", "Cnvt_APR(", "Cost(", "Sell(", "Margin(", "Days_Prd(", "Bond_PRC(", "Bond_YLD(",
    "Cell(", "CellSum(", "CellMean(", "CellMin(", "CellMax(", "CellMedian(", "CellIf(", "CellProd(",
    "xˡ₁(", "xˡ₂(",
];
/// Operators, constants and named variables.
pub const WORDS: &[&str] = &[
    "List", "Mat", "Vct", "Ans", "Str", "𝐘", "𝐫", "𝐗t", "𝐘t", "π", "i", "And", "Or", "Not", "Xor", "Int÷", "Rmdr", "nPr", "nCr", "ˣ√", "Ran#",
    "⁻¹", "²", "³", "!", "°", "ʳ", "ᵍ", "%", "+", "-", "⁻", "×", "÷", "/", "*", "^", "(", ")", ",", "{", "}", "[", "]", "=", "≠", "<", ">", "≤", "≥", "→", "∠", "⌟", ":", "~",
    "ₑ", "e", "∞",
    "x̄", "ȳ", "Σx²", "Σy²", "Σxy", "Σx", "Σy", "σx", "σy", "sx", "sy", "minX", "maxX", "minY", "maxY", "Q₁", "Q₃", "Med", "n",
    "Reg_a", "Reg_b", "Reg_c", "Reg_d", "Reg_e", "Reg_r²", "Reg_r", "MSe", "x₁", "x₂",
    "Xmin", "Xmax", "Xscl", "Ymin", "Ymax", "Yscl", "Tmin", "Tmax", "Tptch", "Getkey", "aₙ₊₁", "aₙ₋₁", "bₙ₊₁", "cₙ₊₁", "aₙ", "bₙ", "cₙ", "𝑛",
];
pub const STATVARS: &[&str] = &["x̄", "ȳ", "Σx²", "Σy²", "Σxy", "Σx", "Σy", "σx", "σy", "sx", "sy", "minX", "maxX", "minY", "maxY", "Q₁", "Q₃", "Med", "n",
    "Reg_a", "Reg_b", "Reg_c", "Reg_d", "Reg_e", "Reg_r²", "Reg_r", "MSe", "x₁", "x₂"];
pub const WINVARS: &[&str] = &["Xmin", "Xmax", "Xscl", "Ymin", "Ymax", "Yscl", "Tmin", "Tmax", "Tptch"];

/// (category, unit, scale, offset): SI = value * scale + offset.
pub const UNITS: &[(&str, &str, f64, f64)] = &[
    ("Length", "fm", 1e-15, 0.), ("Length", "Å", 1e-10, 0.), ("Length", "nm", 1e-9, 0.), ("Length", "μm", 1e-6, 0.), ("Length", "mm", 1e-3, 0.), ("Length", "cm", 1e-2, 0.), ("Length", "m", 1., 0.), ("Length", "km", 1e3, 0.),
    ("Length", "AU", 1.495978707e11, 0.), ("Length", "l.y.", 9.4607304725808e15, 0.), ("Length", "pc", 3.0856775814913673e16, 0.), ("Length", "in", 0.0254, 0.), ("Length", "ft", 0.3048, 0.), ("Length", "yd", 0.9144, 0.), ("Length", "mile", 1609.344, 0.), ("Length", "n mile", 1852., 0.),
    ("Area", "cm²", 1e-4, 0.), ("Area", "m²", 1., 0.), ("Area", "ha", 1e4, 0.), ("Area", "km²", 1e6, 0.), ("Area", "in²", 6.4516e-4, 0.), ("Area", "ft²", 0.09290304, 0.), ("Area", "acre", 4046.8564224, 0.), ("Area", "mile²", 2589988.110336, 0.),
    ("Volume", "cm³", 1e-6, 0.), ("Volume", "mL", 1e-6, 0.), ("Volume", "L", 1e-3, 0.), ("Volume", "m³", 1., 0.), ("Volume", "in³", 1.6387064e-5, 0.), ("Volume", "ft³", 0.028316846592, 0.), ("Volume", "fl_oz(US)", 2.95735295625e-5, 0.), ("Volume", "gal(US)", 3.785411784e-3, 0.), ("Volume", "gal(UK)", 4.54609e-3, 0.), ("Volume", "pt", 4.73176473e-4, 0.), ("Volume", "tsp", 5e-6, 0.), ("Volume", "tbsp", 1.5e-5, 0.), ("Volume", "cup", 2.5e-4, 0.),
    ("Time", "ns", 1e-9, 0.), ("Time", "μs", 1e-6, 0.), ("Time", "ms", 1e-3, 0.), ("Time", "s", 1., 0.), ("Time", "min", 60., 0.), ("Time", "h", 3600., 0.), ("Time", "day", 86400., 0.), ("Time", "week", 604800., 0.), ("Time", "yr", 31556926., 0.),
    ("Temp", "°C", 1., 273.15), ("Temp", "K", 1., 0.), ("Temp", "°F", 5. / 9., 459.67 * 5. / 9.), ("Temp", "°R", 5. / 9., 0.),
    ("Velocity", "m/s", 1., 0.), ("Velocity", "km/h", 1. / 3.6, 0.), ("Velocity", "knot", 1852. / 3600., 0.), ("Velocity", "ft/s", 0.3048, 0.), ("Velocity", "mile/h", 0.44704, 0.),
    ("Mass", "u", 1.66053906660e-27, 0.), ("Mass", "mg", 1e-6, 0.), ("Mass", "g", 1e-3, 0.), ("Mass", "kg", 1., 0.), ("Mass", "mton", 1e3, 0.), ("Mass", "oz", 0.028349523125, 0.), ("Mass", "lb", 0.45359237, 0.), ("Mass", "slug", 14.593902937206, 0.),
    ("Force", "N", 1., 0.), ("Force", "lbf", 4.4482216152605, 0.), ("Force", "dyne", 1e-5, 0.), ("Force", "kgf", 9.80665, 0.), ("Force", "tonf", 8896.443230521, 0.),
    ("Pressure", "Pa", 1., 0.), ("Pressure", "kPa", 1e3, 0.), ("Pressure", "mmH₂O", 9.80665, 0.), ("Pressure", "mmHg", 133.322387415, 0.), ("Pressure", "atm", 101325., 0.), ("Pressure", "bar", 1e5, 0.), ("Pressure", "lbf/in²", 6894.757293168, 0.),
    ("Energy", "eV", 1.602176634e-19, 0.), ("Energy", "J", 1., 0.), ("Energy", "kJ", 1e3, 0.), ("Energy", "calth", 4.184, 0.), ("Energy", "cal", 4.1868, 0.), ("Energy", "kcal", 4186.8, 0.), ("Energy", "kWh", 3.6e6, 0.), ("Energy", "Btu", 1055.05585262, 0.), ("Energy", "erg", 1e-7, 0.), ("Energy", "ft·lbf", 1.3558179483314, 0.),
    ("Power", "W", 1., 0.), ("Power", "kW", 1e3, 0.), ("Power", "hp", 745.69987158227, 0.), ("Power", "calth/s", 4.184, 0.), ("Power", "Btu/min", 17.58426421, 0.), ("Power", "ft·lbf/s", 1.3558179483314, 0.),
];

#[derive(Clone, Debug, PartialEq)]
pub enum T {
    Num(f64),
    K(&'static str),
    V(u8),
    Str(String),
    Unit(usize),
}
pub fn var_index(ch: char) -> Option<u8> {
    match ch { 'A'..='Z' => Some(ch as u8 - b'A'), 'r' => Some(26), 'θ' => Some(27), _ => None }
}
pub fn var_name(i: usize) -> char { match i { 26 => 'r', 27 => 'θ', _ => (b'A' + i as u8) as char } }

pub fn lex(s: &str) -> Res<Vec<T>> {
    let mut out = vec![];
    let mut rest = s;
    'next: loop {
        rest = rest.trim_start();
        let Some(ch) = rest.chars().next() else { return Ok(out) };
        if ch.is_ascii_digit() || ch == '.' {
            let mut end = 0;
            let mut dot = false;
            for (i, d) in rest.char_indices() {
                if d.is_ascii_digit() || (d == '.' && !dot) { dot |= d == '.'; end = i + d.len_utf8(); } else { break; }
            }
            let mut t = rest[..end].to_string();
            if t == "." { return Err(Err::Syntax); }
            if let Some(ex) = rest[end..].strip_prefix('ᴇ') {
                let (neg, digits) = match ex.chars().next() { Some('-') | Some('⁻') | Some('+') => (!ex.starts_with('+'), &ex[ex.chars().next().unwrap().len_utf8()..]), _ => (false, ex) };
                let n = digits.bytes().take_while(|b| b.is_ascii_digit()).count();
                if n == 0 { return Err(Err::Syntax); }
                t += &format!("e{}{}", if neg { "-" } else { "" }, &digits[..n]);
                rest = &digits[n..];
            } else { rest = &rest[end..]; }
            out.push(T::Num(t.parse().map_err(|_| Err::Syntax)?));
            continue;
        }
        if ch == '"' {
            let body = &rest[1..];
            let e = body.find('"').unwrap_or(body.len());
            out.push(T::Str(body[..e].to_string()));
            rest = body.get(e + 1..).unwrap_or("");
            continue;
        }
        if ch == '[' {
            for (i, u) in UNITS.iter().enumerate() {
                if let Some(x) = rest[1..].strip_prefix(u.1).and_then(|x| x.strip_prefix(']')) {
                    // `[m]`-style units only count next to a conversion arrow.
                    if x.starts_with('▶') || matches!(out.last(), Some(T::Unit(_))) { out.push(T::Unit(i)); rest = x.strip_prefix('▶').unwrap_or(x); continue 'next; }
                }
            }
        }
        let mut best: &'static str = "";
        for k in PREFIX.iter().chain(CALLS).chain(WORDS) { if k.len() > best.len() && rest.starts_with(k) { best = k; } }
        if !best.is_empty() && !(var_index(ch).is_some() && best.len() == ch.len_utf8()) {
            out.push(T::K(best));
            rest = &rest[best.len()..];
            continue;
        }
        if let Some(v) = var_index(ch) { out.push(T::V(v)); rest = &rest[ch.len_utf8()..]; continue; }
        return Err(Err::Syntax);
    }
}

#[derive(Clone, Debug, PartialEq)]
pub enum Ex {
    N(f64),
    I,
    V(u8),
    Ans,
    S(String),
    Str(Box<Ex>),
    List(Box<Ex>),
    ListEl(Box<Ex>, Box<Ex>),
    Mat(u8),
    MatEl(u8, Box<Ex>, Box<Ex>),
    Vct(u8),
    L(Vec<Ex>),
    M(Vec<Vec<Ex>>),
    F(&'static str, Vec<Ex>),
    B(&'static str, Box<Ex>, Box<Ex>),
    Neg(Box<Ex>),
    Y(&'static str, usize, Option<Box<Ex>>),
    W(&'static str),
    Conv(Box<Ex>, usize, usize),
}

pub struct Parser<'a> {
    pub t: &'a [T],
    pub p: usize,
}
fn bx(e: Ex) -> Box<Ex> { Box::new(e) }
pub fn parse(s: &str) -> Res<Ex> {
    let t = lex(s)?;
    parse_tokens(&t)
}
pub fn parse_tokens(t: &[T]) -> Res<Ex> {
    let mut p = Parser { t, p: 0 };
    let e = p.expr()?;
    if p.p != t.len() { return Err(Err::Syntax); }
    Ok(e)
}
impl<'a> Parser<'a> {
    fn peek(&self) -> Option<&T> { self.t.get(self.p) }
    pub fn is(&self, k: &str) -> bool { matches!(self.peek(), Some(T::K(x)) if *x == k) }
    pub fn eat(&mut self, k: &str) -> bool { let y = self.is(k); if y { self.p += 1; } y }
    /// Closing brackets may be omitted at the end of the input.
    fn close(&mut self, k: &str) -> Res<()> { if self.eat(k) || self.p >= self.t.len() || self.is("→") { Ok(()) } else { Err(Err::Syntax) } }
    fn any(&mut self, ks: &[&'static str]) -> Option<&'static str> {
        if let Some(T::K(x)) = self.peek() { if let Some(k) = ks.iter().find(|k| *k == x) { self.p += 1; return Some(k); } }
        None
    }
    pub fn expr(&mut self) -> Res<Ex> {
        let mut a = self.and()?;
        while let Some(o) = self.any(&["Or", "Xor"]) { a = Ex::B(o, bx(a), bx(self.and()?)); }
        Ok(a)
    }
    fn and(&mut self) -> Res<Ex> {
        let mut a = self.not()?;
        while self.eat("And") { a = Ex::B("And", bx(a), bx(self.not()?)); }
        Ok(a)
    }
    fn not(&mut self) -> Res<Ex> { if self.eat("Not") { Ok(Ex::F("Not", vec![self.not()?])) } else { self.rel() } }
    fn rel(&mut self) -> Res<Ex> {
        let a = self.add()?;
        if let Some(o) = self.any(&["=", "≠", "<", ">", "≤", "≥"]) { return Ok(Ex::B(o, bx(a), bx(self.add()?))); }
        Ok(a)
    }
    fn add(&mut self) -> Res<Ex> {
        let mut a = self.mul()?;
        while let Some(o) = self.any(&["+", "-", "⁻"]) { a = Ex::B(if o == "+" { "+" } else { "-" }, bx(a), bx(self.mul()?)); }
        Ok(a)
    }
    fn mul(&mut self) -> Res<Ex> {
        let mut a = self.combi()?;
        while let Some(o) = self.any(&["×", "÷", "*", "/", "Int÷", "Rmdr"]) {
            let o = match o { "*" => "×", "/" => "÷", x => x };
            a = Ex::B(o, bx(a), bx(self.combi()?));
        }
        Ok(a)
    }
    fn combi(&mut self) -> Res<Ex> {
        let mut a = self.imp2()?;
        while let Some(o) = self.any(&["nPr", "nCr", "∠"]) { a = Ex::B(o, bx(a), bx(self.imp2()?)); }
        while let (Some(T::Unit(x)), Some(T::Unit(y))) = (self.t.get(self.p), self.t.get(self.p + 1)) { a = Ex::Conv(bx(a), *x, *y); self.p += 2; }
        Ok(a)
    }
    fn at_prefix(&self) -> bool { matches!(self.peek(), Some(T::K(k)) if PREFIX.contains(k)) }
    fn imp2(&mut self) -> Res<Ex> {
        let mut a = self.unary()?;
        while self.at_prefix() || self.at_primary() { a = Ex::B("×", bx(a), bx(self.unary()?)); }
        Ok(a)
    }
    fn unary(&mut self) -> Res<Ex> {
        if self.any(&["-", "⁻"]).is_some() { return Ok(Ex::Neg(bx(self.unary()?))); }
        if self.eat("+") { return self.unary(); }
        if self.at_prefix() {
            let T::K(k) = self.t[self.p] else { unreachable!() };
            self.p += 1;
            let arg = self.unary()?;
            return Ok(Ex::F(k, vec![arg]));
        }
        self.imp()
    }
    fn at_primary(&self) -> bool {
        match self.peek() {
            Some(T::Num(_)) | Some(T::V(_)) | Some(T::Str(_)) => true,
            Some(T::K(k)) => matches!(*k, "(" | "{" | "[" | "List" | "Mat" | "Vct" | "Ans" | "Str" | "π" | "i" | "e" | "∞" | "Ran#" | "𝐘" | "𝐫" | "𝐗t" | "𝐘t" | "Getkey")
                || CALLS.contains(k) || STATVARS.contains(k) || WINVARS.contains(k) || k.contains('ₙ') || *k == "𝑛",
            _ => false,
        }
    }
    fn imp(&mut self) -> Res<Ex> {
        let mut a = self.frac()?;
        while self.at_primary() { a = Ex::B("×", bx(a), bx(self.frac()?)); }
        Ok(a)
    }
    /// `1⌟2` fractions and `2⌟1⌟3` mixed numbers.
    fn frac(&mut self) -> Res<Ex> {
        let a = self.pow()?;
        if !self.eat("⌟") { return Ok(a); }
        let b = self.pow()?;
        if !self.eat("⌟") { return Ok(Ex::B("÷", bx(a), bx(b))); }
        let d = self.pow()?;
        Ok(Ex::B("+", bx(a), bx(Ex::B("÷", bx(b), bx(d)))))
    }
    fn pow(&mut self) -> Res<Ex> {
        let a = self.postfix()?;
        if let Some(o) = self.any(&["^", "ˣ√"]) {
            let b = self.exponent()?;
            return Ok(Ex::B(o, bx(a), bx(b)));
        }
        Ok(a)
    }
    fn exponent(&mut self) -> Res<Ex> {
        if self.any(&["-", "⁻"]).is_some() { return Ok(Ex::Neg(bx(self.exponent()?))); }
        if self.at_prefix() { let T::K(k) = self.t[self.p] else { unreachable!() }; self.p += 1; return Ok(Ex::F(k, vec![self.exponent()?])); }
        self.pow()
    }
    fn postfix(&mut self) -> Res<Ex> {
        let mut a = self.primary()?;
        loop {
            if let Some(o) = self.any(&["²", "³", "⁻¹", "!", "ʳ", "ᵍ", "%"]) { a = Ex::F(o, vec![a]); continue; }
            if self.eat("°") {
                // Sexagesimal input: 12°30°36°
                let mut parts = vec![a];
                while let Some(T::Num(x)) = self.peek().cloned() {
                    if parts.len() == 3 { break; }
                    self.p += 1;
                    if !self.eat("°") { self.p -= 1; break; }
                    parts.push(Ex::N(x));
                }
                a = Ex::F("°", parts);
                continue;
            }
            return Ok(a);
        }
    }
    fn args(&mut self, end: &str) -> Res<Vec<Ex>> {
        let mut v = vec![];
        if self.eat(end) { return Ok(v); }
        loop {
            v.push(self.expr()?);
            if self.eat(",") { continue; }
            self.close(end)?;
            return Ok(v);
        }
    }
    fn letter(&mut self) -> Res<u8> {
        match self.peek() { Some(T::V(v)) if *v < 26 => { let v = *v; self.p += 1; Ok(v) } _ => Err(Err::Syntax) }
    }
    fn index_num(&mut self) -> Res<Ex> {
        match self.peek().cloned() {
            Some(T::Num(x)) => { self.p += 1; Ok(Ex::N(x)) }
            Some(T::V(v)) => { self.p += 1; Ok(Ex::V(v)) }
            Some(T::K("(")) => { self.p += 1; let e = self.expr()?; self.close(")")?; Ok(e) }
            _ => Err(Err::Syntax),
        }
    }
    pub fn primary(&mut self) -> Res<Ex> {
        let Some(t) = self.peek().cloned() else { return Err(Err::Syntax) };
        self.p += 1;
        Ok(match t {
            T::Num(x) => Ex::N(x),
            T::V(v) => Ex::V(v),
            T::Str(s) => Ex::S(s),
            T::Unit(_) => return Err(Err::Syntax),
            T::K(k) => match k {
                "(" => { let e = self.expr()?; self.close(")")?; e }
                "{" => Ex::L(self.args("}")?),
                "[" => {
                    let mut rows = vec![];
                    while self.eat("[") { rows.push(self.args("]")?); }
                    self.close("]")?;
                    if rows.is_empty() || rows.iter().any(|x| x.len() != rows[0].len() || x.is_empty()) { return Err(Err::Syntax); }
                    Ex::M(rows)
                }
                "Ans" => Ex::Ans,
                "π" => Ex::N(std::f64::consts::PI),
                "e" => Ex::N(std::f64::consts::E),
                "∞" => Ex::N(f64::INFINITY),
                "i" => Ex::I,
                "Str" => Ex::Str(bx(self.index_num()?)),
                "List" => {
                    if self.eat("Ans") { return Ok(Ex::Ans); }
                    let n = match self.peek() { Some(T::Str(_)) => self.primary()?, _ => self.index_num()? };
                    if self.eat("[") { let i = self.expr()?; self.close("]")?; Ex::ListEl(bx(n), bx(i)) } else { Ex::List(bx(n)) }
                }
                "Mat" => {
                    if self.eat("Ans") { return Ok(Ex::Ans); }
                    let m = self.letter()?;
                    if self.eat("[") { let i = self.expr()?; if !self.eat(",") { return Err(Err::Syntax); } let j = self.expr()?; self.close("]")?; Ex::MatEl(m, bx(i), bx(j)) } else { Ex::Mat(m) }
                }
                "Vct" => Ex::Vct(self.letter()?),
                "𝐘" | "𝐫" | "𝐗t" | "𝐘t" => {
                    let Some(T::Num(n)) = self.peek().cloned() else { return Err(Err::Syntax) };
                    self.p += 1;
                    let a = if self.eat("(") { let e = self.expr()?; self.close(")")?; Some(bx(e)) } else { None };
                    Ex::Y(k, n as usize, a)
                }
                _ if STATVARS.contains(&k) || WINVARS.contains(&k) || k.contains('ₙ') || k == "𝑛" || k == "Getkey" => Ex::W(k),
                "Ran#" => Ex::F("Ran#", vec![]),
                _ if CALLS.contains(&k) => Ex::F(k, self.args(")")?),
                _ => return Err(Err::Syntax),
            },
        })
    }
}
/// Splits source at top-level occurrences of `sep` (outside quotes).
pub fn split_top<'s>(s: &'s str, sep: char) -> Vec<&'s str> {
    let (mut out, mut start, mut q, mut depth) = (vec![], 0, false, 0i32);
    for (i, ch) in s.char_indices() {
        match ch {
            '"' => q = !q,
            '(' | '{' | '[' if !q => depth += 1,
            ')' | '}' | ']' if !q => depth -= 1,
            _ => {}
        }
        if ch == sep && !q && (sep != ',' || depth == 0) { out.push(&s[start..i]); start = i + ch.len_utf8(); }
    }
    out.push(&s[start..]);
    out
}
