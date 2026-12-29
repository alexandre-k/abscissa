//! The applications behind the main-menu icons.
use crate::cas;
use crate::cell::{self, Edit, Row};
use crate::ctx::*;
use crate::format::{self, short};
use crate::finance as fin;
use crate::gfx::*;
use crate::graph::*;
use crate::menus::{self, M};
use crate::num::{c as cx, r, Err, Mat, Res, Value, C};
use crate::prog::*;
use crate::special as sp;
use crate::stats::{self, Reg, Tail};
use crate::ui::*;
use std::collections::BTreeMap;

type D = Box<dyn Screen>;
macro_rules! app { ($n:expr, $i:expr, $c:expr, $f:expr) => { App { name: $n, icon: $i, color: $c, make: $f } } }
fn run(_: &mut Ctx) -> D { Box::new(Run::new()) }
fn stat(_: &mut Ctx) -> D { Box::new(ListEd { cur: (0, 0), top: 0, left: 0, en: Entry::default() }) }
fn graph(_: &mut Ctx) -> D { Box::new(Exprs::new(Mode::Graph)) }
fn sheet(_: &mut Ctx) -> D { Box::new(Sheet { x: 0, y: 0, tx: 0, ty: 0, ed: None, mark: None, clip: vec![], cache: BTreeMap::new() }) }
const B: u32 = 0x2F62B8; const G: u32 = 0x1C7F5B; const V: u32 = 0x7A3FA8; const O: u32 = 0xC4621A; const T: u32 = 0x0F7480; const P: u32 = 0xB03060; const S: u32 = 0x59636E;
static GIII: &[App] = &[app!("RUN·MAT", "x÷√", B, run), app!("STAT", "stat", G, stat), app!("e·ACT", "note", O, notes), app!("S·SHT", "sheet", G, sheet), app!("GRAPH", "graph", V, graph), app!("DYNA", "dyna", V, |_| Box::new(Exprs::new(Mode::Dyna))), app!("TABLE", "xf(x", V, |_| Box::new(Exprs::new(Mode::Table))), app!("RECUR", "aₙ₊₁", B, |_| Box::new(Exprs::new(Mode::Rec))), app!("CONICS", "conics", V, conics), app!("EQUA", "aX=b", B, equa), app!("PRGM", "If…", S, progs), app!("TVM", "$%", O, tvm), app!("DIST", "dist", G, dist), app!("PYTHON", ">>>", T, pys), app!("LINK", "⇒", S, link), app!("MEMORY", "MEM", S, memory), app!("SYSTEM", "SYS", S, system)];
static CG50: &[App] = &[app!("Run-Mat", "x÷√", B, run), app!("Stat", "stat", G, stat), app!("eAct", "note", O, notes), app!("Sheet", "sheet", G, sheet), app!("Graph", "graph", V, graph), app!("Dyna", "dyna", V, |_| Box::new(Exprs::new(Mode::Dyna))), app!("Table", "xf(x", V, |_| Box::new(Exprs::new(Mode::Table))), app!("Recur", "aₙ₊₁", B, |_| Box::new(Exprs::new(Mode::Rec))), app!("Conic", "conics", V, conics), app!("Equa", "aX=b", B, equa), app!("Program", "If…", S, progs), app!("Finance", "$%", O, tvm), app!("3DGraph", "3d", P, |_| Box::new(Exprs::new(Mode::D3))), app!("Geom", "geo", P, geometry), app!("ProbSim", "dice", O, mathbox), app!("Dist", "dist", G, dist), app!("Python", ">>>", T, pys), app!("Link", "⇒", S, link), app!("Memory", "MEM", S, memory), app!("System", "SYS", S, system)];
static CG100: &[App] = &[app!("Calc", "x÷√", B, run), app!("Graph", "graph", V, graph), app!("Table", "xf(x", V, |_| Box::new(Exprs::new(Mode::Table))), app!("Stat", "stat", G, stat), app!("Dist", "dist", G, dist), app!("Sheet", "sheet", G, sheet), app!("Equa", "aX=b", B, equa), app!("Recur", "aₙ₊₁", B, |_| Box::new(Exprs::new(Mode::Rec))), app!("Base-N", "10₂", T, |c| { if c.set.base == 0 { c.set.base = 10; } Box::new(Run { based: true, ..Run::new() }) }), app!("MathBox", "dice", O, mathbox), app!("Python", ">>>", T, pys), app!("Finance", "$%", O, tvm), app!("Program", "If…", S, progs), app!("Link", "⇒", S, link), app!("Memory", "MEM", S, memory), app!("Setting", "SYS", S, system)];
static CP400: &[App] = &[app!("Main", "a²+b", B, |c| Box::new(CasMain::new(c))), app!("eAct", "note", O, notes), app!("Stats", "stat", G, stat), app!("Sheet", "sheet", G, sheet), app!("Graph", "graph", V, graph), app!("3DGraph", "3d", P, |_| Box::new(Exprs::new(Mode::D3))), app!("Geom", "geo", P, geometry), app!("Conics", "conics", V, conics), app!("DiffEq", "slope", V, |_| Box::new(Exprs::new(Mode::Ode))), app!("Solver", "x=?", B, |_| Box::new(Exprs::new(Mode::NumSolve))), app!("Seq", "aₙ₊₁", B, |_| Box::new(Exprs::new(Mode::Rec))), app!("Finance", "$%", O, tvm), app!("Program", "If…", S, progs), app!("Dist", "dist", G, dist), app!("NumCalc", "x÷√", B, run), app!("Python", ">>>", T, pys), app!("Comm", "⇒", S, link), app!("Memory", "MEM", S, memory), app!("System", "SYS", S, system)];
pub fn apps(m: Model) -> &'static [App] { match m { Model::Mono => GIII, Model::Color => CG50, Model::Wiz => CG100, Model::Cas => CP400 } }

// ───────────── RUN-MAT ─────────────
struct Run { ed: Edit, sel: Option<usize>, last: Option<(Value, u8)>, based: bool, init: bool }
impl Run { fn new() -> Run { Run { ed: Edit::default(), sel: None, last: None, based: false, init: false } } }
/// Draws history with the input line last; keeps the selection or the input in view.
fn history(fb: &mut Fb, h: &[(Row, Row)], sel: Option<usize>, ed: &mut Edit, b: bool, ac: u32) {
    let lim = fb.h - 11; let eh = cell::height(&ed.row).max(8);
    let hh = |i: usize| cell::height(&h[i].0).max(8) + cell::height(&h[i].1).max(8) + 4;
    let anchor = sel.map(|s| s / 2);
    let mut first = h.len(); let mut used = if anchor.is_none() { eh + 2 } else { 0 }; let end = anchor.map_or(h.len(), |a| a + 1);
    while first > 0 { let i = first - 1; if i >= end { first = i; continue; } if used + hh(i) > lim - 2 { break; } used += hh(i); first = i; }
    let first = first.min(end); let first = if first == end && anchor.is_some() { end - 1 } else { first };
    let mut y = 2;
    for i in first..h.len() {
        let (a, r) = &h[i]; let (ha, hr) = (cell::height(a).max(8), cell::height(r).max(8)); if y + ha + hr > lim + 6 && i > first { return; }
        for k in 0..2 { let (row, hh) = if k == 0 { (a, ha) } else { (r, hr) }; let w = cell::row_width(row); let x = if k == 0 { 1 } else { (W - 3 - w).max(1) }; let on = sel == Some(2 * i + k); if on { fb.fill(x - 1, y - 1, w + 2, hh + 1, ac); } cell::draw(fb, row, x, y, if on { BG } else { INK }); y += hh + 1; }
        y += 2;
    }
    if y + 8 <= lim + 2 { ed.draw(fb, 1, y, W - 4, b && sel.is_none()); }
}
fn base_eval(s: &str, base: u8, ans: i32) -> Res<i32> {
    struct Q<'a> { s: &'a str, b: u32, ans: i32 }
    impl Q<'_> {
        fn eat(&mut self, k: &str) -> bool { self.s = self.s.trim_start(); if let Some(x) = self.s.strip_prefix(k) { self.s = x; true } else { false } }
        fn or(&mut self) -> Res<i32> { let mut a = self.and()?; loop { if self.eat("xnor") { a = !(a ^ self.and()?) } else if self.eat("xor") { a ^= self.and()? } else if self.eat("or") { a |= self.and()? } else { return Ok(a) } } }
        fn and(&mut self) -> Res<i32> { let mut a = self.sum()?; while self.eat("and") { a &= self.sum()? } Ok(a) }
        fn sum(&mut self) -> Res<i32> { let mut a = self.mul()?; loop { if self.eat("+") { a = a.checked_add(self.mul()?).ok_or(Err::Math)? } else if self.eat("-") { a = a.checked_sub(self.mul()?).ok_or(Err::Math)? } else { return Ok(a) } } }
        fn mul(&mut self) -> Res<i32> { let mut a = self.un()?; loop { if self.eat("×") { a = a.checked_mul(self.un()?).ok_or(Err::Math)? } else if self.eat("÷") { a = a.checked_div(self.un()?).ok_or(Err::Math)? } else { return Ok(a) } } }
        fn un(&mut self) -> Res<i32> { if self.eat("Neg") || self.eat("⁻") { return Ok(self.un()?.wrapping_neg()); } if self.eat("Not") { return Ok(!self.un()?); } if self.eat("(") { let v = self.or()?; if !self.eat(")") && !self.s.trim().is_empty() { return Err(Err::Syntax); } return Ok(v); } if self.eat("Ans") { return Ok(self.ans); }
            let mut b = self.b; for (k, x) in [("d", 10), ("h", 16), ("b", 2), ("o", 8)] { if self.eat(k) { b = x; break; } } self.s = self.s.trim_start(); let n = self.s.chars().take_while(|c| c.is_ascii_digit() || ('A'..='F').contains(c)).count(); if n == 0 { return Err(Err::Syntax); } let t = &self.s[..n]; self.s = &self.s[n..]; let v = i64::from_str_radix(t, b).map_err(|_| Err::Syntax)?; if b == 10 { i32::try_from(v).map_err(|_| Err::Math) } else { u32::try_from(v).map(|x| x as i32).map_err(|_| Err::Math) } }
    }
    let mut q = Q { s, b: base as u32, ans }; let v = q.or()?; if q.s.trim().is_empty() { Ok(v) } else { Err(Err::Syntax) }
}
fn base_fmt(v: i32, b: u8) -> String { match b { 16 => format!("{v:08X}"), 2 => { let t = format!("{:016b}", v); if t.len() > 16 { format!("{v:032b}") } else { t } } 8 => format!("{v:011o}"), _ => v.to_string() } }
const DO: &[M] = &[M { l: "d", a: menus::A::Ins("d") }, M { l: "h", a: menus::A::Ins("h") }, M { l: "b", a: menus::A::Ins("b") }, M { l: "o", a: menus::A::Ins("o") }];
const LOG: &[M] = &[M { l: "Neg", a: menus::A::Ins("Neg ") }, M { l: "Not", a: menus::A::Ins("Not ") }, M { l: "and", a: menus::A::Ins("and") }, M { l: "or", a: menus::A::Ins("or") }, M { l: "xor", a: menus::A::Ins("xor") }, M { l: "xnor", a: menus::A::Ins("xnor") }];
impl Run {
    fn exec(&mut self, c: &mut Ctx, dec: bool) -> Act {
        if self.ed.is_empty() { return Act::None; }
        let src = self.ed.row.src();
        if c.set.base > 0 { let a = c.ans.real().unwrap_or(0.0) as i32; return fail(base_eval(&src, c.set.base, a), |v| { c.ans = Value::N(r(v as f64)); c.history.push((self.ed.row.clone(), Row::text(&base_fmt(v, c.set.base)))); self.last = None; self.ed = Edit::new(Row::default(), false); Act::None }); }
        let mut res: Res<Value> = Err(Err::Syntax);
        let parts = crate::parser::split_top(&src, ':');
        for p in &parts { res = c.exec(p); if res.is_err() { break; } }
        match res {
            Ok(v) => { let out = format::result(&v, &c.set, c.unit(), dec); c.history.push((self.ed.row.clone(), out)); if c.history.len() > 60 { c.history.remove(0); } self.last = Some((v, dec as u8)); self.ed = Edit::new(Row::default(), c.set.math_io); Act::None }
            // Program commands also work here, one line at a time.
            Err(Err::Syntax) if src.starts_with(|c: char| c.is_ascii_uppercase()) && src.contains(' ') => { let t = Vm::new("RUN", &src).batch(c, &[]); let ok = !t.iter().any(|l| l.starts_with("Syntax")); if ok { c.history.push((self.ed.row.clone(), Row::text(&t.last().cloned().unwrap_or("Done".into())))); self.ed = Edit::new(Row::default(), c.set.math_io); Act::None } else { Act::Fail(Err::Syntax) } }
            Err(e) => Act::Fail(e),
        }
    }
}
impl Screen for Run {
    fn edit(&mut self) -> Option<&mut Edit> { Some(&mut self.ed) }
    fn soft(&self, c: &Ctx) -> Vec<String> { if c.set.base > 0 { return st(&["d~o", "LOG", "▸Dec", "▸Hex", "▸Bin", "▸Oct"]); } if c.set.math_io { st(&["JUMP", "DEL-A", "▸MAT", "MATH", "▸DMS", "▸Rec"]) } else { st(&["JUMP", "DEL-A", "▸MAT", "MATH", "▸DMS", "▸Rec"]) } }
    fn insert(&mut self, c: &mut Ctx, s: &str) -> bool {
        self.sel = None; self.ed.math = c.set.math_io && c.set.base == 0;
        if self.ed.is_empty() && c.set.base < 16 && ["+", "-", "×", "÷", "^", "²", "³", "⁻¹", "!", "%", "→", "nPr", "nCr", "⌟", "ˣ√"].contains(&s) { self.ed.insert("Ans"); }
        self.ed.insert(s); true
    }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) { if !self.init { self.init = true; self.ed.math = c.set.math_io; if c.set.base > 0 && !self.based { self.based = true; } } if c.set.base > 0 { fb.right(W - 1, 1, match c.set.base { 16 => "Hex", 2 => "Bin", 8 => "Oct", _ => "Dec" }, GREY); } history(fb, &c.history, self.sel, &mut self.ed, b, accent(c)); if c.history.is_empty() && self.ed.is_empty() { fb.right(W - 2, fb.h - 20, match c.set.angle { Angle::Deg => "Deg", Angle::Rad => "Rad", Angle::Gra => "Gra" }, GREY); } }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        let n = c.history.len() * 2;
        if c.set.base > 0 { if let K::F(i) = k { match i { 0 => return Act::Soft(DO), 1 => return Act::Soft(LOG), i => { c.set.base = [10, 16, 2, 8][i - 2]; if let (Some(h), Ok(a)) = (c.history.last_mut(), c.ans.real()) { h.1 = Row::text(&base_fmt(a as i32, c.set.base)); } return Act::None; } } } }
        if let Some(s) = self.sel {
            match k {
                K::Up => self.sel = Some(s.saturating_sub(1)), K::Down => self.sel = if s + 1 < n { Some(s + 1) } else { None },
                K::Exe | K::Left | K::Right => { let (a, b) = c.history[s / 2].clone(); let row = if s % 2 == 0 { a } else { b }; self.sel = None; for it in row.0 { match it { cell::Item::T(t) => { let t = if t == "-" { "⁻".into() } else { t }; self.ed.math = c.set.math_io; for x in Row::from_src(&t).0 { if let cell::Item::T(x) = x { self.ed.insert_raw(cell::Item::T(x)); } } } x => self.ed.insert_raw(x) } } }
                K::Del => { c.history.remove(s / 2); self.sel = if c.history.is_empty() { None } else { Some(s.min(c.history.len() * 2 - 1)) }; }
                K::Clip => { let h = &c.history[s / 2]; return Act::Copy(if s % 2 == 0 { h.0.src() } else { h.1.src() }); } K::Exit | K::Ac => self.sel = None,
                K::Touch(..) => self.sel = None, _ => return Act::Pass,
            }
            return Act::None;
        }
        match k {
            K::Exe => return self.exec(c, false), K::Approx => return self.exec(c, true),
            K::Left => { if self.ed.is_empty() && n > 0 { let h = c.history.last().unwrap().0.clone(); self.ed = Edit::new(h, c.set.math_io); } else { self.ed.left(); } }
            K::Right => { if self.ed.is_empty() && n > 0 { let h = c.history.last().unwrap().0.clone(); self.ed = Edit::new(h, c.set.math_io); self.ed.home(); } else { self.ed.right(); } }
            K::Up => if !self.ed.vert(true) && n > 0 { self.sel = Some(n - 1) }, K::Down => { self.ed.vert(false); }
            K::Del => self.ed.del(), K::Undo => self.ed.undo(), K::Ac => { self.ed.clear(); self.ed.math = c.set.math_io; }
            K::Sd | K::SdMix => { let un = c.unit(); if !self.ed.is_empty() { return self.exec(c, true); } if let (Some((v, m)), Some(h)) = (&mut self.last, c.history.last_mut()) { let mut s = c.set.clone(); if *k == K::SdMix { c.set.frac_mixed = !c.set.frac_mixed; s = c.set.clone(); s.math_io = true; *m = 1; } if *m == 1 { s.math_io = true; } *m ^= 1; h.1 = format::result(v, &s, un, *m == 1); } }
            K::Clip => return Act::Copy(self.ed.row.src()),
            K::F(0) => { if n > 0 { self.sel = Some(0) } } K::F(1) => { c.history.clear(); } K::F(2) => return Act::Push(matlist(c, false)), K::F(3) => return Act::Soft(menus::MATH),
            K::F(4) => { if let (Some((v, _)), Some(h)) = (&self.last, c.history.last_mut()) { if let Ok(x) = v.real() { h.1 = Row::text(&format::dms(x)); } } }
            K::F(5) => { let un = c.unit(); if let (Some((v, _)), Some(h)) = (&self.last, c.history.last_mut()) { let mut s = c.set.clone(); s.cplx = if h.1.src().contains('∠') { Cplx::Rect } else { Cplx::Polar }; h.1 = format::result(v, &s, un, true); } }
            K::Touch(_, _) => if n > 0 { self.sel = Some(n - 1) },
            _ => return Act::Pass,
        }
        Act::None
    }
}

