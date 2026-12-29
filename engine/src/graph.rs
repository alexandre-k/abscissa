//! Function lists, graph screen (trace, zoom, sketch, G-Solve), tables, recursion, conics, 3-D and slope fields.
use crate::cell::{Edit, Row};
use crate::ctx::*;
use crate::format::{self, short};
use crate::gfx::*;
use crate::num::{r, Err, Res};
use crate::parser::{parse, Ex};
use crate::special as sp;
use crate::ui::*;

#[derive(Clone)]
pub enum Plot {
    Fun { ex: Ex, b: Option<Ex>, kind: FKind, src: String, col: u32, style: u8 },
    Pts { p: Vec<(f64, f64)>, mark: u8, line: bool, col: u32 },
    Bars { p: Vec<(f64, f64, f64)>, col: u32 },
    Imp { ex: Ex, col: u32 },
    Seg(f64, f64, f64, f64, u32),
    Shade { ex: Ex, a: f64, b: f64, col: u32 },
    Txt(f64, f64, String),
    Hbox([f64; 5], f64, u32),
    Pie(Vec<f64>),
}
pub fn fun(c: &Ctx, src: &str, kind: FKind, col: u32) -> Res<Plot> { let _ = c; Ok(Plot::Fun { ex: parse(src)?, b: None, kind, src: src.into(), col, style: 0 }) }
fn nice(x: f64) -> f64 { let s = format!("{:.9e}", x); s.parse().unwrap_or(x) }

pub fn vwindow(c: &Ctx) -> Act {
    let w = c.win;
    let mk = |w: &Win| vec![nm("Xmin", w.xmin), nm(" max", w.xmax), nm(" scale", w.xscl), nm("Ymin", w.ymin), nm(" max", w.ymax), nm(" scale", w.yscl), nm("Tθmin", w.tmin), nm(" max", w.tmax), nm(" ptch", w.tptch)];
    Act::Push(Box::new(Form::new("View Window", mk(&w), &["INIT", "TRIG", "STD", "STO", "RCL"], move |c, v, i| {
        let u = 1.0 / c.unit();
        let mut w = Win { xmin: v[0], xmax: v[1], xscl: v[2], ymin: v[3], ymax: v[4], yscl: v[5], tmin: v[6], tmax: v[7], tptch: v[8] };
        let t = |w: Win| Win { tmin: 0.0, tmax: 2.0 * std::f64::consts::PI * u, tptch: std::f64::consts::PI * u / 50.0, ..w };
        match i {
            0 => w = t(Win::default()), 1 => { let p = std::f64::consts::PI * u; w = t(Win { xmin: -3.0 * p, xmax: 3.0 * p, xscl: p / 2.0, ymin: -1.6, ymax: 1.6, yscl: 0.5, ..w }) } 2 => w = t(Win { xmin: -10.0, xmax: 10.0, xscl: 1.0, ymin: -10.0, ymax: 10.0, yscl: 1.0, ..w }),
            3 => { c.win_mem[0] = Some(w); return Act::Msg("Stored to V-Win 1".into()); } 4 => match c.win_mem[0] { Some(m) => w = m, None => return Act::Fail(Err::Undefined) },
            _ => {}
        }
        if w.xmin == w.xmax || w.ymin == w.ymax { return Act::Fail(Err::Range); }
        c.win = w;
        if i < 5 { vwindow_again(c) } else { Act::None }
    }).live()))
}
fn vwindow_again(c: &Ctx) -> Act { match vwindow(c) { Act::Push(s) => Act::Replace(s), a => a } }

