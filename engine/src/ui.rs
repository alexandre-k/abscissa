//! Screen framework: keys, screen stack, soft-key menus, forms, lists, catalog, set-up and the main menu.
use crate::cell::{Edit, Row};
use crate::ctx::*;
use crate::format;
use crate::gfx::*;
use crate::menus::{self, A, M};
use crate::num::{Err, Res};

#[derive(Clone, Debug, PartialEq)]
pub enum K {
    F(usize), Left, Right, Up, Down, Exe, Exit, Ac, Del, Undo, Tok(String), Touch(i32, i32), Drag(i32, i32),
    Trace, Zoom, VWin, Sketch, GSolv, GT, Setup, Sd, SdMix, Clip, Paste, Optn, Vars, Prgm, Catalog, Menu, Quit, Approx,
}
pub enum Act { None, Pass, Pop, Push(Box<dyn Screen>), Replace(Box<dyn Screen>), Ins(String), Msg(String), Fail(Err), Soft(&'static [M]), Home, Reset, Python(String, String), Export, Import, Copy(String) }
pub fn fail<T>(r: Res<T>, f: impl FnOnce(T) -> Act) -> Act { match r { Ok(x) => f(x), Err(e) => Act::Fail(e) } }
pub trait Screen {
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, blink: bool);
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act;
    fn soft(&self, _c: &Ctx) -> Vec<String> { vec![] }
    /// Text input. Returns false when the screen has nowhere to put it.
    fn insert(&mut self, _c: &mut Ctx, _s: &str) -> bool { false }
    /// Called every frame; true requests a redraw.
    fn tick(&mut self, _c: &mut Ctx, _keys: i32) -> Option<Act> { None }
    fn optn(&self) -> &'static [M] { menus::OPTN }
    fn linear(&self) -> bool { false }
    /// The natural-display editor in use, if any.
    fn edit(&mut self) -> Option<&mut Edit> { None }
    fn python(&mut self, _out: &str, _need: Option<String>) {}
}
pub fn st(v: &[&str]) -> Vec<String> { v.iter().map(|s| s.to_string()).collect() }
pub fn accent(c: &Ctx) -> u32 { match c.model() { Model::Mono => INK, Model::Color => 0x24508F, Model::Wiz => 0x5B3E96, Model::Cas => 0x0B6E6E } }
pub fn head(c: &Ctx, fb: &mut Fb, t: &str) { fb.fill(0, 0, W, 9, accent(c)); fb.text(2, 1, t, BG); }
pub fn clip(t: &str, n: usize) -> String { if width(t) as usize <= n { t.to_string() } else { let mut o: String = t.chars().take(n.saturating_sub(1)).collect(); o.push('…'); o } }

// ───────────── Value entry used by forms and tables ─────────────
#[derive(Default)]
pub struct Entry { pub ed: Option<Edit> }
impl Entry {
    pub fn insert(&mut self, s: &str) -> bool { self.ed.get_or_insert_with(|| Edit::new(Row::default(), false)).insert(s); true }
    /// Handles editing keys; Some(Ok) when a value was committed.
    pub fn key(&mut self, c: &mut Ctx, k: &K) -> Option<Res<crate::num::C>> {
        let e = self.ed.as_mut()?;
        match k {
            K::Left => { e.left(); } K::Right => { e.right(); } K::Del => { e.del(); if e.is_empty() { self.ed = None; } } K::Undo => e.undo(),
            K::Exit | K::Ac => self.ed = None,
            K::Exe => { let s = e.row.src(); let r = c.eval_str(&s).and_then(|v| v.num()); if r.is_ok() { self.ed = None; } return Some(r); }
            _ => return None,
        }
        Some(Err(Err::Break))
    }
    pub fn draw(&mut self, fb: &mut Fb, y: i32, blink: bool) { if let Some(e) = &mut self.ed { fb.fill(0, y - 2, W, 11, BG); fb.fill(0, y - 2, W, 1, GREY); e.draw(fb, 2, y, W - 6, blink); } }
}

// ───────────── Forms ─────────────
#[derive(Clone)]
pub enum Fv { Num(f64), Ch(Vec<String>, usize), Head }
#[derive(Clone)]
pub struct Fd { pub l: String, pub v: Fv }
pub fn nm(l: &str, v: f64) -> Fd { Fd { l: l.into(), v: Fv::Num(v) } }
pub fn ch(l: &str, o: &[&str], i: usize) -> Fd { Fd { l: l.into(), v: Fv::Ch(st(o), i) } }
pub fn hd(l: &str) -> Fd { Fd { l: l.into(), v: Fv::Head } }
type FormFn = Box<dyn Fn(&mut Ctx, &[f64], usize) -> Act>;
pub struct Form { pub title: String, pub f: Vec<Fd>, pub cur: usize, top: usize, en: Entry, pub sk: Vec<String>, act: FormFn, live: bool, key: Option<String> }
impl Form {
    /// `sk` are actions; EXE on a completed field moves down, and on the last field runs action 0.
    pub fn new(title: &str, f: Vec<Fd>, sk: &[&str], act: impl Fn(&mut Ctx, &[f64], usize) -> Act + 'static) -> Form { let cur = f.iter().position(|x| !matches!(x.v, Fv::Head)).unwrap_or(0); Form { title: title.into(), f, cur, top: 0, en: Entry::default(), sk: st(sk), act: Box::new(act), live: false, key: None } }
    /// Applies changes immediately (settings screens).
    pub fn live(mut self) -> Form { self.live = true; self }
    /// Remembers field values between visits.
    pub fn keep(mut self, c: &Ctx, key: &str) -> Form { if let Some(v) = c.forms.get(key) { for (f, x) in self.f.iter_mut().zip(v) { match &mut f.v { Fv::Num(y) => *y = *x, Fv::Ch(o, i) if (*x as usize) < o.len() => *i = *x as usize, _ => {} } } } self.key = Some(key.into()); self }
    pub fn vals(&self) -> Vec<f64> { self.f.iter().map(|f| match &f.v { Fv::Num(x) => *x, Fv::Ch(_, i) => *i as f64, Fv::Head => 0.0 }).collect() }
    fn step(&mut self, d: i32) { let n = self.f.len() as i32; let mut i = self.cur as i32; for _ in 0..n { i = (i + d).rem_euclid(n); if !matches!(self.f[i as usize].v, Fv::Head) { break; } } self.cur = i as usize; }
    fn fire(&mut self, c: &mut Ctx, i: usize) -> Act { let v = self.vals(); if let Some(k) = &self.key { c.forms.insert(k.clone(), v.clone()); } (self.act)(c, &v, i) }
    fn choices(&self) -> usize { match &self.f[self.cur].v { Fv::Ch(o, _) => o.len(), _ => 0 } }
}
impl Screen for Form {
    fn soft(&self, _c: &Ctx) -> Vec<String> { let mut v = match &self.f[self.cur].v { Fv::Ch(o, _) => o.iter().map(|x| x.chars().take(5).collect()).collect(), _ => vec![] }; v.extend(self.sk.clone()); v }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool { if matches!(self.f[self.cur].v, Fv::Num(_)) { self.en.insert(s) } else { false } }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, blink: bool) {
        head(c, fb, &self.title);
        let rows = ((fb.h - 24) / 9) as usize;
        if self.cur < self.top { self.top = self.cur; } if self.cur >= self.top + rows { self.top = self.cur + 1 - rows; }
        let lw = self.f.iter().map(|f| if matches!(f.v, Fv::Head) { 0 } else { width(&f.l) }).max().unwrap_or(0).max(6);
        for (r, (i, f)) in self.f.iter().enumerate().skip(self.top).take(rows).enumerate() {
            let y = 12 + r as i32 * 9;
            if let Fv::Head = f.v { fb.text(2, y, &f.l, accent(c)); continue; }
            let v = match &f.v { Fv::Num(x) => format::num(*x, &c.set), Fv::Ch(o, i) => o[*i].clone(), Fv::Head => String::new() };
            let t = format!("{}{}:{}", f.l, " ".repeat((lw - width(&f.l)) as usize), v);
            if i == self.cur { fb.inv(0, y, W - 6, &t, accent(c)); } else { fb.text(1, y, &t, INK); }
        }
        bar(fb, self.top, rows, self.f.len());
        self.en.draw(fb, fb.h - 19, blink);
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        if let Some(r) = self.en.key(c, k) { return match r { Ok(z) if z.im == 0.0 => { self.f[self.cur].v = Fv::Num(z.re); if self.live { return self.fire(c, 99); } let last = self.cur + 1 == self.f.len(); if !last { self.step(1); } Act::None } Ok(_) => Act::Fail(Err::NonReal), Err(Err::Break) => Act::None, Err(e) => Act::Fail(e) }; }
        match k {
            K::Up => self.step(-1), K::Down => self.step(1),
            K::Right => if let Fv::Num(x) = self.f[self.cur].v { self.en.ed = Some(Edit::new(Row::from_src(&format::plain(x)), false)); } else if let Fv::Ch(o, i) = &mut self.f[self.cur].v { *i = (*i + 1) % o.len(); if self.live { return self.fire(c, 99); } }
            K::Left => if let Fv::Ch(o, i) = &mut self.f[self.cur].v { *i = (*i + o.len() - 1) % o.len(); if self.live { return self.fire(c, 99); } }
            K::Exe => { if self.live { return Act::Pop; } return self.fire(c, 0); }
            K::F(i) => { let n = self.choices(); if *i < n { if let Fv::Ch(_, j) = &mut self.f[self.cur].v { *j = *i; } if self.live { return self.fire(c, 99); } return self.fire(c, 98); } return self.fire(c, i - n); }
            K::Touch(_, y) => { let i = self.top + ((y - 11).max(0) / 9) as usize; if i < self.f.len() && !matches!(self.f[i].v, Fv::Head) { if i == self.cur { return self.key(c, &K::Right); } self.cur = i; } }
            K::Exit => return Act::Pop,
            _ => return Act::Pass,
        }
        Act::None
    }
}
pub fn bar(fb: &mut Fb, top: usize, rows: usize, n: usize) { if n > rows { let h = fb.h - 22; let a = 11 + (h * top as i32) / n as i32; fb.fill(W - 3, 11, 1, h, GREY); fb.fill(W - 4, a, 3, (h * rows as i32 / n as i32).max(4), INK); } }

// ───────────── Plain text results and pick lists ─────────────
pub struct Lines { pub title: String, pub l: Vec<String>, top: usize, sk: Vec<String>, act: Option<Box<dyn Fn(&mut Ctx, usize) -> Act>> }
impl Lines {
    pub fn new(t: &str, l: Vec<String>) -> Lines { Lines { title: t.into(), l, top: 0, sk: vec![], act: None } }
    pub fn with(mut self, sk: &[&str], f: impl Fn(&mut Ctx, usize) -> Act + 'static) -> Lines { self.sk = st(sk); self.act = Some(Box::new(f)); self }
    pub fn out(t: &str, o: &[(&'static str, f64)], c: &Ctx) -> Lines { Lines::new(t, o.iter().map(|(k, v)| format!("{}{}={}", k, " ".repeat((5 - width(k)).max(0) as usize), format::num(*v, &c.set))).collect()) }
}
impl Screen for Lines {
    fn soft(&self, _c: &Ctx) -> Vec<String> { self.sk.clone() }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, _b: bool) { head(c, fb, &self.title); let rows = ((fb.h - 20) / 8) as usize; for (i, t) in self.l.iter().skip(self.top).take(rows).enumerate() { fb.text(2, 12 + i as i32 * 8, &clip(t, 31), INK); } bar(fb, self.top, rows, self.l.len()); }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act { match k { K::Up => self.top = self.top.saturating_sub(1), K::Down => if self.top + 8 < self.l.len() { self.top += 1 }, K::F(i) if *i < self.sk.len() => return (self.act.as_ref().unwrap())(c, *i), K::Exit | K::Exe | K::Ac => return Act::Pop, _ => return Act::Pass } Act::None }
}
type PickFn = Box<dyn Fn(&mut Ctx, usize, usize) -> Act>;
pub struct Pick { pub title: String, pub l: Vec<String>, pub cur: usize, top: usize, sk: Vec<String>, act: PickFn, find: String, refresh: Option<Box<dyn Fn(&Ctx) -> Vec<String>>> }
impl Pick {
    /// `act(ctx, item, softkey)`; EXE is softkey 0.
    pub fn new(t: &str, l: Vec<String>, sk: &[&str], act: impl Fn(&mut Ctx, usize, usize) -> Act + 'static) -> Pick { Pick { title: t.into(), l, cur: 0, top: 0, sk: st(sk), act: Box::new(act), find: String::new(), refresh: None } }
    pub fn refresh(mut self, f: impl Fn(&Ctx) -> Vec<String> + 'static) -> Pick { self.refresh = Some(Box::new(f)); self }
}
impl Screen for Pick {
    fn soft(&self, _c: &Ctx) -> Vec<String> { self.sk.clone() }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool {
        // Digits choose an item, letters jump to a matching entry.
        if self.find.is_empty() { if let Ok(d) = s.parse::<usize>() { if d >= 1 && d <= self.l.len() && self.l[d - 1].starts_with(&format!("{d}:")) { self.cur = d - 1; return true; } } }
        self.find += &s.to_lowercase();
        if let Some(i) = self.l.iter().position(|x| x.to_lowercase().starts_with(&self.find)) { self.cur = i; } else { self.find = s.to_lowercase(); if let Some(i) = self.l.iter().position(|x| x.to_lowercase().starts_with(&self.find)) { self.cur = i; } }
        true
    }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, _b: bool) {
        if let Some(r) = &self.refresh { self.l = r(c); self.cur = self.cur.min(self.l.len().saturating_sub(1)); }
        head(c, fb, &self.title);
        let rows = ((fb.h - 20) / 9) as usize;
        if self.cur < self.top { self.top = self.cur; } if self.cur >= self.top + rows { self.top = self.cur + 1 - rows; }
        if self.l.is_empty() { fb.center(40, "Nothing here yet", GREY); }
        for (r, (i, t)) in self.l.iter().enumerate().skip(self.top).take(rows).enumerate() { let y = 12 + r as i32 * 9; if i == self.cur { fb.inv(0, y, W - 6, &clip(t, 30), accent(c)); } else { fb.text(1, y, &clip(t, 30), INK); } }
        bar(fb, self.top, rows, self.l.len());
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        let n = self.l.len();
        match k {
            K::Up if n > 0 => { self.cur = (self.cur + n - 1) % n; self.find.clear(); } K::Down if n > 0 => { self.cur = (self.cur + 1) % n; self.find.clear(); }
            K::Left => self.cur = self.cur.saturating_sub(8), K::Right => self.cur = (self.cur + 8).min(n.saturating_sub(1)),
            K::Exe if n > 0 => return (self.act)(c, self.cur, 0), K::F(i) if *i < self.sk.len() => return (self.act)(c, self.cur, *i),
            K::Touch(_, y) => { let i = self.top + ((y - 11).max(0) / 9) as usize; if i < n { if i == self.cur { return (self.act)(c, i, 0); } self.cur = i; } }
            K::Exit | K::Ac => return Act::Pop, _ => return Act::Pass,
        }
        Act::None
    }
}
/// Yes/No confirmation.
pub fn confirm(q: &str, f: impl Fn(&mut Ctx) -> Act + 'static) -> Act { Act::Push(Box::new(Lines::new("Confirm", vec![String::new(), q.to_string(), String::new(), "F1:Yes      F6:No".into()]).with(&["YES", "", "", "", "", "NO"], move |c, i| match i { 0 => f(c), 5 => Act::Pop, _ => Act::None }))) }
/// Asks for a file or program name.
pub struct Name { t: String, ed: Edit, f: Box<dyn Fn(&mut Ctx, String) -> Act> }
pub fn ask(t: &str, init: &str, f: impl Fn(&mut Ctx, String) -> Act + 'static) -> Act { Act::Push(Box::new(Name { t: t.into(), ed: Edit::new(Row::from_src(init), false), f: Box::new(f) })) }
impl Screen for Name {
    fn soft(&self, _c: &Ctx) -> Vec<String> { st(&["OK"]) }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool { self.ed.insert(s); true }
    fn linear(&self) -> bool { true }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) { head(c, fb, &self.t); fb.frame(4, 26, W - 8, 16, INK); self.ed.draw(fb, 9, 30, W - 20, b); fb.text(6, 48, "ALPHA for letters, EXE to save", GREY); }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act { match k { K::Exe | K::F(0) => { let s = self.ed.row.src().trim().to_string(); if s.is_empty() { return Act::None; } return (self.f)(c, s); } K::Left => { self.ed.left(); } K::Right => { self.ed.right(); } K::Del => self.ed.del(), K::Ac => self.ed.clear(), K::Exit => return Act::Pop, _ => return Act::Pass } Act::None }
}

/// All commands in alphabetical order.
pub fn catalog() -> Act {
    fn walk(m: &'static [M], o: &mut Vec<&'static str>) { for i in m { match &i.a { A::Sub(s) => walk(s, o), A::Ins(s) => o.push(s), _ => {} } } }
    let mut v = vec![];
    for m in [menus::OPTN, menus::VARS, menus::PRGM, menus::PMENU] { walk(m, &mut v); }
    for m in crate::parser::CALLS { v.push(m); }
    v.retain(|s| s.chars().next().map_or(false, |c| c.is_alphabetic() || c == '√' || c == '∫') && !s.starts_with("xˡ"));
    v.sort_by_key(|s| s.trim().to_lowercase()); v.dedup_by(|a, b| a.trim() == b.trim());
    let l: Vec<String> = v.iter().map(|s| s.trim().to_string()).collect();
    Act::Push(Box::new(Pick::new("Catalog", l, &["INPUT"], move |_, i, _| Act::Ins(v[i].to_string()))))
}
fn units(cat: &'static str) -> Act {
    let v: Vec<&'static str> = crate::parser::UNITS.iter().filter(|u| u.0 == cat).map(|u| u.1).collect();
    let l = v.iter().map(|s| s.to_string()).collect();
    Act::Push(Box::new(Pick::new(cat, l, &["INPUT"], move |_, i, _| Act::Ins(format!("[{}]", v[i])))))
}

pub fn setup(c: &Ctx) -> Act {
    let s = &c.set;
    let (d, dn) = match s.disp { Disp::Fix(n) => (0, n), Disp::Sci(n) => (1, n), Disp::Norm1 => (2, 4), Disp::Norm2 => (3, 4), Disp::Eng => (4, 4) };
    let onoff = |l: &str, v: bool| ch(l, &["On", "Off"], !v as usize);
    let f = vec![ch("Input/Output", &["Math", "Line"], !s.math_io as usize), ch("Frac Result", &["d/c", "ab/c"], s.frac_mixed as usize), ch("Draw Type", &["Con", "Plot"], !s.connect as usize), onoff("Derivative", s.deriv), ch("Angle", &["Deg", "Rad", "Gra"], s.angle as usize), ch("Complex Mode", &["Real", "a+bi", "r∠θ"], s.cplx as usize),
        onoff("Coord", s.coord), onoff("Grid", s.grid), onoff("Axes", s.axes), onoff("Label", s.labels), ch("Display", &["Fix", "Sci", "Norm1", "Norm2", "Eng"], d), nm("Fix/Sci digits", dn as f64), onoff("Simul Graph", s.simul), ch("Payment", &["BGN", "END"], !s.pay_begin as usize), ch("Date Mode", &["365", "360"], s.days360 as usize), ch("Mode", &["Comp", "Dec", "Hex", "Bin", "Oct"], match s.base { 10 => 1, 16 => 2, 2 => 3, 8 => 4, _ => 0 })];
    Act::Push(Box::new(Form::new("Set Up", f, &[], |c, v, _| {
        let b = |i: usize| v[i] == 0.0;
        let n = v[11].clamp(0.0, 9.0) as u8;
        let s = &mut c.set;
        s.math_io = b(0); s.frac_mixed = !b(1); s.connect = b(2); s.deriv = b(3); s.angle = [Angle::Deg, Angle::Rad, Angle::Gra][v[4] as usize]; s.cplx = [Cplx::Real, Cplx::Rect, Cplx::Polar][v[5] as usize];
        s.coord = b(6); s.grid = b(7); s.axes = b(8); s.labels = b(9); s.disp = [Disp::Fix(n), Disp::Sci(n), Disp::Norm1, Disp::Norm2, Disp::Eng][v[10] as usize]; s.simul = b(12); s.pay_begin = b(13); s.days360 = !b(14); s.base = [0, 10, 16, 2, 8][v[15] as usize];
        Act::None
    }).live()))
}

// ───────────── Main menu ─────────────
pub type Maker = fn(&mut Ctx) -> Box<dyn Screen>;
pub struct App { pub name: &'static str, pub icon: &'static str, pub color: u32, pub make: Maker }
pub fn model_picker(first: bool) -> Box<dyn Screen> {
    let l = Model::ALL.iter().enumerate().map(|(i, m)| format!("{}:{}", i + 1, m.name())).collect();
    let _ = first;
    let mut p = Pick::new("Choose your model", l, &["SEL"], |c, i, _| { c.model = Some(Model::ALL[i]); Act::Reset });
    p.find = String::new();
    Box::new(p)
}
/// 11×7 pictograms.
fn icon(fb: &mut Fb, k: &str, x: i32, y: i32, c: u32) {
    let (a, l) = (c, 0xFFFFFF);
    let mut ln = |v: &[(i32, i32)], col: u32| for w in v.windows(2) { fb.line(x + w[0].0, y + w[0].1, x + w[1].0, y + w[1].1, col) };
    match k {
        "graph" => { ln(&[(2, 0), (2, 12), (22, 12)], l); ln(&[(3, 9), (8, 3), (13, 8), (21, 0)], l); }
        "stat" => { ln(&[(1, 12), (23, 12)], l); for (i, h) in [4, 8, 11, 6].iter().enumerate() { fb.fill(x + 3 + i as i32 * 5, y + 12 - h, 4, *h, l); } }
        "3d" => { ln(&[(12, 0), (22, 4), (12, 8), (2, 4), (12, 0)], l); ln(&[(2, 4), (2, 9), (12, 13), (22, 9), (22, 4)], l); ln(&[(12, 8), (12, 13)], l); }
        "sheet" => { for i in 0..4 { ln(&[(1, i * 4), (22, i * 4)], l); ln(&[(1 + i * 7, 0), (1 + i * 7, 12)], l); } }
        "conics" => { let mut p = vec![]; for i in 0..=16 { let t = i as f64 * 0.3927; p.push(((12.0 + 10.0 * t.cos()) as i32, (6.0 + 6.0 * t.sin()) as i32)); } ln(&p, l); fb.set(x + 7, y + 6, l); fb.set(x + 17, y + 6, l); }
        "dyna" => { for i in 0..3 { ln(&[(1, 12), (12 - i * 4, 1 + i * 2), (23, 12)], l); } }
        "note" => { ln(&[(3, 0), (20, 0), (20, 13), (3, 13), (3, 0)], l); for i in 1..4 { ln(&[(6, i * 3), (17, i * 3)], l); } }
        "geo" => { ln(&[(2, 12), (12, 0), (22, 12), (2, 12)], l); fb.fill(x + 11, y - 1, 3, 3, l); }
        "dist" => { let p: Vec<(i32, i32)> = (0..=22).map(|i| (i, 12 - (12.0 * (-((i - 11) as f64 / 4.5).powi(2) / 1.4).exp()) as i32)).collect(); ln(&p, l); ln(&[(0, 13), (23, 13)], l); }
        "slope" => { for i in 0..5i32 { for j in 0..3i32 { let s = (i - 2 + j).signum(); ln(&[(i * 5, 3 + j * 5 + s), (i * 5 + 3, 3 + j * 5 - s)], l); } } }
        "dice" => { ln(&[(5, 0), (18, 0), (18, 13), (5, 13), (5, 0)], l); for (i, j) in [(8, 3), (14, 3), (11, 6), (8, 9), (14, 9)] { fb.fill(x + i, y + j, 2, 2, l); } }
        t => { let w = width(t) * CW; fb.text(x + (24 - w) / 2, y + 3, t, l); }
    }
    let _ = a;
}
pub struct Main { cur: usize, top: usize }
impl Main { pub fn new() -> Main { Main { cur: 0, top: 0 } } }
const TW: i32 = 46; const TH: i32 = 29;
impl Screen for Main {
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, _b: bool) {
        head(c, fb, "MAIN MENU"); fb.right(W - 2, 1, c.model().name(), BG);
        let a = crate::apps::apps(c.model());
        let rows = ((fb.h - 11) / TH) as usize;
        let r = self.cur / 4; if r < self.top { self.top = r; } if r >= self.top + rows { self.top = r + 1 - rows; }
        for (i, p) in a.iter().enumerate().skip(self.top * 4).take(rows * 4) {
            let (x, y) = (3 + (i % 4) as i32 * TW + (i % 4) as i32, 11 + ((i / 4 - self.top) as i32) * TH);
            let on = i == self.cur;
            let mono = c.model() == Model::Mono;
            fb.fill(x, y, TW, TH - 2, if on { PALE } else { BG });
            fb.fill(x + 8, y + 1, 30, 16, if mono { INK } else { p.color });
            icon(fb, p.icon, x + 11, y + 2, INK);
            let n = p.name; let tx = x + (TW - width(n) * CW) / 2;
            fb.text(tx, y + 18, n, INK);
            if on { fb.frame(x, y, TW, TH - 2, INK); fb.frame(x + 1, y + 1, TW - 2, TH - 4, INK); }
            fb.right(x + TW - 2, y + 10, &std::char::from_digit(i as u32 + 1, 36).unwrap().to_ascii_uppercase().to_string(), if on { INK } else { GREY });
        }
        bar(fb, self.top, rows, (a.len() + 3) / 4);
    }
    fn insert(&mut self, c: &mut Ctx, s: &str) -> bool { if let Some(d) = s.chars().next().and_then(|c| c.to_digit(36)) { if d >= 1 && (d as usize) <= crate::apps::apps(c.model()).len() { self.cur = d as usize - 1; c.tmp.insert("menu", 1.0); return true; } } false }
    fn tick(&mut self, c: &mut Ctx, _k: i32) -> Option<Act> { if c.tmp.remove("menu").is_some() { return Some(self.key(c, &K::Exe)); } None }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        let a = crate::apps::apps(c.model()); let n = a.len();
        match k { K::Left => self.cur = (self.cur + n - 1) % n, K::Right => self.cur = (self.cur + 1) % n, K::Up => self.cur = if self.cur >= 4 { self.cur - 4 } else { self.cur }, K::Down => self.cur = (self.cur + 4).min(n - 1),
            K::Exe => return Act::Push((a[self.cur].make)(c)),
            K::Touch(x, y) => { let i = self.top * 4 + ((y - 11).max(0) / TH * 4 + (x / (TW + 1)).min(3)) as usize; if i < n { self.cur = i; return Act::Push((a[i].make)(c)); } }
            K::Exit | K::Ac => {}, _ => return Act::Pass }
        Act::None
    }
}

// ───────────── The calculator ─────────────
pub struct Calc { pub c: Ctx, pub stack: Vec<Box<dyn Screen>>, pub soft: Vec<&'static [M]>, page: usize, pub shift: bool, pub alpha: bool, pub lock: bool, pub msg: Option<String>, pub fb: Fb, t: u32, dirty: bool, pub clip: String, pub out: Vec<String>, held: i32 }
impl Calc {
    pub fn new(saved: Option<&str>) -> Calc {
        // Undefined numbers are saved as null; read them back as zero.
        fn mend(v: &mut serde_json::Value) { match v { serde_json::Value::Null => *v = 0.0.into(), serde_json::Value::Array(a) => a.iter_mut().for_each(mend), serde_json::Value::Object(o) => for (k, x) in o.iter_mut() { if k != "model" && k != "win_mem" { mend(x) } }, _ => {} } }
        let c: Ctx = saved.and_then(|s| serde_json::from_str::<serde_json::Value>(s).ok()).and_then(|mut v| { mend(&mut v); serde_json::from_value(v).ok() }).filter(|c: &Ctx| c.vars.len() == 28 && c.funcs.len() == 20 && c.lists.len() == 26).unwrap_or_default();
        let mut k = Calc { c, stack: vec![], soft: vec![], page: 0, shift: false, alpha: false, lock: false, msg: None, fb: Fb::new(128, 1), t: 0, dirty: true, clip: String::new(), out: vec![], held: 0 };
        k.reset(); k
    }
    pub fn save(&self) -> String { serde_json::to_string(&self.c).unwrap_or_default() }
    pub fn reset(&mut self) {
        let m = self.c.model();
        self.fb = Fb::new(if m == Model::Cas { 160 } else { 128 }, if m == Model::Mono { 1 } else { 2 });
        self.stack = vec![Box::new(Main::new())]; self.soft.clear(); self.page = 0; self.dirty = true;
        if self.c.model.is_none() { self.stack.push(model_picker(true)); }
    }
    fn act(&mut self, a: Act) {
        self.dirty = true;
        match a {
            Act::None | Act::Pass => {} Act::Pop => { if self.stack.len() > 1 { self.stack.pop(); self.soft.clear(); self.page = 0; } }
            Act::Push(s) => { self.stack.push(s); self.soft.clear(); self.page = 0; } Act::Replace(s) => { self.stack.pop(); self.stack.push(s); self.soft.clear(); self.page = 0; }
            Act::Ins(s) => { self.stack.pop(); self.insert(&s); } Act::Msg(m) => self.msg = Some(m), Act::Fail(e) => self.msg = Some(e.text().into()), Act::Soft(m) => { self.soft.push(m); self.page = 0; }
            Act::Home => { self.stack.truncate(1); self.soft.clear(); self.page = 0; } Act::Reset => self.reset(),
            Act::Python(n, s) => self.out.push(format!("python\n{n}\n{s}")), Act::Export => self.out.push("export".into()), Act::Import => self.out.push("import".into()), Act::Copy(s) => { self.clip = s.clone(); self.out.push(format!("copy\n{s}")); }
        }
    }
    pub fn insert(&mut self, s: &str) { self.dirty = true; if self.msg.take().is_some() { return; } let c = &mut self.c; if let Some(t) = self.stack.last_mut() { t.insert(c, s); } }
    fn labels(&self) -> Vec<(String, bool)> { match self.soft.last() { Some(m) => m.iter().map(|x| (x.l.to_string(), !matches!(x.a, A::Ins(_)))).collect(), None => self.stack.last().unwrap().soft(&self.c).into_iter().map(|s| (s, true)).collect() } }
    fn slots(&self) -> Vec<Option<usize>> { let n = self.labels().len(); if n <= 6 { (0..n).map(Some).collect() } else { let p = self.page * 5; let mut v: Vec<Option<usize>> = (p..p + 5).map(|i| if i < n { Some(i) } else { None }).collect(); v.push(Some(usize::MAX)); v } }
    pub fn event(&mut self, k: K) {
        self.dirty = true;
        if self.msg.take().is_some() && k != K::Menu { return; }
        let lim = |x: i32, y: i32| (x.clamp(0, W - 1), y.clamp(0, self.fb.h - 1));
        let k = match k { K::Touch(x, y) => { let p = lim(x, y); K::Touch(p.0, p.1) } K::Drag(x, y) => { let p = lim(x, y); K::Drag(p.0, p.1) } k => k };
        let k = match k { K::Touch(x, y) if y >= self.fb.h - 9 && !self.labels().is_empty() => K::F((x / 32).clamp(0, 5) as usize), k => k };
        if let K::F(i) = k {
            let Some(Some(j)) = self.slots().get(i).copied() else { return };
            if j == usize::MAX { let n = self.labels().len(); self.page = (self.page + 1) % ((n + 4) / 5); return; }
            if let Some(m) = self.soft.last().copied() { match &m[j].a { A::Sub(s) => { self.soft.push(s); self.page = 0; } A::Ins(s) => { let one = self.soft.len(); self.insert(s); if one > 0 { self.soft.truncate(one); } } A::Unit(u) => { let a = units(u); let keep = self.soft.clone(); self.act(a); self.soft.clear(); let _ = keep; } } return; }
            let a = self.stack.last_mut().unwrap().key(&mut self.c, &K::F(j)); self.act(a); return;
        }
        if !self.soft.is_empty() { match k { K::Exit => { self.soft.pop(); self.page = 0; return; } K::Exe | K::Ac => { self.soft.clear(); self.page = 0; } _ => {} } }
        if let K::Tok(s) = &k { let s = s.clone(); self.insert(&s); return; }
        let a = self.stack.last_mut().unwrap().key(&mut self.c, &k);
        if !matches!(a, Act::Pass) { self.act(a); return; }
        let toggle = |s: &mut Vec<&'static [M]>, p: &mut usize, m: &'static [M]| { let same = s.first().map_or(false, |x| x.as_ptr() == m.as_ptr()); s.clear(); *p = 0; if !same { s.push(m); } };
        match k {
            K::Menu | K::Quit => { if k == K::Quit && self.stack.len() > 2 { self.stack.truncate(2); self.soft.clear(); self.page = 0; } else { self.act(Act::Home) } }
            K::Optn => { let m = self.stack.last().unwrap().optn(); toggle(&mut self.soft, &mut self.page, m) } K::Vars => toggle(&mut self.soft, &mut self.page, menus::VARS), K::Prgm => toggle(&mut self.soft, &mut self.page, menus::PRGM),
            K::Catalog => { let a = catalog(); self.act(a) } K::Setup => { let a = setup(&self.c); self.act(a) } K::VWin => { let a = crate::graph::vwindow(&self.c); self.act(a) }
            K::Paste => { let s = self.clip.clone(); self.insert(&s) }
            K::Exit => self.act(Act::Pop), _ => {}
        }
    }
    /// One physical key press, by legend name.
    pub fn key(&mut self, name: &str) {
        self.dirty = true;
        match name { "SHIFT" => { self.shift = !self.shift; if self.shift && !self.lock { self.alpha = false; } return; } "ALPHA" => { if self.shift { self.lock = true; self.alpha = true; self.shift = false; } else if self.lock { self.lock = false; self.alpha = false; } else { self.alpha = !self.alpha; } return; } _ => {} }
        let (sh, al) = (self.shift, self.alpha);
        self.shift = false; if !self.lock { self.alpha = false; }
        self.held = getkey(name);
        let cas = self.stack.last().unwrap().optn().as_ptr() == menus::ACTION.as_ptr();
        let xvar = || -> String { if cas { "x".into() } else { "X".into() } };
        let k = if al { match name { "UP" | "DOWN" | "LEFT" | "RIGHT" | "EXE" | "EXIT" | "AC" | "DEL" | "MENU" | "OPTN" | "VARS" | "F1" | "F2" | "F3" | "F4" | "F5" | "F6" => None, n => alpha(n) } } else { None };
        let k = k.or_else(|| if sh { shift(name) } else { None }).unwrap_or_else(|| match name {
            "F1" => K::F(0), "F2" => K::F(1), "F3" => K::F(2), "F4" => K::F(3), "F5" => K::F(4), "F6" => K::F(5),
            "UP" => K::Up, "DOWN" => K::Down, "LEFT" => K::Left, "RIGHT" => K::Right, "EXE" => K::Exe, "EXIT" => K::Exit, "AC" => K::Ac, "DEL" => K::Del, "OPTN" => K::Optn, "VARS" => K::Vars, "MENU" => K::Menu, "SD" => K::Sd,
            "X" => K::Tok(xvar()), "LOG" => K::Tok("log ".into()), "LN" => K::Tok("ln ".into()), "SIN" => K::Tok("sin ".into()), "COS" => K::Tok("cos ".into()), "TAN" => K::Tok("tan ".into()),
            "FRAC" => K::Tok("⌟".into()), "STO" => K::Tok("→".into()), "SQ" => K::Tok("²".into()), "POW" => K::Tok("^".into()), "MUL" => K::Tok("×".into()), "DIV" => K::Tok("÷".into()), "ADD" => K::Tok("+".into()), "SUB" => K::Tok("-".into()), "NEG" => K::Tok("⁻".into()), "EXP" => K::Tok("ᴇ".into()), "DOT" => K::Tok(".".into()), "COMMA" => K::Tok(",".into()), "LP" => K::Tok("(".into()), "RP" => K::Tok(")".into()),
            n => K::Tok(n.into()) });
        self.event(k);
    }
    /// Text from a hardware keyboard.
    pub fn typed(&mut self, s: &str) { let m = match s { "*" => "×", "/" => "÷", x => x }; let lin = self.stack.last().unwrap().linear(); if "+-*/=,)|<>".contains(s) { if let Some(e) = self.stack.last_mut().unwrap().edit() { e.leave_power(); } } self.event(K::Tok(if lin { s.into() } else { m.into() })); }
    pub fn tick(&mut self) -> bool {
        self.t += 1;
        if self.t % 30 == 0 { self.dirty = true; }
        let h = self.held;
        if let Some(a) = self.stack.last_mut().unwrap().tick(&mut self.c, h) { self.act(a); }
        self.dirty
    }
    pub fn release(&mut self) { self.held = 0; }
    pub fn render(&mut self) {
        self.dirty = false;
        self.fb.clear();
        let b = self.t / 30 % 2 == 0;
        self.stack.last_mut().unwrap().draw(&mut self.c, &mut self.fb, b);
        let (l, y) = (self.labels(), self.fb.h - 9);
        if !l.is_empty() {
            let col = accent(&self.c);
            self.fb.fill(0, y, W, 9, BG);
            for (i, s) in self.slots().iter().enumerate() {
                let (t, sub) = match s { Some(usize::MAX) => ("▷".to_string(), true), Some(j) => l[*j].clone(), None => continue };
                if t.is_empty() { continue; }
                let t: String = if width(&t) > 5 { t.chars().take(5).collect() } else { t };
                let x = i as i32 * 32; let tx = x + (31 - width(&t) * CW + 1) / 2;
                if sub { self.fb.fill(x, y, 31, 9, col); self.fb.text(tx, y + 1, &t, BG); } else { self.fb.frame(x, y, 31, 9, col); self.fb.text(tx, y + 1, &t, INK); }
            }
        }
        if let Some(m) = &self.msg { let (h, w) = (34, W - 28); let y = 36; self.fb.fill(14, y, w, h, BG); self.fb.frame(14, y, w, h, INK); self.fb.frame(16, y + 2, w - 4, h - 4, INK); self.fb.center(y + 8, &clip(m, 25), INK); self.fb.center(y + 21, "Press:[EXIT]", GREY); }
    }
    pub fn python(&mut self, out: &str, need: Option<String>) { self.dirty = true; if let Some(s) = self.stack.last_mut() { s.python(out, need); } }
}
fn alpha(n: &str) -> Option<K> { let c = match n { "X" => "A", "LOG" => "B", "LN" => "C", "SIN" => "D", "COS" => "E", "TAN" => "F", "FRAC" => "G", "SD" => "H", "LP" => "I", "RP" => "J", "COMMA" => "K", "STO" => "L", "7" => "M", "8" => "N", "9" => "O", "4" => "P", "5" => "Q", "6" => "R", "MUL" => "S", "DIV" => "T", "1" => "U", "2" => "V", "3" => "W", "ADD" => "X", "SUB" => "Y", "0" => "Z", "DOT" => " ", "EXP" => "\"", "SQ" => "r", "POW" => "θ", _ => return None }; Some(K::Tok(c.into())) }
fn shift(n: &str) -> Option<K> {
    let t = |s: &str| Some(K::Tok(s.into()));
    match n {
        "F1" => Some(K::Trace), "F2" => Some(K::Zoom), "F3" => Some(K::VWin), "F4" => Some(K::Sketch), "F5" => Some(K::GSolv), "F6" => Some(K::GT),
        "OPTN" => Some(K::Undo), "VARS" => Some(K::Prgm), "MENU" => Some(K::Setup), "EXIT" => Some(K::Quit), "SQ" => t("√"), "POW" => t("ˣ√"), "X" => t("∠"), "LOG" => t("10^"), "LN" => t("e^"), "SIN" => t("sin⁻¹"), "COS" => t("cos⁻¹"), "TAN" => t("tan⁻¹"),
        "FRAC" => t("⌟"), "SD" => Some(K::SdMix), "LP" => t("³√"), "RP" => t("⁻¹"), "COMMA" => t(":"), "STO" => t("≈"), "7" => Some(K::Approx), "8" => Some(K::Clip), "9" => Some(K::Paste), "4" => Some(K::Catalog), "5" => t("!"), "6" => t("%"), "MUL" => t("{"), "DIV" => t("}"),
        "1" => t("List "), "2" => t("Mat "), "3" => t("Vct "), "ADD" => t("["), "SUB" => t("]"), "0" => t("i"), "DOT" => t("="), "EXP" => t("π"), "NEG" => t("Ans"), "DEL" => Some(K::Undo), "EXE" => Some(K::Approx), _ => None }
}
/// Key codes returned by Getkey.
fn getkey(n: &str) -> i32 { match n { "F1" => 79, "F2" => 69, "F3" => 59, "F4" => 49, "F5" => 39, "F6" => 29, "OPTN" => 68, "VARS" => 58, "MENU" => 48, "EXIT" => 47, "SQ" => 67, "POW" => 57, "LEFT" => 38, "UP" => 28, "DOWN" => 37, "RIGHT" => 27, "X" => 76, "LOG" => 66, "LN" => 56, "SIN" => 46, "COS" => 36, "TAN" => 26, "FRAC" => 75, "SD" => 65, "LP" => 55, "RP" => 45, "COMMA" => 35, "STO" => 25, "7" => 74, "8" => 64, "9" => 54, "DEL" => 44, "4" => 73, "5" => 63, "6" => 53, "MUL" => 43, "DIV" => 33, "1" => 72, "2" => 62, "3" => 52, "ADD" => 42, "SUB" => 32, "0" => 71, "DOT" => 61, "EXP" => 51, "NEG" => 41, "EXE" => 31, _ => 0 } }
