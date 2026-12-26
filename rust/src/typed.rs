//! What the person types into a window of our own: their layout, AltGr and dead keys included. libxkbcommon does the reading.
use std::ffi::{c_char, c_int, c_void, CString};
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _};
use crate::x::X;

type P = *mut c_void;
#[repr(C)]
struct Names { rules: *const c_char, model: *const c_char, layout: *const c_char, variant: *const c_char, options: *const c_char }

pub enum Key { Text(String), Enter, Back, Paste, Nothing }

pub struct Reader { lib: libloading::Library, state: P, compose: P }

impl Reader {
    /// None when the library or the layout cannot be had: then there is no field to type in.
    pub fn new(s: &X) -> Option<Reader> {
        let atom = s.atom("_XKB_RULES_NAMES").ok()?;
        let r = s.c.get_property(false, s.root, atom, AtomEnum::STRING, 0, 1024).ok()?.reply().ok()?;
        let mut parts = r.value.split(|b| *b == 0).map(|p| CString::new(p).unwrap_or_default());
        let mut part = || parts.next().unwrap_or_default();
        let (rules, model, layout, variant, options) = (part(), part(), part(), part(), part());
        unsafe {
            let lib = libloading::Library::new("libxkbcommon.so.0").ok()?;
            macro_rules! f { ($n:literal, $t:ty) => { *lib.get::<$t>($n).ok()? } }
            let context = f!(b"xkb_context_new", unsafe extern "C" fn(c_int) -> P)(0);
            if context.is_null() { return None }
            let names = Names { rules: rules.as_ptr(), model: model.as_ptr(), layout: layout.as_ptr(), variant: variant.as_ptr(), options: options.as_ptr() };
            let map = f!(b"xkb_keymap_new_from_names", unsafe extern "C" fn(P, *const Names, c_int) -> P)(context, &names, 0);
            if map.is_null() { return None }
            let state = f!(b"xkb_state_new", unsafe extern "C" fn(P) -> P)(map);
            if state.is_null() { return None }
            // dead keys: without a table for them the letters still come
            let locale = ["LC_ALL", "LC_CTYPE", "LANG"].iter().filter_map(|v| std::env::var(v).ok()).find(|v| !v.is_empty()).unwrap_or_else(|| "C.UTF-8".into());
            let locale = CString::new(locale).ok()?;
            let table = f!(b"xkb_compose_table_new_from_locale", unsafe extern "C" fn(P, *const c_char, c_int) -> P)(context, locale.as_ptr(), 0);
            let compose = if table.is_null() { table } else { f!(b"xkb_compose_state_new", unsafe extern "C" fn(P, c_int) -> P)(table, 0) };
            Some(Reader { lib, state, compose })
        }
    }

    /// `mods`: held, latched and locked, as the event has them; `group`: the layout in use.
    pub fn key(&self, code: u32, mods: (u32, u32, u32), group: u32) -> Key {
        const CONTROL: u32 = 4;
        const ALT: u32 = 8;
        const SUPER: u32 = 64;
        unsafe {
            macro_rules! f { ($n:literal, $t:ty) => { match self.lib.get::<$t>($n) { Ok(f) => *f, Err(_) => return Key::Nothing } } }
            f!(b"xkb_state_update_mask", unsafe extern "C" fn(P, u32, u32, u32, u32, u32, u32) -> c_int)(self.state, mods.0, mods.1, mods.2, 0, 0, group);
            let sym = f!(b"xkb_state_key_get_one_sym", unsafe extern "C" fn(P, u32) -> u32)(self.state, code);
            let held = mods.0 | mods.1;
            match sym {
                0xff0d | 0xff8d => return Key::Enter,
                0xff08 => return Key::Back,
                0x76 | 0x56 if held & CONTROL != 0 => return Key::Paste,
                _ => {}
            }
            if held & (CONTROL | ALT | SUPER) != 0 { return Key::Nothing }
            let mut buf = [0u8; 64];
            if !self.compose.is_null() {
                f!(b"xkb_compose_state_feed", unsafe extern "C" fn(P, u32) -> c_int)(self.compose, sym);
                match f!(b"xkb_compose_state_get_status", unsafe extern "C" fn(P) -> c_int)(self.compose) {
                    1 | 3 => return Key::Nothing,
                    2 => {
                        let n = f!(b"xkb_compose_state_get_utf8", unsafe extern "C" fn(P, *mut u8, usize) -> c_int)(self.compose, buf.as_mut_ptr(), buf.len());
                        return text(&buf, n)
                    }
                    _ => {}
                }
            }
            let n = f!(b"xkb_state_key_get_utf8", unsafe extern "C" fn(P, u32, *mut u8, usize) -> c_int)(self.state, code, buf.as_mut_ptr(), buf.len());
            text(&buf, n)
        }
    }
}

fn text(buf: &[u8], n: c_int) -> Key {
    let t: String = String::from_utf8_lossy(&buf[..(n.max(0) as usize).min(buf.len())]).chars().filter(|c| !c.is_control()).collect();
    if t.is_empty() { Key::Nothing } else { Key::Text(t) }
}