#[derive(Clone, PartialEq)]
enum Md { View, Trace(usize, f64), Point(i32, i32, u8, Vec<(f64, f64)>), Result(Vec<(f64, f64)>, usize, String), Area(String) }
#[derive(Clone, Copy, PartialEq)]
enum Gm { None, Zoom, Sketch, Solve }
pub struct View { pub plots: Vec<Plot>, sk: Vec<Plot>, md: Md, gm: Gm, prev: Option<Win>, sel: usize, ask: Option<(Entry, u8, Vec<f64>)>, pub dyna: Option<(u8, Vec<f64>, usize, bool, u32)>, pub note: String, pub extra: Vec<(String, Vec<(f64, f64)>)>, drag: Option<(i32, i32)>, table: bool }
impl View {
    pub fn new(plots: Vec<Plot>) -> View { View { plots, sk: vec![], md: Md::View, gm: Gm::None, prev: None, sel: 0, ask: None, dyna: None, note: String::new(), extra: vec![], drag: None, table: false } }
    pub fn graph(c: &Ctx) -> Res<View> {
        let mut v = vec![];
        for (i, f) in c.funcs.iter().enumerate() { if !f.on || f.a.is_empty() { continue; } let b = if f.kind == FKind::Param { Some(parse(&f.b.src())?) } else { None }; v.push(Plot::Fun { ex: parse(&f.a.src())?, b, kind: f.kind, src: format!("{}{}{}", &f.kind.label()[..1], i + 1, format!("{}{}", if f.kind == FKind::Param { "t=" } else { &f.kind.label()[1..] }, f.a.src())), col: PENS[i % 6], style: f.style }); }
        if v.is_empty() { return Err(Err::Undefined); }
        let mut o = View::new(v); o.table = true; Ok(o)
    }
    fn at(&self, c: &mut Ctx, i: usize, t: f64) -> Res<(f64, f64)> {
        match &self.plots[i] {
            Plot::Fun { ex, b, kind, .. } => Ok(match kind { FKind::R => { let q = c.with(27, t, ex)?; let a = t * c.unit(); (q * a.cos(), q * a.sin()) } FKind::Param => (c.with(19, t, ex)?, c.with(19, t, b.as_ref().unwrap())?), FKind::X | FKind::XGt | FKind::XLt | FKind::XGe | FKind::XLe => (c.with(24, t, ex)?, t), _ => (t, c.with(23, t, ex)?) }),
            Plot::Pts { p, .. } => p.get(t as usize).copied().ok_or(Err::Range), Plot::Bars { p, .. } => p.get(t as usize).map(|q| (q.0, q.2)).ok_or(Err::Range),
            _ => Err(Err::Type),
        }
    }
    fn traceable(&self) -> Vec<usize> { (0..self.plots.len()).filter(|i| matches!(self.plots[*i], Plot::Fun { .. } | Plot::Pts { .. } | Plot::Bars { .. })).collect() }
    fn yfuns(&self) -> Vec<usize> { (0..self.plots.len()).filter(|i| matches!(&self.plots[*i], Plot::Fun { kind, .. } if !matches!(kind, FKind::R | FKind::Param | FKind::X | FKind::XGt | FKind::XLt | FKind::XGe | FKind::XLe))).collect() }
    fn step(&self, c: &Ctx, i: usize) -> (f64, f64, f64) { let w = &c.win; match &self.plots[i] { Plot::Fun { kind, .. } => match kind { FKind::R | FKind::Param => (w.tmin, w.tmax, w.tptch), FKind::X | FKind::XGt | FKind::XLt | FKind::XGe | FKind::XLe => (w.ymin, w.ymax, (w.ymax - w.ymin) / 128.0), _ => (w.xmin, w.xmax, (w.xmax - w.xmin) / 191.0) }, Plot::Pts { p, .. } => (0.0, p.len() as f64 - 1.0, 1.0), Plot::Bars { p, .. } => (0.0, p.len() as f64 - 1.0, 1.0), _ => (0.0, 0.0, 1.0) } }
    fn setwin(&mut self, c: &mut Ctx, x0: f64, x1: f64, y0: f64, y1: f64) { if x1 > x0 && y1 > y0 { self.prev = Some(c.win); c.win.xmin = nice(x0); c.win.xmax = nice(x1); c.win.ymin = nice(y0); c.win.ymax = nice(y1); } self.md = Md::View; self.gm = Gm::None; }
    fn zoom(&mut self, c: &mut Ctx, k: f64, cx: f64, cy: f64) { let w = c.win; self.setwin(c, cx - (cx - w.xmin) * k, cx + (w.xmax - cx) * k, cy - (cy - w.ymin) * k, cy + (w.ymax - cy) * k); }
    pub fn auto(&mut self, c: &mut Ctx) {
        let (mut lo, mut hi) = (f64::MAX, f64::MIN);
        for i in self.traceable() { let (a, b, s) = self.step(c, i); let mut t = a; while t <= b { if let Ok((_, y)) = self.at(c, i, t) { if y.is_finite() { lo = lo.min(y); hi = hi.max(y); } } t += s; } }
        if lo < hi { let m = (hi - lo) * 0.08; let w = c.win; self.setwin(c, w.xmin, w.xmax, lo - m, hi + m); }
    }
    fn solve(&mut self, c: &mut Ctx, k: usize) -> Act {
        self.gm = Gm::None;
        if let Some((l, p)) = self.extra.get(k).cloned() { self.md = Md::Result(p, 0, l); return Act::None; }
        let fs = self.yfuns();
        if fs.is_empty() { return Act::Fail(Err::Type); }
        let i = fs[self.sel % fs.len()];
        let w = c.win;
        let Plot::Fun { ex, .. } = self.plots[i].clone() else { return Act::None };
        let mut f = |x: f64| c.with(23, x, &ex);
        let xs = match k {
            0 => sp::roots(&mut f, w.xmin, w.xmax, 760), 1 => sp::maxima(&mut f, w.xmin, w.xmax, 760), 2 => sp::maxima(&mut |x| Ok(-f(x)?), w.xmin, w.xmax, 760), 3 => vec![0.0],
            4 => { let mut v = vec![]; for (a, p) in fs.iter().enumerate() { for q in &fs[a + 1..] { let (Plot::Fun { ex: e1, .. }, Plot::Fun { ex: e2, .. }) = (&self.plots[*p], &self.plots[*q]) else { continue }; for x in sp::roots(&mut |x| Ok(c.with(23, x, e1)? - c.with(23, x, e2)?), w.xmin, w.xmax, 760) { if let Ok(y) = c.with(23, x, e1) { v.push((x, sp::tidy(y, 1e-12))); } } } } v.sort_by(|a: &(f64, f64), b| a.0.total_cmp(&b.0)); if v.is_empty() { return Act::Msg("Not Found".into()); } self.md = Md::Result(v, 0, "ISECT".into()); return Act::None; }
            5 | 6 | 7 => { self.ask = Some((Entry::default(), k as u8, vec![])); return Act::None; }
            _ => return Act::None,
        };
        let v: Vec<(f64, f64)> = xs.into_iter().filter_map(|x| f(x).ok().filter(|y| y.is_finite()).map(|y| (x, if k == 0 { 0.0 } else { sp::tidy(y, 1e-12) }))).collect();
        if v.is_empty() { return Act::Msg("Not Found".into()); }
        self.md = Md::Result(v, 0, ["ROOT", "MAX", "MIN", "Y-ICPT"][k].into());
        Act::None
    }
    fn answer(&mut self, c: &mut Ctx, x: f64) -> Act {
        let (_, k, mut v) = self.ask.take().unwrap();
        let fs = self.yfuns(); let i = fs[self.sel % fs.len()];
        let Plot::Fun { ex, .. } = self.plots[i].clone() else { return Act::None };
        let w = c.win;
        match k {
            5 => fail(c.with(23, x, &ex), |y| { self.md = Md::Result(vec![(x, y)], 0, "Y-CAL".into()); Act::None }),
            6 => { let xs = sp::roots(&mut |t| Ok(c.with(23, t, &ex)? - x), w.xmin, w.xmax, 760); if xs.is_empty() { return Act::Msg("Not Found".into()); } self.md = Md::Result(xs.into_iter().map(|t| (t, x)).collect(), 0, "X-CAL".into()); Act::None }
            _ => { v.push(x); if v.len() < 2 { self.ask = Some((Entry::default(), k, v)); return Act::None; } let r = sp::integrate(&mut |t| c.with(23, t, &ex), v[0], v[1], 1e-11); fail(r, |y| { self.sk.push(Plot::Shade { ex, a: v[0].min(v[1]), b: v[0].max(v[1]), col: ORANGE }); self.md = Md::Area(format!("∫dx={}", format::num(sp::tidy(y, 1e-12), &c.set))); Act::None }) }
        }
    }
    fn sketch(&mut self, c: &mut Ctx, k: usize) -> Act {
        self.gm = Gm::None;
        match k {
            0 => { self.sk.clear(); }
            3 => { for i in self.yfuns() { let (a, b, s) = self.step(c, i); let mut p = vec![]; let mut t = a; while t <= b { if let Ok((x, y)) = self.at(c, i, t) { p.push((y, x)); } t += s; } self.sk.push(Plot::Pts { p, mark: 9, line: true, col: GREY }); } }
            _ => self.md = Md::Point(W / 2, 64, k as u8, vec![]),
        }
        Act::None
    }
    fn place(&mut self, c: &mut Ctx, fbh: i32) -> Act {
        let Md::Point(px, py, k, mut ps) = self.md.clone() else { return Act::None };
        let (x, y) = unmap(&c.win, px, py, fbh);
        let col = TEAL;
        match k {
            1 | 2 => { let fs = self.yfuns(); if fs.is_empty() { return Act::Fail(Err::Type); } let Plot::Fun { ex, .. } = self.plots[fs[self.sel % fs.len()]].clone() else { return Act::None }; let x = nice3(x, c.win.xmax - c.win.xmin); let d = sp::derivative(&mut |t| c.with(23, t, &ex), x); let y = c.with(23, x, &ex); return match (d, y) { (Ok(d), Ok(y)) => { let m = if k == 2 { -1.0 / d } else { d }; let w = c.win; if m.is_infinite() { self.sk.push(Plot::Seg(x, w.ymin, x, w.ymax, col)); } else { self.sk.push(Plot::Seg(w.xmin, y + m * (w.xmin - x), w.xmax, y + m * (w.xmax - x), col)); } self.md = Md::Area(if m.is_infinite() { format!("X={}", format::num(x, &c.set)) } else { format!("Y={}X{}{}", short(m, &c.set, 9), if y - m * x < 0.0 { "" } else { "+" }, short(sp::tidy(y - m * x, 1e-11), &c.set, 9)) }); Act::None } _ => Act::Fail(Err::Math) }; }
            4 => { self.sk.push(Plot::Pts { p: vec![(x, y)], mark: 1, line: false, col }); }
            5 | 6 | 20 => { ps.push((x, y)); if ps.len() == 2 { let (a, b) = (ps[0], ps[1]); match k { 5 => self.sk.push(Plot::Seg(a.0, a.1, b.0, b.1, col)), 6 => { let rr = (b.0 - a.0).hypot(b.1 - a.1); self.sk.push(circle(a.0, a.1, rr, col)); } _ => { self.setwin(c, a.0.min(b.0), a.0.max(b.0), a.1.min(b.1), a.1.max(b.1)); return Act::None; } } ps.clear(); } }
            7 => { let w = c.win; self.sk.push(Plot::Seg(x, w.ymin, x, w.ymax, col)); } 8 => { let w = c.win; self.sk.push(Plot::Seg(w.xmin, y, w.xmax, y, col)); }
            9 => { let p = (px, py); let _ = p; self.sk.push(Plot::Pts { p: vec![(x, y)], mark: 8, line: false, col }); }
            21 | 22 => { let f = if k == 21 { 0.5 } else { 2.0 }; self.zoom(c, f, x, y); return Act::None; }
            _ => {}
        }
        self.md = Md::Point(px, py, k, ps);
        Act::None
    }
}
fn nice3(x: f64, span: f64) -> f64 { let p = 10f64.powf((span / 200.0).log10().floor()); let k = (x / p).round() * p; nice(k) }
fn circle(x: f64, y: f64, q: f64, col: u32) -> Plot { Plot::Pts { p: (0..=120).map(|i| { let t = i as f64 * std::f64::consts::PI / 60.0; (x + q * t.cos(), y + q * t.sin()) }).collect(), mark: 9, line: true, col } }
fn unmap(w: &Win, px: i32, py: i32, h: i32) -> (f64, f64) { (nice3(w.xmin + (w.xmax - w.xmin) * px as f64 / (W - 1) as f64, w.xmax - w.xmin), nice3(w.ymax - (w.ymax - w.ymin) * py as f64 / (h - 1) as f64, w.ymax - w.ymin)) }
pub struct Map { x0: f64, kx: f64, y1: f64, ky: f64 }
impl Map {
    pub fn new(w: &Win, fb: &Fb) -> Map { Map { x0: w.xmin, kx: (W * fb.s - 1) as f64 / (w.xmax - w.xmin), y1: w.ymax, ky: (fb.h * fb.s - 1) as f64 / (w.ymax - w.ymin) } }
    pub fn p(&self, x: f64, y: f64) -> Option<(i32, i32)> { let (a, b) = ((x - self.x0) * self.kx, (self.y1 - y) * self.ky); if a.is_finite() && b.is_finite() && a.abs() < 5000.0 && b.abs() < 5000.0 { Some((a.round() as i32, b.round() as i32)) } else { None } }
    fn clampy(&self, x: f64, y: f64) -> (i32, i32) { (((x - self.x0) * self.kx).round() as i32, ((self.y1 - y) * self.ky).clamp(-900.0, 2500.0).round() as i32) }
}
pub fn axes(c: &Ctx, fb: &mut Fb) {
    let (w, m) = (c.win, Map::new(&c.win, fb));
    let (dw, dh) = (W * fb.s, fb.h * fb.s);
    let (ox, oy) = m.clampy(0.0, 0.0);
    let ticks = |a: f64, b: f64, s: f64| -> Vec<f64> { if s <= 0.0 || (b - a) / s > 100.0 { return vec![]; } let i0 = (a / s).ceil() as i64; (0..).map(|i| (i0 + i) as f64 * s).take_while(|x| *x <= b).collect() };
    let (tx, ty) = (ticks(w.xmin, w.xmax, w.xscl), ticks(w.ymin, w.ymax, w.yscl));
    let mono = fb.s == 1;
    if c.set.grid { for x in &tx { for y in &ty { if let Some((px, py)) = m.p(*x, *y) { if mono { fb.dot(px, py, INK); } } } } if !mono { for x in &tx { let px = m.clampy(*x, 0.0).0; for y in 0..dh { fb.dot(px, y, PALE); } } for y in &ty { let py = m.clampy(0.0, *y).1; for x in 0..dw { fb.dot(x, py, PALE); } } } }
    if !c.set.axes { return; }
    let col = if mono { INK } else { 0x5A6470 };
    for x in 0..dw { fb.dot(x, oy, col); } for y in 0..dh { fb.dot(ox, y, col); }
    for x in &tx { let px = m.clampy(*x, 0.0).0; for k in 1..=fb.s + 1 { fb.dot(px, oy - k, col); } } for y in &ty { let py = m.clampy(0.0, *y).1; for k in 1..=fb.s + 1 { fb.dot(ox + k, py, col); } }
    if c.set.labels { let s = fb.s; fb.text(W - 7, (oy / s + 2).min(fb.h - 9), "x", col); fb.text(ox / s + 3, 1, "y", col); fb.text(ox / s - 7, oy / s + 2, "O", col); }
}
pub fn draw_plot(c: &mut Ctx, fb: &mut Fb, p: &Plot) {
    let (w, m) = (c.win, Map::new(&c.win, fb));
    let (dw, dh, s) = (W * fb.s, fb.h * fb.s, fb.s);
    let conn = c.set.connect;
    let wide = s > 1;
    let poly = |fb: &mut Fb, pts: &mut dyn Iterator<Item = Option<(f64, f64)>>, col: u32, style: u8| {
        let mut last: Option<(i32, i32)> = None; let mut n = 0;
        for q in pts { n += 1; let q = q.filter(|a| a.0.is_finite() && a.1.is_finite()).map(|a| m.clampy(a.0, a.1)); if let Some(b) = q { let skip = (style == 2 && n / 6 % 2 == 1) || (style == 3 && n % 3 != 0); if let (Some(a), true) = (last, conn && style != 3) { if (a.1 - b.1).abs() < dh * 2 && !skip { fb.dline(a.0, a.1, b.0, b.1, col, wide); if style == 1 { fb.dline(a.0, a.1 + 2, b.0, b.1 + 2, col, wide); } } } else if !skip { fb.dot(b.0, b.1, col); if wide { fb.dot(b.0 + 1, b.1, col); fb.dot(b.0, b.1 + 1, col); fb.dot(b.0 + 1, b.1 + 1, col); } } } last = q; }
    };
    match p {
        Plot::Fun { ex, b, kind, col, style, .. } => match kind {
            FKind::R | FKind::Param => { let u = c.unit(); let n = (((w.tmax - w.tmin) / w.tptch).abs().min(4000.0)) as i32; let mut it = (0..=n).map(|i| { let t = w.tmin + w.tptch * i as f64; if *kind == FKind::R { let q = c.with(27, t, ex).ok()?; Some((q * (t * u).cos(), q * (t * u).sin())) } else { Some((c.with(19, t, ex).ok()?, c.with(19, t, b.as_ref()?).ok()?)) } }).collect::<Vec<_>>().into_iter(); poly(fb, &mut it, *col, *style); }
            FKind::X | FKind::XGt | FKind::XLt | FKind::XGe | FKind::XLe => {
                let v: Vec<Option<(f64, f64)>> = (0..dh).map(|i| { let y = w.ymax - i as f64 / m.ky; c.with(24, y, ex).ok().map(|x| (x.clamp(-1e6, 1e6), y)) }).collect();
                if *kind != FKind::X { let gt = matches!(kind, FKind::XGt | FKind::XGe); for (i, q) in v.iter().enumerate() { if let Some((x, _)) = q { let k = ((x - w.xmin) * m.kx) as i32; for j in 0..dw { if (j > k) == gt && (i as i32 + j) % (3 * s) == 0 { fb.dot(j, i as i32, *col); } } } } }
                poly(fb, &mut v.into_iter(), *col, *style);
            }
            _ => {
                let v: Vec<Option<(f64, f64)>> = (0..dw).map(|i| { let x = nice(w.xmin + i as f64 / m.kx); c.with(23, x, ex).ok().map(|y| (x, y)) }).collect();
                if *kind != FKind::Y { let gt = matches!(kind, FKind::YGt | FKind::YGe); for (i, q) in v.iter().enumerate() { if let Some((_, y)) = q { let k = ((w.ymax - y) * m.ky) as i32; for j in 0..dh { if (j < k) == gt && (i as i32 + j) % (3 * s) == 0 { fb.dot(i as i32, j, *col); } } } } }
                // Break the line at poles: a jump that reverses direction across more than the screen.
                let mut o = v.clone();
                for i in 1..v.len() { if let (Some(a), Some(b)) = (v[i - 1], v[i]) { let h = w.ymax - w.ymin; if (a.1 - b.1).abs() > h && (a.1 - (w.ymax + w.ymin) / 2.0) * (b.1 - (w.ymax + w.ymin) / 2.0) < 0.0 { let mid = c.with(23, (a.0 + b.0) / 2.0, ex).unwrap_or(f64::INFINITY); if !((mid - a.1) * (mid - b.1) <= 0.0) { o[i] = None; } else if (a.1 - b.1).abs() > 4.0 * h && i > 1 && i + 1 < v.len() { if let (Some(p), Some(q)) = (v[i - 2], v[i + 1]) { if (a.1 - p.1) * (b.1 - a.1) < 0.0 && (q.1 - b.1) * (b.1 - a.1) < 0.0 { o[i] = None; } } } } } }
                poly(fb, &mut o.into_iter(), *col, *style);
            }
        },
        Plot::Pts { p, mark, line, col } => {
            if *line { let mut last = None; for q in p { let k = m.p(q.0, q.1); if let (Some(a), Some(b)) = (last, k) { let (a, b): ((i32, i32), (i32, i32)) = (a, b); fb.dline(a.0, a.1, b.0, b.1, *col, wide); } last = k; } }
            if *mark < 9 { for q in p { if let Some((x, y)) = m.p(q.0, q.1) { let z = 1 + s; match mark { 0 => for i in -z..=z { fb.dot(x + i, y - z, *col); fb.dot(x + i, y + z, *col); fb.dot(x - z, y + i, *col); fb.dot(x + z, y + i, *col); }, 1 => for i in -z..=z { fb.dot(x + i, y + i, *col); fb.dot(x + i, y - i, *col); if wide { fb.dot(x + i + 1, y + i, *col); fb.dot(x + i + 1, y - i, *col); } }, _ => for i in 0..=s { for j in 0..=s { fb.dot(x + i, y + j, *col); } } } } } }
        }
        Plot::Bars { p, col } => for (a, b, h) in p { let (x0, y0) = m.clampy(*a, *h); let (x1, y1) = m.clampy(*b, 0.0); for x in x0..=x1 { for y in y0.min(y1)..=y0.max(y1) { if x == x0 || x == x1 || y == y0 { fb.dot(x, y, INK); } else if wide { fb.dot(x, y, *col); } } } },
        Plot::Imp { ex, col } => {
            let (nx, ny) = (128, 90);
            let g = |i: i32, n: i32, a: f64, b: f64| a + (b - a) * i as f64 / n as f64;
            let v: Vec<f64> = (0..=ny).flat_map(|j| (0..=nx).map(move |i| (i, j))).map(|(i, j)| { c.vars[24] = r(g(j, ny, w.ymin, w.ymax) + 1e-11); c.with(23, g(i, nx, w.xmin, w.xmax) + 1e-11, ex).unwrap_or(f64::NAN) }).collect();
            for j in 0..ny { for i in 0..nx {
                let q = |a: i32, b: i32| (g(i + a, nx, w.xmin, w.xmax), g(j + b, ny, w.ymin, w.ymax), v[((j + b) * (nx + 1) + i + a) as usize]);
                let k = [q(0, 0), q(1, 0), q(1, 1), q(0, 1)];
                let mut e = vec![];
                for t in 0..4 { let (a, b) = (k[t], k[(t + 1) % 4]); if a.2 * b.2 < 0.0 { let u = a.2 / (a.2 - b.2); e.push((a.0 + u * (b.0 - a.0), a.1 + u * (b.1 - a.1))); } }
                for d in e.chunks(2) { if d.len() == 2 { if let (Some(a), Some(b)) = (m.p(d[0].0, d[0].1), m.p(d[1].0, d[1].1)) { fb.dline(a.0, a.1, b.0, b.1, *col, wide); } } }
            } }
        }
        Plot::Seg(a, b, x, y, col) => { let (p, q) = (m.clampy(*a, *b), m.clampy(*x, *y)); fb.dline(p.0, p.1, q.0, q.1, *col, wide); }
        Plot::Shade { ex, a, b, col } => { let (p, q) = (m.clampy(*a, 0.0), m.clampy(*b, 0.0)); for i in p.0.max(0)..=q.0.min(dw) { if let Ok(y) = c.with(23, w.xmin + i as f64 / m.kx, ex) { let k = m.clampy(0.0, y).1; for j in k.min(p.1)..=k.max(p.1) { if wide || (i + j) % 2 == 0 { if (i + j) % 2 == 0 { fb.dot(i, j, *col); } } } } } }
        Plot::Txt(x, y, t) => { if let Some((a, b)) = m.p(*x, *y) { fb.text(a / s, b / s, t, INK); } }
        Plot::Hbox(q, y, col) => { let p: Vec<i32> = q.iter().map(|x| m.clampy(*x, 0.0).0).collect(); let cy = (*y * s as f64) as i32; let h = 7 * s; for (a, b) in [(p[0], p[1]), (p[3], p[4])] { fb.dline(a, cy, b, cy, INK, wide); } for x in p[1]..=p[3] { for y in cy - h..=cy + h { if x == p[1] || x == p[3] || y == cy - h || y == cy + h || x == p[2] { fb.dot(x, y, INK); } else if wide { fb.dot(x, y, *col); } } } for x in [p[0], p[4]] { fb.dline(x, cy - h / 2, x, cy + h / 2, INK, wide); } }
        Plot::Pie(v) => { let t: f64 = v.iter().sum(); let (cx, cy, q) = (dw / 2, dh / 2 - 4 * s, 48 * s); for y in -q..=q { for x in -q..=q { let d = x * x + y * y; if d > q * q { continue; } let a = (x as f64).atan2(-y as f64).rem_euclid(2.0 * std::f64::consts::PI) / (2.0 * std::f64::consts::PI) * t; let mut k = 0; let mut acc = 0.0; for (i, u) in v.iter().enumerate() { acc += u; k = i; if a < acc { break; } } let edge = d > (q - s) * (q - s); if edge || (!wide && (x + y * (k as i32 % 3 + 1)).rem_euclid(k as i32 % 5 + 2) == 0) { fb.dot(cx + x, cy + y, INK); } else if wide { fb.dot(cx + x, cy + y, PENS[k % 6]); } } } let mut acc = 0.0; for (i, u) in v.iter().enumerate() { let a = (acc + u / 2.0) / t * 2.0 * std::f64::consts::PI; acc += u; let _ = a; fb.text(2, 2 + i as i32 * 9, &format!("{}:{}%", (b'A' + i as u8) as char, crate::format::num_n(u / t * 100.0, Disp::Norm1, 3)), if wide { PENS[i % 6] } else { INK }); } }
    }
}
fn label(fb: &mut Fb, y: i32, t: &str) { fb.fill(0, y - 1, width(t) * CW + 2, 9, BG); fb.text(1, y, t, INK); }
impl Screen for View {
    fn soft(&self, _c: &Ctx) -> Vec<String> {
        if self.ask.is_some() { return vec![]; }
        match self.gm { Gm::Zoom => st(&["BOX", "FACT", "IN", "OUT", "AUTO", "ORIG", "SQR", "RND", "INTG", "PRE"]), Gm::Sketch => st(&["Cls", "Tang", "Norm", "Inv", "PLOT", "LINE", "Crcl", "Vert", "Hztl", "PEN"]), Gm::Solve => if self.extra.is_empty() { st(&["ROOT", "MAX", "MIN", "Y-ICP", "ISCT", "Y-CAL", "X-CAL", "∫dx"]) } else { self.extra.iter().map(|e| e.0.clone()).collect() }, Gm::None => vec![] }
    }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, blink: bool) {
        if let Some((v, l, i, ..)) = &self.dyna { c.vars[*v as usize] = r(l[*i]); }
        let only = matches!(self.plots.first(), Some(Plot::Pie(_)));
        if !only { axes(c, fb); }
        for p in self.plots.iter().chain(&self.sk) { draw_plot(c, fb, p); }
        if let Some((v, l, i, ..)) = &self.dyna { label(fb, 2, &format!("{}={}", crate::parser::var_name(*v as usize), format::num(l[*i], &c.set))); }
        if !self.note.is_empty() { label(fb, 2, &self.note); }
        let h = fb.h;
        let cross = |fb: &mut Fb, w: &Win, x: f64, y: f64| if let Some((a, b)) = Map::new(w, fb).p(x, y) { let s = fb.s; if blink { for k in -4 * s..=4 * s { fb.dot(a + k, b, RED); fb.dot(a, b + k, RED); if s > 1 { fb.dot(a + k, b + 1, RED); fb.dot(a + 1, b + k, RED); } } } };
        let base = if self.gm != Gm::None { h - 19 } else { h - 9 };
        match &self.md {
            Md::View => {}
            Md::Trace(i, t) => { let (i, t) = (*i, *t); if let Plot::Fun { src, .. } = &self.plots[i] { label(fb, 2, &clip(src, 31)); }
                match self.at(c, i, t) { Ok((x, y)) => { cross(fb, &c.win, x, y); if c.set.coord { let s = &c.set; label(fb, base, &match &self.plots[i] { Plot::Fun { kind: FKind::R, .. } => format!("r={} θ={}", short(x.hypot(y), s, 10), short(t, s, 10)), Plot::Fun { kind: FKind::Param, .. } => format!("T={} X={} Y={}", short(t, s, 6), short(x, s, 7), short(y, s, 7)), _ => format!("X={} Y={}", short(x, s, 12), short(y, s, 12)) }); }
                    if c.set.deriv { if let Plot::Fun { ex, kind: FKind::Y, .. } = self.plots[i].clone() { if let Ok(d) = sp::derivative(&mut |x| c.with(23, x, &ex), t) { label(fb, base - 9, &format!("dY/dX={}", short(d, &c.set, 12))); } } } } Err(_) => label(fb, base, &format!("X={} Y=ERROR", short(t, &c.set, 12))) } }
            Md::Result(v, i, l) => { let (x, y) = v[*i]; cross(fb, &c.win, x, y); label(fb, base, &format!("X={} Y={}", short(x, &c.set, 12), short(y, &c.set, 12))); label(fb, base - 9, &format!("{l}{}", if v.len() > 1 { format!(" {}/{} ◀▶", i + 1, v.len()) } else { String::new() })); }
            Md::Area(t) => label(fb, base, t),
            Md::Point(x, y, k, ps) => { let q = unmap(&c.win, *x, *y, h); cross(fb, &c.win, q.0, q.1); for p in ps { if let Some((a, b)) = Map::new(&c.win, fb).p(p.0, p.1) { let s = fb.s; for d in -2 * s..=2 * s { fb.dot(a + d, b + d, INK); fb.dot(a + d, b - d, INK); } if *k == 20 { let e = (*x * s, *y * s); for (u, v, m, n) in [(a, b, e.0, b), (e.0, b, e.0, e.1), (e.0, e.1, a, e.1), (a, e.1, a, b)] { fb.dline(u, v, m, n, INK, false); } } } } label(fb, base, &format!("X={} Y={}", short(q.0, &c.set, 10), short(q.1, &c.set, 10))); }
        }
        if let Some((e, k, v)) = &mut self.ask { let t = match (*k, v.len()) { (5, _) => "Y-CAL  X?", (6, _) => "X-CAL  Y?", (_, 0) => "∫dx  Lower?", _ => "∫dx  Upper?" }; fb.fill(0, h - 22, W, 22, BG); fb.fill(0, h - 22, W, 1, INK); fb.text(1, h - 20, t, INK); e.draw(fb, h - 10, blink); }
    }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool { if let Some((e, ..)) = &mut self.ask { return e.insert(s); } if let Md::Trace(..) = self.md { return false; } false }
    fn tick(&mut self, _c: &mut Ctx, _k: i32) -> Option<Act> { if let Some((_, l, i, true, t)) = &mut self.dyna { *t += 1; if *t % 36 == 0 { *i = (*i + 1) % l.len(); return Some(Act::None); } } None }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        if let Some((e, ..)) = &mut self.ask { if let K::Exit = k { if e.ed.is_none() { self.ask = None; return Act::None; } } return match e.key(c, k) { Some(Ok(z)) => self.answer(c, z.re), Some(Err(Err::Break)) | None => Act::None, Some(Err(e)) => Act::Fail(e) }; }
        let h = if c.model() == Model::Cas { 160 } else { 128 };
        let w = c.win;
        let fs = self.yfuns().len().max(1);
        match k {
            K::F(i) if self.gm == Gm::Zoom => { let (cx, cy) = ((w.xmin + w.xmax) / 2.0, (w.ymin + w.ymax) / 2.0); match i { 0 => { self.gm = Gm::None; self.md = Md::Point(W / 2 - 20, h / 2 - 15, 20, vec![]); } 1 => return Act::Msg("Zoom factor is 2".into()), 2 => { self.gm = Gm::None; self.zoom(c, 0.5, cx, cy) } 3 => { self.gm = Gm::None; self.zoom(c, 2.0, cx, cy) } 4 => self.auto(c), 5 => { let d = Win::default(); self.setwin(c, d.xmin, d.xmax, d.ymin, d.ymax); } 6 => { let hw = (w.xmax - w.xmin) / 2.0 * (h as f64 / W as f64); self.setwin(c, w.xmin, w.xmax, cy - hw, cy + hw); } 7 => { let q = |x: f64, d: f64| (x * 10f64.powi(d as i32)).round() / 10f64.powi(d as i32); let d = 1.0 - (w.xmax - w.xmin).log10().floor(); self.setwin(c, q(w.xmin, d), q(w.xmax, d), q(w.ymin, d), q(w.ymax, d)); } 8 => { let (cx, cy) = (cx.round(), cy.round()); self.setwin(c, cx - 96.0, cx + 95.0, cy - h as f64 / 2.0, cy + h as f64 / 2.0 - 1.0); } 9 => if let Some(p) = self.prev { self.prev = Some(w); c.win = p; self.gm = Gm::None; }, _ => {} } }
            K::F(i) if self.gm == Gm::Sketch => return self.sketch(c, *i),
            K::F(i) if self.gm == Gm::Solve => return self.solve(c, *i),
            K::Trace => { let t = self.traceable(); if let Some(i) = t.first() { self.gm = Gm::None; let (a, b, s) = self.step(c, *i); let m = if matches!(self.plots[*i], Plot::Fun { .. }) && a < 0.0 { let n = ((-a) / s).round(); let x = a + n * s; if x.abs() < s / 2.0 { 0.0 } else { x } } else { a }; self.md = Md::Trace(*i, m.min(b)); } }
            K::Zoom => self.gm = if self.gm == Gm::Zoom { Gm::None } else { Gm::Zoom }, K::Sketch => self.gm = Gm::Sketch, K::GSolv => self.gm = Gm::Solve,
            K::GT if self.table => return Act::Push(Box::new(Table::new(c))),
            K::Ac => { self.md = Md::View; self.gm = Gm::None; }
            K::Exit => { if self.gm != Gm::None { self.gm = Gm::None } else if self.md != Md::View { self.md = Md::View } else { return Act::Pop } }
            K::Exe => { if let Md::Point(..) = self.md { return self.place(c, h); } if let Some(d) = &mut self.dyna { d.3 = !d.3; return Act::None; } return Act::Pop; }
            K::Tok(_) => {}
            K::Touch(x, y) => {
                self.drag = Some((*x, *y));
                match &mut self.md { Md::Point(a, b, ..) => { *a = *x; *b = *y; } Md::Trace(i, t) => { let i = *i; if matches!(self.plots[i], Plot::Fun { kind, .. } if !matches!(kind, FKind::R | FKind::Param | FKind::X)) { *t = nice(w.xmin + (w.xmax - w.xmin) * (*x as f64) / 191.0); } } _ => {} }
            }
            K::Drag(x, y) => { if let (Some((a, b)), Md::View | Md::Area(_)) = (self.drag, &self.md) { let (dx, dy) = ((a - x) as f64 * (w.xmax - w.xmin) / 191.0, (y - b) as f64 * (w.ymax - w.ymin) / (h - 1) as f64); c.win.xmin += dx; c.win.xmax += dx; c.win.ymin += dy; c.win.ymax += dy; self.drag = Some((*x, *y)); } else { return self.key(c, &K::Touch(*x, *y)); } }
            K::Left | K::Right | K::Up | K::Down => {
                let (dx, dy) = match k { K::Left => (-1, 0), K::Right => (1, 0), K::Up => (0, -1), _ => (0, 1) };
                if let (Some(d), true) = (&mut self.dyna, dx != 0) { let n = d.1.len() as i32; d.2 = (d.2 as i32 + dx).rem_euclid(n) as usize; d.3 = false; return Act::None; }
                match &mut self.md {
                    Md::Point(x, y, ..) => { *x = (*x + dx * 3).clamp(0, W - 1); *y = (*y + dy * 3).clamp(0, h - 1); }
                    Md::Result(v, i, _) if dx != 0 => *i = (*i as i32 + dx).rem_euclid(v.len() as i32) as usize,
                    Md::Trace(i, t) => { let (i, t) = (*i, *t); if dy != 0 { let tr = self.traceable(); let p = tr.iter().position(|x| *x == i).unwrap_or(0) as i32; let j = tr[(p + dy).rem_euclid(tr.len() as i32) as usize]; let same = std::mem::discriminant(&self.plots[i]) == std::mem::discriminant(&self.plots[j]); let (a, ..) = self.step(c, j); self.md = Md::Trace(j, if same { t } else { a }); } else { let (a, b, s) = self.step(c, i); let mut n = t + s * dx as f64; if n.abs() < s * 1e-6 { n = 0.0; } let n = nice(n); if matches!(self.plots[i], Plot::Fun { kind: FKind::Y, .. }) && (n < a || n > b) { c.win.xmin += s * dx as f64 * 20.0; c.win.xmax += s * dx as f64 * 20.0; self.md = Md::Trace(i, n); } else { self.md = Md::Trace(i, n.clamp(a, b)); } } }
                    _ => { if self.gm == Gm::Solve || fs > 1 && dy != 0 && matches!(self.md, Md::Result(..)) { self.sel = (self.sel as i32 + dy).rem_euclid(fs as i32) as usize; } else { let (sx, sy) = ((w.xmax - w.xmin) / 8.0 * dx as f64, (w.ymax - w.ymin) / 8.0 * -dy as f64); c.win.xmin = nice(w.xmin + sx); c.win.xmax = nice(w.xmax + sx); c.win.ymin = nice(w.ymin + sy); c.win.ymax = nice(w.ymax + sy); } }
                }
            }
            _ => return Act::Pass,
        }
        Act::None
    }
}

