//! CASIO-style BASIC: a resumable interpreter that runs a slice of statements per frame.
use crate::ctx::*;
use crate::format;
use crate::gfx::*;
use crate::graph::{fun, Plot, View};
use crate::num::{c as cx, r, Err, Mat, Res, Value, C};
use crate::parser::{lex, split_top, Ex};
use crate::stats;
use crate::ui::*;

const COLS: usize = 32;
#[derive(Clone, Debug)]
enum Lp { For(u8, f64, f64, usize), While(usize), Do(usize) }
struct Frame { name: String, st: Vec<String>, pc: usize, lp: Vec<Lp> }
enum S { Run, Pause, Input(String), Menu(Vec<(String, String)>, usize), Done, Halt(Err, String) }
pub struct Vm { f: Vec<Frame>, text: Vec<Vec<char>>, cy: usize, s: S, en: Entry, sin: Option<crate::cell::Edit>, plots: Vec<Plot>, gfx: bool, last: Option<Value>, rows: usize, view: Option<View>, top: usize }

/// Breaks source into statements.
fn split(src: &str) -> Vec<String> {
    let mut o = vec![];
    for line in src.split('\n') {
        if line.trim_start().starts_with('\'') { continue; }
        for part in split_top(line, ':') {
            let mut t = part.trim();
            loop {
                for k in ["Then", "Else"] { if let Some(x) = t.strip_prefix(k) { if !x.starts_with(char::is_alphanumeric) { o.push(k.to_string()); t = x.trim(); } } }
                let (mut q, mut cut) = (false, None);
                for (i, ch) in t.char_indices() { if ch == '"' { q = !q; } if !q && (ch == '⇒' || ch == '◢') { cut = Some((i, ch)); break; } }
                match cut { Some((i, '⇒')) => { o.push(t[..i + '⇒'.len_utf8()].to_string()); t = t[i + '⇒'.len_utf8()..].trim(); } Some((i, ch)) => { if i > 0 { o.push(t[..i].to_string()); } o.push("◢".into()); t = t[i + ch.len_utf8()..].trim(); } None => { if !t.is_empty() { o.push(t.to_string()); } break; } }
                if t.is_empty() { break; }
            }
        }
    }
    o
}
fn word<'a>(s: &'a str, k: &str) -> Option<&'a str> { s.strip_prefix(k).filter(|x| k.ends_with(' ') || x.is_empty() || !x.starts_with(|c: char| c.is_alphanumeric())).map(|x| x.trim()) }

impl Vm {
    pub fn new(name: &str, src: &str) -> Vm { Vm { f: vec![Frame { name: name.into(), st: split(src), pc: 0, lp: vec![] }], text: vec![], cy: 0, s: S::Run, en: Entry::default(), sin: None, plots: vec![], gfx: false, last: None, rows: 14, view: None, top: 0 } }
    fn print(&mut self, t: &str, right: bool) {
        self.gfx = false;
        let ch: Vec<char> = t.chars().collect();
        let mut parts: Vec<Vec<char>> = ch.chunks(COLS).map(|c| c.to_vec()).collect();
        if parts.is_empty() { parts.push(vec![]); }
        for mut p in parts { if right && p.len() < COLS { let mut v = vec![' '; COLS - p.len()]; v.append(&mut p); p = v; } while self.text.len() <= self.cy { self.text.push(vec![]); } self.text[self.cy] = p; self.cy += 1; if self.cy >= self.rows { self.text.remove(0); self.cy -= 1; } }
    }
    fn show(&mut self, c: &Ctx, v: &Value) { match v { Value::M(m) => for i in 0..m.rows.min(8) { let t: Vec<String> = (0..m.cols).map(|j| format::short(m.at(i, j).re, &c.set, 6)).collect(); self.print(&format!("[{}]", t.join(" ")), false); }, Value::S(s) => self.print(&s.clone(), false), v => { let t = format::value(v, &c.set, c.unit()); self.print(&t, true) } } }
    fn seek(&mut self, open: &[&str], close: &[&str], stop: &[&str]) -> Res<()> { // from pc forward, honouring nesting
        let f = self.f.last_mut().unwrap(); let mut d = 0;
        while f.pc < f.st.len() { let s = &f.st[f.pc]; f.pc += 1; if d == 0 && stop.iter().any(|k| word(s, k).is_some()) { return Ok(()); } if open.iter().any(|k| word(s, k).is_some()) { d += 1; } else if close.iter().any(|k| word(s, k).is_some()) { if d == 0 { return Ok(()); } d -= 1; } }
        Err(Err::Nesting)
    }
    fn list(&self, c: &mut Ctx, t: &str) -> Res<usize> { match crate::parser::parse(t)? { Ex::List(n) => { let i = c.eval(&n)?.int()?; if (1..=26).contains(&i) { Ok(i as usize - 1) } else { Err(Err::Arg) } } _ => Err(Err::Syntax) } }
    fn var(&self, t: &str) -> Res<u8> { match lex(t)?.as_slice() { [crate::parser::T::V(v)] => Ok(*v), _ => Err(Err::Syntax) } }

