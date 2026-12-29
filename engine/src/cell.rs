//! Natural-display editing: rows of tokens and 2-D templates, cursor movement, layout and drawing.
use crate::gfx::*;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Tm { Frac, Sqrt, Root, Pow, Abs, Log, Int, Diff, Diff2, Sum, Prod, Mat(u8, u8) }
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub enum Item { T(String), X(Tm, Vec<Row>) }
#[derive(Clone, Debug, PartialEq, Default, Serialize, Deserialize)]
pub struct Row(pub Vec<Item>);

fn slots(t: Tm) -> usize { match t { Tm::Frac | Tm::Root | Tm::Log | Tm::Diff | Tm::Diff2 => 2, Tm::Sqrt | Tm::Pow | Tm::Abs => 1, Tm::Int => 3, Tm::Sum | Tm::Prod => 4, Tm::Mat(r, c) => r as usize * c as usize } }
impl Row {
    pub fn text(s: &str) -> Row { Row(vec![Item::T(s.to_string())]) }
    /// Splits plain source into editable tokens.
    pub fn from_src(s: &str) -> Row {
        let mut v = vec![];
        let mut rest = s;
        while let Some(ch) = rest.chars().next() {
            let k = crate::parser::PREFIX.iter().chain(crate::parser::CALLS).filter(|k| rest.starts_with(**k)).map(|k| k.len()).max().unwrap_or(ch.len_utf8());
            let k = if rest[k..].starts_with('\u{304}') { k + 2 } else { k };
            v.push(Item::T(rest[..k].to_string()));
            rest = &rest[k..];
        }
        Row(v)
    }
    pub fn is_empty(&self) -> bool { self.0.is_empty() }
    pub fn src(&self) -> String {
        let mut o = String::new();
        for it in &self.0 {
            match it {
                Item::T(s) => o += s,
                Item::X(t, r) => {
                    let s: Vec<String> = r.iter().map(|x| x.src()).collect();
                    o += &match t {
                        Tm::Frac => format!("(({})÷({}))", s[0], s[1]),
                        Tm::Sqrt => format!("(√({}))", s[0]),
                        Tm::Root => format!("(({})ˣ√({}))", s[0], s[1]),
                        Tm::Pow => format!("^({})", s[0]),
                        Tm::Abs => format!("(Abs ({}))", s[0]),
                        Tm::Log => format!("logab({},{})", s[0], s[1]),
                        Tm::Int => format!("∫({},{},{})", s[0], s[1], s[2]),
                        Tm::Diff => format!("d/dx({},{})", s[0], s[1]),
                        Tm::Diff2 => format!("d²/dx²({},{})", s[0], s[1]),
                        Tm::Sum => format!("Σ({},{},{},{})", s[0], s[1], s[2], s[3]),
                        Tm::Prod => format!("Π({},{},{},{})", s[0], s[1], s[2], s[3]),
                        Tm::Mat(r, c) => { let mut m = "[".to_string(); for i in 0..*r as usize { m += "["; m += &s[i * *c as usize..(i + 1) * *c as usize].join(","); m += "]"; } m + "]" }
                    };
                }
            }
        }
        o
    }
}

