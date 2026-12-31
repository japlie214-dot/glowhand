//! A field to write in, on a card of our own: a cursor that goes where they click or press, words that can be marked, lines that break.
//! Pango, which draws the text, also says where each letter stands, so this holds for every script and every width.
use crate::error::{Fail, R};
use crate::mark::Words;
use crate::x::Rect;
use std::ffi::{c_char, c_double, c_int, c_uint, c_void};

type P = *mut c_void;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Way { Left, Right, WordLeft, WordRight, Up, Down, Home, End, Top, Bottom }

/// What was done last: letters typed in a row are taken back together.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Did { Typed, Erased, Other }

/// `at` is the cursor and `from` the other end of what is marked, both in bytes.
#[derive(Clone, PartialEq, Debug)]
pub struct Field { text: String, at: usize, from: usize, pub top: i32, back: Vec<(String, usize)>, forth: Vec<(String, usize)>, did: Did, most: usize }

impl Field {
    pub fn new(most: usize) -> Field { Field { text: String::new(), at: 0, from: 0, top: 0, back: vec![], forth: vec![], did: Did::Other, most } }
    pub fn text(&self) -> &str { &self.text }
    pub fn at(&self) -> usize { self.at }
    pub fn marked(&self) -> Option<(usize, usize)> { (self.at != self.from).then(|| (self.at.min(self.from), self.at.max(self.from))) }
    pub fn copied(&self) -> Option<&str> { self.marked().map(|(a, b)| &self.text[a..b]) }

    fn change(&mut self, did: Did, a: usize, b: usize, new: &str) {
        if did == Did::Other || did != self.did || new == " " { self.back.push((self.text.clone(), self.at)); if self.back.len() > 200 { self.back.remove(0); } }
        self.forth.clear();
        self.text.replace_range(a..b, new);
        self.at = a + new.len(); self.from = self.at; self.did = did;
    }
    /// In the place of what is marked, or at the cursor; no more than there is room for.
    pub fn write(&mut self, t: &str, typed: bool) {
        let (a, b) = self.marked().unwrap_or((self.at, self.at));
        let room = self.most.saturating_sub(self.text.chars().count() - self.text[a..b].chars().count());
        let t: String = t.chars().filter(|c| *c == '\n' || !c.is_control()).take(room).collect();
        if !t.is_empty() { self.change(if typed && a == b { Did::Typed } else { Did::Other }, a, b, &t) }
    }
    pub fn erase(&mut self, l: &Laid, way: Way) {
        let (a, b) = self.marked().unwrap_or_else(|| { let to = l.go(self.at, way); (self.at.min(to), self.at.max(to)) });
        if a != b { self.change(if self.at == self.from { Did::Erased } else { Did::Other }, a, b, "") }
    }
    pub fn go(&mut self, l: &Laid, way: Way, mark: bool) {
        // without Shift an arrow goes to the end of what is marked, and unmarks it
        let to = match (self.marked().filter(|_| !mark), way) { (Some((a, _)), Way::Left) => a, (Some((_, b)), Way::Right) => b, _ => l.go(self.at, way) };
        self.put(to, mark);
    }
    pub fn put(&mut self, at: usize, mark: bool) { self.at = at.min(self.text.len()); if !mark { self.from = self.at } self.did = Did::Other; }
    pub fn word(&mut self, l: &Laid, at: usize) { let (a, b) = l.word(at); self.from = a; self.at = b; self.did = Did::Other; }
    pub fn all(&mut self) { self.from = 0; self.at = self.text.len(); self.did = Did::Other; }
    pub fn undo(&mut self, again: bool) {
        let (out, into) = if again { (&mut self.forth, &mut self.back) } else { (&mut self.back, &mut self.forth) };
        let Some((t, at)) = out.pop() else { return };
        into.push((std::mem::replace(&mut self.text, t), self.at));
        self.at = at; self.from = at; self.did = Did::Other;
    }
}

/// A text as it is broken into lines and drawn.
pub struct Laid { text: String, layout: P, cr: P, surface: P, wrap: i32, lib: Libs, _px: Vec<u8> }
struct Libs { cairo: libloading::Library, pango: libloading::Library, pc: libloading::Library, gobject: libloading::Library }

fn missing(e: String) -> Fail { Fail::new("CANNOT_DRAW", "the drawing libraries are not available").found(e).next("install libpangocairo-1.0-0") }
macro_rules! f { ($l:expr, $n:literal, $t:ty) => { *$l.get::<$t>($n).map_err(|e| missing(e.to_string()))? } }
#[repr(C)]
#[derive(Default)]
struct Box4 { x: c_int, y: c_int, w: c_int, h: c_int }
const UNIT: c_int = 1024;