// ───────────── Tables ─────────────
/// Draws a grid; returns the number of visible rows.
pub fn grid(fb: &mut Fb, top: i32, cols: &[(String, i32)], n: usize, first: usize, cur: Option<(usize, usize)>, ac: u32, left: bool, cell: &mut dyn FnMut(usize, usize) -> String) -> usize {
    let rows = ((fb.h - top - 30) / 9) as usize;
    let mut x = 0;
    let tot: i32 = cols.iter().map(|c| c.1).sum();
    fb.fill(0, top, tot, 9, PALE);
    for (j, (h, w)) in cols.iter().enumerate() {
        fb.text(x + (w - width(h) * CW) / 2, top + 1, h, INK);
        for r in 0..rows { let i = first + r; if i >= n { break; } let y = top + 9 + r as i32 * 9; let t = cell(i, j); let on = cur == Some((i, j)); if on { fb.fill(x + 1, y, w - 1, 9, ac); } let c = if on { BG } else { INK }; if left && j == 0 { fb.text(x + 2, y + 1, &t, c); } else { fb.right(x + w - 1, y + 1, &t, c); } }
        fb.fill(x + w, top, 1, 9 + rows as i32 * 9, GREY);
        x += w;
    }
    fb.fill(0, top + 9, tot, 1, INK);
    rows
}
pub struct Table { xs: Vec<f64>, heads: Vec<String>, ys: Vec<Vec<f64>>, cur: (usize, usize), top: usize, en: Entry }
impl Table {
    pub fn new(c: &mut Ctx) -> Table {
        let (a, b, s) = c.table; let n = if s == 0.0 { 0.0 } else { ((b - a) / s + 1e-9).floor().clamp(0.0, 998.0) };
        let mut t = Table { xs: (0..=n as usize).map(|i| nice(a + s * i as f64)).collect(), heads: vec![], ys: vec![], cur: (0, 0), top: 0, en: Entry::default() };
        t.fill(c); t
    }
    fn fill(&mut self, c: &mut Ctx) {
        self.heads = vec!["X".into()]; self.ys.clear();
        for i in 0..20 { let f = c.funcs[i].clone(); if !f.on || f.a.is_empty() { continue; } let v = match f.kind { FKind::R => 27, FKind::Param => 19, FKind::X | FKind::XGt | FKind::XLt | FKind::XGe | FKind::XLe => 24, _ => 23 };
            for (k, row) in [&f.a, &f.b].iter().enumerate() { if k == 1 && f.kind != FKind::Param { continue; } let Ok(e) = parse(&row.src()) else { continue }; self.heads.push(format!("{}{}", if f.kind == FKind::Param { ["Xt", "Yt"][k] } else { &f.kind.label()[..1] }, i + 1)); self.ys.push(self.xs.iter().map(|x| c.with(v, *x, &e).unwrap_or(f64::NAN)).collect());
                if c.set.deriv && f.kind == FKind::Y { self.heads.push(format!("Y'{}", i + 1)); self.ys.push(self.xs.iter().map(|x| sp::derivative(&mut |t| c.with(23, t, &e), *x).unwrap_or(f64::NAN)).collect()); } } }
    }
}
impl Screen for Table {
    fn soft(&self, _c: &Ctx) -> Vec<String> { st(&["FORM", "DEL", "ADD", "G-CON", "G-PLT", "→LIST"]) }
    fn insert(&mut self, _c: &mut Ctx, s: &str) -> bool { self.cur.1 == 0 && self.en.insert(s) }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) {
        let j0 = self.cur.1.saturating_sub(3);
        let cols: Vec<(String, i32)> = self.heads.iter().skip(j0).take(4).map(|h| (h.clone(), 47)).collect();
        if self.cur.0 < self.top { self.top = self.cur.0; }
        let rows = ((fb.h - 30) / 9) as usize; if self.cur.0 >= self.top + rows { self.top = self.cur.0 + 1 - rows; }
        let set = c.set.clone();
        let get = |i: usize, j: usize| if j == 0 { self.xs[i] } else { self.ys[j - 1][i] };
        grid(fb, 0, &cols, self.xs.len(), self.top, Some((self.cur.0, self.cur.1 - j0)), accent(c), false, &mut |i, j| { let v = get(i, j + j0); if v.is_nan() { "ERROR".into() } else { short(v, &set, 7) } });
        if let Some(&x) = self.xs.get(self.cur.0) { let v = if self.cur.1 == 0 { x } else { self.ys[self.cur.1 - 1][self.cur.0] }; fb.right(W - 2, fb.h - 19, &format::num(v, &c.set), INK); }
        self.en.draw(fb, fb.h - 19, b);
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        if let Some(r) = self.en.key(c, k) { return match r { Ok(z) => { if let Some(x) = self.xs.get_mut(self.cur.0) { *x = z.re; } self.fill(c); self.cur.0 = (self.cur.0 + 1).min(self.xs.len().saturating_sub(1)); Act::None } Err(Err::Break) => Act::None, Err(e) => Act::Fail(e) }; }
        let n = self.xs.len();
        match k {
            K::Up => self.cur.0 = self.cur.0.saturating_sub(1), K::Down => self.cur.0 = (self.cur.0 + 1).min(n.saturating_sub(1)), K::Left => self.cur.1 = self.cur.1.saturating_sub(1), K::Right => self.cur.1 = (self.cur.1 + 1).min(self.heads.len() - 1),
            K::F(0) | K::Exit => return Act::Pop, K::F(1) => { if n > 1 { self.xs.remove(self.cur.0); self.cur.0 = self.cur.0.min(n - 2); self.fill(c); } } K::F(2) => { let x = self.xs[self.cur.0]; self.xs.insert(self.cur.0 + 1, x + c.table.2); self.fill(c); }
            K::F(i @ (3 | 4)) => { let p: Vec<Plot> = self.ys.iter().enumerate().map(|(j, y)| Plot::Pts { p: self.xs.iter().copied().zip(y.iter().copied()).filter(|q| q.1.is_finite()).collect(), mark: 2, line: *i == 3, col: PENS[j % 6] }).collect(); return Act::Push(Box::new(View::new(p))); }
            K::F(5) => { for (j, col) in std::iter::once(&self.xs).chain(&self.ys).enumerate() { if j < 26 { c.lists[j] = col.iter().map(|x| r(*x)).collect(); } } return Act::Msg("Copied to List 1…".into()); }
            K::Touch(x, y) => { let i = self.top + ((y - 9).max(0) / 9) as usize; if i < n { self.cur = (i, (self.cur.1.saturating_sub(3) + (x / 47) as usize).min(self.heads.len() - 1)); } }
            _ => return Act::Pass,
        }
        Act::None
    }
}