// ───────────── Main (CAS) ─────────────
struct CasMain { ed: Edit, sel: Option<usize>, env: BTreeMap<String, cas::E>, dec: bool }
impl CasMain {
    fn new(c: &Ctx) -> CasMain { let mut env = BTreeMap::new(); for (k, v) in &c.cas_env { if let Ok(e) = cas::run(v, &mut BTreeMap::new(), true) { env.insert(k.clone(), e); } } CasMain { ed: Edit::new(Row::default(), true), sel: None, env, dec: false } }
    fn exec(&mut self, c: &mut Ctx, dec: bool) -> Act {
        if self.ed.is_empty() { return Act::None; }
        let s = self.ed.row.src();
        let u = c.unit(); let deg = c.set.angle != Angle::Rad && ["sin", "cos", "tan"].iter().any(|k| s.contains(k));
        let s2 = if deg { // the CAS works in radians; scale arguments for other angle units
            let k = if c.set.angle == Angle::Deg { "π/180" } else { "π/200" }; let _ = u; let mut o = s.clone(); for f in ["sin", "cos", "tan"] { o = o.replace(&format!("{f} "), &format!("{f}")); o = o.replace(&format!("{f}("), &format!("{f}({k}×(")); } let mut out = String::new(); let mut st: Vec<bool> = vec![]; let mark = format!("({k}×("); let mut i = 0; while i < o.len() { if o[i..].starts_with(&mark) { out += &mark; st.push(false); st.push(true); i += mark.len(); continue; } let ch = o[i..].chars().next().unwrap(); if ch == '(' { st.push(false) } else if ch == ')' { if st.pop() == Some(true) { out.push(')'); st.pop(); } } out.push(ch); i += ch.len_utf8(); } out } else { s };
        fail(cas::run(&s2, &mut self.env, c.set.cplx != Cplx::Real), |e| { let e = if dec || self.dec { cas::numeric(&e) } else { e }; c.cas_env = self.env.iter().map(|(k, v)| (k.clone(), cas::show(v))).collect(); c.cas_hist.push((self.ed.row.clone(), cas::row(&e))); if c.cas_hist.len() > 50 { c.cas_hist.remove(0); } self.ed = Edit::new(Row::default(), true); Act::None })
    }
}
impl Screen for CasMain {
    fn edit(&mut self) -> Option<&mut Edit> { Some(&mut self.ed) }
    fn optn(&self) -> &'static [M] { menus::ACTION }
    fn soft(&self, _c: &Ctx) -> Vec<String> { st(&["Actn", "y", "z", "t", "a", if self.dec { "Deci" } else { "Stand" }, "MATH", ",", "|", "'", "b", "=", "∞", "Clear"]) }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool { self.sel = None; let s = match s { "X" => "x", "ln " => "ln(", "sin " => "sin(", "cos " => "cos(", "tan " => "tan(", "sin⁻¹" => "sin⁻¹(", "cos⁻¹" => "cos⁻¹(", "tan⁻¹" => "tan⁻¹(", "log " => "log(", s => s }; let lower; let s = if s.len() == 1 && s.chars().all(|c| c.is_ascii_uppercase()) { lower = s.to_lowercase(); &lower } else { s }; if self.ed.is_empty() && ["+", "-", "×", "÷", "^", "²", "→", "⌟"].contains(&s) { self.ed.insert("ans"); } self.ed.insert(s); true }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) { history(fb, &c.cas_hist, self.sel, &mut self.ed, b, accent(c)); }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        let n = c.cas_hist.len() * 2;
        if let Some(s) = self.sel { match k { K::Up => self.sel = Some(s.saturating_sub(1)), K::Down => self.sel = if s + 1 < n { Some(s + 1) } else { None }, K::Exe | K::Left | K::Right => { let (a, b) = c.cas_hist[s / 2].clone(); self.sel = None; for x in if s % 2 == 0 { a } else { b }.0 { self.ed.insert_raw(x); } } K::Del => { c.cas_hist.remove(s / 2); self.sel = None; } K::Clip => { let h = &c.cas_hist[s / 2]; return Act::Copy(if s % 2 == 0 { h.0.src() } else { h.1.src() }); } K::Exit | K::Ac | K::Touch(..) => self.sel = None, _ => return Act::Pass } return Act::None; }
        match k {
            K::Exe => return self.exec(c, false), K::Approx => return self.exec(c, true),
            K::Left => { if self.ed.is_empty() && n > 0 { self.ed = Edit::new(c.cas_hist.last().unwrap().0.clone(), true); } else { self.ed.left(); } } K::Right => { self.ed.right(); } K::Up => if !self.ed.vert(true) && n > 0 { self.sel = Some(n - 1) }, K::Down => { self.ed.vert(false); }
            K::Del => self.ed.del(), K::Undo => self.ed.undo(), K::Ac => self.ed.clear(), K::Clip => return Act::Copy(self.ed.row.src()),
            K::Sd => { if !self.ed.is_empty() { return self.exec(c, true); } if let (Some(h), Some(e)) = (c.cas_hist.last_mut(), self.env.get("ans")) { let d = cas::row(&cas::numeric(e)); h.1 = if h.1 == d { cas::row(e) } else { d }; } }
            K::F(0) => return Act::Soft(menus::ACTION), K::F(5) => self.dec = !self.dec, K::F(6) => return Act::Soft(menus::MATH), K::F(13) => { c.cas_hist.clear(); }
            K::F(i) if *i < 13 => { let s = self.soft(c)[*i].clone(); self.insert(c, &s); }
            K::Touch(..) => if n > 0 { self.sel = Some(n - 1) }, _ => return Act::Pass,
        }
        Act::None
    }
}