impl Laid {
    pub fn new(text: &str, size: f64, wrap: i32) -> R<Laid> {
        let wrap = wrap.max(1);
        unsafe {
            let open = |n: &str| libloading::Library::new(n).map_err(|e| missing(e.to_string()));
            let lib = Libs { cairo: open("libcairo.so.2")?, pango: open("libpango-1.0.so.0")?, pc: open("libpangocairo-1.0.so.0")?, gobject: open("libgobject-2.0.so.0")? };
            // the libraries keep state of their own, so they stay loaded until the command ends
            static KEPT: std::sync::Once = std::sync::Once::new();
            KEPT.call_once(|| for n in ["libcairo.so.2", "libpango-1.0.so.0", "libpangocairo-1.0.so.0", "libgobject-2.0.so.0"] { std::mem::forget(open(n)) });
            let mut px = vec![0u8; 4];
            let surface = f!(lib.cairo, b"cairo_image_surface_create_for_data", unsafe extern "C" fn(*mut u8, c_int, c_int, c_int, c_int) -> P)(px.as_mut_ptr(), 1, 1, 1, 4);
            let cr = f!(lib.cairo, b"cairo_create", unsafe extern "C" fn(P) -> P)(surface);
            let layout = f!(lib.pc, b"pango_cairo_create_layout", unsafe extern "C" fn(P) -> P)(cr);
            let font = f!(lib.pango, b"pango_font_description_from_string", unsafe extern "C" fn(*const c_char) -> P)(c"Sans".as_ptr());
            f!(lib.pango, b"pango_font_description_set_absolute_size", unsafe extern "C" fn(P, c_double))(font, size * f64::from(UNIT));
            f!(lib.pango, b"pango_layout_set_font_description", unsafe extern "C" fn(P, P))(layout, font);
            f!(lib.pango, b"pango_font_description_free", unsafe extern "C" fn(P))(font);
            f!(lib.pango, b"pango_layout_set_width", unsafe extern "C" fn(P, c_int))(layout, wrap * UNIT);
            f!(lib.pango, b"pango_layout_set_wrap", unsafe extern "C" fn(P, c_int))(layout, 2);
            f!(lib.pango, b"pango_layout_set_text", unsafe extern "C" fn(P, *const c_char, c_int))(layout, text.as_ptr().cast(), text.len() as c_int);
            Ok(Laid { text: text.into(), layout, cr, surface, wrap, lib, _px: px })
        }
    }
    /// So many whole letters on from a byte.
    fn on(&self, at: c_int, letters: c_int) -> usize {
        let at = (at.max(0) as usize).min(self.text.len());
        self.text[at..].char_indices().map(|(i, _)| at + i).nth(letters.max(0) as usize).unwrap_or(self.text.len())
    }
    pub fn height(&self) -> i32 { (|| -> R<i32> { let (mut w, mut h) = (0, 0); unsafe { f!(self.lib.pango, b"pango_layout_get_pixel_size", unsafe extern "C" fn(P, *mut c_int, *mut c_int))(self.layout, &mut w, &mut h) }; Ok(h) })().unwrap_or(1).max(1) }
    /// Where the cursor stands before the letter at this byte.
    pub fn cursor(&self, at: usize) -> Rect {
        let mut b = Box4::default();
        let _ = (|| -> R<()> { unsafe { f!(self.lib.pango, b"pango_layout_get_cursor_pos", unsafe extern "C" fn(P, c_int, *mut Box4, *mut Box4))(self.layout, at.min(self.text.len()) as c_int, &mut b, std::ptr::null_mut()) }; Ok(()) })();
        Rect { x: b.x / UNIT, y: b.y / UNIT, w: 0, h: (b.h / UNIT).max(1) }
    }
    /// The place between two letters that is nearest to a point.
    pub fn nearest(&self, x: i32, y: i32) -> usize {
        let (mut at, mut after) = (0, 0);
        let _ = (|| -> R<()> { unsafe { f!(self.lib.pango, b"pango_layout_xy_to_index", unsafe extern "C" fn(P, c_int, c_int, *mut c_int, *mut c_int) -> c_int)(self.layout, x.clamp(0, 100_000) * UNIT, y.clamp(0, 100_000) * UNIT, &mut at, &mut after) }; Ok(()) })();
        let to = self.on(at, after);
        // the end of a line that was broken is also the beginning of the next: stay on the line that was meant
        let line = self.cursor(at.max(0) as usize);
        if after > 0 && self.cursor(to).y > line.y { self.on(at, 0) } else { to }
    }
    /// For each letter, and the end: may the cursor stand there, does a word begin or end there.
    fn places(&self) -> Vec<(usize, bool, bool)> {
        let bits: Vec<c_uint> = (|| -> R<Vec<c_uint>> { unsafe {
            let mut n = 0;
            let p = f!(self.lib.pango, b"pango_layout_get_log_attrs_readonly", unsafe extern "C" fn(P, *mut c_int) -> *const c_uint)(self.layout, &mut n);
            Ok(if p.is_null() { vec![] } else { std::slice::from_raw_parts(p, n.max(0) as usize).to_vec() })
        } })().unwrap_or_default();
        self.text.char_indices().map(|(i, _)| i).chain([self.text.len()]).zip(bits).map(|(i, b)| (i, b & 1 << 5 != 0, b & 1 << 6 != 0)).collect()
    }
    fn word(&self, at: usize) -> (usize, usize) {
        let all = self.places();
        let a = all.iter().filter(|p| p.1 && p.0 <= at).map(|p| p.0).next_back().unwrap_or(0);
        (a, all.iter().find(|p| p.2 && p.0 > a).map_or(self.text.len(), |p| p.0))
    }
    pub fn go(&self, at: usize, way: Way) -> usize {
        let here = self.cursor(at);
        match way {
            Way::Left | Way::Right => {
                let (mut to, mut after) = (at as c_int, 0);
                let _ = (|| -> R<()> { unsafe { f!(self.lib.pango, b"pango_layout_move_cursor_visually", unsafe extern "C" fn(P, c_int, c_int, c_int, c_int, *mut c_int, *mut c_int))(self.layout, 1, at as c_int, 0, if way == Way::Left { -1 } else { 1 }, &mut to, &mut after) }; Ok(()) })();
                if to < 0 { 0 } else if to == c_int::MAX { self.text.len() } else { self.on(to, after) }
            }
            Way::WordLeft => self.places().iter().filter(|p| p.1 && p.0 < at).map(|p| p.0).next_back().unwrap_or(0),
            Way::WordRight => self.places().iter().find(|p| p.2 && p.0 > at).map_or(self.text.len(), |p| p.0),
            Way::Up => if here.y == 0 { 0 } else { self.nearest(here.x, here.y - here.h / 2) },
            Way::Down => if here.y + here.h * 3 / 2 >= self.height() { self.text.len() } else { self.nearest(here.x, here.y + here.h * 3 / 2) },
            Way::Home => self.nearest(0, here.y + here.h / 2),
            Way::End => self.nearest(self.wrap * 2, here.y + here.h / 2),
            Way::Top => 0,
            Way::Bottom => self.text.len(),
        }
    }
    /// The whole text as a picture, with what is marked on a ground of its own.
    pub fn draw(&self, marked: Option<(usize, usize)>, ground: [u8; 3], ink: [u8; 3], on: [u8; 3]) -> R<Words> {
        let (w, h) = (self.wrap, self.height());
        let mut px = [ground[2], ground[1], ground[0], 255].repeat((w * h) as usize);
        unsafe {
            let (c, p) = (&self.lib.cairo, &self.lib.pango);
            if let Some((a, b)) = marked {
                #[repr(C)]
                struct Attr { class: P, start: c_uint, end: c_uint }
                let part = |v: u8| u16::from(v) * 257;
                let list = f!(p, b"pango_attr_list_new", unsafe extern "C" fn() -> P)();
                let attr = f!(p, b"pango_attr_background_new", unsafe extern "C" fn(u16, u16, u16) -> *mut Attr)(part(on[0]), part(on[1]), part(on[2]));
                ((*attr).start, (*attr).end) = (a as c_uint, b as c_uint);
                f!(p, b"pango_attr_list_insert", unsafe extern "C" fn(P, *mut Attr))(list, attr);
                f!(p, b"pango_layout_set_attributes", unsafe extern "C" fn(P, P))(self.layout, list);
                f!(p, b"pango_attr_list_unref", unsafe extern "C" fn(P))(list);
            }
            let surface = f!(c, b"cairo_image_surface_create_for_data", unsafe extern "C" fn(*mut u8, c_int, c_int, c_int, c_int) -> P)(px.as_mut_ptr(), 1, w, h, w * 4);
            let cr = f!(c, b"cairo_create", unsafe extern "C" fn(P) -> P)(surface);
            let part = |c: u8| f64::from(c) / 255.0;
            f!(c, b"cairo_set_source_rgb", unsafe extern "C" fn(P, c_double, c_double, c_double))(cr, part(ink[0]), part(ink[1]), part(ink[2]));
            f!(self.lib.pc, b"pango_cairo_show_layout", unsafe extern "C" fn(P, P))(cr, self.layout);
            f!(c, b"cairo_surface_flush", unsafe extern "C" fn(P))(surface);
            f!(c, b"cairo_destroy", unsafe extern "C" fn(P))(cr);
            f!(c, b"cairo_surface_destroy", unsafe extern "C" fn(P))(surface);
        }
        Ok(Words { w, h, px })
    }
}
impl Drop for Laid {
    fn drop(&mut self) {
        let _ = (|| -> R<()> { unsafe {
            f!(self.lib.gobject, b"g_object_unref", unsafe extern "C" fn(P))(self.layout);
            f!(self.lib.cairo, b"cairo_destroy", unsafe extern "C" fn(P))(self.cr);
            f!(self.lib.cairo, b"cairo_surface_destroy", unsafe extern "C" fn(P))(self.surface);
            Ok(())
        } })();
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn with(t: &str, at: usize) -> Field { let mut f = Field::new(500); f.write(t, false); f.put(at, false); f }
    fn laid(f: &Field, wrap: i32) -> Option<Laid> { Laid::new(f.text(), 20.0, wrap).ok() } // None: no drawing libraries here
    #[test]
    fn writing_goes_where_the_cursor_is() {
        let mut f = with("Ann Smith", 3);
        f.write("a", true); assert_eq!(f.text(), "Anna Smith");
        f.put(5, false); f.put(10, true); assert_eq!(f.copied(), Some("Smith"));
        f.write("Lee", true); assert_eq!((f.text(), f.at()), ("Anna Lee", 8));
        f.undo(false); assert_eq!(f.text(), "Anna Smith"); f.undo(false); f.undo(true); assert_eq!(f.text(), "Anna Smith"); f.undo(true); assert_eq!(f.text(), "Anna Lee");
        let mut f = Field::new(4); f.write("abcdef\t", true); f.write("g", true); assert_eq!(f.text(), "abcd"); f.all(); f.write("xy\nz", false); assert_eq!(f.text(), "xy\nz");
    }
    #[test]
    fn steps_are_whole_letters_and_whole_words_in_any_script() {
        // an accent of its own, a family of several signs, Japanese
        for (t, letters) in [("one two", 7), ("e\u{301}te\u{301}", 3), ("a\u{1f468}\u{200d}\u{1f469}\u{200d}\u{1f467}b", 3), ("\u{65e5}\u{672c}\u{8a9e}", 3)] {
            let mut f = with(t, 0); let Some(l) = laid(&f, 900) else { return };
            for _ in 0..letters { assert!(f.at() < t.len(), "{t}"); f.go(&l, Way::Right, false) }
            assert_eq!(f.at(), t.len(), "{t}");
            for _ in 0..letters { assert!(f.at() > 0, "{t}"); f.go(&l, Way::Left, false) }
            assert_eq!(f.at(), 0, "{t}");
        }
        let mut f = with("one two, three", 14); let Some(l) = laid(&f, 900) else { return };
        f.go(&l, Way::WordLeft, false); assert_eq!(f.at(), 9); f.go(&l, Way::WordLeft, true); assert_eq!(f.copied(), Some("two, "));
        f.go(&l, Way::Right, false); assert_eq!((f.at(), f.marked()), (9, None)); f.word(&l, 5); assert_eq!(f.copied(), Some("two"));
        f.erase(&l, Way::Left); assert_eq!(f.text(), "one , three");
    }
    #[test]
    fn a_click_and_the_arrows_find_their_place_on_lines_that_are_broken() {
        let mut f = with(&"word ".repeat(30), 0); let Some(l) = laid(&f, 200) else { return };
        let lines = l.height() / l.cursor(0).h; assert!(lines > 3);
        for at in 0..=f.text().len() { let c = l.cursor(at); let to = l.nearest(c.x, c.y + c.h / 2); assert!(l.cursor(to).y == c.y && (l.cursor(to).x - c.x).abs() <= 1, "{at} {to}"); }
        f.go(&l, Way::Down, false); let c = l.cursor(f.at()); assert!(c.y > 0 && c.x < 5);
        f.go(&l, Way::End, false); let e = l.cursor(f.at()); assert!(e.y == c.y && e.x > 100);
        f.go(&l, Way::Home, false); assert_eq!(l.cursor(f.at()).x, 0); f.go(&l, Way::Up, false); assert_eq!(f.at(), 0);
        for _ in 0..lines { f.go(&l, Way::Down, false) } assert_eq!(f.at(), f.text().len());
    }
}