// ───────────── Expression lists ─────────────
#[derive(Clone, Copy, PartialEq)]
pub enum Mode { Graph, Table, Dyna, D3, Rec, Ode, NumSolve }
pub struct Exprs { m: Mode, cur: usize, top: usize, ed: Option<Edit>, typ: bool }
impl Exprs {
    pub fn new(m: Mode) -> Exprs { Exprs { m, cur: 0, top: 0, ed: None, typ: false } }
    fn rows(&self, c: &Ctx) -> Vec<(usize, usize, String)> { match self.m { Mode::Graph | Mode::Table | Mode::Dyna => c.funcs.iter().enumerate().flat_map(|(i, f)| { let l = f.kind.label(); if f.kind == FKind::Param { vec![(i, 0, format!("Xt{}=", i + 1)), (i, 1, format!("Yt{}=", i + 1))] } else { vec![(i, 0, format!("{}{}{}", &l[..1], i + 1, &l[1..]))] } }).collect(), Mode::D3 => (0..6).map(|i| (i, 0, format!("Z{}=", i + 1))).collect(), Mode::Rec => { let s = ["ₙ=", "ₙ₊₁=", "ₙ₊₂="][c.rec_kind as usize]; (0..3).map(|i| (i, 0, format!("{}{}", ["a", "b", "c"][i], s))).collect() } Mode::Ode => vec![(0, 0, "y'=".into())], Mode::NumSolve => vec![(0, 0, "Eq:".into())] } }
    fn slot<'a>(&self, c: &'a mut Ctx, i: usize, k: usize) -> &'a mut Row { match self.m { Mode::Graph | Mode::Table | Mode::Dyna => if k == 0 { &mut c.funcs[i].a } else { &mut c.funcs[i].b }, Mode::D3 => &mut c.graph3[i].a, Mode::Rec => &mut c.rec[i], Mode::Ode => &mut c.ode, Mode::NumSolve => &mut c.solver_eq } }
    fn on(&self, c: &Ctx, i: usize) -> bool { match self.m { Mode::Graph | Mode::Table | Mode::Dyna => c.funcs[i].on && !c.funcs[i].a.is_empty(), Mode::D3 => c.graph3[i].on && !c.graph3[i].a.is_empty(), Mode::Rec => !c.rec[i].is_empty(), _ => false } }
    fn title(&self) -> &'static str { match self.m { Mode::Graph => "Graph Func", Mode::Table => "Table Func", Mode::Dyna => "Dynamic Func", Mode::D3 => "3D Graph Func", Mode::Rec => "Recursion", Mode::Ode => "Differential Equation", Mode::NumSolve => "Solver" } }
    fn commit(&mut self, c: &mut Ctx) -> Res<()> { if let Some(e) = &self.ed { let s = e.row.src(); if !s.is_empty() { let t = s.replace(['='], "-"); parse(if self.m == Mode::NumSolve { &t } else { &s })?; } let (i, k, _) = self.rows(c)[self.cur]; *self.slot(c, i, k) = e.row.clone(); self.ed = None; } Ok(()) }
    fn run(&mut self, c: &mut Ctx) -> Act {
        match self.m {
            Mode::Graph => fail(View::graph(c), |v| Act::Push(Box::new(v))),
            Mode::Table => Act::Push(Box::new(Table::new(c))),
            Mode::Dyna => { let (v, a, b, s) = c.dyn_var; if s == 0.0 || (b - a) / s < 0.0 { return Act::Fail(Err::Range); } let l: Vec<f64> = (0..=((b - a) / s + 1e-9).min(60.0) as usize).map(|i| nice(a + s * i as f64)).collect(); fail(View::graph(c), |mut w| { w.dyna = Some((v, l, 0, true, 0)); Act::Push(Box::new(w)) }) }
            Mode::D3 => { let v: Res<Vec<Ex>> = c.graph3.iter().filter(|f| f.on && !f.a.is_empty()).map(|f| parse(&f.a.src())).collect(); fail(v, |v| if v.is_empty() { Act::Fail(Err::Undefined) } else { Act::Push(Box::new(View3::new(c, v))) }) }
            Mode::Rec => Act::Push(Box::new(RecTable::new(c))),
            Mode::Ode => { let e = parse(&c.ode.src().replace('y', "Y").replace('x', "X")); fail(e, |e| { let w = c.win; let mut f = |x: f64, y: f64| { c.vars[24] = r(y); c.with(23, x, &e).ok().filter(|v| v.is_finite()) }; let mut p = vec![]; let (nx, ny) = (22, 15); let asp = (w.ymax - w.ymin) / (w.xmax - w.xmin) * 1.5; for i in 0..nx { for j in 0..ny { let (x, y) = (w.xmin + (w.xmax - w.xmin) * (i as f64 + 0.5) / nx as f64, w.ymin + (w.ymax - w.ymin) * (j as f64 + 0.5) / ny as f64); if let Some(m) = f(x, y) { let l = (w.xmax - w.xmin) / nx as f64 * 0.38; let d = l / (1.0 + (m / asp).powi(2)).sqrt(); p.push(Plot::Seg(x - d, y - m * d, x + d, y + m * d, GREY)); } } }
                    let ics = c.ode_ic.clone(); let mut f = |x: f64, y: f64| { c.vars[24] = r(y); c.with(23, x, &e).ok().filter(|v| v.is_finite()) };
                    for (k, (x0, y0)) in ics.iter().enumerate() { for dir in [1.0, -1.0] { let h = dir * (w.xmax - w.xmin) / 800.0; let (mut x, mut y) = (*x0, *y0); let mut q = vec![(x, y)]; while x >= w.xmin && x <= w.xmax && y.abs() < 1e6 { let Some(k1) = f(x, y) else { break }; let (Some(k2), Some(k3)) = (f(x + h / 2.0, y + h / 2.0 * k1), f(x + h / 2.0, y + h / 2.0 * k1)) else { break }; let k3 = f(x + h / 2.0, y + h / 2.0 * k2).unwrap_or(k3); let Some(k4) = f(x + h, y + h * k3) else { break }; y += h / 6.0 * (k1 + 2.0 * k2 + 2.0 * k3 + k4); x += h; q.push((x, y)); } p.push(Plot::Pts { p: q, mark: 9, line: true, col: PENS[k % 6] }); } p.push(Plot::Pts { p: vec![(*x0, *y0)], mark: 0, line: false, col: PENS[k % 6] }); }
                    Act::Push(Box::new(View::new(p))) }) }
            Mode::NumSolve => solver(c),
        }
    }
    fn settings(&self, c: &Ctx) -> Act {
        match self.m {
            Mode::Table => { let t = c.table; Act::Push(Box::new(Form::new("Table Setting", vec![nm("Start", t.0), nm("End", t.1), nm("Step", t.2)], &["OK"], |c, v, _| { if v[2] == 0.0 { return Act::Fail(Err::Range); } c.table = (v[0], v[1], v[2]); Act::Pop }))) }
            Mode::Dyna => { let d = c.dyn_var; let l: Vec<String> = (0..26).filter(|i| *i != 23).map(|i| crate::parser::var_name(i).to_string()).collect(); let o: Vec<&str> = l.iter().map(|s| s.as_str()).collect(); Act::Push(Box::new(Form::new("Dynamic Var", vec![ch("Variable", &o, if d.0 > 23 { d.0 - 1 } else { d.0 } as usize), nm("Start", d.1), nm("End", d.2), nm("Step", d.3)], &["OK"], |c, v, _| { let i = v[0] as u8; c.dyn_var = (if i >= 23 { i + 1 } else { i }, v[1], v[2], v[3]); Act::Pop }))) }
            Mode::Rec => { let (r0, q) = (c.rec_range, c.rec_init); Act::Push(Box::new(Form::new("Table Setting", vec![nm("Start", r0.0), nm("End", r0.1), nm("a first", q[0]), nm("a second", q[1]), nm("b first", q[2]), nm("b second", q[3]), nm("c first", q[4]), nm("c second", q[5])], &["OK"], |c, v, _| { c.rec_range = (v[0].floor(), v[1].floor()); c.rec_init.copy_from_slice(&v[2..8]); Act::Pop }))) }
            Mode::Ode => { let q = c.ode_ic.clone(); let g = |i: usize| q.get(i).copied().unwrap_or((f64::NAN, f64::NAN)); let _ = g; let mut f = vec![nm("Curves (1-4)", q.len() as f64)]; for i in 0..4 { let (x, y) = q.get(i).copied().unwrap_or((0.0, i as f64)); f.push(nm(&format!("x{}", i + 1), x)); f.push(nm(&format!("y{}", i + 1), y)); } Act::Push(Box::new(Form::new("Initial Conditions", f, &["OK"], |c, v, _| { c.ode_ic = (0..v[0].clamp(0.0, 4.0) as usize).map(|i| (v[1 + 2 * i], v[2 + 2 * i])).collect(); Act::Pop }))) }
            Mode::D3 => { let q = c.win3; Act::Push(Box::new(Form::new("3D View Window", vec![nm("Xmin", q[0]), nm("Xmax", q[1]), nm("Ymin", q[2]), nm("Ymax", q[3]), nm("Zmin", q[4]), nm("Zmax", q[5])], &["OK"], |c, v, _| { if v[0] >= v[1] || v[2] >= v[3] || v[4] >= v[5] { return Act::Fail(Err::Range); } c.win3.copy_from_slice(&v[..6]); Act::Pop }))) }
            _ => vwindow(c),
        }
    }
}
impl Screen for Exprs {
    fn edit(&mut self) -> Option<&mut Edit> { self.ed.as_mut() }
    fn soft(&self, _c: &Ctx) -> Vec<String> {
        if self.typ { return if self.m == Mode::Rec { st(&["aₙ", "aₙ₊₁", "aₙ₊₂"]) } else { FKind::ALL.iter().map(|k| k.label().to_string()).collect() }; }
        if self.ed.is_some() { return if self.m == Mode::Rec { st(&["𝑛", "aₙ", "bₙ", "cₙ", "aₙ₊₁", "bₙ₊₁"]) } else if self.m == Mode::D3 || self.m == Mode::Ode { st(&["X", "Y"]) } else if self.m == Mode::NumSolve { st(&["="]) } else { st(&["𝐘", "𝐫", "𝐗t", "𝐘t"]) }; }
        match self.m { Mode::Graph => st(&["SEL", "DEL", "TYPE", "STYL", "V-WIN", "DRAW"]), Mode::Table => st(&["SEL", "DEL", "TYPE", "STYL", "SET", "TABL"]), Mode::Dyna => st(&["SEL", "DEL", "TYPE", "VAR", "V-WIN", "DYNA"]), Mode::D3 => st(&["SEL", "DEL", "TMPL", "", "V-WIN", "DRAW"]), Mode::Rec => st(&["", "DEL", "TYPE", "", "SET", "TABL"]), Mode::Ode => st(&["V-WIN", "DEL", "", "", "IC", "DRAW"]), Mode::NumSolve => st(&["", "DEL", "", "", "", "SOLV"]) }
    }
    fn insert(&mut self, c: &mut Ctx, s: &str) -> bool { let m = c.set.math_io; let s = match (self.m, s) { (Mode::Rec, "X") => "𝑛", (Mode::Graph | Mode::Table | Mode::Dyna, "X") => match c.funcs[self.rows(c)[self.cur].0].kind { FKind::R => "θ", FKind::Param => "T", FKind::X | FKind::XGt | FKind::XLt | FKind::XGe | FKind::XLe => "Y", _ => "X" }, (_, s) => s }; self.ed.get_or_insert_with(|| Edit::new(Row::default(), m)).insert(s); true }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, b: bool) {
        head(c, fb, self.title());
        let rows = self.rows(c); let lim = fb.h - 11;
        if self.cur < self.top { self.top = self.cur; }
        // Scroll until the current row fits.
        loop { let mut y = 11; let mut ok = false; for (n, (i, k, _)) in rows.iter().enumerate().skip(self.top) { let h = if n == self.cur && self.ed.is_some() { crate::cell::height(&self.ed.as_ref().unwrap().row) } else { crate::cell::height(self.slot(c, *i, *k)) }.max(8) + 2; y += h; if n == self.cur { ok = y <= lim; break; } } if ok || self.top >= self.cur { break; } self.top += 1; }
        let mut y = 12;
        for (n, (i, k, l)) in rows.iter().enumerate().skip(self.top) {
            let on = self.on(c, *i); let lw = width(l) * CW; let col = if fb.s > 1 { PENS[i % 6] } else { INK };
            let row = self.slot(c, *i, *k).clone();
            let r = if n == self.cur && self.ed.is_some() { self.ed.as_ref().unwrap().row.clone() } else { row };
            let h = crate::cell::height(&r).max(8); if y + h > lim { break; }
            let ax = y + if r.is_empty() { 4 } else { crate::cell::above(&r) } - 4;
            if on && *k == 0 && self.m != Mode::Rec { fb.fill(0, ax - 1, lw + 1, 9, if fb.s > 1 { col } else { INK }); fb.text(1, ax, l, BG); } else { fb.text(1, ax, l, INK); }
            if n == self.cur && self.ed.is_some() { let e = self.ed.as_mut().unwrap(); e.draw(fb, lw + 4, y, W - lw - 8, b); } else if !r.is_empty() { if n == self.cur { fb.frame(lw + 2, y - 1, (crate::cell::row_width(&r) + 4).min(W - lw - 4), h + 1, GREY); } crate::cell::draw(fb, &r, lw + 4, y, INK); } else if n == self.cur { fb.fill(lw + 4, y, 5, 7, if b { INK } else { PALE }); }
            y += h + 2;
        }
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        let rows = self.rows(c); let (i, sub, _) = rows[self.cur.min(rows.len() - 1)].clone();
        if self.typ { if let K::F(j) = k { self.typ = false; if self.m == Mode::Rec { if *j < 3 { c.rec_kind = *j as u8; } } else if *j < 12 { c.funcs[i].kind = FKind::ALL[*j]; } return Act::None; } self.typ = false; return Act::None; }
        if let Some(e) = &mut self.ed {
            match k {
                K::Left => { e.left(); } K::Right => { e.right(); } K::Up => { if !e.vert(true) { return fail(self.commit(c), |_| Act::None); } } K::Down => { if !e.vert(false) { return fail(self.commit(c), |_| Act::None); } } K::Del => e.del(), K::Undo => e.undo(), K::Ac => { if e.is_empty() { self.ed = None } else { e.clear() } } K::Exit => self.ed = None,
                K::Exe => { let r = self.commit(c); if r.is_ok() { let m = self.m; if m == Mode::NumSolve { return self.run(c); } self.cur = (self.cur + 1).min(self.rows(c).len() - 1); } return fail(r, |_| Act::None); }
                K::F(j) => { let s = self.soft(c); if let Some(t) = s.get(*j) { let t = t.clone(); self.ed.as_mut().unwrap().insert(&t); } }
                K::Optn | K::Vars | K::Catalog | K::Setup | K::Paste | K::Prgm => return Act::Pass,
                _ => {}
            }
            return Act::None;
        }
        match k {
            K::Up => self.cur = self.cur.saturating_sub(1), K::Down => self.cur = (self.cur + 1).min(rows.len() - 1),
            K::Right | K::Left => { let m = c.set.math_io; let r = self.slot(c, i, sub).clone(); let mut e = Edit::new(r, m); if *k == K::Right { e.home(); } self.ed = Some(e); }
            K::Exe => return self.run(c),
            K::Touch(_, y) => { let n = (self.top + ((y - 11).max(0) / 10) as usize).min(rows.len() - 1); if n == self.cur { return self.key(c, &K::Left); } self.cur = n; }
            K::F(1) => { *self.slot(c, i, sub) = Row::default(); if self.m == Mode::Graph { c.funcs[i].b = Row::default(); } }
            K::F(5) => return self.run(c),
            K::F(0) => match self.m { Mode::Graph | Mode::Table | Mode::Dyna => c.funcs[i].on = !c.funcs[i].on, Mode::D3 => c.graph3[i].on = !c.graph3[i].on, Mode::Ode => return vwindow(c), _ => {} },
            K::F(2) => match self.m { Mode::D3 => { let t = [("Paraboloid", "X²÷2-Y²÷2"), ("Sphere cap", "√(9-X²-Y²)"), ("Ripple", "sin (X²+Y²)"), ("Plane", "X+Y÷2-1"), ("Cone", "√(X²+Y²)-2"), ("Saddle wave", "sin X×cos Y")]; return Act::Push(Box::new(Pick::new("Templates", t.iter().map(|x| format!("{}  Z={}", x.0, x.1)).collect(), &["SEL"], move |c, j, _| { c.graph3[i].a = Row::from_src(t[j].1); c.graph3[i].on = true; Act::Pop }))); } Mode::Ode | Mode::NumSolve => {} _ => self.typ = true },
            K::F(3) => match self.m { Mode::Dyna => return self.settings(c), Mode::Graph | Mode::Table => { let f = &mut c.funcs[i]; f.style = (f.style + 1) % 4; return Act::Msg(["Line: Normal", "Line: Thick", "Line: Broken", "Line: Dot"][f.style as usize].into()); } _ => {} },
            K::F(4) => return match self.m { Mode::Graph | Mode::Dyna => vwindow(c), Mode::NumSolve => Act::None, _ => self.settings(c) },
            K::GT if self.m == Mode::Graph => return Act::Push(Box::new(Table::new(c))),
            K::Exit => return Act::Pop, _ => return Act::Pass,
        }
        Act::None
    }
}
fn solver(c: &mut Ctx) -> Act {
    let src = c.solver_eq.src();
    let mut it = src.split('=');
    let (l, q) = (it.next().unwrap_or("").to_string(), it.next().unwrap_or("0").to_string());
    if it.next().is_some() || l.is_empty() { return Act::Fail(Err::Syntax); }
    let (el, er) = match (parse(&l), parse(&q)) { (Ok(a), Ok(b)) => (a, b), _ => return Act::Fail(Err::Syntax) };
    let mut vs: Vec<u8> = vec![];
    for t in crate::parser::lex(&format!("({l})({q})")).unwrap_or_default() { if let crate::parser::T::V(v) = t { if !vs.contains(&v) { vs.push(v); } } }
    if vs.is_empty() { return Act::Fail(Err::NoVar); }
    let mut f: Vec<Fd> = vs.iter().map(|v| nm(&crate::parser::var_name(*v as usize).to_string(), c.vars[*v as usize].re)).collect();
    f.push(nm("Lower", -9e99)); f.push(nm("Upper", 9e99));
    let names: Vec<String> = vs.iter().map(|v| format!("▸{}", crate::parser::var_name(*v as usize))).collect(); let sk: Vec<&str> = names.iter().map(|s| s.as_str()).collect();
    let mut fm = Form::new(&format!("Eq:{}", clip(&src, 28)), f, &sk, move |c, v, i| {
        for (j, k) in vs.iter().enumerate() { c.vars[*k as usize] = r(v[j]); }
        if i >= vs.len() { return Act::None; }
        let k = vs[i]; let (lo, hi) = (v[vs.len()], v[vs.len() + 1]);
        let x = sp::solve(&mut |x| Ok(c.with(k, x, &el)? - c.with(k, x, &er)?), v[i], lo, hi);
        fail(x, |x| { c.vars[k as usize] = r(x); let (a, b) = (c.real(&el).unwrap_or(f64::NAN), c.real(&er).unwrap_or(f64::NAN)); Act::Push(Box::new(Lines::out("Solution", &[(["A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z", "r", "θ"][k as usize], x), ("Lft", a), ("Rgt", b)], c))) })
    });
    fm.cur = 0;
    Act::Push(Box::new(fm))
}

