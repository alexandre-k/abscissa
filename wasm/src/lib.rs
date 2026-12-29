//! C-style WebAssembly interface: strings go through a shared buffer, pixels through a pointer.
use engine::ui::{Calc, K};
use std::cell::RefCell;

thread_local! { static CALC: RefCell<Option<Calc>> = const { RefCell::new(None) }; static BUF: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; static PX: RefCell<Vec<u8>> = const { RefCell::new(Vec::new()) }; }
fn with<T: Default>(f: impl FnOnce(&mut Calc) -> T) -> T { CALC.with(|c| c.borrow_mut().as_mut().map(f).unwrap_or_default()) }
fn text(len: usize) -> String { BUF.with(|b| String::from_utf8_lossy(&b.borrow()[..len.min(b.borrow().len())]).into_owned()) }
fn give(s: String) -> usize { BUF.with(|b| { let mut b = b.borrow_mut(); *b = s.into_bytes(); b.len() }) }

/// Reserves `len` bytes for the host to write UTF-8 into.
#[no_mangle] pub extern "C" fn buf(len: usize) -> *mut u8 { BUF.with(|b| { let mut b = b.borrow_mut(); if b.len() < len { b.resize(len, 0); } b.as_mut_ptr() }) }
#[no_mangle] pub extern "C" fn init(len: usize) { let s = text(len); let c = Calc::new(if s.is_empty() { None } else { Some(&s) }); CALC.with(|k| *k.borrow_mut() = Some(c)); }
#[no_mangle] pub extern "C" fn key(len: usize) { let s = text(len); with(|c| c.key(&s)); }
#[no_mangle] pub extern "C" fn typed(len: usize) { let s = text(len); with(|c| c.typed(&s)); }
#[no_mangle] pub extern "C" fn paste(len: usize) { let s = text(len); with(|c| { c.clip = s.clone(); c.insert(&s) }); }
#[no_mangle] pub extern "C" fn release() { with(|c| c.release()); }
#[no_mangle] pub extern "C" fn touch(x: i32, y: i32, drag: i32) { with(|c| c.event(if drag != 0 { K::Drag(x, y) } else { K::Touch(x, y) })); }
/// Advances one frame; true when the screen changed.
#[no_mangle] pub extern "C" fn tick() -> i32 { with(|c| c.tick() as i32) }
#[no_mangle] pub extern "C" fn width() -> i32 { with(|c| engine::gfx::W * c.fb.s) }
#[no_mangle] pub extern "C" fn height() -> i32 { with(|c| c.fb.h * c.fb.s) }
#[no_mangle] pub extern "C" fn scale() -> i32 { with(|c| c.fb.s) }
/// Bit 0 shift, bit 1 alpha, bit 2 alpha lock, bits 4.. model.
#[no_mangle] pub extern "C" fn state() -> i32 { with(|c| c.shift as i32 | (c.alpha as i32) << 1 | (c.lock as i32) << 2 | (c.c.model() as i32) << 4) }
/// Draws the screen and returns RGBA pixels.
#[no_mangle] pub extern "C" fn render() -> *const u8 {
    with(|c| { c.render(); let mono = c.fb.s == 1; PX.with(|p| { let mut p = p.borrow_mut(); p.clear(); for v in &c.fb.px { let (r, g, b) = ((v >> 16) as u8, (v >> 8) as u8, *v as u8); if mono { let l = (r as u32 * 3 + g as u32 * 6 + b as u32) / 10; let k = if l > 215 { [0xD9, 0xE2, 0xD0] } else if l > 140 { [0x8F, 0x9C, 0x8C] } else { [0x17, 0x21, 0x1B] }; p.extend_from_slice(&[k[0], k[1], k[2], 255]); } else { p.extend_from_slice(&[r, g, b, 255]); } } p.as_ptr() as usize }) }) as *const u8
}
#[no_mangle] pub extern "C" fn save() -> usize { let s = with(|c| c.save()); give(s) }
/// Next message for the host (python, copy, export, import), or 0.
#[no_mangle] pub extern "C" fn poll() -> usize { let s = with(|c| if c.out.is_empty() { String::new() } else { c.out.remove(0) }); give(s) }
/// Python output; `need` = 1 when the text after the last U+0001 is an input() prompt.
#[no_mangle] pub extern "C" fn python(len: usize, need: i32) { let s = text(len); with(|c| if need != 0 { let (o, q) = s.rsplit_once('\u{1}').unwrap_or((&s, "")); c.python(o, Some(q.to_string())) } else { c.python(&s, None) }); }