/// Size of a laid-out box: width, height above and below the axis.
#[derive(Clone, Copy, Debug)]
struct Sz { w: i32, a: i32, d: i32 }
fn size(r: &Row) -> Sz {
    if r.is_empty() { return Sz { w: CW, a: 4, d: 4 }; }
    let mut z = Sz { w: 0, a: 4, d: 4 };
    let mut prev = z;
    for it in &r.0 { let s = isize_(it, prev); prev = s; z.w += s.w; z.a = z.a.max(s.a); z.d = z.d.max(s.d); }
    z
}
fn isize_(it: &Item, before: Sz) -> Sz {
    match it {
        Item::T(s) => Sz { w: width(s) * CW, a: 4, d: 4 },
        Item::X(t, r) => {
            let z: Vec<Sz> = r.iter().map(size).collect();
            let h = |s: &Sz| s.a + s.d;
            match t {
                Tm::Frac => Sz { w: z[0].w.max(z[1].w) + 4, a: h(&z[0]) + 1, d: h(&z[1]) + 1 },
                Tm::Sqrt => Sz { w: z[0].w + 7, a: z[0].a + 2, d: z[0].d },
                Tm::Root => Sz { w: z[0].w + z[1].w + 6, a: (z[1].a + 2).max(h(&z[0]) - 1), d: z[1].d },
                Tm::Pow => Sz { w: z[0].w, a: before.a.min(12) + h(&z[0]) - 4, d: 0 },
                Tm::Abs => Sz { w: z[0].w + 6, a: z[0].a + 1, d: z[0].d },
                Tm::Log => Sz { w: 18 + z[0].w + z[1].w + 12, a: z[1].a, d: z[1].d.max(h(&z[0]) + 1) },
                Tm::Int => Sz { w: 6 + z[1].w.max(z[2].w) + z[0].w + 14, a: (h(&z[2]) + 3).max(z[0].a), d: (h(&z[1]) + 3).max(z[0].d) },
                Tm::Diff | Tm::Diff2 => { let k = if *t == Tm::Diff { 14 } else { 20 }; Sz { w: k + z[0].w + 14 + 18 + z[1].w, a: z[0].a.max(9), d: z[0].d.max(9).max(h(&z[1])) } }
                Tm::Sum | Tm::Prod => { let lo = z[1].w + CW + z[2].w; Sz { w: lo.max(z[3].w).max(8) + z[0].w + 14, a: (h(&z[3]) + 5).max(z[0].a), d: (h(&z[2]).max(h(&z[1])) + 5).max(z[0].d) } }
                Tm::Mat(rr, cc) => { let (cw, rh) = mat_dims(&z, *rr as usize, *cc as usize); let hh: i32 = rh.iter().map(|x| x.a + x.d + 1).sum(); Sz { w: cw.iter().sum::<i32>() + 8, a: hh / 2 + 1, d: hh - hh / 2 + 1 } }
            }
        }
    }
}
fn mat_dims(z: &[Sz], r: usize, c: usize) -> (Vec<i32>, Vec<Sz>) {
    ((0..c).map(|j| (0..r).map(|i| z[i * c + j].w).max().unwrap() + 6).collect(),
     (0..r).map(|i| Sz { w: 0, a: (0..c).map(|j| z[i * c + j].a).max().unwrap(), d: (0..c).map(|j| z[i * c + j].d).max().unwrap() }).collect())
}
pub fn height(r: &Row) -> i32 { let z = size(r); z.a + z.d }
pub fn above(r: &Row) -> i32 { size(r).a }
pub fn row_width(r: &Row) -> i32 { size(r).w }