    fn step(&mut self, c: &mut Ctx) -> Res<()> {
        let f = self.f.last_mut().unwrap();
        if f.pc >= f.st.len() {
            if self.f.len() > 1 { self.f.pop(); return Ok(()); }
            if let Some(v) = self.last.take() { self.show(c, &v); }
            self.s = S::Done; return Ok(());
        }
        let s = f.st[f.pc].clone(); f.pc += 1; let pc = f.pc;
        let last = std::mem::take(&mut self.last);
        let nums = |c: &mut Ctx, t: &str| -> Res<Vec<f64>> { split_top(t, ',').into_iter().map(|x| c.real_str(x)).collect() };
        if s == "◢" { if let Some(v) = last { self.show(c, &v); } self.s = S::Pause; return Ok(()); }
        if let Some(q) = s.strip_suffix('⇒') { if c.exec(q)?.num()?.is_zero() { let f = self.f.last_mut().unwrap(); if f.pc < f.st.len() { f.pc += 1; while f.st.get(f.pc).map_or(false, |x| x == "◢") { f.pc += 1; } } } return Ok(()); }
        macro_rules! w { ($k:expr) => { word(&s, $k) } }
        if let Some(x) = w!("If") { if c.eval_str(x)?.num()?.is_zero() { self.seek(&["If"], &["IfEnd"], &["Else"])?; } return Ok(()); }
        if s == "Then" || s == "IfEnd" { return Ok(()); }
        if s == "Else" { return self.seek(&["If"], &["IfEnd"], &[]); }
        if let Some(x) = w!("For") {
            let (a, rest) = x.split_once("To").ok_or(Err::Syntax)?; let (b, st) = match rest.split_once("Step") { Some((b, s)) => (b, c.real_str(s)?), None => (rest, 1.0) };
            let (e, v) = a.rsplit_once('→').ok_or(Err::Syntax)?; let v = self.var(v)?; let x0 = c.real_str(e)?; let end = c.real_str(b)?; if st == 0.0 { return Err(Err::Arg); }
            c.vars[v as usize] = r(x0);
            if (st > 0.0 && x0 > end) || (st < 0.0 && x0 < end) { return self.seek(&["For"], &["Next"], &[]); }
            self.f.last_mut().unwrap().lp.push(Lp::For(v, end, st, pc)); return Ok(());
        }
        if s == "Next" { let f = self.f.last_mut().unwrap(); let Some(Lp::For(v, end, st, p)) = f.lp.last().cloned() else { return Err(Err::Nesting) }; let x = c.vars[v as usize] + r(st); c.vars[v as usize] = x; if (st > 0.0 && x.re <= end) || (st < 0.0 && x.re >= end) { f.pc = p; } else { f.lp.pop(); } return Ok(()); }
        if let Some(x) = w!("While") { if c.eval_str(x)?.num()?.is_zero() { self.seek(&["While"], &["WhileEnd"], &[])?; } else { self.f.last_mut().unwrap().lp.push(Lp::While(pc - 1)); } return Ok(()); }
        if s == "WhileEnd" { let f = self.f.last_mut().unwrap(); let Some(Lp::While(p)) = f.lp.pop() else { return Err(Err::Nesting) }; f.pc = p; return Ok(()); }
        if s == "Do" { self.f.last_mut().unwrap().lp.push(Lp::Do(pc)); return Ok(()); }
        if let Some(x) = w!("LpWhile") { let y = c.eval_str(x)?.num()?; let f = self.f.last_mut().unwrap(); let Some(Lp::Do(p)) = f.lp.last().cloned() else { return Err(Err::Nesting) }; if y.is_zero() { f.lp.pop(); } else { f.pc = p; } return Ok(()); }
        if s == "Break" { let l = self.f.last_mut().unwrap().lp.pop().ok_or(Err::Nesting)?; let (o, e) = match l { Lp::For(..) => ("For", "Next"), Lp::While(_) => ("While", "WhileEnd"), Lp::Do(_) => ("Do", "LpWhile") }; return self.seek(&[o], &[e], &[]); }
        if s == "Return" { if self.f.len() > 1 { self.f.pop(); } else { self.s = S::Done; } return Ok(()); }
        if s == "Stop" { self.s = S::Done; return Ok(()); }
        if w!("Lbl").is_some() { return Ok(()); }
        if let Some(x) = w!("Goto") { return self.goto(x); }
        if let Some(x) = w!("Isz").map(|x| (x, 1.0)).or(w!("Dsz").map(|x| (x, -1.0))) { let v = self.var(x.0)?; let y = c.vars[v as usize] + r(x.1); c.vars[v as usize] = y; if y.is_zero() { self.f.last_mut().unwrap().pc += 1; } return Ok(()); }
        if let Some(x) = w!("Prog") { let n = x.trim_matches('"').to_string(); let src = c.progs.get(&n).ok_or(Err::Goto)?.clone(); if self.f.len() > 10 { return Err(Err::Nesting); } self.f.push(Frame { name: n, st: split(&src), pc: 0, lp: vec![] }); return Ok(()); }
        if let Some(x) = w!("Menu") { let p = split_top(x, ','); let q = |t: &str| t.trim().trim_matches('"').to_string(); let v = p[1..].chunks(2).filter(|k| k.len() == 2).map(|k| (q(k[0]), k[1].trim().to_string())).collect(); self.print(&q(p[0]), false); self.s = S::Menu(v, 0); return Ok(()); }
        if let Some(x) = w!("Locate") { let p = split_top(x, ','); if p.len() != 3 { return Err(Err::Syntax); } let (x, y) = (c.eval_str(p[0])?.int()?, c.eval_str(p[1])?.int()?); if !(1..=COLS as i64).contains(&x) || !(1..=self.rows as i64).contains(&y) { return Err(Err::Arg); } let t = match c.eval_str(p[2])? { Value::S(s) => s, v => format::value(&v, &c.set, c.unit()) }; let y = y as usize - 1; self.gfx = false; while self.text.len() <= y { self.text.push(vec![]); } let l = &mut self.text[y]; for (i, ch) in t.chars().enumerate() { let k = x as usize - 1 + i; if k >= COLS { break; } while l.len() <= k { l.push(' '); } l[k] = ch; } return Ok(()); }
        if s == "ClrText" { self.text.clear(); self.cy = 0; self.gfx = false; return Ok(()); }
        if s == "ClrGraph" || s == "Cls" { self.plots.clear(); if s == "ClrGraph" { c.win = Win::default(); } return Ok(()); }
        if let Some(x) = w!("ClrList") { if x.is_empty() { c.lists.iter_mut().for_each(|l| l.clear()); } else { let i = if let Ok(k) = x.parse::<usize>() { k - 1 } else { self.list(c, x)? }; c.lists.get_mut(i).ok_or(Err::Arg)?.clear(); } return Ok(()); }
        if let Some(x) = w!("ClrMat").map(|x| (x, false)).or(w!("ClrVct").map(|x| (x, true))) { let m = if x.1 { &mut c.vcts } else { &mut c.mats }; if x.0.is_empty() { m.iter_mut().for_each(|m| *m = Mat::default()); } else { let v = lex(x.0)?; let Some(crate::parser::T::V(i)) = v.last() else { return Err(Err::Syntax) }; m[*i as usize % 26] = Mat::default(); } return Ok(()); }
        if s == "DrawGraph" { let v = View::graph(c)?; self.plots.extend(v.plots); self.graph(c, true); return Ok(()); }
        if s == "DrawStat" { for i in 0..3 { if c.sgraph[i].on { self.plots.extend(crate::apps::stat_plots(c, i)?); } } self.graph(c, true); return Ok(()); }
        if s == "DispF-Tbl" { let t = crate::graph::Table::new(c); c.tmp.insert("pushtable", 1.0); let _ = t; return Ok(()); }
        if let Some(x) = w!("ViewWindow") { let v = nums(c, x)?; let w = &mut c.win; let mut it = v.into_iter(); for k in [&mut w.xmin, &mut w.xmax, &mut w.xscl, &mut w.ymin, &mut w.ymax, &mut w.yscl, &mut w.tmin, &mut w.tmax, &mut w.tptch] { if let Some(y) = it.next() { *k = y; } } if c.win.xmin == c.win.xmax || c.win.ymin == c.win.ymax { return Err(Err::Range); } return Ok(()); }
        for (k, kd) in [("Graph Y=", FKind::Y), ("Graph X=", FKind::X), ("Graph r=", FKind::R), ("Graph Y>", FKind::YGt), ("Graph Y<", FKind::YLt), ("Graph Y≥", FKind::YGe), ("Graph Y≤", FKind::YLe)] { if let Some(x) = s.strip_prefix(k) { let p = fun(c, x, kd, BLUE)?; self.plots.push(p); self.graph(c, false); return Ok(()); } }
        for (k, on) in [("G_SelOn ", true), ("G_SelOff ", false)] { if let Some(x) = s.strip_prefix(k) { let i = c.real_str(x)? as usize; c.funcs.get_mut(i.wrapping_sub(1)).ok_or(Err::Arg)?.on = on; return Ok(()); } }
        let w0 = c.win; let col = RED;
        let mut g: Option<Vec<Plot>> = None;
        if let Some(x) = w!("PlotOn").or(w!("Plot")) { let v = nums(c, x)?; if v.len() < 2 { return Err(Err::Syntax); } g = Some(vec![Plot::Pts { p: vec![(v[0], v[1])], mark: 8, line: false, col }]); }
        else if let Some(x) = w!("PxlOn") { let v = nums(c, x)?; if v.len() < 2 { return Err(Err::Syntax); } g = Some(vec![Plot::Pts { p: vec![(w0.xmin + (v[1] - 1.0) / 126.0 * (w0.xmax - w0.xmin), w0.ymax - (v[0] - 1.0) / 62.0 * (w0.ymax - w0.ymin))], mark: 8, line: false, col }]); }
        else if let Some(x) = w!("F-Line") { let v = nums(c, x)?; if v.len() < 4 { return Err(Err::Syntax); } g = Some(vec![Plot::Seg(v[0], v[1], v[2], v[3], col)]); }
        else if let Some(x) = w!("Circle") { let v = nums(c, x)?; if v.len() < 3 { return Err(Err::Syntax); } g = Some(vec![Plot::Pts { p: (0..=90).map(|i| { let t = i as f64 * std::f64::consts::PI / 45.0; (v[0] + v[2] * t.cos(), v[1] + v[2] * t.sin()) }).collect(), mark: 9, line: true, col }]); }
        else if let Some(x) = w!("Vertical") { let v = c.real_str(x)?; g = Some(vec![Plot::Seg(v, w0.ymin, v, w0.ymax, col)]); }
        else if let Some(x) = w!("Horizontal") { let v = c.real_str(x)?; g = Some(vec![Plot::Seg(w0.xmin, v, w0.xmax, v, col)]); }
        else if let Some(x) = w!("Text") { let p = split_top(x, ','); if p.len() != 3 { return Err(Err::Syntax); } let (a, b) = (c.real_str(p[0])?, c.real_str(p[1])?); let t = match c.eval_str(p[2])? { Value::S(s) => s, v => format::value(&v, &c.set, c.unit()) }; g = Some(vec![Plot::Txt(w0.xmin + (b - 1.0) / 126.0 * (w0.xmax - w0.xmin), w0.ymax - (a - 1.0) / 62.0 * (w0.ymax - w0.ymin), t)]); }
        if let Some(p) = g { self.plots.extend(p); self.graph(c, false); return Ok(()); }
        match s.as_str() { "Deg" => c.set.angle = Angle::Deg, "Rad" => c.set.angle = Angle::Rad, "Gra" => c.set.angle = Angle::Gra, "AxesOn" => c.set.axes = true, "AxesOff" => c.set.axes = false, "GridOn" => c.set.grid = true, "GridOff" => c.set.grid = false, "CoordOn" => c.set.coord = true, "CoordOff" => c.set.coord = false, "LabelOn" => c.set.labels = true, "LabelOff" => c.set.labels = false, "Real" => c.set.cplx = Cplx::Real, "a+bi" => c.set.cplx = Cplx::Rect, "r∠θ" => c.set.cplx = Cplx::Polar, "G-Connect" => c.set.connect = true, "G-Plot" => c.set.connect = false, "Norm" => c.set.disp = Disp::Norm1, "Eng" | "EngOn" => c.set.disp = Disp::Eng, "EngOff" | "FuncOn" | "FuncOff" | "S-WindAuto" | "S-WindMan" | "BG-None" => {}
            _ => {
                for (k, i) in [("Fix ", 0), ("Sci ", 1), ("Norm ", 2)] { if let Some(x) = s.strip_prefix(k) { if let Ok(n) = x.trim().parse::<u8>() { c.set.disp = match i { 0 => Disp::Fix(n.min(9)), 1 => Disp::Sci(n.min(9)), _ => if n == 2 { Disp::Norm2 } else { Disp::Norm1 } }; return Ok(()); } } }
                for (k, up) in [("SortA(", true), ("SortD(", false)] { if let Some(x) = s.strip_prefix(k) { let ix: Vec<usize> = split_top(x.trim_end_matches(')'), ',').into_iter().map(|t| self.list(c, t)).collect::<Res<_>>()?; crate::apps::sort_lists(c, &ix, up)?; return Ok(()); } }
                for (k, n) in [("Swap ", 3), ("*Row+ ", 4), ("*Row ", 3), ("Row+ ", 3)] { if let Some(x) = s.strip_prefix(k) { let p = split_top(x, ','); if p.len() != n { return Err(Err::Syntax); } let o = if k.starts_with('*') { 1 } else { 0 }; let kf = if o == 1 { c.eval_str(p[0])?.num()? } else { r(1.0) }; let crate::parser::T::V(m) = lex(p[o])?[0] else { return Err(Err::Syntax) }; let i = |c: &mut Ctx, j: usize| -> Res<usize> { let v = c.eval_str(p[j])?.int()?; Ok(v as usize - 1) }; let (a, b) = (i(c, o + 1)?, if o + 2 < n { i(c, o + 2)? } else { 0 }); let mt = c.mats.get_mut(m as usize).ok_or(Err::Syntax)?; if a >= mt.rows || b >= mt.rows { return Err(Err::Dim); } match k { "Swap " => mt.swap(a, b), "*Row " => for j in 0..mt.cols { let v = mt.at(a, j) * kf; mt.set(a, j, v); }, _ => for j in 0..mt.cols { let v = mt.at(b, j) + mt.at(a, j) * kf; mt.set(b, j, v); } } return Ok(()); } }
                if let Some(x) = s.strip_prefix("1-Variable ") { let l: Vec<Vec<f64>> = split_top(x, ',').into_iter().map(|t| c.eval_str(t)?.list().map(|v| v.iter().map(|z| z.re).collect())).collect::<Res<_>>()?; let o = stats::one_var(&l[0], l.get(1).map(|v| v.as_slice()))?; self.stat(c, &o); return Ok(()); }
                if let Some(x) = s.strip_prefix("2-Variable ") { let l: Vec<Vec<f64>> = split_top(x, ',').into_iter().map(|t| c.eval_str(t)?.list().map(|v| v.iter().map(|z| z.re).collect())).collect::<Res<_>>()?; if l.len() < 2 { return Err(Err::Syntax); } let o = stats::two_var(&l[0], &l[1], l.get(2).map(|v| v.as_slice()))?; self.stat(c, &o); return Ok(()); }
                use stats::Reg::*;
                for (k, g) in [("LinearReg(ax+b) ", Linear), ("LinearReg(a+bx) ", LinearAB), ("LinearReg ", Linear), ("Med-MedLine ", MedMed), ("QuadReg ", Quad), ("CubicReg ", Cubic), ("QuartReg ", Quart), ("LogReg ", Log), ("ExpReg(a·e^bx) ", ExpE), ("ExpReg(a·b^x) ", ExpAB), ("ExpReg ", ExpE), ("PowerReg ", Power), ("SinReg ", Sin), ("LogisticReg ", Logistic)] { if let Some(x) = s.strip_prefix(k) { let l: Vec<Vec<f64>> = split_top(x, ',').into_iter().map(|t| c.eval_str(t)?.list().map(|v| v.iter().map(|z| z.re).collect())).collect::<Res<_>>()?; if l.len() < 2 { return Err(Err::Syntax); } let (_, o) = stats::regress(g, &l[0], &l[1], l.get(2).map(|v| v.as_slice()))?; crate::apps::store_reg(c, &o); self.print(g.formula(), false); for (n, v) in &o { self.print(&format!(" {n}={}", format::num(*v, &c.set)), false); } return Ok(()); } }
                // Input command.
                let (mut q, mut at) = (false, None); for (i, ch) in s.char_indices() { if ch == '"' { q = !q; } if ch == '?' && !q { at = Some(i); break; } }
                if let Some(i) = at { let p = s[..i].trim(); let t = s[i + 1..].trim().strip_prefix('→').ok_or(Err::Syntax)?.trim().to_string(); let pr = if p.is_empty() { "?".to_string() } else { format!("{}?", p.trim_matches('"')) }; self.print(&pr, false); if t.starts_with("Str") { self.sin = Some(Default::default()); } self.s = S::Input(t); return Ok(()); }
                let v = c.exec(&s)?;
                if s.starts_with('"') && matches!(v, Value::S(_)) && lex(&s)?.len() == 1 { self.show(c, &v); } else { self.last = Some(v); }
            } }
        Ok(())
    }
    fn stat(&mut self, c: &mut Ctx, o: &stats::Out) { for (k, v) in o { c.stat.insert(k.to_string(), *v); } for (k, v) in o { self.print(&format!("{k}={}", format::num(*v, &c.set)), false); } }
    fn graph(&mut self, _c: &mut Ctx, pause: bool) { self.gfx = true; self.view = None; let _ = pause; }
    fn goto(&mut self, x: &str) -> Res<()> { let f = self.f.last_mut().unwrap(); let i = f.st.iter().position(|s| word(s, "Lbl").map_or(false, |y| y == x.trim())).ok_or(Err::Goto)?; f.pc = i; f.lp.clear(); Ok(()) }
    fn run(&mut self, c: &mut Ctx, n: usize) { for _ in 0..n { if !matches!(self.s, S::Run) { return; } if let Err(e) = self.step(c) { let f = self.f.last().unwrap(); let at = f.st.get(f.pc.saturating_sub(1)).cloned().unwrap_or_default(); self.s = S::Halt(e, format!("{}: {at}", f.name)); } } }
    /// Runs without a screen (tests): inputs are supplied in order; returns printed text.
    pub fn batch(&mut self, c: &mut Ctx, inputs: &[&str]) -> Vec<String> { let mut it = inputs.iter(); for _ in 0..200_000 { match &self.s { S::Run => self.run(c, 1), S::Pause => self.s = S::Run, S::Input(t) => { let t = t.clone(); let v = it.next().unwrap_or(&"0"); if c.exec(&format!("{v}→{t}")).is_err() { break; } self.s = S::Run; } S::Menu(v, _) => { let l = v[it.next().and_then(|x| x.parse::<usize>().ok()).unwrap_or(1) - 1].1.clone(); self.s = S::Run; let _ = self.goto(&l); } S::Done => break, S::Halt(e, at) => { let t = format!("{e:?} {at}"); self.print(&t, false); break; } } } self.text.iter().map(|l| l.iter().collect::<String>().trim().to_string()).collect() }
}
impl Screen for Vm {
    fn linear(&self) -> bool { self.sin.is_some() }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool { match self.s { S::Input(_) => { if let Some(e) = &mut self.sin { e.insert(s); true } else { self.en.insert(s) } } S::Menu(ref v, ref mut i) => { if let Ok(d) = s.parse::<usize>() { if d >= 1 && d <= v.len() { *i = d - 1; } } true } _ => false } }
    fn tick(&mut self, c: &mut Ctx, key: i32) -> Option<Act> { if let S::Run = self.s { c.key = key; self.run(c, 400); if c.tmp.remove("pushtable").is_some() { return Some(Act::Push(Box::new(crate::graph::Table::new(c)))); } return Some(Act::None); } None }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) {
        self.rows = (fb.h / 8 - 1) as usize;
        if self.gfx && !matches!(self.s, S::Halt(..)) { crate::graph::axes(c, fb); for p in &self.plots { crate::graph::draw_plot(c, fb, p); } if let S::Pause = self.s { fb.right(W - 1, fb.h - 9, "-Disp-", INK); } return; }
        let _ = self.top;
        for (i, l) in self.text.iter().enumerate() { let t: String = l.iter().collect(); fb.text(0, i as i32 * 8, &t, INK); }
        let y = self.cy as i32 * 8;
        match &self.s {
            S::Pause => fb.right(W - 2, y.min(fb.h - 9), "- Disp -", GREY),
            S::Input(_) => { if let Some(e) = &mut self.sin { e.draw(fb, 0, y, W - 6, b); } else if let Some(e) = &mut self.en.ed { e.draw(fb, 0, y, W - 6, b); } else if b { fb.fill(0, y, 5, 7, INK); } }
            S::Menu(v, i) => for (k, (t, _)) in v.iter().enumerate() { let y = y + k as i32 * 9 + 1; let t = format!("{}:{t}", k + 1); if k == *i { fb.inv(0, y, W, &t, accent(c)) } else { fb.text(1, y, &t, INK); } },
            S::Halt(e, at) => { fb.fill(0, fb.h - 28, W, 28, BG); fb.fill(0, fb.h - 28, W, 1, INK); fb.text(2, fb.h - 25, e.text(), RED); fb.text(2, fb.h - 16, &clip(at, 31), INK); fb.text(2, fb.h - 8, "EXIT to close", GREY); }
            S::Done => fb.right(W - 2, fb.h - 9, "Done", GREY), S::Run => {}
        }
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        if let K::Exit = k { if !matches!(self.s, S::Run) || true { return Act::Pop; } }
        match &mut self.s {
            S::Run => if let K::Ac = k { self.s = S::Halt(Err::Break, self.f.last().unwrap().name.clone()); },
            S::Pause => if let K::Exe | K::Touch(..) = k { self.s = S::Run },
            S::Done => match k { K::Exe => { let f = self.f.swap_remove(0); let n = f.name.clone(); let src = c.progs.get(&n).cloned().unwrap_or_default(); *self = Vm::new(&n, &src); } K::Ac => return Act::Pop, _ => {} },
            S::Halt(..) => return Act::Pop,
            S::Menu(v, i) => match k { K::Up => *i = (*i + v.len() - 1) % v.len(), K::Down => *i = (*i + 1) % v.len(), K::Exe => { let l = v[*i].1.clone(); self.s = S::Run; if let Err(e) = self.goto(&l) { self.s = S::Halt(e, l); } } _ => {} },
            S::Input(t) => {
                let t = t.clone();
                if let Some(e) = &mut self.sin { match k { K::Left => { e.left(); } K::Right => { e.right(); } K::Del => e.del(), K::Ac => e.clear(), K::Exe => { let s = e.row.src(); self.sin = None; self.print(&s, false); let tk = lex(&t); let q = tk.and_then(|tk| c.assign(&tk, Value::S(s))); self.s = match q { Ok(_) => S::Run, Err(e) => S::Halt(e, t) }; } _ => return Act::Pass } return Act::None; }
                if k == &K::Exe { if let Some(e) = &self.en.ed { let s = e.row.src(); match c.eval_str(&s) { Ok(v) => { self.en.ed = None; self.print(&s, false); let q = lex(&t).and_then(|tk| c.assign(&tk, v)); self.s = match q { Ok(_) => S::Run, Err(e) => S::Halt(e, t) }; } Err(e) => return Act::Fail(e) } } return Act::None; }
                if self.en.key(c, k).is_none() { if let K::Ac = k { self.s = S::Halt(Err::Break, t); return Act::None; } return Act::Pass; }
            }
        }
        Act::None
    }
}
#[allow(unused)] fn _u(_: C) { let _ = cx(0.0, 0.0); }