// ───────────── Matrices ─────────────
fn matlist(_c: &Ctx, vct: bool) -> D {
    let nm = if vct { "Vct" } else { "Mat" };
    let list = move |c: &Ctx| -> Vec<String> { (0..26).map(|i| { let m = if vct { &c.vcts[i] } else { &c.mats[i] }; format!("{nm} {}  :{}", (b'A' + i as u8) as char, if m.rows == 0 { "None".into() } else { format!("{}×{}", m.rows, m.cols) }) }).collect() };
    Box::new(Pick::new(if vct { "Vector" } else { "Matrix" }, vec![], &["EDIT", "DEL", "DEL-A", "DIM", "", "M/V"], move |c, i, k| {
        let store = if vct { &mut c.vcts } else { &mut c.mats };
        match k {
            0 if store[i].rows > 0 => { let m = store[i].clone(); Act::Push(Box::new(MatEd::new(&format!("{nm} {}", (b'A' + i as u8) as char), m, true, move |c, m, _| { if vct { c.vcts[i] = m.clone() } else { c.mats[i] = m.clone() } Act::None }, &[]))) }
            0 | 3 => { let (a, b) = if store[i].rows > 0 { (store[i].rows, store[i].cols) } else if vct { (1, 3) } else { (2, 2) }; Act::Push(Box::new(Form::new("Dimension m×n", vec![crate::ui::nm("m", a as f64), crate::ui::nm("n", b as f64)], &["OK"], move |c, v, _| { let (m, n) = (v[0], v[1]); if !(1.0..=99.0).contains(&m) || !(1.0..=99.0).contains(&n) || (vct && m != 1.0 && n != 1.0) { return Act::Fail(Err::Dim); } if vct { c.vcts[i].resize(m as usize, n as usize) } else { c.mats[i].resize(m as usize, n as usize) } Act::Pop }))) }
            1 => { store[i] = Mat::default(); Act::None } 2 => confirm(if vct { "Delete all vectors?" } else { "Delete all matrices?" }, move |c| { if vct { c.vcts.iter_mut().for_each(|m| *m = Mat::default()) } else { c.mats.iter_mut().for_each(|m| *m = Mat::default()) } Act::Pop }),
            5 => Act::Replace(matlist(c, !vct)), _ => Act::None,
        }
    }).refresh(list))
}
type MatFn = Box<dyn Fn(&mut Ctx, &Mat, usize) -> Act>;
pub struct MatEd { t: String, m: Mat, cur: (usize, usize), top: usize, en: Entry, ops: bool, f: MatFn, sk: Vec<String>, heads: Vec<String> }
impl MatEd { pub fn new(t: &str, m: Mat, ops: bool, f: impl Fn(&mut Ctx, &Mat, usize) -> Act + 'static, sk: &[&str]) -> MatEd { MatEd { t: t.into(), heads: (1..=m.cols).map(|i| i.to_string()).collect(), m, cur: (0, 0), top: 0, en: Entry::default(), ops, f: Box::new(f), sk: st(sk) } } }
impl Screen for MatEd {
    fn soft(&self, _c: &Ctx) -> Vec<String> { if self.ops { st(&["SWAP", "×Rw", "×Rw+", "R-DEL", "R-INS", "R-ADD", "C-DEL", "C-INS", "C-ADD"]) } else { self.sk.clone() } }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool { self.en.insert(s) }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) {
        head(c, fb, &self.t); let vis = 4.min(self.m.cols); let j0 = self.cur.1.saturating_sub(vis - 1); let rows = ((fb.h - 9 - 30) / 9) as usize;
        if self.cur.0 < self.top { self.top = self.cur.0 } if self.cur.0 >= self.top + rows { self.top = self.cur.0 + 1 - rows; }
        let mut cols = vec![(String::new(), 20)]; cols.extend(self.heads.iter().skip(j0).take(vis).map(|h| (h.clone(), 42)));
        let (m, set, u) = (&self.m, &c.set, c.unit());
        grid(fb, 9, &cols, m.rows, self.top, Some((self.cur.0, self.cur.1 - j0 + 1)), accent(c), false, &mut |i, j| if j == 0 { (i + 1).to_string() } else { let z = m.at(i, j - 1 + j0); if z.im == 0.0 { short(z.re, set, 6) } else { let t = format::complex(z, set, u); clip(&t, 6) } });
        if m.rows > 0 { let z = m.at(self.cur.0, self.cur.1); fb.right(W - 2, fb.h - 19, &if z.im == 0.0 && set.math_io { format::exact(z.re, false).map(|r| r.src()).filter(|s| s.contains('÷') && s.len() < 40).map(|s| s.replace(['(', ')'], "").replace('÷', "/")).unwrap_or(format::num(z.re, set)) } else { format::complex(z, set, u) }, INK); }
        self.en.draw(fb, fb.h - 19, b);
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        if let Some(r) = self.en.key(c, k) { return match r { Ok(z) => { self.m.set(self.cur.0, self.cur.1, z); if self.cur.1 + 1 < self.m.cols { self.cur.1 += 1 } else if self.cur.0 + 1 < self.m.rows { self.cur = (self.cur.0 + 1, 0) } (self.f)(c, &self.m, 99) } Err(Err::Break) => Act::None, Err(e) => Act::Fail(e) }; }
        let (i, j) = self.cur; let (rr, cc) = (self.m.rows, self.m.cols);
        match k {
            K::Up => self.cur.0 = i.saturating_sub(1), K::Down => self.cur.0 = (i + 1).min(rr - 1), K::Left => self.cur.1 = j.saturating_sub(1), K::Right => self.cur.1 = (j + 1).min(cc - 1),
            K::Touch(x, y) => { let vis = 4.min(cc); let j0 = j.saturating_sub(vis - 1); let r0 = self.top + ((y - 18).max(0) / 9) as usize; if r0 < rr && *x > 20 { self.cur = (r0, (j0 + ((x - 20) / 42) as usize).min(cc - 1)); } }
            K::F(n) if self.ops => {
                let edit = |m: &Mat, row: bool, at: usize, ins: bool| -> Mat { let (r2, c2) = if row { (if ins { rr + 1 } else { rr - 1 }, cc) } else { (rr, if ins { cc + 1 } else { cc - 1 }) }; let mut o = Mat::new(r2, c2); for a in 0..r2 { for b in 0..c2 { let q = if row { a } else { b }; let src = if ins { if q == at { continue; } else if q > at { q - 1 } else { q } } else if q >= at { q + 1 } else { q }; o.set(a, b, if row { m.at(src, b) } else { m.at(a, src) }); } } o };
                match n {
                    0 | 1 | 2 => { let n = *n; let (t, f) = match n { 0 => ("Row Swap", vec![nm("m", 1.0), nm("n", 2.0)]), 1 => ("k×Row", vec![nm("k", 1.0), nm("m", 1.0)]), _ => ("k×Row m+n→n", vec![nm("k", 1.0), nm("m", 1.0), nm("n", 2.0)]) }; c.forms.insert("matop".into(), vec![]); return Act::Push(Box::new(Form::new(t, f, &["OK"], move |c, v, _| { let mut w = vec![n as f64]; w.extend_from_slice(v); c.forms.insert("matop".into(), w); Act::Pop }))); }
                    3 if rr > 1 => { self.m = edit(&self.m, true, i, false); self.cur.0 = i.min(rr - 2); } 4 => self.m = edit(&self.m, true, i, true), 5 => { self.m = edit(&self.m, true, i + 1, true); self.cur.0 += 1; }
                    6 if cc > 1 => { self.m = edit(&self.m, false, j, false); self.cur.1 = j.min(cc - 2); } 7 => self.m = edit(&self.m, false, j, true), 8 => { self.m = edit(&self.m, false, j + 1, true); self.cur.1 += 1; } _ => {}
                }
                self.heads = (1..=self.m.cols).map(|i| i.to_string()).collect(); return (self.f)(c, &self.m, 99);
            }
            K::F(n) => return (self.f)(c, &self.m, *n), K::Exe => { if !self.ops { return (self.f)(c, &self.m, 0); } self.cur.0 = (i + 1).min(rr - 1); }
            K::Exit => return Act::Pop, _ => return Act::Pass,
        }
        Act::None
    }
    fn tick(&mut self, c: &mut Ctx, _k: i32) -> Option<Act> { if !self.ops { return None; } if let Some(v) = c.forms.remove("matop") { if v.is_empty() { c.forms.insert("matop".into(), v); return None; } let ix = |k: usize| -> Option<usize> { let x = v[k]; if x >= 1.0 && x as usize <= self.m.rows { Some(x as usize - 1) } else { None } }; let ok = match v[0] as u8 { 0 => ix(1).zip(ix(2)).map(|(a, b)| self.m.swap(a, b)), 1 => ix(2).map(|a| for j in 0..self.m.cols { let z = self.m.at(a, j) * r(v[1]); self.m.set(a, j, z); }), _ => ix(2).zip(ix(3)).map(|(a, b)| for j in 0..self.m.cols { let z = self.m.at(b, j) + self.m.at(a, j) * r(v[1]); self.m.set(b, j, z); }) }; if ok.is_none() { return Some(Act::Fail(Err::Dim)); } return Some((self.f)(c, &self.m, 99)); } None }
}

// ───────────── Equations ─────────────
fn equa(_: &mut Ctx) -> D {
    Box::new(Pick::new("Equation", st(&["1:Simultaneous", "2:Polynomial", "3:Solver"]), &["SEL"], |c, i, _| match i {
        2 => Act::Push(Box::new(Exprs::new(Mode::NumSolve))),
        _ => { let _ = c; Act::Push(Box::new(Pick::new(if i == 0 { "Number Of Unknowns?" } else { "Degree?" }, (2..=6).map(|k| k.to_string()).collect(), &["SEL"], move |c, k, _| { let n = k + 2; let key = format!("eq{i}{n}"); let old = c.forms.get(&key).cloned().unwrap_or_default(); let (rr, cc) = if i == 0 { (n, n + 1) } else { (1, n + 1) }; let mut m = Mat::new(rr, cc); for (a, b) in m.d.iter_mut().zip(old.chunks(2)) { *a = cx(b[0], b[1]); }
            let mut e = MatEd::new(&if i == 0 { "aₙX+bₙY+…=dₙ".to_string() } else { format!("aX^{n}+bX^{}+…=0", n - 1) }, m, false, move |c, m, f| { c.forms.insert(key.clone(), m.d.iter().flat_map(|z| [z.re, z.im]).collect()); match f { 0 => if i == 0 { sim(c, m) } else { poly(c, m) }, 1 => { c.forms.remove(&key); Act::Pop } _ => Act::None } }, &["SOLV", "CLR"]);
            e.heads = (0..cc).map(|j| ((b'a' + j as u8) as char).to_string()).collect(); Act::Push(Box::new(e)) }))) }
    }))
}
fn show_c(z: C, c: &Ctx) -> String { let e = |x: f64| if c.set.math_io { format::exact(x, false).map(|r| r.src().replace("÷", "/")) } else { None }; if z.im == 0.0 { if let Some(s) = e(z.re) { let s = s.replace("((", "(").replace("))", ")"); return format!("{}  = {}", format::num(z.re, &c.set), if s.starts_with('(') && s.ends_with(')') && s.matches('(').count() == 2 { s.replace(['(', ')'], "") } else { s }); } } format::complex(z, &c.set, c.unit()) }
fn sim(c: &Ctx, m: &Mat) -> Act { match crate::equa::simultaneous(m) { crate::equa::Sim::One(v) => Act::Push(Box::new(Lines::new("Solution", v.iter().enumerate().map(|(i, z)| format!("{}={}", ["X", "Y", "Z", "T", "U", "V"][i], show_c(*z, c))).collect()).with(&["REPT"], |_, _| Act::Pop))), crate::equa::Sim::Infinite => Act::Msg("Infinitely Many Solutions".into()), _ => Act::Msg("No Solution".into()) } }
fn poly(c: &Ctx, m: &Mat) -> Act { fail(crate::equa::poly_roots(&m.d), |v| { let real = c.set.cplx == Cplx::Real; let mut l: Vec<(C, usize)> = vec![]; for z in v { if real && z.im != 0.0 { continue; } match l.iter_mut().find(|p| p.0 == z) { Some(p) => p.1 += 1, None => l.push((z, 1)) } } if l.is_empty() { return Act::Msg("No Real Roots".into()); } Act::Push(Box::new(Lines::new("Solution", l.iter().enumerate().map(|(i, (z, k))| format!("X{}={}{}", i + 1, show_c(*z, c), if *k > 1 { format!("  (×{k})") } else { String::new() })).collect()).with(&["REPT"], |_, _| Act::Pop))) }) }

// ───────────── Statistics ─────────────
struct ListEd { cur: (usize, usize), top: usize, left: usize, en: Entry }
pub fn sort_lists(c: &mut Ctx, ix: &[usize], up: bool) -> Res<()> { let k = c.lists.get(ix[0]).ok_or(Err::Arg)?.clone(); if k.is_empty() { return Err(Err::Undefined); } if ix.iter().any(|i| c.lists.get(*i).map_or(true, |l| l.len() != k.len())) { return Err(Err::Dim); } let mut o: Vec<usize> = (0..k.len()).collect(); o.sort_by(|a, b| { let q = k[*a].re.total_cmp(&k[*b].re); if up { q } else { q.reverse() } }); for i in ix { c.lists[*i] = o.iter().map(|j| c.lists[*i][*j]).collect(); } Ok(()) }
pub fn store_reg(c: &mut Ctx, o: &stats::Out) { for (k, v) in o { let n = match *k { "MSe" => "MSe".to_string(), k => format!("Reg_{k}") }; c.stat.insert(n, *v); } }
fn freq(c: &Ctx, f: f64) -> Option<Vec<f64>> { if f as usize == 0 { None } else { Some(c.reals(f as usize - 1)) } }
fn lists() -> Vec<String> { (1..=26).map(|i| format!("List{i}")).collect() }
fn lch(l: &str, i: usize) -> Fd { Fd { l: l.into(), v: Fv::Ch(lists(), i) } }
fn fch(l: &str, i: usize) -> Fd { let mut v = vec!["1".to_string()]; v.extend(lists()); Fd { l: l.into(), v: Fv::Ch(v, i) } }
const GT: [&str; 21] = ["Scat", "xy", "NPP", "Pie", "Hist", "Box", "Bar", "N·Dis", "Brkn", "ax+b", "a+bx", "Med", "X^2", "X^3", "X^4", "Log", "ae^bx", "ab^x", "Pwr", "Sin", "Lgst"];
/// Plots for statistical graph `i`, also setting the window automatically.
pub fn stat_plots(c: &mut Ctx, i: usize) -> Res<Vec<Plot>> {
    let g = c.sgraph[i].clone(); let x = c.reals(g.x); let y = c.reals(g.y); let f = freq(c, g.f as f64); let col = PENS[i];
    if x.is_empty() { return Err(Err::Undefined); }
    let paired = matches!(g.kind, 0 | 1) || g.kind >= 9;
    if paired && x.len() != y.len() { return Err(Err::Dim); }
    let mm = |v: &[f64]| (v.iter().cloned().fold(f64::MAX, f64::min), v.iter().cloned().fold(f64::MIN, f64::max));
    let mut win = |a: f64, b: f64, lo: f64, hi: f64| { let (dx, dy) = (if a == b { 1.0 } else { (b - a) * 0.08 }, if lo == hi { 1.0 } else { (hi - lo) * 0.12 }); let w = Win { xmin: a - dx, xmax: b + dx, xscl: scale(b - a), ymin: lo - dy, ymax: hi + dy, yscl: scale(hi - lo), ..c.win }; c.win = w; };
    let (a, b) = mm(&x);
    Ok(match g.kind {
        0 | 1 => { let (p, q) = mm(&y); win(a, b, p, q); vec![Plot::Pts { p: x.into_iter().zip(y).collect(), mark: g.mark, line: g.kind == 1, col }] }
        2 => { let mut s = x.clone(); s.sort_by(f64::total_cmp); let n = s.len() as f64; let z: Vec<f64> = (0..s.len()).map(|k| sp::inv_cdf((2.0 * k as f64 + 1.0) / (2.0 * n), f64::NEG_INFINITY, sp::norm_cdf)).collect::<Res<_>>()?; win(a, b, z[0], z[z.len() - 1]); vec![Plot::Pts { p: s.into_iter().zip(z).collect(), mark: g.mark, line: false, col }] }
        3 => { if x.len() > 12 || x.iter().any(|v| *v < 0.0) { return Err(Err::Range); } vec![Plot::Pie(x)] }
        4 | 8 => { let n = (x.len() as f64).sqrt().ceil().clamp(5.0, 15.0); let st = scale((b - a).max(1e-9)) * 1.0; let st = if (b - a) / st > 2.0 * n { st * 2.0 } else if (b - a) / st < 4.0 { st / 2.0 } else { st }; let x0 = (a / st).floor() * st; let k = ((b - x0) / st).floor() as usize + 1; let mut h = vec![0.0; k]; for (j, v) in x.iter().enumerate() { let q = (((v - x0) / st + 1e-9) as usize).min(k - 1); h[q] += f.as_ref().map_or(1.0, |f| f.get(j).copied().unwrap_or(0.0)); } let top = h.iter().cloned().fold(0.0, f64::max); win(x0, x0 + st * k as f64, 0.0, top); if g.kind == 4 { vec![Plot::Bars { p: h.iter().enumerate().map(|(j, v)| (x0 + st * j as f64, x0 + st * (j + 1) as f64, *v)).collect(), col }] } else { vec![Plot::Pts { p: h.iter().enumerate().map(|(j, v)| (x0 + st * (j as f64 + 0.5), *v)).collect(), mark: 2, line: true, col }] } }
        5 => { let q = stats::quartiles(&x, f.as_deref())?; win(a, b, 0.0, 1.0); vec![Plot::Hbox(q, 30.0 + 28.0 * i as f64, col)] }
        6 => { let top = mm(&x).1.max(0.0); win(0.5, x.len() as f64 + 0.5, a.min(0.0), top); vec![Plot::Bars { p: x.iter().enumerate().map(|(j, v)| (j as f64 + 0.7, j as f64 + 1.3, *v)).collect(), col }] }
        7 => { let o = stats::one_var(&x, f.as_deref())?; let g = |k: &str| o.iter().find(|p| p.0 == k).unwrap().1; let (m, s) = (g("x̄"), g("σx")); if s == 0.0 { return Err(Err::Math); } win(m - 3.5 * s, m + 3.5 * s, 0.0, sp::norm_pdf(0.0) / s); vec![fun(c, &format!("NormPD(X,{},{})", format::plain(s), format::plain(m)), FKind::Y, col)?] }
        k => { let rg = Reg::ALL[k as usize - 9]; let (q, o) = stats::regress(rg, &x, &y, f.as_deref())?; store_reg(c, &o); let (p, z) = mm(&y); let dx = (b - a) * 0.08; let dy = (z - p).max(1e-9) * 0.12; c.win = Win { xmin: a - dx, xmax: b + dx, xscl: scale(b - a), ymin: p - dy, ymax: z + dy, yscl: scale(z - p), ..c.win }; vec![Plot::Pts { p: x.into_iter().zip(y).collect(), mark: g.mark, line: false, col }, fun(c, &rg.expr(&q), FKind::Y, col)?] }
    })
}
fn scale(span: f64) -> f64 { if span <= 0.0 { return 1.0; } let p = 10f64.powf((span / 5.0).log10().floor()); let m = span / 5.0 / p; p * if m > 5.0 { 10.0 } else if m > 2.0 { 5.0 } else if m > 1.0 { 2.0 } else { 1.0 } }
struct StatView { v: View, i: usize }
impl Screen for StatView {
    fn soft(&self, c: &Ctx) -> Vec<String> { let s = self.v.soft(c); if !s.is_empty() { return s; } let mut v = vec!["1VAR".to_string()]; if matches!(c.sgraph[self.i].kind, 0 | 1) || c.sgraph[self.i].kind >= 9 { v = GT[9..].iter().map(|s| s.to_string()).collect(); v.push("2VAR".into()); } v }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) { self.v.draw(c, fb, b) }
    fn insert(&mut self, c: &mut Ctx, s: &str) -> bool { self.v.insert(c, s) }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        if let (K::F(j), true) = (k, self.v.soft(c).is_empty()) {
            let g = c.sgraph[self.i].clone(); let (x, y, f) = (c.reals(g.x), c.reals(g.y), freq(c, g.f as f64));
            if self.soft(c).len() == 1 { return fail(stats::one_var(&x, f.as_deref()), |o| { put(c, &o); Act::Push(Box::new(Lines::out("1-Variable", &o, c))) }); }
            if *j == 12 { return fail(stats::two_var(&x, &y, f.as_deref()), |o| { put(c, &o); Act::Push(Box::new(Lines::out("2-Variable", &o, c))) }); }
            if *j < 12 { let rg = Reg::ALL[*j]; let i = self.i; return reg_result(c, rg, &x, &y, f.as_deref(), Some(i)); }
            return Act::None;
        }
        self.v.key(c, k)
    }
    fn tick(&mut self, c: &mut Ctx, k: i32) -> Option<Act> { if c.tmp.remove("drawreg").is_some() { let s = c.strs[18].clone(); if let Ok(p) = fun(c, &s, FKind::Y, RED) { self.v.plots.retain(|p| !matches!(p, Plot::Fun { .. })); self.v.plots.push(p); } return Some(Act::None); } self.v.tick(c, k) }
}
fn put(c: &mut Ctx, o: &stats::Out) { for (k, v) in o { c.stat.insert(k.to_string(), *v); } }
fn reg_result(c: &mut Ctx, rg: Reg, x: &[f64], y: &[f64], f: Option<&[f64]>, draw: Option<usize>) -> Act {
    fail(stats::regress(rg, x, y, f), |(k, o)| { store_reg(c, &o); if let Ok(t) = stats::two_var(x, y, f) { put(c, &t); } let mut l = vec![rg.formula().to_string()]; l.extend(o.iter().map(|(k, v)| format!(" {k}{}={}", " ".repeat(3 - width(k).min(3) as usize), format::num(*v, &c.set)))); let e = rg.expr(&k); Act::Push(Box::new(Lines::new(rg.label(), l).with(if draw.is_some() { &["COPY", "DRAW"] } else { &["COPY"] }, move |c, i| if i == 0 { match c.funcs.iter().position(|f| f.a.is_empty()) { Some(j) => { c.funcs[j].a = Row::from_src(&e); c.funcs[j].kind = FKind::Y; c.funcs[j].on = true; Act::Msg(format!("Copied to Y{}", j + 1)) } None => Act::Msg("Graph list is full".into()) } } else { c.strs[18] = e.clone(); c.tmp.insert("drawreg", 1.0); Act::Pop }))) })
}
fn stat_graph(c: &mut Ctx, ix: &[usize]) -> Act { let mut p = vec![]; let mut w: Option<Win> = None; for i in ix { match stat_plots(c, *i) { Ok(v) => { p.extend(v); let n = c.win; w = Some(match w { None => n, Some(o) => Win { xmin: o.xmin.min(n.xmin), xmax: o.xmax.max(n.xmax), ymin: o.ymin.min(n.ymin), ymax: o.ymax.max(n.ymax), ..n } }); } Err(e) => return Act::Fail(e) } } if let Some(w) = w { c.win = w; } Act::Push(Box::new(StatView { v: View::new(p), i: ix[0] })) }
fn stat_set(i: usize) -> Act { fn mk(c: &Ctx, i: usize) -> Form { let g = &c.sgraph[i]; let k: Vec<&str> = GT.to_vec(); Form::new(&format!("StatGraph{}", i + 1), vec![ch("Graph Type", &k, g.kind as usize), lch("XList", g.x), lch("YList", g.y), fch("Frequency", g.f), ch("Mark Type", &["□", "×", "·"], g.mark as usize), ch("Draw", &["On", "Off"], !g.on as usize)], &["OK"], move |c, v, _| { c.sgraph[i] = SGraph { kind: v[0] as u8, x: v[1] as usize, y: v[2] as usize, f: v[3] as usize, mark: v[4] as u8, on: v[5] == 0.0 }; Act::Pop }) } Act::Push(Box::new(Pick::new("Set Graph", st(&["1:GPH1", "2:GPH2", "3:GPH3"]), &["SEL"], move |c, j, _| Act::Push(Box::new(mk(c, j)))))).also(i) }
impl Act { fn also(self, _: usize) -> Act { self } }
impl Screen for ListEd {
    fn soft(&self, _c: &Ctx) -> Vec<String> { st(&["GRPH", "CALC", "TEST", "INTR", "DIST", "SRT-A", "SRT-D", "DEL", "DEL-A", "INS", "TOP", "BTM", "SUB"]) }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool { self.en.insert(s) }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) {
        let rows = ((fb.h - 30) / 9) as usize; if self.cur.1 < self.left { self.left = self.cur.1 } if self.cur.1 >= self.left + 4 { self.left = self.cur.1 - 3; } if self.cur.0 < self.top { self.top = self.cur.0 } if self.cur.0 >= self.top + rows { self.top = self.cur.0 + 1 - rows; }
        let mut cols = vec![(String::new(), 20)]; for j in self.left..self.left + 4 { let n = &c.list_names[j]; cols.push((if n.is_empty() { format!("List{}", j + 1) } else { clip(n, 6) }, 42)); }
        let n = c.lists[self.left..self.left + 4].iter().map(|l| l.len()).max().unwrap_or(0).max(self.cur.0) + 1; let (l, set, u, lf) = (&c.lists, &c.set, c.unit(), self.left);
        grid(fb, 0, &cols, n, self.top, Some((self.cur.0, self.cur.1 - lf + 1)), accent(c), false, &mut |i, j| if j == 0 { (i + 1).to_string() } else { match l[lf + j - 1].get(i) { Some(z) if z.im == 0.0 => short(z.re, set, 6), Some(z) => clip(&format::complex(*z, set, u), 6), None => String::new() } });
        if let Some(z) = l[self.cur.1].get(self.cur.0) { fb.right(W - 2, fb.h - 19, &format::complex(*z, set, u), INK); } self.en.draw(fb, fb.h - 19, b);
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        if let (K::Exe, Some(e)) = (k, &self.en.ed) { let s = e.row.src(); if s.contains('{') || s.contains("List") || s.contains("Seq") { return match c.eval_str(&s) { Ok(Value::L(v)) => { c.lists[self.cur.1] = v; self.en.ed = None; Act::None } Ok(_) => Act::Fail(Err::Type), Err(e) => Act::Fail(e) }; } }
        if let Some(r) = self.en.key(c, k) { return match r { Ok(z) => { let l = &mut c.lists[self.cur.1]; if self.cur.0 < l.len() { l[self.cur.0] = z } else { l.push(z); self.cur.0 = l.len() - 1; } self.cur.0 += 1; Act::None } Err(Err::Break) => Act::None, Err(e) => Act::Fail(e) }; }
        let len = c.lists[self.cur.1].len();
        match k {
            K::Up => self.cur.0 = self.cur.0.saturating_sub(1), K::Down => self.cur.0 = (self.cur.0 + 1).min(len), K::Left => { self.cur.1 = self.cur.1.saturating_sub(1); self.cur.0 = self.cur.0.min(c.lists[self.cur.1].len()); } K::Right => { self.cur.1 = (self.cur.1 + 1).min(25); self.cur.0 = self.cur.0.min(c.lists[self.cur.1].len()); }
            K::Touch(x, y) => { if *x > 20 { self.cur.1 = (self.left + ((x - 20) / 42) as usize).min(self.left + 3).min(25); self.cur.0 = (self.top + ((y - 9).max(0) / 9) as usize).min(c.lists[self.cur.1].len()); } }
            K::Del => { if self.cur.0 < len { c.lists[self.cur.1].remove(self.cur.0); } }
            K::F(0) => return Act::Push(Box::new(Pick::new("Graph", st(&["1:GPH1", "2:GPH2", "3:GPH3", "4:Selected graphs", "5:SET (type and lists)"]), &["SEL"], |c, i, _| match i { 0..=2 => stat_graph(c, &[i]), 3 => { let v: Vec<usize> = (0..3).filter(|i| c.sgraph[*i].on).collect(); if v.is_empty() { Act::Msg("No graph is On".into()) } else { stat_graph(c, &v) } } _ => stat_set(0) }))),
            K::F(1) => return Act::Push(Box::new(Form::new("Calculation", vec![lch("XList", 0), lch("YList", 1), fch("Freq", 0)], &["1VAR", "2VAR", "REG"], |c, v, i| { let (x, y, f) = (c.reals(v[0] as usize), c.reals(v[1] as usize), freq(c, v[2])); match i { 0 => fail(stats::one_var(&x, f.as_deref()), |o| { put(c, &o); Act::Push(Box::new(Lines::out("1-Variable", &o, c))) }), 1 => fail(stats::two_var(&x, &y, f.as_deref()), |o| { put(c, &o); Act::Push(Box::new(Lines::out("2-Variable", &o, c))) }), 2 => Act::Push(Box::new(Pick::new("Regression", Reg::ALL.iter().map(|r| r.label().to_string()).collect(), &["EXE"], move |c, i, _| reg_result(c, Reg::ALL[i], &x, &y, f.as_deref(), None)))), _ => Act::None } }).keep(c, "calcset"))),
            K::F(2) => return tests(), K::F(3) => return intervals(), K::F(4) => return Act::Push(dist(c)),
            K::F(i @ (5 | 6)) => { let up = *i == 5; let l = self.cur.1; return Act::Push(Box::new(Form::new("Sort", vec![lch("Base list", l), fch("2nd list", 0), fch("3rd list", 0)], &["OK"], move |c, v, _| { let mut ix = vec![v[0] as usize]; for k in &v[1..] { if *k > 0.0 { ix.push(*k as usize - 1); } } fail(sort_lists(c, &ix, up), |_| Act::Pop) }))); }
            K::F(7) => { if self.cur.0 < len { c.lists[self.cur.1].remove(self.cur.0); } } K::F(8) => { let l = self.cur.1; return confirm(&format!("Delete List {}?", l + 1), move |c| { c.lists[l].clear(); Act::Pop }); } K::F(9) => { if self.cur.0 <= len { c.lists[self.cur.1].insert(self.cur.0, r(0.0)); } } K::F(10) => self.cur.0 = 0, K::F(11) => self.cur.0 = len,
            K::F(12) => { let l = self.cur.1; let old = c.list_names[l].clone(); return ask("List name (8 characters)", &old, move |c, s| { c.list_names[l] = s.chars().take(8).collect(); Act::Pop }); }
            K::Exe => self.cur.0 = (self.cur.0 + 1).min(len), K::Exit => return Act::Pop, _ => return Act::Pass,
        }
        Act::None
    }
}
fn tail(v: f64) -> Tail { [Tail::Ne, Tail::Lt, Tail::Gt][v as usize] }
fn result(c: &mut Ctx, t: &str, o: Res<stats::Out>) -> Act { fail(o, |o| if o.iter().take(2).any(|p| p.1.is_nan()) { Act::Fail(Err::Math) } else { Act::Push(Box::new(Lines::out(t, &o, c))) }) }
fn sample(c: &Ctx, l: f64, f: f64) -> Res<(f64, f64, f64)> { let o = stats::one_var(&c.reals(l as usize), freq(c, f).as_deref())?; let g = |k: &str| o.iter().find(|p| p.0 == k).unwrap().1; Ok((g("x̄"), g("sx"), g("n"))) }
/// Sample data comes from a list or from summary values typed into the form.
fn data1(s: bool) -> Vec<Fd> { let mut v = vec![ch("Data", &["List", "Var"], 0), lch("List", 0), fch("Freq", 0), nm("x̄", 0.0)]; if s { v.push(nm("sx", 1.0)); } v.push(nm("n", 10.0)); v }
fn data2(s: bool) -> Vec<Fd> { let mut v = vec![ch("Data", &["List", "Var"], 0), lch("List(1)", 0), lch("List(2)", 1), nm("x̄1", 0.0)]; if s { v.push(nm("sx1", 1.0)); } v.push(nm("n1", 10.0)); v.push(nm("x̄2", 0.0)); if s { v.push(nm("sx2", 1.0)); } v.push(nm("n2", 10.0)); v }
fn get1(c: &Ctx, v: &[f64], s: bool) -> Res<(f64, f64, f64)> { if v[0] == 0.0 { sample(c, v[1], v[2]) } else if s { Ok((v[3], v[4], v[5])) } else { Ok((v[3], 0.0, v[4])) } }
fn get2(c: &Ctx, v: &[f64], s: bool) -> Res<[f64; 6]> { if v[0] == 0.0 { let (a, b) = (sample(c, v[1], 0.0)?, sample(c, v[2], 0.0)?); Ok([a.0, a.1, a.2, b.0, b.1, b.2]) } else if s { Ok([v[3], v[4], v[5], v[6], v[7], v[8]]) } else { Ok([v[3], 0.0, v[4], v[5], 0.0, v[6]]) } }
fn cat(a: Vec<Fd>, b: Vec<Fd>) -> Vec<Fd> { a.into_iter().chain(b).collect() }
fn tests() -> Act {
    let l = ["1-Sample Z", "2-Sample Z", "1-Prop Z", "2-Prop Z", "1-Sample t", "2-Sample t", "LinearReg t", "χ² GOF", "χ² 2-Way", "2-Sample F", "One-Way ANOVA", "Two-Way ANOVA"];
    let ne = |s: &str| ch(s, &["≠", "<", ">"], 0);
    Act::Push(Box::new(Pick::new("Test", l.iter().map(|s| s.to_string()).collect(), &["SEL"], move |c, i, _| {
        let f = match i {
            0 => cat(vec![ne("μ"), nm("μ0", 0.0), nm("σ", 1.0)], data1(false)), 1 => cat(vec![ne("μ1"), nm("σ1", 1.0), nm("σ2", 1.0)], data2(false)), 2 => vec![ne("Prop"), nm("p0", 0.5), nm("x", 0.0), nm("n", 10.0)], 3 => vec![ne("p1"), nm("x1", 0.0), nm("n1", 10.0), nm("x2", 0.0), nm("n2", 10.0)],
            4 => cat(vec![ne("μ"), nm("μ0", 0.0)], data1(true)), 5 => cat(vec![ne("μ1"), ch("Pooled", &["On", "Off"], 1)], data2(true)), 6 => vec![ne("β & ρ"), lch("XList", 0), lch("YList", 1)], 7 => vec![lch("Observed", 0), lch("Expected", 1), nm("df", 1.0)],
            8 => vec![ch("Observed", &["Mat A", "Mat B", "Mat C", "Mat D"], 0), ch("Expected", &["Mat A", "Mat B", "Mat C", "Mat D"], 1)], 9 => cat(vec![ne("σ1")], data2(true)), 10 => vec![lch("Factor A", 0), lch("Dependent", 1)], _ => vec![lch("Factor A", 0), lch("Factor B", 1), lch("Dependent", 2)] };
        let t = l[i]; let kf = i;
        Act::Push(Box::new(Form::new(t, f, &["CALC"], move |c, v, k| { if k > 0 { return Act::None; } let anova = |c: &Ctx, q: Res<Vec<(&'static str, [f64; 5])>>| fail(q, |q| { let mut l = vec![]; for (n, r) in q { l.push(format!("{n}:")); for (k, x) in ["df", "SS", "MS", "F", "p"].iter().zip(r) { if !x.is_nan() { l.push(format!("  {k:<2}={}", format::num(x, &c.set))); } } } Act::Push(Box::new(Lines::new("ANOVA", l))) }); let o: Res<stats::Out> = (|| Ok(match kf {
            0 => { let (m, _, n) = get1(c, &v[3..], false)?; stats::z1(tail(v[0]), v[1], v[2], m, n) } 1 => { let d = get2(c, &v[3..], false)?; stats::z2(tail(v[0]), v[1], v[2], d[0], d[2], d[3], d[5]) } 2 => stats::p1(tail(v[0]), v[1], v[2], v[3]), 3 => stats::p2(tail(v[0]), v[1], v[2], v[3], v[4]),
            4 => { let (m, s, n) = get1(c, &v[2..], true)?; stats::t1(tail(v[0]), v[1], m, s, n) } 5 => { let d = get2(c, &v[2..], true)?; stats::t2(tail(v[0]), d[0], d[1], d[2], d[3], d[4], d[5], v[1] == 0.0) } 6 => stats::t_reg(tail(v[0]), &c.reals(v[1] as usize), &c.reals(v[2] as usize))?, 7 => stats::chi_gof(&c.reals(v[0] as usize), &c.reals(v[1] as usize), v[2])?,
            8 => { let (o, e) = stats::chi_2way(&c.mats[v[0] as usize])?; c.mats[v[1] as usize] = e; o } 9 => { let d = get2(c, &v[1..], true)?; stats::f2(tail(v[0]), d[1], d[2], d[4], d[5]) } _ => vec![] }))(); if kf == 10 { let q = stats::anova1(&c.reals(v[0] as usize), &c.reals(v[1] as usize)); return anova(c, q); } if kf == 11 { let q = stats::anova2(&c.reals(v[0] as usize), &c.reals(v[1] as usize), &c.reals(v[2] as usize)); return anova(c, q); } result(c, t, o) }).keep(c, &format!("test{i}"))))
    })))
}
fn intervals() -> Act {
    let l = ["1-Sample Z", "2-Sample Z", "1-Prop Z", "2-Prop Z", "1-Sample t", "2-Sample t"];
    Act::Push(Box::new(Pick::new("Confidence Interval", l.iter().map(|s| s.to_string()).collect(), &["SEL"], move |c, i, _| {
        let cl = nm("C-Level", 0.95); let f = match i { 0 => cat(vec![cl, nm("σ", 1.0)], data1(false)), 1 => cat(vec![cl, nm("σ1", 1.0), nm("σ2", 1.0)], data2(false)), 2 => vec![cl, nm("x", 5.0), nm("n", 10.0)], 3 => vec![cl, nm("x1", 5.0), nm("n1", 10.0), nm("x2", 5.0), nm("n2", 10.0)], 4 => cat(vec![cl], data1(true)), _ => cat(vec![cl, ch("Pooled", &["On", "Off"], 1)], data2(true)) };
        let t = l[i]; Act::Push(Box::new(Form::new(t, f, &["CALC"], move |c, v, k| { if k > 0 { return Act::None; } let cl = if v[0] > 1.0 { v[0] / 100.0 } else { v[0] }; let o: Res<stats::Out> = (|| match i { 0 => { let (m, _, n) = get1(c, &v[2..], false)?; stats::ci_z1(cl, v[1], m, n) } 1 => { let d = get2(c, &v[3..], false)?; stats::ci_z2(cl, v[1], v[2], d[0], d[2], d[3], d[5]) } 2 => stats::ci_p1(cl, v[1], v[2]), 3 => stats::ci_p2(cl, v[1], v[2], v[3], v[4]), 4 => { let (m, s, n) = get1(c, &v[1..], true)?; stats::ci_t1(cl, m, s, n) } _ => { let d = get2(c, &v[2..], true)?; stats::ci_t2(cl, d[0], d[1], d[2], d[3], d[4], d[5], v[1] == 0.0) } })(); result(c, t, o) }).keep(c, &format!("ci{i}"))))
    })))
}

