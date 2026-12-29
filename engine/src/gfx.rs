//! Pixel screen. Coordinates are logical (192 wide); colour models render at double resolution.
use std::sync::OnceLock;

pub const W: i32 = 192;
pub const CW: i32 = 6;
pub const CH: i32 = 8;
pub const BG: u32 = 0xFFFFFF;
pub const INK: u32 = 0x15181C;
pub const GREY: u32 = 0x9AA3AD;
pub const PALE: u32 = 0xE3E9EF;
pub const BLUE: u32 = 0x1F5FD0;
pub const RED: u32 = 0xD02F3C;
pub const GREEN: u32 = 0x12805C;
pub const PURPLE: u32 = 0x8A35B5;
pub const ORANGE: u32 = 0xD9730D;
pub const TEAL: u32 = 0x0B7285;
pub const PENS: [u32; 6] = [BLUE, RED, GREEN, PURPLE, ORANGE, TEAL];

const ASCII: &[u8] = b"\x00\x00\x00\x00\x00\x00\x00\x5F\x00\x00\x00\x07\x00\x07\x00\x14\x7F\x14\x7F\x14\x24\x2A\x7F\x2A\x12\x23\x13\x08\x64\x62\x36\x49\x56\x20\x50\x00\x05\x03\x00\x00\x00\x1C\x22\x41\x00\x00\x41\x22\x1C\x00\x14\x08\x3E\x08\x14\x08\x08\x3E\x08\x08\x00\x50\x30\x00\x00\x08\x08\x08\x08\x08\x00\x60\x60\x00\x00\x20\x10\x08\x04\x02\
\x3E\x51\x49\x45\x3E\x00\x42\x7F\x40\x00\x42\x61\x51\x49\x46\x21\x41\x45\x4B\x31\x18\x14\x12\x7F\x10\x27\x45\x45\x45\x39\x3C\x4A\x49\x49\x30\x01\x71\x09\x05\x03\x36\x49\x49\x49\x36\x06\x49\x49\x29\x1E\
\x00\x36\x36\x00\x00\x00\x56\x36\x00\x00\x08\x14\x22\x41\x00\x14\x14\x14\x14\x14\x00\x41\x22\x14\x08\x02\x01\x51\x09\x06\x32\x49\x79\x41\x3E\
\x7E\x11\x11\x11\x7E\x7F\x49\x49\x49\x36\x3E\x41\x41\x41\x22\x7F\x41\x41\x22\x1C\x7F\x49\x49\x49\x41\x7F\x09\x09\x09\x01\x3E\x41\x49\x49\x7A\x7F\x08\x08\x08\x7F\x00\x41\x7F\x41\x00\x20\x40\x41\x3F\x01\x7F\x08\x14\x22\x41\x7F\x40\x40\x40\x40\x7F\x02\x0C\x02\x7F\x7F\x04\x08\x10\x7F\x3E\x41\x41\x41\x3E\x7F\x09\x09\x09\x06\x3E\x41\x51\x21\x5E\x7F\x09\x19\x29\x46\x46\x49\x49\x49\x31\x01\x01\x7F\x01\x01\x3F\x40\x40\x40\x3F\x1F\x20\x40\x20\x1F\x3F\x40\x38\x40\x3F\x63\x14\x08\x14\x63\x07\x08\x70\x08\x07\x61\x51\x49\x45\x43\
\x00\x7F\x41\x41\x00\x02\x04\x08\x10\x20\x00\x41\x41\x7F\x00\x04\x02\x01\x02\x04\x40\x40\x40\x40\x40\x00\x01\x02\x04\x00\
\x20\x54\x54\x54\x78\x7F\x48\x44\x44\x38\x38\x44\x44\x44\x20\x38\x44\x44\x48\x7F\x38\x54\x54\x54\x18\x08\x7E\x09\x01\x02\x0C\x52\x52\x52\x3E\x7F\x08\x04\x04\x78\x00\x44\x7D\x40\x00\x20\x40\x44\x3D\x00\x7F\x10\x28\x44\x00\x00\x41\x7F\x40\x00\x7C\x04\x18\x04\x78\x7C\x08\x04\x04\x78\x38\x44\x44\x44\x38\x7C\x14\x14\x14\x08\x08\x14\x14\x18\x7C\x7C\x08\x04\x04\x08\x48\x54\x54\x54\x20\x04\x3F\x44\x40\x20\x3C\x40\x40\x20\x7C\x1C\x20\x40\x20\x1C\x3C\x40\x30\x40\x3C\x44\x28\x10\x28\x44\x0C\x50\x50\x50\x3C\x44\x64\x54\x4C\x44\
\x00\x08\x36\x41\x00\x00\x00\x7F\x00\x00\x00\x41\x36\x08\x00\x08\x04\x08\x10\x08";
/// Extra glyphs, one string per character: seven 5-pixel rows.
const EXTRA: &[(char, &str)] = &[
    ('π', "..... ..... ##### .#.#. .#.#. .#.#. #..##"), ('√', "...## ...#. ...#. ...#. #..#. .#.#. ..#.."), ('²', "##... ..#.. .#... ###.. ..... ..... ....."), ('³', "###.. .##.. ..#.. ##... ..... ..... ....."),
    ('¹', ".#... ##... .#... ###.. ..... ..... ....."), ('⁴', "#.#.. ###.. ..#.. ..#.. ..... ..... ....."), ('⁻', "..... ..... ###.. ..... ..... ..... ....."), ('→', "..... ..#.. ...#. ##### ...#. ..#.. ....."),
    ('×', "..... #...# .#.#. ..#.. .#.#. #...# ....."), ('÷', "..... ..#.. ..... ##### ..... ..#.. ....."), ('≤', "...#. ..#.. .#... ..#.. ...#. ..... #####"), ('≥', ".#... ..#.. ...#. ..#.. .#... ..... #####"),
    ('≠', "..... ...#. ##### ..#.. ##### .#... ....."), ('°', ".##.. #..#. .##.. ..... ..... ..... ....."), ('ʳ', "#.#.. ##... #.... ..... ..... ..... ....."), ('ᵍ', ".##.. #.#.. .##.. ..#.. ##... ..... ....."),
    ('∠', "..... ....# ...#. ..#.. .#... ##### ....."), ('θ', ".###. #...# #...# ##### #...# #...# .###."), ('Σ', "##### #.... .#... ..#.. .#... #.... #####"), ('Π', "##### .#.#. .#.#. .#.#. .#.#. .#.#. .#.#."),
    ('Δ', "..... ..#.. ..#.. .#.#. .#.#. #...# #####"), ('∫', "...## ..#.. ..#.. ..#.. ..#.. ..#.. ##..."), ('σ', "..... ..... .#### #..#. #..#. #..#. .##.."), ('₁', "..... ..... ..... .#... ##... .#... ###.."),
    ('₂', "..... ..... ..... ##... ..#.. .#... ###.."), ('₃', "..... ..... ..... ###.. .##.. ..#.. ##..."), ('ₙ', "..... ..... ..... ..... ##... #.#.. #.#.."), ('₊', "..... ..... ..... ..... .#... ###.. .#..."),
    ('₋', "..... ..... ..... ..... ..... ###.. ....."), ('ₑ', "..... ..... ..... .##.. ####. #.... .##.."), ('ᴇ', "..... ..... ####. #.... ###.. #.... ####."), ('𝐘', "##.## ##.## .###. ..##. ..##. ..##. ..##."),
    ('𝐫', "..... ..... ##.## ###.. ##... ##... ##..."), ('𝐗', "##.## ##.## .###. ..#.. .###. ##.## ##.##"), ('⌟', "....# ....# ....# ....# .#### ..... ....."), ('∞', "..... ..... .#.#. #.#.# .#.#. ..... ....."),
    ('▶', ".#... .##.. .###. .#### .###. .##.. .#..."), ('▷', "#.... ##... #.#.. #..#. #.#.. ##... #...."), ('◀', "...#. ..##. .###. ####. .###. ..##. ...#."), ('▲', "..... ..#.. .###. .###. ##### ##### ....."), ('▼', "..... ##### ##### .###. .###. ..#.. ....."),
    ('◢', "....# ...## ..### .#### ##### ..... ....."), ('⇒', "..#.. ####. ....# ####. ..#.. ..... ....."), ('χ', "..... #..#. .#.#. ..#.. .#.#. #..#. ....."), ('μ', "..... ..... #..#. #..#. #..#. ###.# #...."),
    ('λ', "##... ..#.. ..#.. .#.#. .#.#. #...# #...#"), ('Å', "..#.. ..... .###. #...# ##### #...# #...#"), ('·', "..... ..... ..... ..#.. ..... ..... ....."), ('ˣ', "#.#.. .#... #.#.. ..... ..... ..... ....."), ('ˡ', ".#... .#... .#... ..... ..... ..... ....."),
    ('𝑛', "..... ..... #.##. .#..# .#..# .#..# .#..#"), ('…', "..... ..... ..... ..... ..... ..... #.#.#"), ('√', "...## ...#. ...#. ...#. #..#. .#.#. ..#.."), ('■', "##### ##### ##### ##### ##### ##### #####"),
    ('□', "##### #...# #...# #...# #...# #...# #####"), ('✓', "..... ....# ...#. ...#. #.#.. .#... ....."), ('α', "..... ..... .##.# #..#. #..#. #..#. .##.#"), ('β', ".##.. #..#. ###.. #..#. #..#. ###.. #...."), ('▸', "..... .#... .##.. .###. .##.. .#... ....."), ('ˆ', "..#.. .#.#. ..... ..... ..... ..... ....."),
];
fn is_mark(c: char) -> bool { matches!(c, '\u{304}' | '\u{302}') }
type Glyph = [u8; 7];
fn glyph(c: char) -> Glyph {
    let mut g = [0u8; 7];
    match c {
        ' '..='~' => { let i = (c as usize - 32) * 5; for col in 0..5 { let b = ASCII[i + col]; for (row, r) in g.iter_mut().enumerate() { if b >> row & 1 == 1 { *r |= 16 >> col; } } } }
        '\u{304}' | 'ȳ' | '\u{302}' => {
            if c == 'ȳ' { g = glyph('y'); g[0] = 0b01111; } else { g[0] = if c == '\u{304}' { 0b11111 } else { 0b00100 }; if c == '\u{302}' { g[1] = 0b01010; } }
        }
        _ => match EXTRA.iter().find(|e| e.0 == c) {
            Some((_, s)) => for (row, line) in s.split(' ').enumerate() { for (i, b) in line.bytes().enumerate() { if b == b'#' { g[row] |= 16 >> i; } } },
            None => g = [31, 17, 17, 17, 17, 17, 31],
        },
    }
    g
}
fn cached(c: char) -> Glyph {
    static T: OnceLock<std::collections::HashMap<char, Glyph>> = OnceLock::new();
    let t = T.get_or_init(|| { let mut m = std::collections::HashMap::new(); for c in ' '..='~' { m.insert(c, glyph(c)); } for e in EXTRA { m.insert(e.0, glyph(e.0)); } for c in ['\u{304}', '\u{302}', 'ȳ'] { m.insert(c, glyph(c)); } m });
    t.get(&c).copied().unwrap_or([31, 17, 17, 17, 17, 17, 31])
}
pub fn width(s: &str) -> i32 { s.chars().filter(|c| !is_mark(*c)).count() as i32 }