/// Where the cursor ended up on screen: x, axis y, half-height.
pub type Spot = Option<(i32, i32)>;
struct Pen<'a> { fb: &'a mut Fb, c: u32, spot: Spot }
impl Pen<'_> {
    fn bracket(&mut self, x: i32, y: i32, a: i32, d: i32, open: bool) {
        let c = self.c;
        if a + d <= 9 { self.fb.text(x, y - 4, if open { "(" } else { ")" }, c); return; }
        let (o, i) = if open { (x + 1, x + 3) } else { (x + 3, x + 1) };
        self.fb.fill(o, y - a + 2, 1, a + d - 4, c);
        let m = (o + i) / 2;
        self.fb.set(m, y - a + 1, c); self.fb.set(i, y - a, c); self.fb.set(m, y + d - 2, c); self.fb.set(i, y + d - 1, c);
    }
    fn row(&mut self, r: &Row, x: i32, y: i32, cur: Option<(&[(usize, usize)], usize)>) {
        let here = cur.filter(|c| c.0.is_empty()).map(|c| c.1);
        if r.is_empty() { let c = self.c; self.fb.frame(x, y - 4, 5, 7, if c == INK { GREY } else { c }); if here.is_some() { self.spot = Some((x, y)); } return; }
        let mut cx = x;
        let mut acc = Sz { w: 0, a: 4, d: 4 };
        for (i, it) in r.0.iter().enumerate() {
            if here == Some(i) { self.spot = Some((cx, y)); }
            let sub = cur.and_then(|(p, k)| p.first().filter(|f| f.0 == i).map(|f| (f.1, &p[1..], k)));
            let z = isize_(it, acc);
            let c = self.c;
            match it {
                Item::T(s) => { self.fb.text(cx, y - 4, s, c); }
                Item::X(t, rs) => {
                    let q = |s: usize| sub.filter(|u| u.0 == s).map(|u| (u.1, u.2));
                    let zs: Vec<Sz> = rs.iter().map(size).collect();
                    match t {
                        Tm::Frac => {
                            self.row(&rs[0], cx + (z.w - zs[0].w) / 2, y - 1 - zs[0].d, q(0));
                            self.fb.fill(cx + 1, y - 1, z.w - 3, 1, c);
                            self.row(&rs[1], cx + (z.w - zs[1].w) / 2, y + 1 + zs[1].a, q(1));
                        }
                        Tm::Sqrt | Tm::Root => {
                            let b = rs.len() - 1;
                            let x0 = if *t == Tm::Root { self.row(&rs[0], cx, y - zs[1].a + zs[0].a - 3 - (zs[0].a + zs[0].d - 8).max(0), q(0)); cx + zs[0].w - 1 } else { cx };
                            let (top, bot) = (y - zs[b].a - 1, y + zs[b].d - 2);
                            self.fb.line(x0, bot - 3, x0 + 2, bot, c); self.fb.line(x0 + 2, bot, x0 + 5, top, c); self.fb.fill(x0 + 5, top, zs[b].w + 1, 1, c);
                            self.row(&rs[b], x0 + 6, y, q(b));
                        }
                        Tm::Pow => self.row(&rs[0], cx, y - acc.a.min(12) + 4 - zs[0].d, q(0)),
                        Tm::Abs => { self.fb.fill(cx + 1, y - z.a, 1, z.a + z.d, c); self.fb.fill(cx + z.w - 3, y - z.a, 1, z.a + z.d, c); self.row(&rs[0], cx + 3, y, q(0)); }
                        Tm::Log => { let e = self.fb.text(cx, y - 4, "log", c); self.row(&rs[0], e, y + 1 + zs[0].a, q(0)); let e = e + zs[0].w; self.bracket(e, y, zs[1].a, zs[1].d, true); self.row(&rs[1], e + 6, y, q(1)); self.bracket(e + 6 + zs[1].w, y, zs[1].a, zs[1].d, false); }
                        Tm::Int => {
                            let (t0, b0) = (y - z.a + zs[2].a + zs[2].d - 3, y + z.d - zs[1].a - zs[1].d + 2);
                            let (t0, b0) = (t0.min(y - 6), b0.max(y + 5));
                            self.fb.fill(cx + 2, t0 + 1, 1, b0 - t0, c); self.fb.set(cx + 3, t0, c); self.fb.set(cx + 4, t0 + 1, c); self.fb.set(cx + 1, b0 + 1, c); self.fb.set(cx, b0, c);
                            let lw = zs[1].w.max(zs[2].w);
                            self.row(&rs[2], cx + 6, y - z.a + zs[2].a, q(2)); self.row(&rs[1], cx + 5, y + z.d - zs[1].d, q(1));
                            self.row(&rs[0], cx + 6 + lw, y, q(0)); self.fb.text(cx + 7 + lw + zs[0].w, y - 4, "dx", c);
                        }
                        Tm::Diff | Tm::Diff2 => {
                            let two = *t == Tm::Diff2;
                            let k = if two { 20 } else { 14 };
                            self.fb.text(cx + if two { 3 } else { 3 }, y - 9, if two { "d²" } else { "d" }, c); self.fb.fill(cx, y - 1, k - 2, 1, c); self.fb.text(cx, y + 1, if two { "dx²" } else { "dx" }, c);
                            self.bracket(cx + k - 1, y, zs[0].a, zs[0].d, true); self.row(&rs[0], cx + k + 5, y, q(0)); let e = cx + k + 5 + zs[0].w; self.bracket(e, y, zs[0].a, zs[0].d, false);
                            self.fb.fill(e + 6, y - z.a, 1, z.a + z.d, c); let e = self.fb.text(e + 8, y + z.d - 8, "X=", c); self.row(&rs[1], e, y + z.d - zs[1].d, q(1));
                        }
                        Tm::Sum | Tm::Prod => {
                            let lo = zs[1].w + CW + zs[2].w;
                            let k = lo.max(zs[3].w).max(8);
                            let m = cx + (k - 7) / 2;
                            if *t == Tm::Sum { self.fb.fill(m, y - 5, 7, 1, c); self.fb.line(m, y - 5, m + 3, y - 1, c); self.fb.line(m + 3, y - 1, m, y + 3, c); self.fb.fill(m, y + 3, 7, 1, c); } else { self.fb.fill(m, y - 5, 7, 1, c); self.fb.fill(m + 1, y - 5, 1, 9, c); self.fb.fill(m + 5, y - 5, 1, 9, c); }
                            self.row(&rs[3], cx + (k - zs[3].w) / 2, y - z.a + zs[3].a, q(3));
                            let ly = y + z.d - zs[2].d.max(zs[1].d);
                            self.row(&rs[1], cx, ly, q(1)); let e = self.fb.text(cx + zs[1].w, ly - 4, "=", c); self.row(&rs[2], e, ly, q(2));
                            self.bracket(cx + k, y, zs[0].a, zs[0].d, true); self.row(&rs[0], cx + k + 6, y, q(0)); self.bracket(cx + k + 6 + zs[0].w, y, zs[0].a, zs[0].d, false);
                        }
                        Tm::Mat(rr, cc) => {
                            let (cw, rh) = mat_dims(&zs, *rr as usize, *cc as usize);
                            let (x1, h) = (cx + z.w - 2, z.a + z.d);
                            for bx in [cx, x1] { self.fb.fill(bx, y - z.a, 1, h, c); let o = if bx == cx { bx } else { bx - 2 }; self.fb.fill(o, y - z.a, 3, 1, c); self.fb.fill(o, y + z.d - 1, 3, 1, c); }
                            let mut yy = y - z.a + 1;
                            for i in 0..*rr as usize { let mut xx = cx + 3; for j in 0..*cc as usize { let k = i * *cc as usize + j; self.row(&rs[k], xx + (cw[j] - zs[k].w) / 2, yy + rh[i].a, q(k)); xx += cw[j]; } yy += rh[i].a + rh[i].d + 1; }
                        }
                    }
                }
            }
            cx += z.w;
            acc = z;
        }
        if here == Some(r.0.len()) { self.spot = Some((cx, y)); }
    }
}
/// Draws a row with its top-left corner at (x, top).
pub fn draw(fb: &mut Fb, r: &Row, x: i32, top: i32, c: u32) { let a = size(r).a; Pen { fb, c, spot: None }.row(r, x, top + a, None); }