// ───────────── DIST ─────────────
fn dist(_: &mut Ctx) -> D {
    let l = ["Normal", "Student-t", "χ²", "F", "Binomial", "Poisson", "Geometric", "Hypergeometric"];
    Box::new(Pick::new("Distribution", l.iter().map(|s| s.to_string()).collect(), &["SEL"], move |c, i, _| {
        let disc = i >= 4; let mut f = vec![if disc { ch("Tail", &["X≤x", "a≤X≤b", "X≥x", "X=x"], 0) } else { ch("Tail", &["X≤x", "a≤X≤b", "X≥x"], 0) }, nm("x", if disc { 2.0 } else { 0.0 }), nm("Lower", if disc { 1.0 } else { -1.0 }), nm("Upper", if disc { 3.0 } else { 1.0 }), nm("Area (inv)", 0.95)];
        f.extend(match i { 0 => vec![nm("σ", 1.0), nm("μ", 0.0)], 1 => vec![nm("df", 10.0)], 2 => vec![nm("df", 5.0)], 3 => vec![nm("n:df", 5.0), nm("d:df", 10.0)], 4 => vec![nm("Numtrial", 5.0), nm("p", 0.5)], 5 => vec![nm("λ", 3.0)], 6 => vec![nm("p", 0.3)], _ => vec![nm("n", 5.0), nm("M", 10.0), nm("N", 20.0)] });
        let t = l[i]; Act::Push(Box::new(Form::new(t, f, &["EXE", "INV"], move |c, v, k| if k > 1 { Act::None } else { let mut v = v.to_vec(); fail(dist_view(c, i, &mut v, k == 1), |w| Act::Push(Box::new(w))) }).keep(c, &format!("dist{i}"))))
    }))
}
fn dist_view(c: &mut Ctx, i: usize, v: &mut [f64], inv: bool) -> Res<View> {
    let (p, q, s) = (v[5], v.get(6).copied().unwrap_or(0.0), v.get(7).copied().unwrap_or(0.0));
    if p <= 0.0 || (i == 3 && q <= 0.0) || ((i == 4) && !(0.0..=1.0).contains(&q)) || (i == 6 && p > 1.0) { return Err(Err::Math); }
    let cdf = |x: f64| match i { 0 => sp::norm_cdf((x - q) / p), 1 => sp::t_cdf(x, p), 2 => sp::chi_cdf(x, p), _ => sp::f_cdf(x, p, q) };
    let pmf = |k: f64| match i { 4 => sp::binom_pdf(k, p, q), 5 => sp::poisson_pdf(k, p), 6 => sp::geo_pdf(k, p), _ => sp::hyper_pdf(k, p, q, s) };
    let disc = i >= 4; let start = if i == 6 { 1.0 } else { 0.0 }; let lo0 = if i <= 1 { f64::NEG_INFINITY } else { 0.0 };
    if inv { let a = v[4]; let sc = |z: f64| sp::tidy(z, 1e-12); match (v[0] as u8, disc) { (1, false) if i <= 1 => { let ic = |a: f64| if i == 0 { sp::inv_cdf(a, lo0, sp::norm_cdf).map(|z| z * p + q) } else { sp::inv_cdf(a, lo0, cdf) }; v[2] = sc(ic(0.5 - a / 2.0)?); v[3] = sc(ic(0.5 + a / 2.0)?); } (0, false) => v[1] = sc(sp::inv_cdf(a, lo0, cdf)?), (2, false) => v[1] = sc(sp::inv_cdf(1.0 - a, lo0, cdf)?), (0, true) => v[1] = sp::inv_discrete(a, start, pmf)?, (2, true) => v[1] = sp::inv_discrete(1.0 - a, start, pmf)? + 1.0, _ => return Err(Err::Type) } }
    let t = v[0] as u8; let f = |x: f64| short(x, &c.set, 8);
    let (a, b) = match t { 0 => (f64::NEG_INFINITY, v[1]), 1 => (v[2], v[3]), 2 => (v[1], f64::INFINITY), _ => (v[1], v[1]) };
    let label = match t { 0 => format!("P(X≤{})", f(v[1])), 1 => format!("P({}≤X≤{})", f(a), f(b)), 2 => format!("P(X≥{})", f(v[1])), _ => format!("P(X={})", f(v[1])) };
    let old = c.win;
    let (mut plots, prob, w);
    if disc { let top = match i { 4 => p, 7 => p.min(q), 5 => (p + 5.0 * p.sqrt() + 3.0).ceil(), _ => (6.0 / p).ceil().min(60.0) }.min(200.0); let end = if t == 2 { sp::sum_pdf(start, a - 1.0, pmf) } else { 0.0 }; prob = if t == 2 { 1.0 - end } else { sp::sum_pdf(a.max(start), b, pmf) }; let k: Vec<f64> = (0..=top as i64).map(|k| k as f64).collect(); let m = k.iter().map(|k| pmf(*k)).fold(1e-9, f64::max); let bars = |on: bool| Plot::Bars { p: k.iter().filter(|k| (**k >= a && **k <= b) == on).map(|k| (k - 0.35, k + 0.35, pmf(*k))).collect(), col: if on { ORANGE } else { 0xD5DCE4 } }; plots = vec![bars(false), bars(true)]; w = Win { xmin: -1.0, xmax: top + 1.0, xscl: scale(top), ymin: -m * 0.25, ymax: m * 1.25, yscl: m * 2.0, ..old }; if c.model() == Model::Mono { plots.push(Plot::Pts { p: k.iter().filter(|k| **k >= a && **k <= b).map(|k| (*k, pmf(*k) / 2.0)).collect(), mark: 2, line: false, col: INK }); } }
    else { prob = match t { 0 => cdf(b), 1 => match i { 0 => sp::norm_between((a - q) / p, (b - q) / p), 1 => sp::t_between(a, b, p), 2 => sp::chi_sf(a, p) - sp::chi_sf(b, p), _ => sp::f_sf(a, p, q) - sp::f_sf(b, p, q) }, _ => match i { 0 => sp::norm_cdf(-(a - q) / p), 1 => sp::t_cdf(-a, p), 2 => sp::chi_sf(a, p), _ => sp::f_sf(a, p, q) } }; let (x0, x1, src) = match i { 0 => (q - 4.0 * p, q + 4.0 * p, format!("NormPD(X,{},{})", format::plain(p), format::plain(q))), 1 => (-5.0, 5.0, format!("tPD(X,{})", format::plain(p))), 2 => (0.001, p + 5.0 * (2.0 * p).sqrt(), format!("ChiPD(X,{})", format::plain(p))), _ => (0.001, 5.0, format!("FPD(X,{},{})", format::plain(p), format::plain(q))) }; let ex = crate::parser::parse(&src)?; let m = (1..200).map(|k| c.with(23, x0 + (x1 - x0) * k as f64 / 200.0, &ex).unwrap_or(0.0)).fold(1e-9, f64::max).min(2.0); plots = vec![Plot::Shade { ex: ex.clone(), a: a.max(x0), b: b.min(x1), col: ORANGE }, fun(c, &src, FKind::Y, BLUE)?]; w = Win { xmin: x0 - if i > 1 { (x1 - x0) * 0.05 } else { 0.0 }, xmax: x1, xscl: scale(x1 - x0), ymin: -m * 0.25, ymax: m * 1.25, yscl: m * 2.0, ..old }; }
    c.win = w; c.ans = Value::N(r(prob)); c.stat.insert("p".into(), prob);
    let mut o = View::new(plots); o.note = format!("{label}={}", format::num(prob, &c.set)); Ok(o)
}