pub struct Fb { pub h: i32, pub s: i32, pub px: Vec<u32> }
impl Fb {
    pub fn new(h: i32, s: i32) -> Fb { Fb { h, s, px: vec![BG; (W * s * h * s) as usize] } }
    pub fn clear(&mut self) { self.px.fill(BG); }
    pub fn rows(&self) -> i32 { self.h / CH }
    /// Plots one device pixel.
    pub fn dot(&mut self, x: i32, y: i32, c: u32) { if x >= 0 && y >= 0 && x < W * self.s && y < self.h * self.s { self.px[(y * W * self.s + x) as usize] = c; } }
    pub fn get(&self, x: i32, y: i32) -> u32 { if x >= 0 && y >= 0 && x < W * self.s && y < self.h * self.s { self.px[(y * W * self.s + x) as usize] } else { BG } }
    pub fn set(&mut self, x: i32, y: i32, c: u32) { let s = self.s; for i in 0..s { for j in 0..s { self.dot(x * s + i, y * s + j, c); } } }
    pub fn fill(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) { let s = self.s; for j in y * s..(y + h) * s { for i in x * s..(x + w) * s { self.dot(i, j, c); } } }
    pub fn frame(&mut self, x: i32, y: i32, w: i32, h: i32, c: u32) { self.fill(x, y, w, 1, c); self.fill(x, y + h - 1, w, 1, c); self.fill(x, y, 1, h, c); self.fill(x + w - 1, y, 1, h, c); }
    /// Line in device pixels.
    pub fn dline(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32, wide: bool) {
        let (dx, dy) = ((x1 - x0).abs(), -(y1 - y0).abs());
        if dx > 6000 || dy < -6000 { return; }
        let (sx, sy) = ((x1 - x0).signum(), (y1 - y0).signum());
        let (mut x, mut y, mut e) = (x0, y0, dx + dy);
        loop {
            self.dot(x, y, c);
            if wide { if dx > -dy { self.dot(x, y + 1, c) } else { self.dot(x + 1, y, c) } }
            if x == x1 && y == y1 { break; }
            let e2 = 2 * e;
            if e2 >= dy { e += dy; x += sx; }
            if e2 <= dx { e += dx; y += sy; }
        }
    }
    pub fn line(&mut self, x0: i32, y0: i32, x1: i32, y1: i32, c: u32) { let s = self.s; self.dline(x0 * s, y0 * s, x1 * s, y1 * s, c, s > 1); }
    pub fn text(&mut self, x: i32, y: i32, t: &str, c: u32) -> i32 {
        let s = self.s;
        let mut cx = x;
        for ch in t.chars() {
            let gx = if is_mark(ch) { cx - CW } else { cx };
            let g = cached(ch);
            let on = |r: i32, k: i32| (0..7).contains(&r) && (0..5).contains(&k) && g[r as usize] >> (4 - k) & 1 == 1;
            for r in 0..7 { for k in 0..5 {
                let p = on(r, k);
                if s == 1 { if p { self.dot(gx + k, y + r, c); } continue; }
                // Scale2x keeps diagonals smooth at double resolution.
                let (u, d, l, rt) = (on(r - 1, k), on(r + 1, k), on(r, k - 1), on(r, k + 1));
                let q = [if l == u && l != d && u != rt { u } else { p }, if u == rt && u != l && rt != d { rt } else { p }, if d == l && d != rt && l != u { l } else { p }, if rt == d && rt != u && d != l { rt } else { p }];
                for (i, v) in q.iter().enumerate() { if *v { self.dot((gx + k) * 2 + (i as i32 & 1), (y + r) * 2 + (i as i32 >> 1), c); } }
            } }
            if !is_mark(ch) { cx += CW; }
        }
        cx
    }
    pub fn inv(&mut self, x: i32, y: i32, w: i32, t: &str, bg: u32) { self.fill(x, y - 1, w, 9, bg); self.text(x + 1, y, t, BG); }
    pub fn right(&mut self, x: i32, y: i32, t: &str, c: u32) { self.text(x - width(t) * CW, y, t, c); }
    pub fn center(&mut self, y: i32, t: &str, c: u32) { self.text((W - width(t) * CW) / 2, y, t, c); }
}