// ───────────── Text editor for programs and scripts ─────────────
pub struct TextEd { name: String, l: Vec<String>, x: usize, y: usize, top: usize, py: bool, find: String }
impl TextEd {
    pub fn new(name: &str, src: &str, py: bool) -> TextEd { TextEd { name: name.into(), l: src.split('\n').map(|s| s.to_string()).collect(), x: 0, y: 0, top: 0, py, find: String::new() } }
    fn save(&self, c: &mut Ctx) { let s = self.l.join("\n"); if self.py { c.pys.insert(self.name.clone(), s); } else { c.progs.insert(self.name.clone(), s); } }
    fn off(&self) -> usize { self.l[self.y].char_indices().nth(self.x).map_or(self.l[self.y].len(), |p| p.0) }
    fn len(&self) -> usize { self.l[self.y].chars().count() }
    fn newline(&mut self) { let o = self.off(); let rest = self.l[self.y].split_off(o); let ind: String = if self.py { let mut i: String = self.l[self.y].chars().take_while(|c| *c == ' ').collect(); if self.l[self.y].trim_end().ends_with(':') { i += "  "; } i } else { String::new() }; self.x = ind.chars().count(); self.y += 1; self.l.insert(self.y, ind + &rest); }
}
impl Screen for TextEd {
    fn linear(&self) -> bool { self.py }
    fn soft(&self, _c: &Ctx) -> Vec<String> { if self.py { st(&["RUN", "SYBL", "COM", "OPER", "A/a", "LIB"]) } else { st(&["TOP", "BTM", "SRC", "MENU", "SYBL", "RUN"]) } }
    fn insert(&mut self, c: &mut Ctx, s: &str) -> bool {
        let s: String = if self.py { match s { "×" => "*".into(), "÷" => "/".into(), "^" => "**".into(), "⁻" => "-".into(), "→" => "=".into(), "²" => "**2".into(), "π" => "pi".into(), "√" => "sqrt(".into(), "ᴇ" => "e".into(), "sin " | "cos " | "tan " | "log " => format!("{}(", s.trim()), "ln " => "log(".into(), "e^" => "exp(".into(), "[[" => "[".into(), s if s.len() == 1 && s.chars().all(|c| c.is_ascii_uppercase()) && !c.tmp.contains_key("upper") => s.to_lowercase(), s => s.to_string() } } else { s.to_string() };
        let o = self.off(); self.l[self.y].insert_str(o, &s); self.x += s.chars().count();
        if s.contains('\n') { let j = self.l.join("\n"); self.l = j.split('\n').map(|s| s.to_string()).collect(); self.y += s.matches('\n').count(); self.x = s.rsplit('\n').next().unwrap().chars().count(); }
        true
    }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) {
        head(c, fb, &format!("{}{}", self.name, if self.py { ".py" } else { "" }));
        let rows = ((fb.h - 20) / 8) as usize;
        if self.y < self.top { self.top = self.y; } if self.y >= self.top + rows { self.top = self.y + 1 - rows; }
        let nw = 3; let vis = COLS - nw - 1;
        for (r, i) in (self.top..self.l.len().min(self.top + rows)).enumerate() {
            let y = 11 + r as i32 * 8; fb.text(0, y, &format!("{:>3}", i + 1), GREY);
            let sc = if i == self.y && self.x > vis { self.x - vis } else { 0 };
            let ch: Vec<char> = self.l[i].chars().skip(sc).take(vis + 1).collect();
            let com = self.l[i].trim_start().starts_with(if self.py { '#' } else { '\'' });
            fb.text(20, y, &ch.iter().collect::<String>(), if com { GREEN } else { INK });
            if i == self.y && b { fb.fill(19 + (self.x - sc) as i32 * CW, y - 1, 1, 9, INK); }
        }
        bar(fb, self.top, rows, self.l.len());
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        match k {
            K::Left => { if self.x > 0 { self.x -= 1 } else if self.y > 0 { self.y -= 1; self.x = self.len() } } K::Right => { if self.x < self.len() { self.x += 1 } else if self.y + 1 < self.l.len() { self.y += 1; self.x = 0 } }
            K::Up => if self.y > 0 { self.y -= 1; self.x = self.x.min(self.len()) }, K::Down => if self.y + 1 < self.l.len() { self.y += 1; self.x = self.x.min(self.len()) },
            K::Exe => self.newline(),
            K::Del => { if self.x > 0 { let o = self.off(); let pre = self.l[self.y][..o].to_string(); let k = if self.py { 1 } else { crate::cell::Row::from_src(&pre).0.last().map_or(1, |t| if let crate::cell::Item::T(s) = t { s.chars().count() } else { 1 }) }; let nx = self.x - k; let a: String = self.l[self.y].chars().take(nx).chain(self.l[self.y].chars().skip(self.x)).collect(); self.l[self.y] = a; self.x = nx; } else if self.y > 0 { let s = self.l.remove(self.y); self.y -= 1; self.x = self.len(); self.l[self.y] += &s; } }
            K::Exit | K::Quit => { self.save(c); return Act::Pop; }
            K::Menu => { self.save(c); return Act::Home; }
            K::Clip => return Act::Copy(self.l[self.y].clone()),
            K::F(i) if self.py => match i {
                0 => { self.save(c); return Act::Push(Box::new(Shell::new(&self.name, &self.l.join("\n")))); }
                1 => return symbols(),
                2 | 3 | 5 => { let v: &'static [&'static str] = match i { 2 => &["if :", "else:", "elif :", "for i in range():", "while :", "def f():", "return ", "break", "continue", "import ", "from  import *", "try:", "except:"], 3 => &["==", "!=", ">=", "<=", "**", "//", "%", " and ", " or ", "not ", " in ", "+=", "-="], _ => &["print(", "input(", "int(input(", "float(input(", "len(", "range(", "abs(", "round(", "sum(", "from math import *", "from random import *", "randint(", "random()", "sqrt(", "from casioplot import *", "set_pixel(", "get_pixel(", "draw_string(", "clear_screen()", "show_screen()"] }; return Act::Push(Box::new(Pick::new("Insert", v.iter().map(|s| s.to_string()).collect(), &["INPUT"], move |_, i, _| Act::Ins(v[i].into())))); }
                4 => { if c.tmp.remove("upper").is_none() { c.tmp.insert("upper", 1.0); return Act::Msg("Upper case".into()); } return Act::Msg("Lower case".into()); }
                _ => {} },
            K::F(i) => match i { 0 => { self.x = 0; self.y = 0 } 1 => { self.y = self.l.len() - 1; self.x = self.len() } 2 => { let f = self.find.clone(); self.save(c); return ask("Search For Text", &f, |c, s| { c.strs[19] = s; c.tmp.insert("search", 1.0); Act::Pop }); } 3 => return Act::Soft(crate::menus::PMENU), 4 => return symbols(), 5 => { self.save(c); return Act::Push(Box::new(Vm::new(&self.name, &self.l.join("\n")))); } _ => {} },
            K::Touch(x, y) => { self.y = (self.top + ((y - 10).max(0) / 8) as usize).min(self.l.len() - 1); self.x = (((x - 18).max(0) / CW) as usize).min(self.len()); }
            K::Drag(..) => {}
            K::Trace | K::Zoom | K::VWin => return Act::None,
            K::Optn if self.py => return self.key(c, &K::F(5)),
            _ => return Act::Pass,
        }
        Act::None
    }
    fn tick(&mut self, c: &mut Ctx, _k: i32) -> Option<Act> { if c.tmp.remove("search").is_some() { self.find = c.strs[19].clone(); let n = self.l.len(); for d in 0..=n { let i = (self.y + d) % n; let from = if d == 0 { self.x + 1 } else { 0 }; let s: String = self.l[i].chars().skip(from).collect(); if let Some(p) = s.find(&self.find) { self.y = i; self.x = from + s[..p].chars().count(); return Some(Act::None); } } return Some(Act::Msg("Not Found".into())); } None }
}
pub fn symbols() -> Act { let v: Vec<char> = crate::menus::SYMBOLS.chars().collect(); Act::Push(Box::new(Symbols { v, cur: 0 })) }
struct Symbols { v: Vec<char>, cur: usize }
impl Screen for Symbols {
    fn soft(&self, _c: &Ctx) -> Vec<String> { st(&["INPUT"]) }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, _b: bool) { head(c, fb, "Character Select"); for (i, ch) in self.v.iter().enumerate() { let (x, y) = (6 + (i % 12) as i32 * 15, 14 + (i / 12) as i32 * 12); if i == self.cur { fb.fill(x - 3, y - 2, 12, 11, accent(c)); } fb.text(x, y, &ch.to_string(), if i == self.cur { BG } else { INK }); } }
    fn key(&mut self, _c: &mut Ctx, k: &K) -> Act { let n = self.v.len(); match k { K::Left => self.cur = (self.cur + n - 1) % n, K::Right => self.cur = (self.cur + 1) % n, K::Up => self.cur = self.cur.saturating_sub(12), K::Down => self.cur = (self.cur + 12).min(n - 1), K::Exe | K::F(0) => return Act::Ins(self.v[self.cur].to_string()), K::Touch(x, y) => { let i = ((y - 12).max(0) / 12 * 12 + (x - 3).max(0) / 15) as usize; if i < n { return Act::Ins(self.v[i].to_string()); } } K::Exit => return Act::Pop, _ => return Act::Pass } Act::None }
}