// ───────────── TVM ─────────────
fn tvm(_: &mut Ctx) -> D {
    let l = ["1:Simple Interest", "2:Compound Interest", "3:Cash Flow", "4:Amortization", "5:Conversion", "6:Cost/Sel/Mrg", "7:Days Calculation", "8:Depreciation", "9:Bond Calculation"];
    Box::new(Pick::new("Financial (TVM)", l.iter().map(|s| s.to_string()).collect(), &["SEL"], move |c, i, _| {
        let ans = |c: &Ctx, l: &'static str, x: f64| Act::Push(Box::new(Lines::out("Result", &[(l, x)], c)));
        let day = |v: &[f64]| (v[2] as i64, v[0] as i64, v[1] as i64);
        let f = match i {
            0 => Form::new(&l[0][2..], vec![nm("n", 90.0), nm("I%", 5.0), nm("PV", -10000.0)], &["SI", "SFV"], move |c, v, k| { let s = -v[0] / if c.set.days360 { 360.0 } else { 365.0 } * v[2] * v[1] / 100.0; match k { 0 => ans(c, "SI", s), 1 => ans(c, "SFV", s - v[2]), _ => Act::None } }),
            1 => Form::new(&l[1][2..], vec![nm("n", 48.0), nm("I%", 4.0), nm("PV", -1000.0), nm("PMT", -300.0), nm("FV", 0.0), nm("P/Y", 12.0), nm("C/Y", 12.0)], &["n", "I%", "PV", "PMT", "FV", "GRPH"], move |c, v, k| { let t = fin::Tvm { n: v[0], i: v[1], pv: v[2], pmt: v[3], fv: v[4], py: v[5], cy: v[6], begin: c.set.pay_begin }; let r = match k { 0 => t.solve_n(), 1 => t.solve_i(), 2 => Ok(t.solve_pv()), 3 => Ok(t.solve_pmt()), 4 => Ok(t.solve_fv()), 5 => { let n = v[0].clamp(1.0, 600.0) as usize; let p: Vec<(f64, f64)> = (0..=n).map(|k| (k as f64, fin::Tvm { n: k as f64, ..t }.solve_fv())).filter(|p| p.1.is_finite()).collect(); let (lo, hi) = p.iter().fold((0.0f64, 0.0f64), |a, q| (a.0.min(q.1), a.1.max(q.1))); let m = (hi - lo).max(1.0) * 0.1; c.win = Win { xmin: -(n as f64) * 0.05, xmax: n as f64 * 1.05, xscl: scale(n as f64), ymin: lo - m, ymax: hi + m, yscl: scale(hi - lo), ..c.win }; let mut w = View::new(vec![Plot::Pts { p, mark: 9, line: true, col: BLUE }]); w.note = "FV by period".into(); return Act::Push(Box::new(w)); } _ => return Act::None }; fail(r, |x| if x.is_finite() { ans(c, ["n", "I%", "PV", "PMT", "FV"][k], x) } else { Act::Fail(Err::Math) }) }),
            2 => Form::new(&l[2][2..], vec![nm("I%", 10.0), lch("Csh", 0)], &["NPV", "IRR", "PBP", "NFV", "LIST"], move |c, v, k| { let f = c.reals(v[1] as usize); if k == 4 { return Act::Push(stat(c)); } if k > 4 { return Act::None; } if f.is_empty() { return Act::Msg("Cash flow list is empty".into()); } fail(match k { 0 => Ok(fin::npv(v[0], &f)), 1 => fin::irr(&f), 2 => fin::pbp(v[0], &f), _ => Ok(fin::nfv(v[0], &f)) }, |x| ans(c, ["NPV", "IRR", "PBP", "NFV"][k], x)) }),
            3 => Form::new(&l[3][2..], vec![nm("PM1", 1.0), nm("PM2", 12.0), nm("I%", 6.0), nm("PV", 140000.0), nm("PMT", -1007.0), nm("P/Y", 12.0), nm("C/Y", 12.0)], &["BAL", "INT", "PRN", "ΣINT", "ΣPRN"], move |c, v, k| { if k > 4 { return Act::None; } let t = fin::Tvm { n: 0.0, i: v[2], pv: v[3], pmt: v[4], fv: 0.0, py: v[5], cy: v[6], begin: c.set.pay_begin }; fail(t.amort(v[0] as usize, v[1] as usize), |o| ans(c, ["BAL", "INT", "PRN", "ΣINT", "ΣPRN"][k], o[k])) }),
            4 => Form::new(&l[4][2..], vec![nm("n", 12.0), nm("I%", 5.0)], &["▸EFF", "▸APR"], move |c, v, k| match k { 0 => ans(c, "EFF", fin::eff(v[0], v[1])), 1 => ans(c, "APR", fin::apr(v[0], v[1])), _ => Act::None }),
            5 => Form::new(&l[5][2..], vec![nm("Cst", 100.0), nm("Sel", 125.0), nm("Mrg", 20.0)], &["COST", "SEL", "MRG"], move |c, v, k| match k { 0 => ans(c, "Cst", v[1] * (1.0 - v[2] / 100.0)), 1 => ans(c, "Sel", v[0] / (1.0 - v[2] / 100.0)), 2 => ans(c, "Mrg", (1.0 - v[0] / v[1]) * 100.0), _ => Act::None }),
            6 => Form::new(&l[6][2..], vec![nm("d1 month", 1.0), nm("d1 day", 1.0), nm("d1 year", 2026.0), nm("d2 month", 12.0), nm("d2 day", 31.0), nm("d2 year", 2026.0), nm("D (days)", 100.0)], &["PRD", "d1+D", "d1-D"], move |c, v, k| { if k > 2 { return Act::None; } let a = day(v); if k == 0 { return fail(fin::days(a, day(&v[3..]), c.set.days360), |x| ans(c, "Prd", x as f64)); } fail(fin::day_num(a.0, a.1, a.2), |n| { let d = fin::date_of(n + v[6] as i64 * if k == 1 { 1 } else { -1 }); let w = ["Mon", "Tue", "Wed", "Thu", "Fri", "Sat", "Sun"][{ let n = fin::day_num(d.0, d.1, d.2).unwrap(); (n - fin::day_num(2024, 1, 1).unwrap()).rem_euclid(7) as usize }]; Act::Push(Box::new(Lines::new("Result", vec![format!("{}/{}/{} ({w})", d.1, d.2, d.0)]))) }) }),
            7 => Form::new(&l[7][2..], vec![nm("n", 6.0), nm("I%", 25.0), nm("PV", 12000.0), nm("FV", 0.0), nm("j", 1.0), nm("Y-1 months", 12.0)], &["SL", "FP", "SYD", "DB", "TABL"], move |c, v, k| { if k == 4 { let mut l = vec!["j   SL       SYD      DB".to_string()]; for j in 1..=v[0] as usize { let g = |m| fin::depreciation(m, v[0], v[1], v[2], v[3], j, v[5]).map(|r| short(r.0, &c.set, 8)).unwrap_or("-".into()); l.push(format!("{j:<3} {:<8} {:<8} {}", g(0), g(2), g(3))); } return Act::Push(Box::new(Lines::new("Depreciation", l))); } if k > 4 { return Act::None; } fail(fin::depreciation(k as u8, v[0], v[1], v[2], v[3], v[4] as usize, v[5]), |(d, m)| Act::Push(Box::new(Lines::out("Depreciation", &[(["SL", "FP", "SYD", "DB"][k], d), ("RDV", m)], c)))) }),
            _ => Form::new(&l[8][2..], vec![nm("d1 month", 6.0), nm("d1 day", 1.0), nm("d1 year", 2024.0), nm("d2 month", 12.0), nm("d2 day", 15.0), nm("d2 year", 2026.0), nm("RDV", 100.0), nm("CPN", 3.0), nm("PRC", -97.0), nm("YLD", 4.0), ch("Periods/YR", &["Annu", "Semi"], 1)], &["PRC", "YLD"], move |c, v, k| { let fq = if v[10] == 0.0 { 1 } else { 2 }; if k > 1 { return Act::None; } fail(fin::coupons(day(v), day(&v[3..]), fq, c.set.days360), |(n, fr)| if k == 0 { let (p, a) = fin::bond_price(v[6], v[7], v[9], fq as f64, n, fr); Act::Push(Box::new(Lines::out("Bond", &[("PRC", -p), ("INT", -a), ("CST", -p - a)], c))) } else { fail(sp::solve(&mut |y| Ok(fin::bond_price(v[6], v[7], y, fq as f64, n, fr).0 - v[8].abs()), v[7].max(1.0), -50.0, 1000.0), |y| ans(c, "YLD", y)) }) }),
        };
        Act::Push(Box::new(f.keep(c, &format!("tvm{i}"))))
    }))
}