// ───────────── Recursion ─────────────
struct RecTable { n: Vec<f64>, v: Vec<Vec<f64>>, heads: Vec<String>, cur: (usize, usize), top: usize, ask: bool }
impl RecTable {
    fn new(c: &mut Ctx) -> RecTable {
        let (a, b) = c.rec_range; let cnt = (b - a).clamp(0.0, 998.0) as usize + 1; let kd = c.rec_kind;
        let ex: Vec<Option<Ex>> = (0..3).map(|i| parse(&c.rec[i].src()).ok()).collect();
        let mut s: Vec<Vec<f64>> = vec![vec![]; 3];
        const N: [[&str; 2]; 3] = [["aₙ", "aₙ₊₁"], ["bₙ", "bₙ₊₁"], ["cₙ", "cₙ₊₁"]];
        for i in 0..3 { if kd > 0 && ex[i].is_some() { s[i].push(c.rec_init[2 * i]); if kd > 1 { s[i].push(c.rec_init[2 * i + 1]); } } }
        for k in 0..cnt {
            c.tmp.insert("𝑛", a + k as f64);
            if kd > 0 { for i in 0..3 { if let Some(x) = s[i].get(k) { c.tmp.insert(N[i][0], *x); } if let Some(x) = s[i].get(k + 1) { c.tmp.insert(N[i][1], *x); } } }
            let nx: Vec<Option<f64>> = (0..3).map(|i| ex[i].as_ref().map(|e| c.real(e).unwrap_or(f64::NAN))).collect();
            for i in 0..3 { if let Some(x) = nx[i] { if s[i].len() < cnt { s[i].push(x); } } }
        }
        c.tmp.clear();
        let mut t = RecTable { n: (0..cnt).map(|i| a + i as f64).collect(), v: vec![], heads: vec!["n".into()], cur: (0, 0), top: 0, ask: false };
        for i in 0..3 { if ex[i].is_some() { t.heads.push(["aₙ", "bₙ", "cₙ"][i].into()); s[i].resize(cnt, f64::NAN); t.v.push(s[i].clone()); let mut z = 0.0; t.heads.push(["Σaₙ", "Σbₙ", "Σcₙ"][i].into()); t.v.push(s[i].iter().map(|x| { z += x; z }).collect()); } }
        t
    }
}
impl Screen for RecTable {
    fn soft(&self, _c: &Ctx) -> Vec<String> { if self.ask { st(&["aₙ", "Σaₙ"]) } else { st(&["FORM", "", "PHAS", "WEB", "G-CON", "G-PLT"]) } }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, _b: bool) {
        let j0 = self.cur.1.saturating_sub(3); let cols: Vec<(String, i32)> = self.heads.iter().skip(j0).take(4).map(|h| (h.clone(), 47)).collect();
        if self.cur.0 < self.top { self.top = self.cur.0; } let rows = ((fb.h - 30) / 9) as usize; if self.cur.0 >= self.top + rows { self.top = self.cur.0 + 1 - rows; }
        let set = c.set.clone(); let get = |i: usize, j: usize| if j == 0 { self.n[i] } else { self.v[j - 1][i] };
        grid(fb, 0, &cols, self.n.len(), self.top, Some((self.cur.0, self.cur.1 - j0)), accent(c), false, &mut |i, j| { let v = get(i, j + j0); if v.is_nan() { "ERROR".into() } else { short(v, &set, 7) } });
        fb.right(W - 2, fb.h - 19, &format::num(get(self.cur.0, self.cur.1), &c.set), INK);
    }
    fn key(&mut self, c: &mut Ctx, k: &K) -> Act {
        let pts = |v: &Vec<f64>| -> Vec<(f64, f64)> { self.n.iter().copied().zip(v.iter().copied()).filter(|p| p.1.is_finite()).collect() };
        match k {
            K::Up => self.cur.0 = self.cur.0.saturating_sub(1), K::Down => self.cur.0 = (self.cur.0 + 1).min(self.n.len() - 1), K::Left => self.cur.1 = self.cur.1.saturating_sub(1), K::Right => self.cur.1 = (self.cur.1 + 1).min(self.heads.len() - 1),
            K::F(i @ (4 | 5)) => { let sum = self.cur.1 > 0 && self.cur.1 % 2 == 0; let p: Vec<Plot> = self.v.iter().enumerate().filter(|(j, _)| (j % 2 == 1) == sum).map(|(j, v)| Plot::Pts { p: pts(v), mark: 2, line: *i == 4, col: PENS[j / 2] }).collect(); if p.is_empty() { return Act::Fail(Err::Undefined); } return Act::Push(Box::new(View::new(p))); }
            K::F(2) => { if self.v.len() < 4 { return Act::Msg("Needs two sequences".into()); } let p = self.v[0].iter().copied().zip(self.v[2].iter().copied()).filter(|p| p.0.is_finite() && p.1.is_finite()).collect(); return Act::Push(Box::new(View::new(vec![Plot::Pts { p, mark: 2, line: true, col: BLUE }]))); }
            K::F(3) => { if c.rec_kind != 1 || self.v.is_empty() { return Act::Msg("Needs aₙ₊₁ type".into()); } let src = c.rec[0].src().replace("aₙ", "X"); let mut p = vec![Plot::Seg(-1e3, -1e3, 1e3, 1e3, GREY)]; match fun(c, &src, FKind::Y, BLUE) { Ok(f) => p.push(f), Err(e) => return Act::Fail(e) } let v = &self.v[0]; let mut q = vec![(v[0], 0.0)]; for w in v.windows(2) { if w[1].is_finite() { q.push((w[0], w[1])); q.push((w[1], w[1])); } } p.push(Plot::Pts { p: q, mark: 9, line: true, col: RED }); return Act::Push(Box::new(View::new(p))); }
            K::F(0) | K::Exit | K::Exe => return Act::Pop, _ => return Act::Pass,
        }
        Act::None
    }
}