/// Runs MicroPython in the host and shows its output or its casioplot canvas.
pub struct Shell { name: String, src: String, out: Vec<String>, need: Option<String>, ans: Vec<String>, ed: crate::cell::Edit, top: usize, started: bool, img: Vec<(i32, i32, u32)>, txt: Vec<(i32, i32, u32, String)>, pic: bool }
impl Shell { pub fn new(n: &str, s: &str) -> Shell { Shell { name: n.into(), src: s.into(), out: vec!["Running…".into()], need: None, ans: vec![], ed: Default::default(), top: 0, started: false, img: vec![], txt: vec![], pic: false } } fn go(&self) -> Act { Act::Python(self.name.clone(), format!("{}\u{1}{}", self.src, self.ans.join("\u{1}"))) } }
impl Screen for Shell {
    fn linear(&self) -> bool { true }
    fn soft(&self, _c: &Ctx) -> Vec<String> { if self.img.is_empty() && self.txt.is_empty() { st(&["RUN"]) } else { st(&["RUN", "TEXT", "DRAW"]) } }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool { if self.need.is_some() { self.ed.insert(match s { "⁻" => "-", "×" => "*", "÷" => "/", s => s }); } true }
    fn tick(&mut self, _c: &mut Ctx, _k: i32) -> Option<Act> { if !self.started { self.started = true; return Some(self.go()); } None }
    fn python(&mut self, out: &str, need: Option<String>) {
        self.img.clear(); self.txt.clear(); let mut t = String::new();
        for l in out.split('\n') { if let Some(p) = l.strip_prefix("\u{2}T") { let v: Vec<&str> = p.splitn(4, ',').collect(); if v.len() == 4 { self.txt.push((v[0].parse().unwrap_or(0), v[1].parse().unwrap_or(0), v[2].parse().unwrap_or(0), v[3].into())); } } else if let Some(p) = l.strip_prefix('\u{2}') { let v: Vec<i64> = p.split(',').filter_map(|x| x.parse().ok()).collect(); if v.len() == 3 { self.img.push((v[0] as i32, v[1] as i32, v[2] as u32)); } } else { t += l; t.push('\n'); } }
        self.pic = !(self.img.is_empty() && self.txt.is_empty()) && need.is_none();
        self.out.clear(); for l in t.trim_end_matches('\n').split('\n') { let ch: Vec<char> = l.chars().collect(); if ch.is_empty() { self.out.push(String::new()); } for p in ch.chunks(COLS - 1) { self.out.push(p.iter().collect()); } }
        self.need = need; self.ed = Default::default(); self.top = self.out.len().saturating_sub(12);
    }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) {
        if self.pic { let s = fb.s; let big = self.img.iter().any(|p| p.0 >= W || p.1 >= 128); for (x, y, k) in &self.img { let k = *k; if big && s > 1 { fb.dot(*x, *y, k) } else { fb.set(*x, *y, k) } } for (x, y, k, t) in &self.txt { let d = if big { s } else { 1 }; fb.text(x / d, y / d, t, *k); } return; }
        head(c, fb, "SHELL"); let rows = ((fb.h - 20) / 8) as usize;
        let n = self.out.len() + self.need.is_some() as usize; self.top = self.top.min(n.saturating_sub(1)); if self.need.is_some() { self.top = n.saturating_sub(rows); }
        for (r, l) in self.out.iter().skip(self.top).take(rows).enumerate() { fb.text(1, 11 + r as i32 * 8, l, if l.contains("Error") || l.starts_with("Traceback") { RED } else { INK }); }
        if self.need.is_some() { let y = 11 + (self.out.len() - self.top) as i32 * 8; let q = clip(self.need.as_deref().unwrap_or(""), 24); let q = if q.is_empty() { ">".to_string() } else { q }; let x = fb.text(1, y, &q, TEAL); self.ed.draw(fb, x + 1, y, W - x - 6, b); }
        bar(fb, self.top, rows, n);
    }
    fn key(&mut self, _c: &mut Ctx, k: &K) -> Act {
        match k {
            K::Exe if self.need.is_some() => { self.ans.push(self.ed.row.src()); self.need = None; self.out.push("…".into()); return self.go(); }
            K::Left => { self.ed.left(); } K::Right => { self.ed.right(); } K::Del => self.ed.del(),
            K::Up => self.top = self.top.saturating_sub(1), K::Down => self.top += 1,
            K::F(0) | K::Exe => { self.ans.clear(); self.pic = false; self.out = vec!["Running…".into()]; return self.go(); } K::F(1) => self.pic = false, K::F(2) => self.pic = true,
            K::Exit | K::Ac => { return Act::Pop; } K::Tok(_) => {}, _ => return Act::Pass,
        }
        Act::None
    }
}