// ───────────── Spreadsheet ─────────────
struct Sheet { x: usize, y: usize, tx: usize, ty: usize, ed: Option<Edit>, mark: Option<(usize, usize)>, clip: Vec<(i32, i32, String)>, cache: BTreeMap<String, Res<C>> }
fn addr(x: usize, y: usize) -> String { format!("{}{}", (b'A' + x as u8) as char, y + 1) }
/// Replaces cell references (A1, $A$1, A1:B3) using `f(column, row, fixed column, fixed row)` / `g(range)`.
fn refs(s: &str, f: &mut dyn FnMut(usize, usize, bool, bool) -> String, g: &mut dyn FnMut((usize, usize), (usize, usize)) -> Option<String>) -> String {
    let c: Vec<char> = s.chars().collect(); let mut o = String::new(); let mut i = 0;
    let at = |i: usize| -> Option<(usize, usize, bool, bool, usize)> { let mut j = i; let fx = c.get(j) == Some(&'$'); if fx { j += 1; } let l = *c.get(j)?; if !l.is_ascii_uppercase() { return None; } j += 1; let fy = c.get(j) == Some(&'$'); if fy { j += 1; } let st = j; while c.get(j).map_or(false, |x| x.is_ascii_digit()) { j += 1; } if st == j || j - st > 3 || c.get(j).map_or(false, |x| x.is_alphabetic() || *x == '(') { return None; } let y: usize = c[st..j].iter().collect::<String>().parse().ok()?; if y == 0 { return None; } Some((l as usize - 65, y - 1, fx, fy, j)) };
    let mut q = false;
    while i < c.len() { if c[i] == '"' { q = !q; } let pre = i > 0 && (c[i - 1].is_alphanumeric() || c[i - 1] == '_'); if !q && !pre { if let Some((x, y, a, b, j)) = at(i) { if c.get(j) == Some(&':') { if let Some((x2, y2, a2, b2, j2)) = at(j + 1) { if let Some(t) = g((x, y), (x2, y2)) { o += &t; } else { o += &f(x, y, a, b); o.push(':'); o += &f(x2, y2, a2, b2); } i = j2; continue; } } o += &f(x, y, a, b); i = j; continue; } } o.push(c[i]); i += 1; }
    o
}
impl Sheet {
    fn val(&mut self, c: &mut Ctx, x: usize, y: usize, d: u32) -> Res<C> {
        let k = addr(x, y); if let Some(v) = self.cache.get(&k) { return *v; }
        if d > 60 { return Err(Err::Circular); }
        let Some(s) = c.sheet.get(&k).cloned() else { return Ok(r(0.0)) };
        self.cache.insert(k.clone(), Err(Err::Circular));
        let v = if let Some(e) = s.strip_prefix('=') {
            let mut err = None; let need: std::cell::RefCell<Vec<(usize, usize)>> = Default::default();
            refs(e, &mut |x, y, _, _| { need.borrow_mut().push((x, y)); String::new() }, &mut |a, b| { for i in a.0.min(b.0)..=a.0.max(b.0) { for j in a.1.min(b.1)..=a.1.max(b.1) { need.borrow_mut().push((i, j)); } } Some(String::new()) });
            let mut vals: BTreeMap<(usize, usize), C> = BTreeMap::new();
            for p in need.into_inner() { if c.sheet.get(&addr(p.0, p.1)).map_or(true, |t| t.starts_with('"') || t.is_empty()) { continue; } match self.val(c, p.0, p.1, d + 1) { Ok(z) => { vals.insert(p, z); } Err(e) => err = Some(e) } }
            let n = |z: C| if z.im == 0.0 { format!("({})", format::plain(z.re)) } else { format!("({}+{}i)", format::plain(z.re), format::plain(z.im)) };
            let t = refs(e, &mut |x, y, _, _| n(vals.get(&(x, y)).copied().unwrap_or_default()), &mut |a, b| { let mut l = vec![]; for i in a.0.min(b.0)..=a.0.max(b.0) { for j in a.1.min(b.1)..=a.1.max(b.1) { if let Some(z) = vals.get(&(i, j)) { l.push(n(*z)); } } } Some(format!("{{{}}}", l.join(","))) });
            match err { Some(e) => Err(e), None => c.eval_str(&t).and_then(|v| v.num()) }
        } else { c.eval_str(&s).and_then(|v| v.num()) };
        self.cache.insert(k, v); v
    }
    fn range(&self) -> (usize, usize, usize, usize) { match self.mark { Some((a, b)) => (a.min(self.x), b.min(self.y), a.max(self.x), b.max(self.y)), None => (self.x, self.y, self.x, self.y) } }
    fn shift(s: &str, dx: i32, dy: i32) -> String { refs(s, &mut |x, y, a, b| format!("{}{}{}{}", if a { "$" } else { "" }, (b'A' + if a { x as i32 } else { (x as i32 + dx).clamp(0, 25) } as u8) as char, if b { "$" } else { "" }, if b { y as i32 } else { (y as i32 + dy).clamp(0, 998) } + 1), &mut |_, _| None) }
    fn structural(c: &mut Ctx, row: bool, at: usize, ins: bool) { let old = std::mem::take(&mut c.sheet); let mv = |x: usize, y: usize| -> (usize, usize) { let q = if row { y } else { x }; let n = if ins { if q >= at { q + 1 } else { q } } else if q > at { q - 1 } else { q }; if row { (x, n) } else { (n, y) } }; for (k, v) in old { let x = k.as_bytes()[0] as usize - 65; let y: usize = k[1..].parse::<usize>().unwrap() - 1; if !ins && (if row { y } else { x }) == at { continue; } let (a, b) = mv(x, y); if a > 25 || b > 998 { continue; } let v = if v.starts_with('=') { refs(&v, &mut |x, y, p, q| { let (a, b) = mv(x, y); format!("{}{}{}{}", if p { "$" } else { "" }, (b'A' + a.min(25) as u8) as char, if q { "$" } else { "" }, b + 1) }, &mut |_, _| None) } else { v }; c.sheet.insert(addr(a, b), v); } }
}
const CELLM: &[M] = &[M { l: "Sum", a: menus::A::Ins("CellSum(") }, M { l: "Mean", a: menus::A::Ins("CellMean(") }, M { l: "Min", a: menus::A::Ins("CellMin(") }, M { l: "Max", a: menus::A::Ins("CellMax(") }, M { l: "Med", a: menus::A::Ins("CellMedian(") }, M { l: "Prod", a: menus::A::Ins("CellProd(") }, M { l: "If", a: menus::A::Ins("CellIf(") }];
impl Screen for Sheet {
    fn soft(&self, _c: &Ctx) -> Vec<String> { if self.ed.is_some() { st(&["$", ":", "CELL", "≤", "≥", "\""]) } else { st(&["COPY", "PASTE", "MARK", "CLR", "FILL", "SEQ", "R-INS", "R-DEL", "C-INS", "C-DEL", "→LIST", "LIST→", "GRPH", "JUMP", "ALL-D"]) } }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool { self.ed.get_or_insert_with(|| Edit::new(Row::default(), false)).insert(s); true }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) {
        self.cache.clear(); let rows = ((fb.h - 30) / 9) as usize; if self.x < self.tx { self.tx = self.x } if self.x >= self.tx + 4 { self.tx = self.x - 3 } if self.y < self.ty { self.ty = self.y } if self.y >= self.ty + rows { self.ty = self.y + 1 - rows }
        let mut cols = vec![(String::new(), 20)]; for j in 0..4 { cols.push((((b'A' + (self.tx + j) as u8) as char).to_string(), 42)); }
        let mut t: Vec<Vec<String>> = vec![]; for i in 0..rows { let mut q = vec![(self.ty + i + 1).to_string()]; for j in 0..4 { let (x, y) = (self.tx + j, self.ty + i); q.push(match c.sheet.get(&addr(x, y)) { None => String::new(), Some(s) if s.starts_with('"') => clip(s.trim_matches('"'), 6), Some(_) => match self.val(c, x, y, 0) { Ok(z) if z.im == 0.0 => short(z.re, &c.set, 6), Ok(z) => clip(&format::complex(z, &c.set, 1.0), 6), Err(_) => "ERROR".into() } }); } t.push(q); }
        let ty = self.ty; grid(fb, 0, &cols, 999, ty, Some((self.y, self.x - self.tx + 1)), accent(c), false, &mut |i, j| t[i - ty][j].clone());
        if self.mark.is_some() { let (x0, y0, x1, y1) = self.range(); let (a, d) = (x0.max(self.tx) - self.tx, y0.max(ty) - ty); let (e, f) = ((x1.min(self.tx + 3) + 1).saturating_sub(self.tx), (y1.min(ty + rows - 1) + 1).saturating_sub(ty)); fb.frame(20 + a as i32 * 42, 9 + d as i32 * 9, (e.saturating_sub(a)) as i32 * 42, (f.saturating_sub(d)) as i32 * 9 + 1, RED); }
        if self.ed.is_none() { fb.text(2, fb.h - 19, &clip(&format!("{}: {}", addr(self.x, self.y), c.sheet.get(&addr(self.x, self.y)).cloned().unwrap_or_default()), 31), INK); }
        if let Some(e) = &mut self.ed { fb.fill(0, fb.h - 21, W, 11, BG); fb.fill(0, fb.h - 21, W, 1, GREY); e.draw(fb, 2, fb.h - 19, W - 6, b); }
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        if let Some(e) = &mut self.ed { match k { K::Left => { e.left(); } K::Right => { e.right(); } K::Del => e.del(), K::Undo => e.undo(), K::Exit | K::Ac => self.ed = None, K::F(2) => return Act::Soft(CELLM), K::F(i) => { let s = self.soft(c)[*i].clone(); self.insert(c, &s); }
            K::Exe => { let s = e.row.src(); if !s.starts_with('"') { let t = refs(s.trim_start_matches('='), &mut |_, _, _, _| "(1)".into(), &mut |_, _| Some("{1}".into())); if let Err(e) = crate::parser::parse(&t) { return Act::Fail(e); } } if s.is_empty() { c.sheet.remove(&addr(self.x, self.y)); } else { c.sheet.insert(addr(self.x, self.y), s); } self.ed = None; self.y = (self.y + 1).min(998); } _ => return Act::Pass } return Act::None; }
        let (x0, y0, x1, y1) = self.range();
        match k {
            K::Up => self.y = self.y.saturating_sub(1), K::Down => self.y = (self.y + 1).min(998), K::Left => self.x = self.x.saturating_sub(1), K::Right => self.x = (self.x + 1).min(25),
            K::Touch(x, y) => if *x > 20 { let nx = (self.tx + ((x - 20) / 42) as usize).min(25); let ny = self.ty + ((y - 9).max(0) / 9) as usize; if (nx, ny) == (self.x, self.y) { return self.key(c, &K::Exe); } self.x = nx; self.y = ny.min(998); },
            K::Exe => { let s = c.sheet.get(&addr(self.x, self.y)).cloned().unwrap_or_default(); self.ed = Some(Edit::new(Row::from_src(&s), false)); }
            K::F(0) | K::Clip => { self.clip.clear(); for x in x0..=x1 { for y in y0..=y1 { if let Some(s) = c.sheet.get(&addr(x, y)) { self.clip.push(((x - x0) as i32, (y - y0) as i32, s.clone())); } } } self.clip.push((-(x0 as i32) - 1, -(y0 as i32) - 1, String::new())); self.mark = None; return Act::Msg("Copied".into()); }
            K::F(1) | K::Paste => { let Some((ox, oy, _)) = self.clip.last().cloned() else { return Act::None }; let (ox, oy) = (-ox - 1, -oy - 1); for (dx, dy, s) in self.clip[..self.clip.len() - 1].to_vec() { let (x, y) = (self.x as i32 + dx, self.y as i32 + dy); if x > 25 || y > 998 { continue; } let s = if s.starts_with('=') { Sheet::shift(&s, self.x as i32 - ox, self.y as i32 - oy) } else { s }; c.sheet.insert(addr(x as usize, y as usize), s); } }
            K::F(2) => self.mark = if self.mark.is_some() { None } else { Some((self.x, self.y)) }, K::F(3) | K::Del => { for x in x0..=x1 { for y in y0..=y1 { c.sheet.remove(&addr(x, y)); } } self.mark = None; }
            K::F(4) => { if let Some(s) = c.sheet.get(&addr(x0, y0)).cloned() { for x in x0..=x1 { for y in y0..=y1 { let t = if s.starts_with('=') { Sheet::shift(&s, (x - x0) as i32, (y - y0) as i32) } else { s.clone() }; c.sheet.insert(addr(x, y), t); } } } self.mark = None; }
            K::F(5) => { let (x, y) = (self.x, self.y); return ask("Expr in X, start, end", "X²,1,10", move |c, s| { let p = crate::parser::split_top(&s, ','); if p.len() < 3 { return Act::Fail(Err::Syntax); } let v = c.eval_str(&format!("Seq({},X,{},{},{})", p[0], p[1], p[2], p.get(3).unwrap_or(&"1"))).and_then(|v| v.list()); fail(v, |v| { for (i, z) in v.iter().enumerate() { if y + i < 999 { c.sheet.insert(addr(x, y + i), format::plain(z.re)); } } Act::Pop }) }); }
            K::F(6) => Sheet::structural(c, true, self.y, true), K::F(7) => Sheet::structural(c, true, self.y, false), K::F(8) => Sheet::structural(c, false, self.x, true), K::F(9) => Sheet::structural(c, false, self.x, false),
            K::F(10) => { self.cache.clear(); let last = c.sheet.keys().filter(|k| k.as_bytes()[0] as usize - 65 == self.x).filter_map(|k| k[1..].parse::<usize>().ok()).max().unwrap_or(0); let (a, b) = if self.mark.is_some() { (y0, y1 + 1) } else { (0, last) }; let mut v = vec![]; for y in a..b { if c.sheet.get(&addr(self.x, y)).map_or(false, |s| !s.starts_with('"')) { match self.val(c, self.x, y, 0) { Ok(z) => v.push(z), Err(e) => return Act::Fail(e) } } } return Act::Push(Box::new(Form::new("Store In List", vec![lch("List", 0)], &["OK"], move |c, w, k| { if k > 0 { return Act::None; } c.lists[w[0] as usize] = v.clone(); Act::Pop }))); }
            K::F(11) => { let (x, y) = (self.x, self.y); return Act::Push(Box::new(Form::new("Recall From List", vec![lch("List", 0)], &["OK"], move |c, w, k| { if k > 0 { return Act::None; } for (i, z) in c.lists[w[0] as usize].clone().iter().enumerate() { c.sheet.insert(addr(x, y + i), format::plain(z.re)); } Act::Pop }))); }
            K::F(12) => { self.cache.clear(); for (j, x) in (x0..=x1).take(2).enumerate() { let mut v = vec![]; for y in y0..=y1 { v.push(self.val(c, x, y, 0).unwrap_or_default()); } c.lists[j] = v; } return if y0 == y1 { Act::Msg("MARK a column range first".into()) } else { stat_graph(c, &[0]) }; }
            K::F(13) => return ask("Go to cell", "A1", |c, s| { c.strs[17] = s; c.tmp.insert("jump", 1.0); Act::Pop }), K::F(14) => return confirm("Clear the whole sheet?", |c| { c.sheet.clear(); Act::Pop }),
            K::Exit => { if self.mark.is_some() { self.mark = None } else { return Act::Pop } } _ => return Act::Pass,
        }
        Act::None
    }
    fn tick(&mut self, c: &mut Ctx, _k: i32) -> Option<Act> { if c.tmp.remove("jump").is_some() { let s = c.strs[17].to_uppercase(); if let (Some(l), Ok(n)) = (s.chars().next().filter(|c| c.is_ascii_uppercase()), s.get(1..).unwrap_or("").parse::<usize>()) { self.x = l as usize - 65; self.y = n.clamp(1, 999) - 1; } return Some(Act::None); } None }
}