// ───────────── Conics ─────────────
pub fn conics(_c: &mut Ctx) -> Box<dyn Screen> {
    let l = ["X=A(Y-K)²+H", "X=AY²+BY+C", "Y=A(X-H)²+K", "Y=AX²+BX+C", "(X-H)²+(Y-K)²=R²", "AX²+AY²+BX+CY+D=0", "(X-H)²/A²+(Y-K)²/B²=1", "(X-H)²/A²-(Y-K)²/B²=1", "(Y-K)²/A²-(X-H)²/B²=1", "R=2Acosθ", "R=2Asinθ", "R=E·H÷(1+Ecosθ)", "AX²+BXY+CY²+DX+EY+F=0"];
    Box::new(Pick::new("Conics", l.iter().map(|s| s.to_string()).collect(), &["SEL"], move |c, i, _| {
        let vs: &[&str] = [&["A", "K", "H"][..], &["A", "B", "C"], &["A", "H", "K"], &["A", "B", "C"], &["H", "K", "R"], &["A", "B", "C", "D"], &["A", "B", "H", "K"], &["A", "B", "H", "K"], &["A", "B", "H", "K"], &["A"], &["A"], &["E", "H"], &["A", "B", "C", "D", "E", "F"]][i];
        let f = Form::new(l[i], vs.iter().map(|v| nm(v, 1.0)).collect(), &["DRAW", "V-WIN"], move |c, v, k| { if k == 1 { return vwindow(c); } if k > 5 { return Act::None; } conic(c, i, v) }).keep(c, &format!("conic{i}"));
        Act::Push(Box::new(f))
    }))
}
fn conic(c: &Ctx, i: usize, v: &[f64]) -> Act {
    let n = |k: usize| format!("({})", format::plain(v[k]));
    if v[0] == 0.0 && i != 4 && i != 12 { return Act::Fail(Err::Math); }
    let mut info: Vec<(String, Vec<(f64, f64)>)> = vec![]; let mut deco = vec![];
    let mut para = |a: f64, h: f64, k: f64, hor: bool| { let p = 1.0 / (4.0 * a); let s = |x: f64, y: f64| if hor { (k + y, h + x) } else { (h + x, k + y) }; info.push(("FOCS".into(), vec![s(0.0, p)])); info.push(("VTX".into(), vec![s(0.0, 0.0)])); info.push(("LEN".into(), vec![s(-2.0 * p, p), s(2.0 * p, p)])); deco.push(if hor { Plot::Seg(k - p, -1e4, k - p, 1e4, GREY) } else { Plot::Seg(-1e4, k - p, 1e4, k - p, GREY) }); };
    let src = match i {
        0 => { para(v[0], v[1], v[2], true); format!("{}(Y-{})²+{}-X", n(0), n(1), n(2)) } 1 => { let h = -v[1] / (2.0 * v[0]); para(v[0], h, v[2] - v[0] * h * h, true); format!("{}Y²+{}Y+{}-X", n(0), n(1), n(2)) }
        2 => { para(v[0], v[1], v[2], false); format!("{}(X-{})²+{}-Y", n(0), n(1), n(2)) } 3 => { let h = -v[1] / (2.0 * v[0]); para(v[0], h, v[2] - v[0] * h * h, false); format!("{}X²+{}X+{}-Y", n(0), n(1), n(2)) }
        4 => { info.push(("CNTR".into(), vec![(v[0], v[1])])); info.push(("RADS".into(), vec![(v[0] + v[2], v[1])])); format!("(X-{})²+(Y-{})²-{}²", n(0), n(1), n(2)) }
        5 => { let (h, k) = (-v[1] / (2.0 * v[0]), -v[2] / (2.0 * v[0])); let q = h * h + k * k - v[3] / v[0]; if q < 0.0 { return Act::Fail(Err::Math); } info.push(("CNTR".into(), vec![(h, k)])); info.push(("RADS".into(), vec![(h + q.sqrt(), k)])); format!("{}X²+{}Y²+{}X+{}Y+{}", n(0), n(0), n(1), n(2), n(3)) }
        6 => { let (a, b, h, k) = (v[0].abs(), v[1].abs(), v[2], v[3]); let e = (a * a - b * b).abs().sqrt(); info.push(("FOCS".into(), if a >= b { vec![(h - e, k), (h + e, k)] } else { vec![(h, k - e), (h, k + e)] })); info.push(("VTX".into(), vec![(h - a, k), (h, k + b), (h + a, k), (h, k - b)])); info.push(("CNTR".into(), vec![(h, k)])); format!("(X-{})²÷{}²+(Y-{})²÷{}²-1", n(2), n(0), n(3), n(1)) }
        7 | 8 => { let (a, b, h, k) = (v[0].abs(), v[1].abs(), v[2], v[3]); let e = a.hypot(b); let q = |d: f64| if i == 7 { (h + d, k) } else { (h, k + d) }; info.push(("FOCS".into(), vec![q(-e), q(e)])); info.push(("VTX".into(), vec![q(-a), q(a)])); info.push(("CNTR".into(), vec![(h, k)])); let m = if i == 7 { b / a } else { a / b }; for s in [m, -m] { deco.push(Plot::Seg(h - 1e3, k - 1e3 * s, h + 1e3, k + 1e3 * s, GREY)); } if i == 7 { format!("(X-{})²÷{}²-(Y-{})²÷{}²-1", n(2), n(0), n(3), n(1)) } else { format!("(Y-{})²÷{}²-(X-{})²÷{}²-1", n(3), n(0), n(2), n(1)) } }
        9 => { info.push(("CNTR".into(), vec![(v[0], 0.0)])); format!("X²+Y²-2{}X", n(0)) } 10 => { info.push(("CNTR".into(), vec![(0.0, v[0])])); format!("X²+Y²-2{}Y", n(0)) }
        11 => { info.push(("FOCS".into(), vec![(0.0, 0.0)])); format!("√(X²+Y²)+{}X-{}×{}", n(0), n(0), n(1)) }
        _ => { info.push(("CNTR".into(), { let d = 4.0 * v[0] * v[2] - v[1] * v[1]; if d == 0.0 { vec![] } else { vec![((v[1] * v[4] - 2.0 * v[2] * v[3]) / d, (v[1] * v[3] - 2.0 * v[0] * v[4]) / d)] } })); format!("{}X²+{}XY+{}Y²+{}X+{}Y+{}", n(0), n(1), n(2), n(3), n(4), n(5)) }
    };
    fail(parse(&src), |ex| { let mut c2 = c.clone(); let mut hits = |axis: bool| { let w = c.win; let (a, b) = if axis { (w.xmin, w.xmax) } else { (w.ymin, w.ymax) }; sp::roots(&mut |t| { c2.vars[24] = r(if axis { 0.0 } else { t }); c2.with(23, if axis { t } else { 0.0 }, &ex) }, a, b, 800).into_iter().map(|t| if axis { (t, 0.0) } else { (0.0, t) }).collect::<Vec<_>>() }; info.push(("X-IN".into(), hits(true))); info.push(("Y-IN".into(), hits(false))); info.retain(|x| !x.1.is_empty()); let mut p = deco; p.push(Plot::Imp { ex, col: BLUE }); let mut v = View::new(p); v.extra = info; Act::Push(Box::new(v)) })
}