#[derive(Clone, Debug, Default)]
pub struct Edit { pub row: Row, pub path: Vec<(usize, usize)>, pub pos: usize, pub math: bool, pub scroll: i32, undo: Vec<Row> }
impl Edit {
    pub fn new(row: Row, math: bool) -> Edit { let pos = row.0.len(); Edit { row, pos, math, ..Default::default() } }
    fn cur(&mut self) -> &mut Row { let mut r = &mut self.row; for (i, s) in &self.path { let Item::X(_, v) = &mut r.0[*i] else { unreachable!() }; r = &mut v[*s]; } r }
    fn save(&mut self) { self.undo.push(self.row.clone()); if self.undo.len() > 30 { self.undo.remove(0); } }
    pub fn undo(&mut self) { if let Some(r) = self.undo.pop() { self.path.clear(); self.pos = r.0.len(); self.row = r; } }
    pub fn is_empty(&self) -> bool { self.row.is_empty() }
    pub fn clear(&mut self) { self.save(); self.row = Row::default(); self.path.clear(); self.pos = 0; self.scroll = 0; }
    fn put(&mut self, it: Item) { let p = self.pos; self.cur().0.insert(p, it); self.pos += 1; }
    /// Inserts one finished item as it is.
    pub fn insert_raw(&mut self, it: Item) { self.put(it); }
    /// Inserts source text; known 2-D functions become templates in math mode.
    pub fn insert(&mut self, s: &str) {
        self.save();
        if self.math {
            let t = match s { "√" => Some(Tm::Sqrt), "^" => Some(Tm::Pow), "⌟" => Some(Tm::Frac), "Abs " | "Abs" => Some(Tm::Abs), "ˣ√" => Some(Tm::Root), "logab(" => Some(Tm::Log), "∫(" => Some(Tm::Int), "d/dx(" => Some(Tm::Diff), "d²/dx²(" => Some(Tm::Diff2), "Σ(" => Some(Tm::Sum), "Π(" => Some(Tm::Prod), "³√" => {
                self.put(Item::X(Tm::Root, vec![Row::text("3"), Row::default()])); let p = self.pos - 1; self.path.push((p, 1)); self.pos = 0; return; }
                "e^" => { self.put(Item::T("e".into())); Some(Tm::Pow) } "10^" => { self.put(Item::T("1".into())); self.put(Item::T("0".into())); Some(Tm::Pow) } _ => None };
            if let Some(t) = t { self.template(t); return; }
            if s.starts_with("[[") { let r = s[1..].matches('[').count(); let c = s.matches(',').count() / r + 1; self.template(Tm::Mat(r as u8, c as u8)); return; }
        }
        if s.starts_with("e^") || s.starts_with("10^") || s.starts_with("[[") { for it in Row::from_src(s).0 { self.put(it); } if s != "[[" { let t = Item::T("(".into()); if s.ends_with('^') { self.put(t); } } return; }
        self.put(Item::T(s.to_string()));
    }
    /// Steps out of a filled-in exponent, so `x^2+1` typed on a keyboard reads as expected.
    pub fn leave_power(&mut self) {
        while let Some((i, sl)) = self.path.last().copied() {
            let open = self.cur().0.iter().fold(0, |d, t| match t { Item::T(s) if s.ends_with('(') => d + 1, Item::T(s) if s == ")" => d - 1, _ => d });
            if self.pos == 0 || open > 0 { return; }
            self.path.pop();
            if !matches!(self.cur().0[i], Item::X(Tm::Pow, _)) { self.path.push((i, sl)); return; }
            self.pos = i + 1;
        }
    }
    fn template(&mut self, t: Tm) {
        let mut rs = vec![Row::default(); slots(t)];
        let mut slot = 0;
        if t == Tm::Frac {
            // A number, variable or bracketed group just before the cursor becomes the numerator.
            let end = self.pos;
            let r = self.cur();
            let mut i = end;
            let mut depth = 0;
            while i > 0 {
                let ok = match &r.0[i - 1] {
                    Item::T(s) if s == ")" => { depth += 1; true }
                    Item::T(s) if s.ends_with('(') || s == "(" => { depth -= 1; depth >= 0 }
                    Item::T(s) => depth > 0 || s.chars().all(|c| c.is_alphanumeric() || matches!(c, '.' | 'π' | 'θ' | '²' | '³' | '𝑛')),
                    Item::X(..) => true,
                };
                if !ok { break; }
                i -= 1;
            }
            let mut taken: Vec<Item> = r.0.drain(i..end).collect();
            let wrapped = taken.len() > 2 && taken.first() == Some(&Item::T("(".into())) && taken.last() == Some(&Item::T(")".into())) && taken.iter().filter(|x| **x == Item::T("(".into())).count() == 1;
            if wrapped { taken.pop(); taken.remove(0); }
            self.pos = i;
            if !taken.is_empty() { rs[0] = Row(taken); slot = 1; }
        }
        if matches!(t, Tm::Sum | Tm::Prod) { rs[1] = Row::text("X"); }
        self.put(Item::X(t, rs));
        let p = self.pos - 1;
        self.path.push((p, slot));
        self.pos = 0;
    }
    pub fn del(&mut self) {
        self.save();
        if self.pos > 0 {
            let p = self.pos - 1;
            // Backspacing onto a template steps inside it first.
            if let Item::X(_, v) = &self.cur().0[p] { if v.iter().any(|r| !r.is_empty()) { let s = v.len() - 1; let n = v[s].0.len(); self.path.push((p, s)); self.pos = n; return; } }
            self.cur().0.remove(p);
            self.pos = p;
        } else if let Some((i, s)) = self.path.pop() {
            let r = self.cur();
            let Item::X(_, v) = &mut r.0[i] else { return };
            let keep: Vec<Item> = v.iter_mut().flat_map(|x| std::mem::take(&mut x.0)).collect();
            let _ = s;
            r.0.splice(i..=i, keep);
            self.pos = i;
        }
    }
    pub fn left(&mut self) -> bool {
        if self.pos > 0 {
            let p = self.pos - 1;
            if let Item::X(_, v) = &self.cur().0[p] { let s = v.len() - 1; let n = v[s].0.len(); self.path.push((p, s)); self.pos = n; } else { self.pos = p; }
            true
        } else if let Some((i, s)) = self.path.pop() {
            if s > 0 { self.path.push((i, s - 1)); self.pos = self.cur().0.len(); } else { self.pos = i; }
            true
        } else { false }
    }
    pub fn right(&mut self) -> bool {
        let p = self.pos;
        let r = self.cur();
        if p < r.0.len() {
            if let Item::X(..) = &r.0[p] { self.path.push((p, 0)); self.pos = 0; } else { self.pos += 1; }
            true
        } else if let Some((i, s)) = self.path.pop() {
            let Item::X(_, v) = &self.cur().0[i] else { return false };
            if s + 1 < v.len() { self.path.push((i, s + 1)); self.pos = 0; } else { self.pos = i + 1; }
            true
        } else { false }
    }
    pub fn vert(&mut self, up: bool) -> bool {
        for k in (0..self.path.len()).rev() {
            let (i, s) = self.path[k];
            let full = std::mem::replace(&mut self.path, vec![]);
            self.path = full[..k].to_vec();
            let t = match &self.cur().0[i] { Item::X(t, _) => *t, _ => unreachable!() };
            let to = match (t, s, up) {
                (Tm::Frac, 1, true) => Some(0), (Tm::Frac, 0, false) => Some(1),
                (Tm::Int, 0, true) | (Tm::Int, 1, true) => Some(2), (Tm::Int, 0, false) | (Tm::Int, 2, false) => Some(1),
                (Tm::Sum | Tm::Prod, 0 | 1 | 2, true) => Some(3), (Tm::Sum | Tm::Prod, 0 | 3, false) => Some(2),
                (Tm::Mat(_, c), s, true) if s >= c as usize => Some(s - c as usize), (Tm::Mat(r, c), s, false) if s + (c as usize) < (r * c) as usize => Some(s + c as usize),
                _ => None,
            };
            if let Some(n) = to { self.path.push((i, n)); let l = self.cur().0.len(); self.pos = self.pos.min(l); return true; }
            self.path = full;
        }
        false
    }
    pub fn home(&mut self) { self.path.clear(); self.pos = 0; }
    pub fn end(&mut self) { self.path.clear(); self.pos = self.row.0.len(); }
    /// Draws inside a box and keeps the cursor visible. Returns the height used.
    pub fn draw(&mut self, fb: &mut Fb, x: i32, top: i32, w: i32, blink: bool) -> i32 {
        let z = size(&self.row);
        if !self.math && z.w > w {
            // Linear text wraps.
            let (mut cx, mut y, mut spot) = (x, top, (x, top));
            for (i, it) in self.row.0.iter().enumerate() {
                if let Item::T(s) = it { let tw = width(s) * CW; if cx + tw > x + w && tw < w { cx = x; y += CH; } if i == self.pos { spot = (cx, y); } cx = fb.text(cx, y, s, INK); }
            }
            if self.pos == self.row.0.len() { spot = (cx, y); }
            if blink { fb.fill(spot.0, spot.1 - 1, 1, 9, INK); }
            return y + CH - top;
        }
        let mut probe = Pen { fb: &mut Fb { h: 0, s: 1, px: vec![] }, c: INK, spot: None };
        if self.row.is_empty() { probe.spot = Some((0, 0)); } else { probe.row(&self.row, 0, 0, Some((&self.path, self.pos))); }
        let (sx, sy) = probe.spot.unwrap_or((0, 0));
        if sx - self.scroll > w - 4 { self.scroll = sx - w + 10; }
        if sx < self.scroll { self.scroll = (sx - 10).max(0); }
        if z.w < w - 4 { self.scroll = 0; }
        if !self.row.is_empty() { let mut p = Pen { fb, c: INK, spot: None }; p.row(&self.row, x - self.scroll, top + z.a, Some((&self.path, self.pos))); if x > 0 { fb.fill(0, top, x, 0, BG); } }
        if blink { let ax = x + sx - self.scroll; fb.fill(ax - (ax > 0) as i32, top + z.a + sy - 5, 1, 9, INK); }
        z.a + z.d
    }
}