// ───────────── eActivity ─────────────
fn notes(_: &mut Ctx) -> D { Box::new(Pick::new("eActivity", vec![], &["OPEN", "NEW", "DEL"], |c, i, k| match k { 0 if i < c.notes.len() => Act::Push(Box::new(Note1 { i, y: 0, top: 0, ed: None })), 1 => ask("File Name", "", |c, s| { c.notes.push(Note { name: s, lines: vec![NoteLine { calc: false, row: Row::default(), out: String::new() }] }); Act::Replace(Box::new(Note1 { i: c.notes.len() - 1, y: 0, top: 0, ed: None })) }), 2 if i < c.notes.len() => confirm("Delete this file?", move |c| { c.notes.remove(i); Act::Pop }), _ => Act::None }).refresh(|c| c.notes.iter().map(|n| n.name.clone()).collect())) }
struct Note1 { i: usize, y: usize, top: usize, ed: Option<Edit> }
impl Note1 {
    fn open(&mut self, c: &Ctx) { let l = &c.notes[self.i].lines[self.y]; self.ed = Some(Edit::new(l.row.clone(), l.calc && c.set.math_io)); }
    fn close(&mut self, c: &mut Ctx) { if let Some(e) = self.ed.take() { c.notes[self.i].lines[self.y].row = e.row; } }
}
impl Screen for Note1 {
    fn edit(&mut self) -> Option<&mut Edit> { self.ed.as_mut() }
    fn soft(&self, c: &Ctx) -> Vec<String> { let calc = c.notes.get(self.i).map_or(false, |n| n.lines[self.y].calc); st(&[if calc { "→TEXT" } else { "→CALC" }, "INS-T", "INS-C", "DEL-L", "MATH", "CHAR", "TOP", "BTM"]) }
    fn insert(&mut self, c: &mut Ctx, s: &str) -> bool { if self.ed.is_none() { self.open(c); } self.ed.as_mut().unwrap().insert(s); true }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) {
        if self.ed.is_none() { self.open(c); } head(c, fb, &c.notes[self.i].name.clone()); if self.y < self.top { self.top = self.y }
        let lh = |s: &Self, c: &Ctx, i: usize| { let l = &c.notes[s.i].lines[i]; let r = if i == s.y { &s.ed.as_ref().unwrap().row } else { &l.row }; let h = if l.calc { cell::height(r).max(8) } else { ((cell::row_width(r) - 1).max(0) / (W - 6) + 1) * 8 }; h + if l.calc && !l.out.is_empty() { 10 } else { 2 } };
        while self.top < self.y && (self.top..=self.y).map(|i| lh(self, c, i)).sum::<i32>() > fb.h - 24 { self.top += 1; }
        let mut y = 12; for i in self.top..c.notes[self.i].lines.len() { let h = lh(self, c, i); if y + h > fb.h - 10 { break; } let l = c.notes[self.i].lines[i].clone(); if l.calc { fb.fill(0, y, 1, h - 2, TEAL); } let mut e = if i == self.y { self.ed.clone().unwrap() } else { Edit::new(l.row.clone(), l.calc) }; if !l.calc { e.math = false; } let u = e.draw(fb, 3, y, W - 6, b && i == self.y).max(8); if i == self.y { self.ed.as_mut().unwrap().scroll = e.scroll; } if l.calc && !l.out.is_empty() { fb.right(W - 3, y + u, &clip(&l.out, 30), TEAL); } y += h; }
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        if self.ed.is_none() { self.open(c); } let i = self.i; let n = c.notes[i].lines.len(); let mk = |calc| NoteLine { calc, row: Row::default(), out: String::new() };
        match k {
            K::Up | K::Down => { let up = *k == K::Up; if !self.ed.as_mut().unwrap().vert(up) { self.close(c); if up { self.y = self.y.saturating_sub(1) } else { self.y = (self.y + 1).min(n - 1) } self.open(c); } }
            K::Left => { self.ed.as_mut().unwrap().left(); } K::Right => { self.ed.as_mut().unwrap().right(); }
            K::Del => { let e = self.ed.as_mut().unwrap(); if e.is_empty() && n > 1 { c.notes[i].lines.remove(self.y); self.y = self.y.saturating_sub(1); self.ed = None; self.open(c); } else { e.del(); c.notes[i].lines[self.y].out.clear(); } } K::Ac => self.ed.as_mut().unwrap().clear(), K::Undo => self.ed.as_mut().unwrap().undo(),
            K::Exe => { self.close(c); let calc = c.notes[i].lines[self.y].calc; if calc { let s = c.notes[i].lines[self.y].row.src(); if !s.is_empty() { let cas = c.model() == Model::Cas; let o = if cas { let mut env: BTreeMap<String, cas::E> = BTreeMap::new(); for (k, v) in &c.cas_env { if let Ok(e) = cas::run(v, &mut BTreeMap::new(), true) { env.insert(k.clone(), e); } } let r = cas::run(&s, &mut env, false).map(|e| cas::show(&e)); c.cas_env = env.iter().map(|(k, v)| (k.clone(), cas::show(v))).collect(); r } else { c.exec(&s).map(|v| format::value(&v, &c.set, c.unit())) }; match o { Ok(t) => c.notes[i].lines[self.y].out = t, Err(e) => { self.open(c); return Act::Fail(e); } } } } if self.y + 1 == n || !calc { c.notes[i].lines.insert(self.y + 1, mk(calc)); } self.y += 1; self.open(c); }
            K::F(0) => { self.close(c); let l = &mut c.notes[i].lines[self.y]; l.calc = !l.calc; l.out.clear(); self.open(c); } K::F(q @ (1 | 2)) => { self.close(c); c.notes[i].lines.insert(self.y, mk(*q == 2)); self.open(c); } K::F(3) => { c.notes[i].lines.remove(self.y); if c.notes[i].lines.is_empty() { c.notes[i].lines.push(mk(false)); } self.y = self.y.min(c.notes[i].lines.len() - 1); self.ed = None; self.open(c); }
            K::F(4) => return Act::Soft(menus::MATH), K::F(5) => return symbols(), K::F(6) => { self.close(c); self.y = 0; } K::F(7) => { self.close(c); self.y = n - 1; }
            K::Exit | K::Quit => { self.close(c); return Act::Pop; } K::Menu => { self.close(c); return Act::Home; } _ => return Act::Pass,
        }
        Act::None
    }
}

// ───────────── Program and Python lists ─────────────
fn progs(_: &mut Ctx) -> D { Box::new(Pick::new("Program List", vec![], &["EXE", "EDIT", "NEW", "DEL", "DEL-A", "REN", "COPY"], |c, i, k| { let n = c.progs.keys().nth(i).cloned(); let s = n.as_ref().map(|n| c.progs[n].clone()).unwrap_or_default(); match (k, n) { (0, Some(n)) => Act::Push(Box::new(Vm::new(&n, &s))), (1, Some(n)) => Act::Push(Box::new(TextEd::new(&n, &s, false))), (2, _) => ask("Program Name", "", |c, s| { let s: String = s.chars().take(8).collect(); if c.progs.contains_key(&s) { return Act::Msg("Already Exists".into()); } c.progs.insert(s.clone(), String::new()); Act::Replace(Box::new(TextEd::new(&s, "", false))) }), (3, Some(n)) => confirm(&format!("Delete {n}?"), move |c| { c.progs.remove(&n); Act::Pop }), (4, _) => confirm("Delete all programs?", |c| { c.progs.clear(); Act::Pop }), (5, Some(n)) => ask("Rename", &n.clone(), move |c, s| { if c.progs.contains_key(&s) { return Act::Msg("Already Exists".into()); } if let Some(v) = c.progs.remove(&n) { c.progs.insert(s, v); } Act::Pop }), (6, Some(_)) => Act::Copy(s), _ => Act::None } }).refresh(|c| c.progs.iter().map(|(k, v)| format!("{k:<14}:{:>5}", v.len())).collect())) }
fn pys(_: &mut Ctx) -> D { Box::new(Pick::new("Python", vec![], &["RUN", "OPEN", "NEW", "SHELL", "DEL", "COPY"], |c, i, k| { let n = c.pys.keys().nth(i).cloned(); let s = n.as_ref().map(|n| c.pys[n].clone()).unwrap_or_default(); match (k, n) { (0, Some(n)) => Act::Push(Box::new(Shell::new(&n, &s))), (1, Some(n)) => Act::Push(Box::new(TextEd::new(&n, &s, true))), (2, _) => ask("File Name", "", |c, s| { let s = s.to_lowercase(); c.pys.entry(s.clone()).or_default(); let t = c.pys[&s].clone(); Act::Replace(Box::new(TextEd::new(&s, &t, true))) }), (3, _) => ask("Expression or statement", "", |_, s| Act::Replace(Box::new(Shell::new("shell", &format!("try:\n  _r = eval({s:?})\n  if _r is not None: print(repr(_r))\nexcept SyntaxError:\n  exec({s:?})"))))), (4, Some(n)) => confirm(&format!("Delete {n}.py?"), move |c| { c.pys.remove(&n); Act::Pop }), (5, Some(_)) => Act::Copy(s), _ => Act::None } }).refresh(|c| c.pys.keys().map(|k| format!("{k}.py")).collect())) }

// ───────────── Memory, link and system ─────────────
fn link(_: &mut Ctx) -> D { Box::new(Pick::new("Link", st(&["1:Save backup file", "2:Load backup file", "3:Copy backup as text"]), &["SEL"], |c, i, _| match i { 0 => Act::Export, 1 => Act::Import, _ => Act::Copy(serde_json::to_string(c).unwrap_or_default()) })) }
fn memory(_: &mut Ctx) -> D {
    let size = |c: &Ctx| -> Vec<String> { let m = |v: &Vec<Mat>| v.iter().map(|m| m.d.len() * 16).sum::<usize>(); let t = [("Variables", 28 * 16), ("Lists", c.lists.iter().map(|l| l.len() * 16).sum()), ("Matrices", m(&c.mats)), ("Vectors", m(&c.vcts)), ("Strings", c.strs.iter().map(|s| s.len()).sum()), ("Graph functions", c.funcs.iter().map(|f| f.a.src().len() + f.b.src().len()).sum()), ("Programs", c.progs.values().map(|s| s.len()).sum()), ("Python files", c.pys.values().map(|s| s.len()).sum()), ("Spreadsheet", c.sheet.values().map(|s| s.len()).sum()), ("eActivity", c.notes.iter().map(|n| n.lines.iter().map(|l| l.row.src().len()).sum::<usize>()).sum()), ("History", c.history.len() * 32 + c.cas_hist.len() * 32)]; t.iter().map(|(n, k)| format!("{n:<18}:{k:>7} B")).collect() };
    Box::new(Pick::new("Main Memory", vec![], &["DEL"], |_, i, _| confirm("Delete this data?", move |c| { let d = Ctx::default(); match i { 0 => c.vars = d.vars, 1 => { c.lists = d.lists; c.list_names = d.list_names } 2 => c.mats = d.mats, 3 => c.vcts = d.vcts, 4 => c.strs = d.strs, 5 => c.funcs = d.funcs, 6 => c.progs.clear(), 7 => c.pys.clear(), 8 => c.sheet.clear(), 9 => c.notes.clear(), _ => { c.history.clear(); c.cas_hist.clear() } } Act::Pop })).refresh(size))
}
fn system(_: &mut Ctx) -> D { Box::new(Pick::new("System Manager", vec![], &["SEL"], |c, i, _| match i { 0 => Act::Push(model_picker(false)), 1 => setup(c), 2 => confirm("Reset setup data?", |c| { c.set = Settings::default(); c.win = Win::default(); Act::Pop }), 3 => confirm("Reset all memory?", |c| { let m = c.model; *c = Ctx::default(); c.model = m; Act::Reset }), _ => Act::Push(Box::new(Lines::new("Version", st(&["Abscissa 1.0", "", "Independent graphing calculator.", "Not made or endorsed by CASIO.", "", "Python: MicroPython (MIT)"])))) }).refresh(|c| vec![format!("1:Model ({})", c.model().name()), "2:Set Up".into(), "3:Reset setup".into(), "4:Reset all memory".into(), "5:Version".into()])) }