// ───────────── 3-D surfaces ─────────────
struct View3 { z: Vec<Vec<f64>>, a: f64, b: f64, zoom: f64, spin: bool, w: [f64; 6], drag: Option<(i32, i32)> }
const N3: usize = 26;
impl View3 {
    fn new(c: &mut Ctx, v: Vec<Ex>) -> View3 { let w = c.win3; let z = v.iter().map(|e| (0..=N3).flat_map(|j| (0..=N3).map(move |i| (i, j))).map(|(i, j)| { c.vars[24] = r(w[2] + (w[3] - w[2]) * j as f64 / N3 as f64); c.with(23, w[0] + (w[1] - w[0]) * i as f64 / N3 as f64, e).unwrap_or(f64::NAN) }).collect()).collect(); View3 { z, a: 0.6, b: 0.5, zoom: 1.0, spin: false, w, drag: None } }
}
fn quad(fb: &mut Fb, p: &[(f64, f64); 4], c: u32) {
    let (lo, hi) = p.iter().fold((f64::MAX, f64::MIN), |a, q| (a.0.min(q.1), a.1.max(q.1)));
    for y in lo.ceil().max(0.0) as i32..=hi.floor().min((fb.h * fb.s) as f64) as i32 { let yy = y as f64; let mut xs: Vec<f64> = vec![]; for i in 0..4 { let (a, b) = (p[i], p[(i + 1) % 4]); if (a.1 <= yy) != (b.1 <= yy) { xs.push(a.0 + (yy - a.1) / (b.1 - a.1) * (b.0 - a.0)); } } xs.sort_by(f64::total_cmp); for k in xs.chunks(2) { if k.len() == 2 { for x in k[0].round() as i32..=k[1].round() as i32 { fb.dot(x, y, c); } } } }
}
impl Screen for View3 {
    fn soft(&self, _c: &Ctx) -> Vec<String> { st(&["SPIN", "IN", "OUT", "TOP", "SIDE", "INIT"]) }
    fn draw(&mut self, c: &mut Ctx, fb: &mut Fb, _b: bool) {
        let _ = c; let s = fb.s as f64; let k = 46.0 * s * self.zoom; let (cx, cy) = (96.0 * s, (fb.h as f64 / 2.0 - 5.0) * s); let (sa, ca, sb, cb) = (self.a.sin(), self.a.cos(), self.b.sin(), self.b.cos());
        let pr = |x: f64, y: f64, z: f64| { let (u, v) = (x * ca - y * sa, x * sa + y * ca); (cx + u * k, cy + (v * sb - z * cb) * k, v * cb + z * sb) };
        let e = 1.15; let w = self.w;
        for (p, l) in [((e, -1.0, -1.0), "x"), ((-1.0, e, -1.0), "y"), ((-1.0, -1.0, e), "z")] { let (a, b) = (pr(-1.0, -1.0, -1.0), pr(p.0, p.1, p.2)); fb.dline(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, INK, s > 1.0); fb.text((b.0 / s) as i32, (b.1 / s) as i32 - 4, l, INK); }
        let mut q: Vec<(f64, [(f64, f64); 4], f64, usize)> = vec![];
        for (m, z) in self.z.iter().enumerate() { for j in 0..N3 { for i in 0..N3 { let g = |i: usize, j: usize| { let v = z[j * (N3 + 1) + i]; let nz = (v - w[4]) / (w[5] - w[4]) * 2.0 - 1.0; (i as f64 / N3 as f64 * 2.0 - 1.0, j as f64 / N3 as f64 * 2.0 - 1.0, nz) }; let c4 = [g(i, j), g(i + 1, j), g(i + 1, j + 1), g(i, j + 1)]; if c4.iter().any(|p| !(p.2.abs() <= 1.02)) { continue; } let p: Vec<_> = c4.iter().map(|p| pr(p.0, p.1, p.2)).collect(); q.push((p.iter().map(|p| p.2).sum(), [(p[0].0, p[0].1), (p[1].0, p[1].1), (p[2].0, p[2].1), (p[3].0, p[3].1)], c4.iter().map(|p| p.2).sum::<f64>() / 4.0, m)); } } }
        let (lo, hi) = q.iter().fold((f64::MAX, f64::MIN), |a, p| (a.0.min(p.2), a.1.max(p.2)));
        q.sort_by(|a, b| a.0.total_cmp(&b.0)); if q.is_empty() { fb.center(50, "Nothing inside the window", INK); }
        for (_, p, z, m) in q { let t = if hi > lo { (z - lo) / (hi - lo) } else { 0.5 }; let mix = |a: u32, b: u32| { let f = |sh: u32| ((a >> sh & 255) as f64 * (1.0 - t) + (b >> sh & 255) as f64 * t) as u32; f(16) << 16 | f(8) << 8 | f(0) }; let col = if fb.s == 1 { BG } else if m % 2 == 0 { mix(0x2B4FB8, 0xF2B33D) } else { mix(0x0F6B5C, 0xF07A6A) }; quad(fb, &p, col); for i in 0..4 { let (a, b) = (p[i], p[(i + 1) % 4]); fb.dline(a.0 as i32, a.1 as i32, b.0 as i32, b.1 as i32, if fb.s == 1 { INK } else { 0x26303C }, false); } }
    }
    fn tick(&mut self, _c: &mut Ctx, _k: i32) -> Option<Act> { if self.spin { self.a += 0.02; return Some(Act::None); } None }
    fn key(&mut self, _c: &mut Ctx, k: &K) -> Act { match k { K::Left => self.a -= 0.15, K::Right => self.a += 0.15, K::Up => self.b = (self.b + 0.12).min(1.57), K::Down => self.b = (self.b - 0.12).max(-1.57), K::F(0) => self.spin = !self.spin, K::F(1) => self.zoom *= 1.25, K::F(2) => self.zoom /= 1.25, K::F(3) => { self.a = 0.0; self.b = 1.57 } K::F(4) => { self.a = 0.0; self.b = 0.0 } K::F(5) => { self.a = 0.6; self.b = 0.5; self.zoom = 1.0 } K::Touch(x, y) => self.drag = Some((*x, *y)), K::Drag(x, y) => { if let Some((a, b)) = self.drag { self.a += (x - a) as f64 * 0.02; self.b = (self.b + (y - b) as f64 * 0.02).clamp(-1.57, 1.57); } self.drag = Some((*x, *y)); } K::Exit | K::Exe => return Act::Pop, _ => return Act::Pass } Act::None }
}