// ───────────── Math Box ─────────────
fn mathbox(_: &mut Ctx) -> D {
    Box::new(Pick::new("Math Box", st(&["1:Dice Roll", "2:Coin Toss", "3:Number Line", "4:Unit Circle"]), &["SEL"], |c, i, _| match i {
        0 | 1 => { let f = if i == 0 { vec![ch("Dice", &["1", "2", "3"], 1), nm("Attempts", 100.0), ch("Show", &["Sum", "Differ"], 0)] } else { vec![ch("Coins", &["1", "2", "3"], 0), nm("Attempts", 100.0)] }; Act::Push(Box::new(Form::new(if i == 0 { "Dice Roll" } else { "Coin Toss" }, f, &["EXE"], move |c, v, k| { if k > 0 { return Act::None; } let n = v[1]; if !(1.0..=9999.0).contains(&n) { return Act::Fail(Err::Range); } let q = v[0] as usize + 1; let sides = if i == 0 { 6.0 } else { 2.0 }; let mut h: BTreeMap<i64, f64> = BTreeMap::new(); let mut l = vec![]; for _ in 0..n as usize { let d: Vec<i64> = (0..q).map(|_| (c.rand() * sides).floor() as i64 + (i == 0) as i64).collect(); let s = if i == 0 && v[2] == 1.0 && q > 1 { d.iter().max().unwrap() - d.iter().min().unwrap() } else { d.iter().sum() }; *h.entry(s).or_default() += 1.0; l.push(r(s as f64)); } c.lists[0] = l; let (lo, hi) = (*h.keys().next().unwrap() as f64, *h.keys().last().unwrap() as f64); let top = h.values().cloned().fold(0.0, f64::max); c.win = Win { xmin: lo - 1.0, xmax: hi + 1.0, xscl: 1.0, ymin: -top * 0.2, ymax: top * 1.2, yscl: scale(top), ..c.win }; let p = h.iter().map(|(k, v)| (*k as f64 - 0.4, *k as f64 + 0.4, *v)).collect(); let lines: Vec<String> = h.iter().map(|(k, v)| format!("{k:>5}  Freq {v:>5}  {}", short(v / n, &c.set, 6))).collect(); let mut w = View::new(vec![Plot::Bars { p, col: ORANGE }]); w.note = "Results are in List 1".into(); let _ = Act::Push(Box::new(w)); let (pl, wn) = (h.clone(), c.win); Act::Push(Box::new(Lines::new("Relative Frequency", lines).with(&["GRPH"], move |c, _| { c.win = wn; let mut w = View::new(vec![Plot::Bars { p: pl.iter().map(|(k, v)| (*k as f64 - 0.4, *k as f64 + 0.4, *v)).collect(), col: ORANGE }]); w.note = "Results are in List 1".into(); Act::Push(Box::new(w)) }))) }).keep(c, &format!("box{i}")))) }
        2 => Act::Push(Box::new(Form::new("Number Line", vec![ch("Type A", &["x≤b", "x<b", "x≥a", "x>a", "a≤x≤b", "a<x<b"], 4), nm("a", -2.0), nm("b", 3.0), ch("Type B", &["None", "x≤b", "x<b", "x≥a", "x>a", "a≤x≤b", "a<x<b"], 0), nm("a2", 0.0), nm("b2", 5.0)], &["DRAW"], |c, v, k| { if k > 0 { return Act::None; } let mut e: Vec<f64> = vec![v[1], v[2]]; if v[3] > 0.0 { e.extend([v[4], v[5]]); } let (lo, hi) = (e.iter().cloned().fold(0.0, f64::min), e.iter().cloned().fold(0.0, f64::max)); let m = (hi - lo).max(1.0) * 0.3; c.win = Win { xmin: lo - m, xmax: hi + m, xscl: scale(hi - lo + 2.0 * m), ymin: -2.0, ymax: 4.0, yscl: 10.0, ..c.win }; let w = c.win; let mut p = vec![]; let mut one = |t: usize, a: f64, b: f64, y: f64, col: u32| { let (x0, x1) = match t { 0 | 1 => (w.xmin, b), 2 | 3 => (a, w.xmax), _ => (a, b) }; p.push(Plot::Seg(x0, y, x1, y, col)); for x in [x0, x1] { if x != w.xmin && x != w.xmax { p.push(Plot::Seg(x, 0.0, x, y, col)); p.push(Plot::Pts { p: vec![(x, y)], mark: if t % 2 == 0 { 2 } else { 0 }, line: false, col }); p.push(Plot::Txt(x, -0.4, short(x, &c.set, 5))); } } }; one(v[0] as usize, v[1], v[2], 1.2, BLUE); if v[3] > 0.0 { one(v[3] as usize - 1, v[4], v[5], 2.4, RED); } Act::Push(Box::new(View::new(p))) }).keep(c, "box2"))),
        _ => Act::Push(Box::new(Form::new("Unit Circle", vec![nm("θ", if c.set.angle == Angle::Deg { 30.0 } else { 1.0 })], &["DRAW"], |c, v, k| { if k > 0 { return Act::None; } let t = v[0] * c.unit(); let (s, q) = t.sin_cos(); c.win = Win { xmin: -1.8, xmax: 1.8, xscl: 0.5, ymin: -1.2, ymax: 1.2, yscl: 0.5, ..c.win }; let mut w = View::new(vec![Plot::Pts { p: (0..=120).map(|i| { let a = i as f64 * std::f64::consts::PI / 60.0; (a.cos(), a.sin()) }).collect(), mark: 9, line: true, col: INK }, Plot::Seg(0.0, 0.0, q, s, BLUE), Plot::Seg(q, 0.0, q, s, RED), Plot::Seg(0.0, 0.0, q, 0.0, GREEN)]); w.note = format!("cos={} sin={}", short(sp::tidy(q, 1e-14), &c.set, 9), short(sp::tidy(s, 1e-14), &c.set, 9)); Act::Push(Box::new(w)) }))),
    }))
}

// ───────────── Geometry ─────────────
struct Geo { pts: Vec<(f64, f64)>, fig: Vec<(u8, Vec<usize>)>, cur: (i32, i32), tool: u8, pend: Vec<usize>, grab: Option<usize>, undo: Vec<(Vec<(f64, f64)>, Vec<(u8, Vec<usize>)>)>, info: String }
fn geometry(_: &mut Ctx) -> D { Box::new(Geo { pts: vec![], fig: vec![], cur: (96, 60), tool: 0, pend: vec![], grab: None, undo: vec![], info: "Pick a tool, EXE places points".into() }) }
const GTOOL: [&str; 9] = ["Move", "Point", "Segmt", "Line", "Circl", "Tri", "Polyg", "MidPt", "Perp"];
impl Geo {
    fn near(&self) -> Option<usize> { self.pts.iter().enumerate().map(|(i, p)| (i, (p.0 - self.cur.0 as f64).hypot(p.1 - self.cur.1 as f64))).filter(|p| p.1 < 6.0).min_by(|a, b| a.1.total_cmp(&b.1)).map(|p| p.0) }
    fn measure(&mut self, c: &Ctx) { let u = 10.0; let d = |a: (f64, f64), b: (f64, f64)| (a.0 - b.0).hypot(a.1 - b.1) / u; let f = |x: f64| short(sp::tidy(x, 1e-9), &c.set, 7); if let Some((k, v)) = self.fig.last() { let p: Vec<(f64, f64)> = v.iter().map(|i| self.pts[*i]).collect(); self.info = match k { 2 | 3 => format!("Length {}", f(d(p[0], p[1]))), 4 => { let q = d(p[0], p[1]); format!("r={} Area={}", f(q), f(q * q * std::f64::consts::PI)) } 5 | 6 => { let n = p.len(); let a: f64 = (0..n).map(|i| p[i].0 * p[(i + 1) % n].1 - p[(i + 1) % n].0 * p[i].1).sum::<f64>().abs() / 2.0 / u / u; let l: f64 = (0..n).map(|i| d(p[i], p[(i + 1) % n])).sum(); if n == 3 { let an = |i: usize| { let (a, b, e) = (p[i], p[(i + 1) % 3], p[(i + 2) % 3]); let (v, w) = ((b.0 - a.0, b.1 - a.1), (e.0 - a.0, e.1 - a.1)); ((v.0 * w.0 + v.1 * w.1) / (v.0.hypot(v.1) * w.0.hypot(w.1))).acos().to_degrees() }; format!("Area {} ∠{}°{}°{}°", f(a), short(an(0), &c.set, 4), short(an(1), &c.set, 4), short(an(2), &c.set, 4)) } else { format!("Area {} Perim {}", f(a), f(l)) } } _ => String::new() }; } }
    fn put(&mut self, c: &Ctx) { self.undo.push((self.pts.clone(), self.fig.clone())); let i = self.near().unwrap_or_else(|| { self.pts.push((self.cur.0 as f64, self.cur.1 as f64)); self.pts.len() - 1 }); self.pend.push(i); let need = match self.tool { 1 => 1, 2 | 3 | 4 | 7 => 2, 5 | 8 => 3, _ => 99 }; let closed = self.tool == 6 && self.pend.len() > 3 && self.pend[0] == i; if closed { self.pend.pop(); }
        if self.pend.len() == need || closed { let p = std::mem::take(&mut self.pend); match self.tool { 1 => {} 7 => { let (a, b) = (self.pts[p[0]], self.pts[p[1]]); self.pts.push(((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0)); self.fig.push((2, p)); } 8 => { let (a, b, q) = (self.pts[p[0]], self.pts[p[1]], self.pts[p[2]]); let d = (b.0 - a.0, b.1 - a.1); let t = ((q.0 - a.0) * d.0 + (q.1 - a.1) * d.1) / (d.0 * d.0 + d.1 * d.1).max(1e-9); self.pts.push((a.0 + t * d.0, a.1 + t * d.1)); let n = self.pts.len() - 1; self.fig.push((2, vec![p[2], n])); } t => self.fig.push((t, p)) } self.measure(c); } else { self.info = format!("Point {} placed{}", self.pend.len(), if self.tool == 6 { "; end on the first" } else { "" }); } }
}
impl Screen for Geo {
    fn soft(&self, _c: &Ctx) -> Vec<String> { let mut v: Vec<String> = GTOOL.iter().map(|s| s.to_string()).collect(); v.extend(st(&["UNDO", "CLEAR"])); v }
    fn draw(&mut self, _c: &mut Ctx, fb: &mut Fb, b: bool) {
        for x in (6..W).step_by(10) { for y in (0..fb.h - 10).step_by(10) { fb.set(x, y, GREY); } }
        for (n, (k, v)) in self.fig.iter().enumerate() { let col = PENS[n % 6]; let p: Vec<(i32, i32)> = v.iter().map(|i| (self.pts[*i].0 as i32, self.pts[*i].1 as i32)).collect(); match k { 2 => fb.line(p[0].0, p[0].1, p[1].0, p[1].1, col), 3 => { let (dx, dy) = (p[1].0 - p[0].0, p[1].1 - p[0].1); fb.line(p[0].0 - 8 * dx, p[0].1 - 8 * dy, p[0].0 + 8 * dx, p[0].1 + 8 * dy, col); } 4 => { let q = ((p[1].0 - p[0].0) as f64).hypot((p[1].1 - p[0].1) as f64); let s = fb.s as f64; for i in 0..720 { let t = i as f64 * std::f64::consts::PI / 360.0; let (x, y) = ((p[0].0 as f64 + q * t.cos()) * s, (p[0].1 as f64 + q * t.sin()) * s); fb.dot(x as i32, y as i32, col); if s > 1.0 { fb.dot(x as i32 + 1, y as i32, col); } } } _ => for i in 0..p.len() { let q = p[(i + 1) % p.len()]; fb.line(p[i].0, p[i].1, q.0, q.1, col); } } }
        for w in self.pend.windows(2) { let (a, b) = (self.pts[w[0]], self.pts[w[1]]); if self.tool == 6 { fb.line(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, GREY); } }
        for (i, p) in self.pts.iter().enumerate() { fb.fill(p.0 as i32 - 1, p.1 as i32 - 1, 3, 3, INK); if i < 26 { fb.text(p.0 as i32 + 3, p.1 as i32 - 8, &((b'A' + i as u8) as char).to_string(), INK); } }
        if b || self.grab.is_some() { let (x, y) = self.cur; for d in 2..5 { fb.set(x + d, y, RED); fb.set(x - d, y, RED); fb.set(x, y + d, RED); fb.set(x, y - d, RED); } }
        fb.fill(0, fb.h - 19, W, 9, BG); fb.text(1, fb.h - 18, &clip(&format!("{}:{}", GTOOL[self.tool as usize], self.info), 31), INK);
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        let mv = |s: &mut Self, x: i32, y: i32| { s.cur = (x.clamp(0, W - 1), y.clamp(0, 140)); if let Some(i) = s.grab { s.pts[i] = (s.cur.0 as f64, s.cur.1 as f64); s.measure(c); } };
        match k { K::Left => mv(self, self.cur.0 - 2, self.cur.1), K::Right => mv(self, self.cur.0 + 2, self.cur.1), K::Up => mv(self, self.cur.0, self.cur.1 - 2), K::Down => mv(self, self.cur.0, self.cur.1 + 2),
            K::Exe => { if self.tool == 0 { self.grab = if self.grab.is_some() { None } else { self.near() }; } else { self.put(c); } } K::Touch(x, y) => { self.cur = (*x, *y); if self.tool == 0 { self.grab = self.near(); } else { self.put(c); } } K::Drag(x, y) => if self.tool == 0 { mv(self, *x, *y) },
            K::F(9) | K::Undo => { if let Some((p, f)) = self.undo.pop() { self.pts = p; self.fig = f; self.pend.clear(); self.grab = None; } } K::F(10) => { self.undo.push((self.pts.clone(), self.fig.clone())); self.pts.clear(); self.fig.clear(); self.pend.clear(); self.info.clear(); } K::F(i) if *i < 9 => { self.tool = *i as u8; self.pend.clear(); self.grab = None; self.info = ["drag a point", "tap a place", "2 points", "2 points", "centre, edge", "3 corners", "tap corners", "2 points", "line A,B then point"][*i].into(); }
            K::Ac => self.pend.clear(), K::Exit => return Act::Pop, _ => return Act::Pass }
        Act::None
    }
}
