//! Accessibility through the system's libatspi, loaded at run time so everything else works without it.
use crate::error::{Fail, R};
use std::ffi::CStr;
use std::os::raw::{c_char, c_int, c_void};

type O = *mut c_void;
pub static CUT_SAID: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
type E = *mut c_void;
#[repr(C)]
struct CRect { x: c_int, y: c_int, w: c_int, h: c_int }

pub struct A11y {
    desktop: unsafe extern "C" fn(c_int) -> O,
    count: unsafe extern "C" fn(O, E) -> c_int,
    child: unsafe extern "C" fn(O, c_int, E) -> O,
    name: unsafe extern "C" fn(O, E) -> *mut c_char,
    describe: unsafe extern "C" fn(O, E) -> *mut c_char,
    role: unsafe extern "C" fn(O, E) -> *mut c_char,
    pid: unsafe extern "C" fn(O, E) -> u32,
    states: unsafe extern "C" fn(O) -> O,
    has: unsafe extern "C" fn(O, c_int) -> c_int,
    component: unsafe extern "C" fn(O) -> O,
    extents: unsafe extern "C" fn(O, c_int, E) -> *mut CRect,
    text_iface: unsafe extern "C" fn(O) -> O,
    chars: unsafe extern "C" fn(O, E) -> c_int,
    text: unsafe extern "C" fn(O, c_int, c_int, E) -> *mut c_char,
    action_iface: unsafe extern "C" fn(O) -> O,
    n_actions: unsafe extern "C" fn(O, E) -> c_int,
    action_name: unsafe extern "C" fn(O, c_int, E) -> *mut c_char,
    edit_iface: unsafe extern "C" fn(O) -> O,
    set_contents: unsafe extern "C" fn(O, *const c_char, E) -> c_int,
    value_iface: unsafe extern "C" fn(O) -> O,
    set_value: unsafe extern "C" fn(O, f64, E) -> c_int,
    get_value: unsafe extern "C" fn(O, E) -> f64,
    act: unsafe extern "C" fn(O, c_int, E) -> c_int,
    relations: unsafe extern "C" fn(O, E) -> *mut GArray,
    rel_type: unsafe extern "C" fn(O) -> c_int,
    rel_target: unsafe extern "C" fn(O, c_int) -> O,
    scroll_to: unsafe extern "C" fn(O, c_int, E) -> c_int, grab_focus: unsafe extern "C" fn(O, E) -> c_int,
    parent: unsafe extern "C" fn(O, E) -> O,
    toolkit: unsafe extern "C" fn(O, E) -> *mut c_char,
    max_value: unsafe extern "C" fn(O, E) -> f64,
    min_value: unsafe extern "C" fn(O, E) -> f64,
    forget: unsafe extern "C" fn(O),
    unref: unsafe extern "C" fn(O),
    hit: unsafe extern "C" fn(O, c_int, c_int, c_int, E) -> O,
    caret: unsafe extern "C" fn(O, E) -> c_int,
    set_caret: unsafe extern "C" fn(O, c_int, E) -> c_int,
    letter: unsafe extern "C" fn(O, c_int, c_int, E) -> *mut CRect,
    chosen: unsafe extern "C" fn(O, c_int, E) -> *mut CRange,
    choose: unsafe extern "C" fn(O, c_int, c_int, c_int, E) -> c_int, choose_more: unsafe extern "C" fn(O, c_int, c_int, E) -> c_int,
    show_part: unsafe extern "C" fn(O, c_int, c_int, c_int, E) -> c_int,
    selections: unsafe extern "C" fn(O, E) -> c_int,
    picks: unsafe extern "C" fn(O) -> O,
    picked: unsafe extern "C" fn(O, c_int, E) -> O,
    insert: unsafe extern "C" fn(O, c_int, *const c_char, c_int, E) -> c_int,
    key_binding: unsafe extern "C" fn(O, c_int, E) -> *mut c_char,
    attributes: unsafe extern "C" fn(O, E) -> *mut GArray,
    listener_new: unsafe extern "C" fn(unsafe extern "C" fn(*mut Event, *mut c_void), *mut c_void, *mut c_void) -> O,
    listen: unsafe extern "C" fn(O, *const c_char, E) -> c_int,
    iterate: unsafe extern "C" fn(*mut c_void, c_int) -> c_int,
    /// also walk controls that are not on screen (scrolled out of view)
    pub include_hidden: std::cell::Cell<bool>,
    /// The places last read were added up from those inside the window, which can be off: see `places`.
    pub added_up: std::cell::Cell<bool>,
    /// How long reading may take, in ms, when it is to be quick; and whether it then left something out.
    hurry: std::cell::Cell<Option<u64>>,
    unread: std::cell::Cell<bool>,
    // never unloaded: GLib types stay registered, and loading it a second time would crash
    _lib: std::mem::ManuallyDrop<libloading::Library>,
}

pub const BUSY: c_int = 3;
pub const CHECKED: c_int = 4;
pub const FOCUSED: c_int = 12;
pub const EDITABLE: c_int = 7;
pub const MODAL: c_int = 16;
pub const MULTI_LINE: c_int = 17;
pub const SELECTED: c_int = 23;
pub const SENSITIVE: c_int = 24;
pub const SHOWING: c_int = 25;
const HORIZONTAL: c_int = 14;
const VERTICAL: c_int = 29;
const VISIBLE: c_int = 30;
#[repr(C)]
struct CRange { from: c_int, to: c_int }
#[repr(C)]
struct GArray { data: *mut O, len: u32 }
#[repr(C)]
pub struct Event { kind: *const c_char, source: O }
static EVENTS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
static WATCHED_PID: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
static PID_OF: std::sync::OnceLock<unsafe extern "C" fn(O, E) -> u32> = std::sync::OnceLock::new();
unsafe extern "C" fn on_event(event: *mut Event, _: *mut c_void) {
    use std::sync::atomic::Ordering::Relaxed;
    if event.is_null() || (*event).source.is_null() { return }
    if PID_OF.get().map(|pid| pid((*event).source, std::ptr::null_mut()) == WATCHED_PID.load(Relaxed)).unwrap_or(false) { EVENTS.fetch_add(1, Relaxed); }
}

#[derive(Clone)]
pub struct Node { pub obj: O, pub depth: usize, pub role: String, pub name: String, pub rect: (i32, i32, i32, i32) }

unsafe fn take(p: *mut c_char) -> String {
    if p.is_null() { return String::new() }
    let s = CStr::from_ptr(p).to_string_lossy().into_owned();
    libc::free(p as *mut c_void);
    s
}

pub fn setting_on() -> Option<bool> {
    let o = std::process::Command::new("gsettings").args(["get", "org.gnome.desktop.interface", "toolkit-accessibility"]).output().ok()?;
    Some(String::from_utf8_lossy(&o.stdout).trim() == "true")
}

impl A11y {
    pub fn load() -> R<A11y> {
        hold();
        A11y::open()
    }
    fn open() -> R<A11y> {
        let missing = |e: String| Fail::new("A11Y_LIBRARY_MISSING", "the accessibility library is not available, so `tree` and `press` cannot run")
            .found(e)
            .next("everything else works: use `shot` to see the window and `click` to act")
            .next("to enable tree/press the user can run: sudo apt install libatspi2.0-0t64 at-spi2-core");
        unsafe {
            let lib = libloading::Library::new("libatspi.so.0").map_err(|e| missing(e.to_string()))?;
            macro_rules! f { ($n:expr) => { *lib.get($n).map_err(|e| missing(e.to_string()))? } }
            hush_refusal();
            let init: unsafe extern "C" fn() -> c_int = f!(b"atspi_init");
            let timeout: unsafe extern "C" fn(c_int, c_int) = f!(b"atspi_set_timeout");
            let a = A11y {
                desktop: f!(b"atspi_get_desktop"), count: f!(b"atspi_accessible_get_child_count"),
                child: f!(b"atspi_accessible_get_child_at_index"), describe: f!(b"atspi_accessible_get_description"), name: f!(b"atspi_accessible_get_name"),
                role: f!(b"atspi_accessible_get_role_name"), pid: f!(b"atspi_accessible_get_process_id"),
                states: f!(b"atspi_accessible_get_state_set"), has: f!(b"atspi_state_set_contains"),
                component: f!(b"atspi_accessible_get_component_iface"), extents: f!(b"atspi_component_get_extents"),
                text_iface: f!(b"atspi_accessible_get_text_iface"), chars: f!(b"atspi_text_get_character_count"),
                text: f!(b"atspi_text_get_text"), action_iface: f!(b"atspi_accessible_get_action_iface"),
                act: f!(b"atspi_action_do_action"),
                n_actions: f!(b"atspi_action_get_n_actions"), action_name: f!(b"atspi_action_get_action_name"),
                edit_iface: f!(b"atspi_accessible_get_editable_text_iface"), set_contents: f!(b"atspi_editable_text_set_text_contents"),
                value_iface: f!(b"atspi_accessible_get_value_iface"), set_value: f!(b"atspi_value_set_current_value"),
                get_value: f!(b"atspi_value_get_current_value"),
                relations: f!(b"atspi_accessible_get_relation_set"), rel_type: f!(b"atspi_relation_get_relation_type"),
                rel_target: f!(b"atspi_relation_get_target"), scroll_to: f!(b"atspi_component_scroll_to"), grab_focus: f!(b"atspi_component_grab_focus"),
                toolkit: f!(b"atspi_accessible_get_toolkit_name"), parent: f!(b"atspi_accessible_get_parent"), max_value: f!(b"atspi_value_get_maximum_value"),
                min_value: f!(b"atspi_value_get_minimum_value"), listener_new: f!(b"atspi_event_listener_new"),
                listen: f!(b"atspi_event_listener_register"), iterate: f!(b"g_main_context_iteration"),
                forget: f!(b"atspi_accessible_clear_cache"), unref: f!(b"g_object_unref"), hit: f!(b"atspi_component_get_accessible_at_point"),
                caret: f!(b"atspi_text_get_caret_offset"), set_caret: f!(b"atspi_text_set_caret_offset"),
                letter: f!(b"atspi_text_get_character_extents"), chosen: f!(b"atspi_text_get_selection"),
                choose: f!(b"atspi_text_set_selection"), choose_more: f!(b"atspi_text_add_selection"), show_part: f!(b"atspi_text_scroll_substring_to"),
                picks: f!(b"atspi_accessible_get_selection_iface"), picked: f!(b"atspi_selection_get_selected_child"),
                selections: f!(b"atspi_text_get_n_selections"), insert: f!(b"atspi_editable_text_insert_text"),
                key_binding: f!(b"atspi_action_get_key_binding"), attributes: f!(b"atspi_accessible_get_attributes_as_array"),
                include_hidden: Default::default(), added_up: Default::default(), hurry: Default::default(), unread: Default::default(), _lib: std::mem::ManuallyDrop::new(lib),
            };
            if init() > 1 { return Err(missing("atspi_init failed: the accessibility bus is not running".into())) }
            timeout(800, 1500);
            Ok(a)
        }
    }
    unsafe fn children(&self, n: O) -> Vec<O> {
        (0..(self.count)(n, std::ptr::null_mut()).clamp(0, 300))
            .map(|i| (self.child)(n, i, std::ptr::null_mut())).filter(|c| !c.is_null()).collect()
    }
    /// The same asked anew, as the library remembers what it was told.
    pub fn has_state_now(&self, n: O, s: c_int) -> bool { unsafe { (self.forget)(n) }; self.has_state(n, s) }
    pub fn has_state(&self, n: O, s: c_int) -> bool {
        unsafe {
            let set = (self.states)(n);
            if set.is_null() { return false }
            let has = (self.has)(set, s) != 0;
            (self.unref)(set); // ours to free, and the recorder asks for a great many
            has
        }
    }
    fn rect(&self, n: O) -> (i32, i32, i32, i32) { self.extents_in(n, 0) }
    /// kind 0 = screen coordinates, 1 = window coordinates
    fn extents_in(&self, n: O, kind: c_int) -> (i32, i32, i32, i32) {
        unsafe {
            let c = (self.component)(n);
            if c.is_null() { return (0, 0, 0, 0) }
            let r = (self.extents)(c, kind, std::ptr::null_mut());
            if r.is_null() { return (0, 0, 0, 0) }
            let v = ((*r).x, (*r).y, (*r).w, (*r).h);
            libc::free(r as *mut c_void);
            v
        }
    }
    /// The accessible top level for an X window: matched by title, else the same process's top level
    /// whose size is closest (dialogs often have an empty or different title). Twins with one title are told
    /// apart by position; `Err` when that cannot be done, since acting on the wrong one would be silent.
    pub fn root(&self, title: &str, pid: u32, (x, y, w, h): (i32, i32, i32, i32)) -> Result<Option<O>, ()> {
        unsafe {
            let d = (self.desktop)(0);
            (self.forget)(d); // the library caches states, and with no main loop running they go stale
            let mut best: Option<(i32, O)> = None;
            let mut twins: Vec<(i32, O)> = vec![];
            // the window's own program first, so that others which have frozen cannot hold this up for long
            let mut apps: Vec<(bool, O)> = self.children(d).into_iter().map(|a| ((self.pid)(a, std::ptr::null_mut()) == pid, a)).collect();
            apps.sort_by_key(|a| !a.0);
            let started = std::time::Instant::now();
            for (mine, app) in apps {
                if !mine && started.elapsed().as_secs() >= 5 { break }
                for top in self.children(app) {
                    let r = self.rect(top);
                    // toolkits report logical or physical pixels
                    let off = (1..=2).map(|k| (r.2 * k - w).abs() + (r.3 * k - h).abs()).min().unwrap_or(i32::MAX);
                    let same_title = !title.is_empty() && take((self.name)(top, std::ptr::null_mut())) == title;
                    if same_title && mine {
                        let away = (1..=2).map(|k| (r.0.saturating_mul(k) - x).saturating_abs().saturating_add((r.1.saturating_mul(k) - y).saturating_abs())).min().unwrap_or(i32::MAX);
                        twins.push((off.saturating_add(away), top));
                        continue;
                    }
                    if !mine && !same_title { continue }
                    let score = if same_title { off / 4 } else { off };
                    if best.map(|b| score < b.0).unwrap_or(true) { best = Some((score, top)) }
                }
            }
            twins.sort_by_key(|t| t.0);
            match twins.as_slice() {
                [] => Ok(best.map(|b| b.1)),
                [one] => Ok(Some(one.1)),
                [first, second, ..] if second.0.saturating_sub(first.0) > 16 => Ok(Some(first.1)),
                _ => Err(()),
            }
        }
    }
    /// A menu that belongs to no window, such as one from a right click: GTK 3 tells of it as a window without a name, in just the place of the menu.
    pub fn free_menu(&self, pid: u32, (x, y, w, h): (i32, i32, i32, i32)) -> Option<O> {
        unsafe {
            let d = (self.desktop)(0);
            (self.forget)(d);
            let near = |a: i32, b: i32| (a - b).abs() <= 4;
            self.children(d).into_iter().filter(|a| (self.pid)(*a, std::ptr::null_mut()) == pid).flat_map(|a| self.children(a))
                .filter(|t| take((self.role)(*t, std::ptr::null_mut())) == "window")
                .find(|t| { let r = self.rect(*t); (1..=2).any(|k| near(r.0.saturating_mul(k), x) && near(r.1.saturating_mul(k), y) && near(r.2.saturating_mul(k), w) && near(r.3.saturating_mul(k), h)) })
        }
    }
    /// Everything showing under `root`, but for no longer than this: (what was found, whether that is all).
    pub fn nodes_within(&self, root: O, content: (i32, i32, i32), ms: u64) -> (Vec<Node>, bool) {
        self.hurry.set(Some(ms)); self.unread.set(false);
        let found = self.nodes(root, content);
        self.hurry.set(None);
        (found, !self.unread.get())
    }
    /// Everything showing under `root`, in reading order, in screen pixels.
    /// `content` is the window without client-side shadows.
    pub fn nodes(&self, root: O, content: (i32, i32, i32)) -> Vec<Node> {
        let (cx, cy, window_width) = content;
        // GTK4 reports every screen position as 0,0: use window positions and add the origin ourselves
        let relative = !self.any_screen_position(root);
        self.added_up.set(relative);
        let (kind, ox, oy) = if relative { (1, cx, cy) } else { (0, 0, 0) };
        let wide = self.extents_in(root, kind).2;
        let k = if wide > 0 { ((window_width as f64 / wide as f64).round() as i32).max(1) } else { 1 };
        let mut out = vec![];
        let mut cut = false;
        let (started, mut last, mut slow) = (std::time::Instant::now(), std::time::Instant::now(), 0);
        let mut stack = vec![(0usize, root, k)];
        while let Some((depth, n, mut k)) = stack.pop() {
            if out.len() >= 4000 { cut = true; break }
            let showing = depth == 0 || self.has_state(n, SHOWING);
            if !showing && !(self.has_state(n, VISIBLE) && (self.include_hidden.get() || unsafe { (self.count)(n, std::ptr::null_mut()) } > 0)) { continue }
            // an app that stops answering costs one timeout per question: give up instead of walking on
            if last.elapsed().as_millis() > 700 { slow += 1 }
            last = std::time::Instant::now();
            if self.hurry.get().is_some_and(|ms| started.elapsed().as_millis() as u64 >= ms) { self.unread.set(true); break }
            if slow >= 3 || started.elapsed().as_secs() >= 20 {
                println!("NOTE this app is answering very slowly, so reading stopped early: what is listed is incomplete");
                break;
            }
            let r = self.extents_in(n, kind);
            // GTK parks what is not shown (other tabs, scrolled-out rows) at the lowest integer
            // a container can carry it while its children are on screen, so keep walking
            let parked = !self.include_hidden.get() && (!showing || depth > 0 && (r.0 < -1_000_000 || r.1 < -1_000_000));
            // Electron reports web content in screen pixels although its frame uses logical ones
            if r.2 > 0 && r.2 * k > window_width * 6 / 5 && unsafe { take((self.role)(n, std::ptr::null_mut())) } == "document web" {
                k = ((window_width as f64 / r.2 as f64).round() as i32).max(1);
            }
            unsafe {
                if !parked { out.push(Node { obj: n, depth, role: take((self.role)(n, std::ptr::null_mut())),
                    name: self.label(n), rect: (ox.saturating_add(r.0.saturating_mul(k)), oy.saturating_add(r.1.saturating_mul(k)), r.2 * k, r.3 * k) }) }
                if (self.count)(n, std::ptr::null_mut()) > 300 || depth >= 40 && (self.count)(n, std::ptr::null_mut()) > 0 { cut = true }
                if depth < 40 { for c in self.children(n).into_iter().rev() { stack.push((depth + 1, c, k)) } }
            }
        }
        if cut && self.hurry.get().is_some() { self.unread.set(true) }
        else if cut && !CUT_SAID.swap(true, std::sync::atomic::Ordering::Relaxed) {
            println!("NOTE this window is too big to read whole: some controls are left out. Use shot, or scroll and read again.");
        }
        out
    }
    /// The control's own name, else the text of the label that points at it.
    unsafe fn label(&self, n: O) -> String {
        let own = take((self.name)(n, std::ptr::null_mut()));
        let role = take((self.role)(n, std::ptr::null_mut()));
        // a list to choose from may go by what is chosen: then its label is its name, and `text` tells the choice
        if !own.is_empty() && role != "combo box" { return own }
        // a button that is only an icon often has its tooltip as its description
        if matches!(role.as_str(), "button" | "push button" | "toggle button" | "check box" | "radio button" | "link") { return take((self.describe)(n, std::ptr::null_mut())).trim().to_string() }
        if !matches!(role.as_str(), "text" | "entry" | "spin button" | "combo box" | "slider" | "list" | "table") { return own }
        let set = (self.relations)(n, std::ptr::null_mut());
        if set.is_null() { return own }
        let mut parts = vec![];
        for i in 0..(*set).len.min(16) as usize {
            let rel = *(*set).data.add(i);
            if (self.rel_type)(rel) != 2 { continue } // labelled-by
            let target = (self.rel_target)(rel, 0);
            if !target.is_null() && take((self.role)(target, std::ptr::null_mut())) != "password text" {
                parts.push(take((self.name)(target, std::ptr::null_mut())));
            }
        }
        parts.retain(|p| !p.is_empty());
        if parts.is_empty() { own } else { parts.join(" ") }
    }
    /// Gives a control the focus, which most toolkits bring into view for it.
    pub fn focus(&self, n: &Node) -> bool {
        unsafe { let c = (self.component)(n.obj); !c.is_null() && { crate::held::mark_shown(); (self.grab_focus)(c, std::ptr::null_mut()) != 0 } }
    }
    /// Ask for a control to be scrolled into view: the toolkit's own request first, else its scroll bars.
    pub fn reveal(&self, n: &Node, view: (i32, i32, i32, i32)) {
        unsafe {
            let c = (self.component)(n.obj);
            if !c.is_null() && (self.scroll_to)(c, 0, std::ptr::null_mut()) != 0 { return }
            for (state, axis) in [(VERTICAL, 1), (HORIZONTAL, 0)] {
                let Some(bar) = self.scroll_bar(n.obj, state) else { continue };
                let value = (self.value_iface)(bar);
                let (min, max) = ((self.min_value)(value, std::ptr::null_mut()), (self.max_value)(value, std::ptr::null_mut()));
                let span = if axis == 1 { view.3 } else { view.2 };
                // GTK gives no position for what is scrolled out, so step along until the control has one
                let mut to = min;
                for _ in 0..80 {
                    let r = self.rect(n.obj);
                    let at = if axis == 1 { r.1 } else { r.0 };
                    if at > -1_000_000 { break }
                    crate::held::mark_shown();
                    (self.set_value)(value, to, std::ptr::null_mut());
                    crate::x::sleep(60);
                    if to >= max { break }
                    to = (to + span as f64 / 4.0).min(max);
                }
                // then centre it; a place that is added up counts from the window, not from the screen
                let inside = self.added_up.get();
                let r = self.extents_in(n.obj, i32::from(inside) as c_int);
                let (at, size) = if axis == 1 { (r.1, r.3) } else { (r.0, r.2) };
                if at <= -1_000_000 { continue }
                let k = (n.rect.2.max(1) / r.2.max(1)).max(1);
                let middle = if axis == 1 { view.3 / 2 + if inside { 0 } else { view.1 } } else { view.2 / 2 + if inside { 0 } else { view.0 } };
                let off = at * k + size * k / 2 - middle;
                if off.abs() > span / 3 {
                    let now = (self.get_value)(value, std::ptr::null_mut());
                    crate::held::mark_shown();
                    let to = (now + (off / k) as f64).clamp(min, max);
                    // in steps that can be followed
                    let steps = if crate::follow::calm() { 15 } else { 1 };
                    for i in 1..=steps {
                        (self.set_value)(value, now + (to - now) * crate::follow::eased(f64::from(i) / f64::from(steps)), std::ptr::null_mut());
                        if i < steps { crate::x::sleep(25); }
                    }
                }
            }
        }
    }
    /// Whether this belongs to the browser itself and not to a page in it, as its address bar does: there it proposes pages the person has visited.
    /// Only a browser's two engines have pages, so their names are the only sign there is. Apps built with them have all their controls in a page.
    pub fn is_browsers_own(&self, n: &Node) -> bool {
        unsafe {
            if !matches!(take((self.toolkit)(n.obj, std::ptr::null_mut())).as_str(), "Chromium" | "Gecko") { return false }
            let mut at = n.obj;
            for _ in 0..200 { at = (self.parent)(at, std::ptr::null_mut()); if at.is_null() { return true } if take((self.role)(at, std::ptr::null_mut())) == "document web" { return false } }
            false
        }
    }
    /// The menus a control stands in, from the outside in, when they are closed: nothing brings it into view until they are opened.
    pub fn closed_menu(&self, n: &Node) -> Option<Vec<String>> {
        let (mut at, mut nearest, mut path) = (n.obj, None, vec![]);
        unsafe {
            for _ in 0..24 {
                at = (self.parent)(at, std::ptr::null_mut());
                if at.is_null() { break }
                if !matches!(take((self.role)(at, std::ptr::null_mut())).as_str(), "menu" | "popup menu") { continue }
                nearest.get_or_insert(at);
                let name = self.label(at);
                if !name.trim().is_empty() && path.first() != Some(&name) { path.insert(0, name) }
            }
        }
        // of a long menu that is open, some of it shows
        nearest.filter(|&m| !self.children_of(m).into_iter().any(|c| self.has_state(c, SHOWING))).map(|_| path)
    }
    fn children_of(&self, n: O) -> Vec<O> { unsafe { self.children(n) } }
    /// The nearest scroll bar of that direction around a control.
    unsafe fn scroll_bar(&self, from: O, direction: c_int) -> Option<O> {
        let mut at = from;
        for _ in 0..24 {
            at = (self.parent)(at, std::ptr::null_mut());
            if at.is_null() { break }
            let hit = self.children(at).into_iter().find(|&c| !(self.value_iface)(c).is_null() && self.has_state(c, direction)
                && take((self.role)(c, std::ptr::null_mut())) == "scroll bar");
            if hit.is_some() { return hit }
        }
        None
    }
    /// (name, key binding, aria key shortcut) of everything under `root`, showing or not.
    pub fn bindings(&self, root: O) -> Vec<(String, String, String)> {
        let (mut out, mut stack, mut visited) = (vec![], vec![(0usize, root)], 0);
        let started = std::time::Instant::now();
        while let Some((depth, n)) = stack.pop() {
            visited += 1;
            if visited > 6000 || started.elapsed().as_secs() >= 15 { println!("NOTE the app is large: the list may be incomplete"); break }
            unsafe {
                let action = (self.action_iface)(n);
                let keys = if action.is_null() { String::new() } else { take((self.key_binding)(action, 0, std::ptr::null_mut())) };
                let mut extra = String::new();
                let attrs = (self.attributes)(n, std::ptr::null_mut());
                if !attrs.is_null() {
                    for i in 0..(*attrs).len.min(40) as usize {
                        let a = CStr::from_ptr(*(*attrs).data.add(i) as *const c_char).to_string_lossy();
                        if let Some(v) = a.strip_prefix("keyshortcuts:") { extra = v.to_string(); }
                    }
                }
                let name = take((self.name)(n, std::ptr::null_mut()));
                if !name.is_empty() || !extra.is_empty() { out.push((name, keys, extra)); }
                if depth < 40 { for c in self.children(n).into_iter().rev() { stack.push((depth + 1, c)) } }
            }
        }
        out
    }
    /// Start counting the app's own change events (dropped by the registry when this process exits).
    pub fn watch(&self, pid: u32) {
        WATCHED_PID.store(pid, std::sync::atomic::Ordering::Relaxed);
        let _ = PID_OF.set(self.pid);
        unsafe {
            let l = (self.listener_new)(on_event, std::ptr::null_mut(), std::ptr::null_mut());
            for kind in [&b"object:children-changed\0"[..], b"object:property-change\0", b"object:state-changed:busy\0", b"object:state-changed:showing\0", b"object:text-changed\0"] {
                (self.listen)(l, kind.as_ptr().cast(), std::ptr::null_mut());
            }
        }
    }
    /// Deliver pending events and say how many the app has sent so far.
    pub fn events(&self) -> u64 {
        unsafe { for _ in 0..200 { if (self.iterate)(std::ptr::null_mut(), 0) == 0 { break } } }
        EVENTS.load(std::sync::atomic::Ordering::Relaxed)
    }
    fn any_screen_position(&self, root: O) -> bool {
        let mut queue = std::collections::VecDeque::from([root]);
        for _ in 0..60 {
            let Some(n) = queue.pop_front() else { break };
            let r = self.rect(n);
            if r.0 != 0 || r.1 != 0 { return true }
            unsafe { queue.extend(self.children(n)) }
        }
        false
    }
    /// What the app says a control is for, often its tooltip: the only name many icon buttons have.
    pub fn description(&self, n: &Node) -> String {
        unsafe { take((self.describe)(n.obj, std::ptr::null_mut())) }.replace(['\u{fffc}', '\n'], " ").trim().to_string()
    }
    /// What a list to choose from shows: its own name, or the first words in it, whichever the toolkit uses.
    /// One of the "key:value" pairs a toolkit adds to a control.
    unsafe fn attribute(&self, n: O, key: &str) -> Option<String> {
        let attrs = (self.attributes)(n, std::ptr::null_mut());
        if attrs.is_null() { return None }
        (0..(*attrs).len.min(60) as usize).find_map(|i| {
            let a = CStr::from_ptr(*(*attrs).data.add(i) as *const c_char).to_string_lossy();
            a.strip_prefix(key)?.strip_prefix(':').map(String::from)
        })
    }
    /// The name of what is chosen in a list, where the app tells that.
    pub fn choice(&self, n: O) -> Option<String> {
        unsafe {
            let list = (self.picks)(n);
            if list.is_null() { return None }
            let one = (self.picked)(list, 0, std::ptr::null_mut());
            if one.is_null() { None } else { Some(take((self.name)(one, std::ptr::null_mut()))).filter(|t| !t.is_empty()) }
        }
    }
    unsafe fn chosen(&self, n: &Node) -> String {
        let own = take((self.name)(n.obj, std::ptr::null_mut()));
        if !own.is_empty() && own != n.name { return own }
        if let Some(one) = self.choice(n.obj) { return one }
        // GTK 4 tells it as an attribute, a browser in the menu inside the list
        if let Some(one) = self.attribute(n.obj, "valuetext").filter(|t| !t.is_empty()) { return one }
        for c in self.children(n.obj).into_iter().take(3) { if let Some(one) = self.choice(c) { return one } }
        let mut inside = std::collections::VecDeque::from(self.children(n.obj));
        for _ in 0..12 {
            let Some(c) = inside.pop_front() else { break };
            let name = take((self.name)(c, std::ptr::null_mut()));
            if take((self.role)(c, std::ptr::null_mut())) == "label" && self.has_state(c, SHOWING) && !name.is_empty() { return name }
            inside.extend(self.children(c));
        }
        String::new()
    }
    /// A box for a password or a card number by its name, although it shows what is in it.
    pub fn secret(&self, n: &Node) -> bool {
        matches!(n.role.as_str(), "text" | "entry" | "spin button") && crate::fill::refuse_secret(&n.name).is_err() && !self.has_state(n.obj, MULTI_LINE)
    }
    /// What it holds or shows, whole. To be shown it goes through `brief::text`.
    pub fn text(&self, n: &Node) -> String {
        if n.role == "password text" || self.secret(n) { return "<hidden>".into() }
        unsafe {
            let i = (self.text_iface)(n.obj);
            if i.is_null() { return if n.role == "combo box" { self.chosen(n) } else { String::new() } }
            let all = (self.chars)(i, std::ptr::null_mut());
            let len = all.clamp(0, 2_000_000);
            if len == 0 { return String::new() }
            let t = take((self.text)(i, 0, len, std::ptr::null_mut()));
            // a list in a web page holds its menu, not words
            if n.role == "combo box" && t.chars().all(|c| c == '\u{fffc}') { return self.chosen(n) }
            t
        }
    }
    /// Where the app says the control is right now, in its own terms: only good for telling whether it moves.
    pub fn place_of(&self, o: O) -> (i32, i32, i32, i32) { self.extents_in(o, 0) }
    pub fn place(&self, n: &Node) -> [(i32, i32, i32, i32); 2] { [self.extents_in(n.obj, 0), self.extents_in(n.obj, 1)] }
    /// The innermost thing at a point of the screen. Asked twice: a browser answers the first time with what it knew, and looks then.
    pub fn at_point(&self, root: O, (x, y): (i32, i32)) -> Option<O> {
        unsafe {
            let c = (self.component)(root);
            if c.is_null() { return None }
            let first = (self.hit)(c, x, y, 0, std::ptr::null_mut());
            if first.is_null() { return None }
            crate::sleep(12);
            Some((self.hit)(c, x, y, 0, std::ptr::null_mut())).filter(|h| !h.is_null() && *h != root)
        }
    }
    /// It and what it lies in, from the inside out.
    fn up(&self, o: O) -> Vec<O> {
        let mut all = vec![o];
        while let Some(p) = all.last().map(|l| unsafe { (self.parent)(*l, std::ptr::null_mut()) }).filter(|p| !p.is_null() && all.len() < 60) { all.push(p) }
        all
    }
    /// Whether it is a part of a web page.
    pub fn in_page(&self, o: O) -> bool { self.up(o).iter().any(|o| unsafe { take((self.role)(*o, std::ptr::null_mut())) }.starts_with("document")) }
    /// Whether one is a part of the other.
    pub fn akin(&self, a: O, b: O) -> bool { a == b || self.up(a).contains(&b) || self.up(b).contains(&a) }
    /// Whether the first belongs to the second as far as a press goes: it takes its very place, as a picture that begins to play under the pointer, or both are parts of
    /// one small thing.
    pub fn beside(&self, a: O, b: O) -> bool {
        let (ra, rb) = (self.extents_in(a, 0), self.extents_in(b, 0));
        let area = |r: (i32, i32, i32, i32)| i64::from(r.2.max(0)) * i64::from(r.3.max(0));
        let both = area((0, 0, (ra.0 + ra.2).min(rb.0 + rb.2) - ra.0.max(rb.0), (ra.1 + ra.3).min(rb.1 + rb.3) - ra.1.max(rb.1)));
        if area(rb) == 0 { return false }
        if both * 10 > (area(ra) + area(rb) - both) * 6 { return true }
        let of_a = self.up(a);
        self.up(b).iter().skip(1).take(3).find(|p| of_a.contains(p)).is_some_and(|p| area(self.extents_in(*p, 0)) <= area(rb) * 6)
    }
    /// What it is, for a person or an agent: the nearest thing round it that has a name.
    pub fn words_of(&self, o: O) -> String {
        let named = |o: &O| unsafe { (take((self.role)(*o, std::ptr::null_mut())), take((self.name)(*o, std::ptr::null_mut()))) };
        let all: Vec<(String, String)> = self.up(o).iter().take(6).map(named).collect();
        let pick = all.iter().find(|(r, n)| !n.trim().is_empty() && matches!(r.as_str(), "button" | "push button" | "link" | "dialog" | "alert")).or_else(|| all.iter().find(|(_, n)| !n.trim().is_empty())).or(all.first());
        pick.map(|(r, n)| if n.trim().is_empty() { r.clone() } else { format!("{r} {:?}", crate::brief::name(n.trim(), 60)) }).unwrap_or_default()
    }
    /// The last few characters before the cursor, without reading the rest. None when the field does not tell.
    pub fn before_caret(&self, n: &Node, many: i32) -> Option<String> {
        unsafe {
            let t = (self.text_iface)(n.obj);
            if t.is_null() { return None }
            let c = (self.caret)(t, std::ptr::null_mut());
            if c < 0 { return None }
            if c == 0 { return Some(String::new()) }
            Some(take((self.text)(t, (c - many).max(0), c, std::ptr::null_mut())))
        }
    }
    /// How many characters a field holds, without reading them.
    pub fn length(&self, n: &Node) -> Option<i32> { unsafe { let i = (self.text_iface)(n.obj); (!i.is_null()).then(|| (self.chars)(i, std::ptr::null_mut())) } }
    pub fn actionable(&self, n: &Node) -> bool { unsafe { !(self.action_iface)(n.obj).is_null() } }
    pub fn do_action(&self, n: &Node, index: usize) -> bool {
        crate::held::mark_sent();
        unsafe { let a = (self.action_iface)(n.obj); !a.is_null() && (self.act)(a, index as c_int, std::ptr::null_mut()) != 0 }
    }
    pub fn actions(&self, n: &Node) -> Vec<String> {
        unsafe {
            let a = (self.action_iface)(n.obj);
            if a.is_null() { return vec![] }
            (0..(self.n_actions)(a, std::ptr::null_mut()).clamp(0, 20)).map(|i| take((self.action_name)(a, i, std::ptr::null_mut()))).collect()
        }
    }
    /// The whole text of a field, including what rich editors keep in child elements.
    pub fn field_text(&self, obj: O) -> Option<String> {
        unsafe {
            let i = (self.text_iface)(obj);
            let own = if i.is_null() { None } else {
                let len = (self.chars)(i, std::ptr::null_mut()).clamp(0, 2_000_000);
                Some(if len == 0 { String::new() } else { take((self.text)(i, 0, len, std::ptr::null_mut())) })
            };
            match own {
                Some(t) if !t.contains('\u{fffc}') => Some(t),
                None => None,
                Some(_) => Some(self.children(obj).into_iter().filter_map(|c| self.field_text(c)).collect::<Vec<_>>().join("\n")),
            }
        }
    }
    pub fn settable(&self, n: &Node) -> Option<bool> {
        unsafe {
            if !(self.edit_iface)(n.obj).is_null() { Some(true) } else if !(self.value_iface)(n.obj).is_null() { Some(false) } else { None }
        }
    }
    /// The text of just this, in which places are counted: without what it keeps in parts of its own, each of which stands in it as one sign.
    pub fn own_text(&self, n: &Node) -> Option<String> {
        unsafe {
            let i = (self.text_iface)(n.obj);
            if i.is_null() { return None }
            let len = (self.chars)(i, std::ptr::null_mut()).clamp(0, 2_000_000);
            Some(if len == 0 { String::new() } else { take((self.text)(i, 0, len, std::ptr::null_mut())) })
        }
    }
    /// Where one character is. kind 0 = screen coordinates, 1 = window coordinates
    pub fn letter_at(&self, n: &Node, at: i32, kind: c_int) -> Option<(i32, i32, i32, i32)> {
        unsafe {
            let t = (self.text_iface)(n.obj);
            if t.is_null() { return None }
            let r = (self.letter)(t, at, kind, std::ptr::null_mut());
            if r.is_null() { return None }
            let v = ((*r).x, (*r).y, (*r).w, (*r).h);
            libc::free(r as *mut c_void);
            Some(v)
        }
    }
    /// What is marked in a text; the cursor twice when nothing is. None when it does not tell.
    pub fn selection(&self, n: &Node) -> Option<(i32, i32)> {
        unsafe {
            let t = (self.text_iface)(n.obj);
            if t.is_null() { return None }
            if (self.selections)(t, std::ptr::null_mut()) > 0 {
                let r = (self.chosen)(t, 0, std::ptr::null_mut());
                if !r.is_null() { let v = ((*r).from.min((*r).to), (*r).from.max((*r).to)); libc::free(r as *mut c_void); if v.0 != v.1 { return Some(v) } }
            }
            self.has_state(n.obj, EDITABLE).then(|| self.caret(n)).flatten().map(|c| (c, c))
        }
    }
    /// Marks it from outside, without mouse or keys.
    pub fn mark(&self, n: &Node, from: i32, to: i32) -> bool {
        unsafe {
            let t = (self.text_iface)(n.obj);
            !t.is_null() && ((self.selections)(t, std::ptr::null_mut()) > 0 && (self.choose)(t, 0, from, to, std::ptr::null_mut()) != 0 || (self.choose_more)(t, from, to, std::ptr::null_mut()) != 0)
        }
    }
    /// Asks the app to scroll so that this part of a text shows.
    pub fn show_text(&self, n: &Node, from: i32, to: i32) { unsafe { let t = (self.text_iface)(n.obj); if !t.is_null() { (self.show_part)(t, from, to, 6, std::ptr::null_mut()); } } }
    /// Whether a press on it goes somewhere: it is a link or a button, or a part of one.
    pub fn in_link(&self, o: O) -> bool { self.up(o).iter().take(5).any(|p| matches!(unsafe { take((self.role)(*p, std::ptr::null_mut())) }.as_str(), "link" | "button" | "push button" | "menu item")) }
    /// Where the text cursor stands in a field, and setting it there again.
    pub fn caret(&self, n: &Node) -> Option<i32> { unsafe { let t = (self.text_iface)(n.obj); (!t.is_null()).then(|| (self.caret)(t, std::ptr::null_mut())).filter(|c| *c >= 0) } }
    /// The cursor to this spot with nothing selected: many fields select all they hold when they get the cursor, and the next letter would take its place.
    /// False when it is not known to be so.
    pub fn stand_at(&self, n: &Node, at: i32) -> bool {
        let picked = || unsafe { let t = (self.text_iface)(n.obj); !t.is_null() && (self.selections)(t, std::ptr::null_mut()) > 0 };
        for _ in 0..4 {
            if self.caret(n) == Some(at) && !picked() { return true }
            // a field that has it there already does nothing, and keeps what is selected
            if self.caret(n) == Some(at) { self.put_caret(n, if at > 0 { at - 1 } else { 1 }); }
            self.put_caret(n, at);
            crate::sleep(40);
        }
        self.caret(n) == Some(at) && !picked()
    }
    pub fn put_caret(&self, n: &Node, at: i32) -> bool { unsafe { let t = (self.text_iface)(n.obj); !t.is_null() && (self.set_caret)(t, at, std::ptr::null_mut()) != 0 } }
    /// Put text in at the caret without any key events. False when this field cannot take it that way:
    /// read-only, or with a selection (keys would replace it, an insert would not).
    pub fn insert_at_caret(&self, n: &Node, text: &str) -> bool {
        let Ok(c) = std::ffi::CString::new(text) else { return false };
        if !self.has_state(n.obj, EDITABLE) { return false }
        unsafe {
            let (t, e) = ((self.text_iface)(n.obj), (self.edit_iface)(n.obj));
            if t.is_null() || e.is_null() || (self.selections)(t, std::ptr::null_mut()) > 0 { return false }
            let at = (self.caret)(t, std::ptr::null_mut());
            if at < 0 { return false }
            crate::held::mark_sent();
            if (self.insert)(e, at, c.as_ptr(), text.len() as c_int, std::ptr::null_mut()) == 0 { return false }
            (self.set_caret)(t, at + text.chars().count() as c_int, std::ptr::null_mut());
            true
        }
    }
    pub fn set_text(&self, n: &Node, value: &str) -> bool {
        let Ok(c) = std::ffi::CString::new(value) else { return false };
        crate::held::mark_sent();
        unsafe { let i = (self.edit_iface)(n.obj); !i.is_null() && (self.set_contents)(i, c.as_ptr(), std::ptr::null_mut()) != 0 }
    }
    pub fn set_number(&self, n: &Node, value: f64) -> bool {
        crate::held::mark_sent();
        unsafe { let i = (self.value_iface)(n.obj); !i.is_null() && (self.set_value)(i, value, std::ptr::null_mut()) != 0 }
    }
    pub fn number(&self, n: &Node) -> f64 {
        unsafe { let i = (self.value_iface)(n.obj); if i.is_null() { f64::NAN } else { (self.get_value)(i, std::ptr::null_mut()) } }
    }
    /// How far along it is, from 0 to 1.
    pub fn part(&self, n: &Node) -> Option<f64> {
        unsafe {
            let i = (self.value_iface)(n.obj); if i.is_null() { return None }
            let (v, min, max) = ((self.get_value)(i, std::ptr::null_mut()), (self.min_value)(i, std::ptr::null_mut()), (self.max_value)(i, std::ptr::null_mut()));
            (max > min).then(|| (v - min) / (max - min))
        }
    }
    pub fn apps(&self) -> Vec<String> {
        unsafe { self.children((self.desktop)(0)).into_iter().map(|a| take((self.name)(a, std::ptr::null_mut()))).collect() }
    }
}

/// GTK 3 can crash (in gtk_main_do_event) when a key arrives while an accessibility client is coming or going, and
/// each command here is such a client. So one more stays connected while this tool is being used, and then the
/// apps' list of listeners never empties under their feet.
const HOLD_SECONDS: f64 = 600.0;

fn hold() {
    use std::os::fd::AsRawFd;
    let dir = crate::glow::dir();
    if crate::glow::stamp("a11y.until", HOLD_SECONDS).is_err() { return }
    let Ok(lock) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("a11y.lock")) else { return };
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 { return } // one is there
    drop(lock);
    let ready = dir.join("a11y.ready");
    let _ = std::fs::remove_file(&ready);
    let Ok(exe) = std::env::current_exe() else { return };
    let null = std::process::Stdio::null;
    let Ok(mut child) = std::process::Command::new(exe).arg("__a11y").stdin(null()).stdout(null()).stderr(null()).spawn() else { return };
    // it has to be listening before this process starts to read
    for _ in 0..100 {
        if ready.exists() || matches!(child.try_wait(), Ok(Some(_))) { return }
        crate::x::sleep(20);
    }
}

/// The `__a11y` process: listens to one rare event until the tool has been idle for a while or the screen is gone.
pub fn keep_listening() -> R<()> {
    use std::os::fd::AsRawFd;
    use x11rb::protocol::xproto::ConnectionExt as _;
    let dir = crate::glow::dir();
    let Ok(lock) = std::fs::OpenOptions::new().create(true).append(true).open(dir.join("a11y.lock")) else { return Ok(()) };
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 { return Ok(()) }
    unsafe { libc::setsid() };
    let screen = crate::x::X::open()?;
    let ax = A11y::open()?;
    unsafe {
        let listener = (ax.listener_new)(on_event, std::ptr::null_mut(), std::ptr::null_mut());
        (ax.listen)(listener, b"window:activate\0".as_ptr().cast(), std::ptr::null_mut());
    }
    ax.apps();
    let _ = std::fs::write(dir.join("a11y.ready"), "");
    while crate::glow::running("a11y.until") && screen.c.get_input_focus().ok().and_then(|c| c.reply().ok()).is_some() {
        ax.events();
        crate::x::sleep(200);
    }
    Ok(())
}

/// libatspi opens a private connection into every app it reads, and the app never closes its end when we
/// exit (3 files each time). After about 340 reads a desktop hits its open-file limit and the session dies.
/// This takes the place of libdbus's function for libatspi only to refuse those, so reading goes over the
/// shared accessibility bus. Exported to shared libraries by build.rs.
#[no_mangle]
pub unsafe extern "C" fn dbus_connection_open_private(address: *const c_char, error: *mut c_void) -> *mut c_void {
    if !address.is_null() && std::ffi::CStr::from_ptr(address).to_bytes().windows(9).any(|w| w == b"/at-spi2-") {
        // the caller reads the reason, so a refusal has to carry one
        let set = sym(b"dbus_set_error_const\0");
        if !set.is_null() && !error.is_null() {
            let set: unsafe extern "C" fn(*mut c_void, *const c_char, *const c_char) = std::mem::transmute(set);
            set(error, b"org.freedesktop.DBus.Error.FileNotFound\0".as_ptr().cast(), b"direct app connections are not used\0".as_ptr().cast());
        }
        return std::ptr::null_mut();
    }
    let real = sym(b"dbus_connection_open_private\0");
    if real.is_null() { return std::ptr::null_mut() }
    let real: unsafe extern "C" fn(*const c_char, *mut c_void) -> *mut c_void = std::mem::transmute(real);
    real(address, error)
}

unsafe fn sym(name: &[u8]) -> *mut c_void {
    let lib = libc::dlopen(b"libdbus-1.so.3\0".as_ptr().cast(), libc::RTLD_NOW);
    if lib.is_null() { std::ptr::null_mut() } else { libc::dlsym(lib, name.as_ptr().cast()) }
}

/// libatspi warns once per app about the refusal above. Drop exactly that warning and pass on the rest.
unsafe extern "C" fn dbind_log(domain: *const c_char, level: c_int, message: *const c_char, default: *mut c_void) {
    if !message.is_null() && std::ffi::CStr::from_ptr(message).to_bytes().ends_with(b"direct app connections are not used") { return }
    let default: unsafe extern "C" fn(*const c_char, c_int, *const c_char, *mut c_void) = std::mem::transmute(default);
    default(domain, level, message, std::ptr::null_mut());
}
fn hush_refusal() {
    unsafe {
        let lib = libc::dlopen(b"libglib-2.0.so.0\0".as_ptr().cast(), libc::RTLD_NOW);
        if lib.is_null() { return }
        let (set, default) = (libc::dlsym(lib, b"g_log_set_handler\0".as_ptr().cast()), libc::dlsym(lib, b"g_log_default_handler\0".as_ptr().cast()));
        if set.is_null() || default.is_null() { return }
        type Handler = unsafe extern "C" fn(*const c_char, c_int, *const c_char, *mut c_void);
        let set: unsafe extern "C" fn(*const c_char, c_int, Handler, *mut c_void) -> u32 = std::mem::transmute(set);
        set(b"dbind\0".as_ptr().cast(), 1 << 4, dbind_log, default); // 1 << 4 = G_LOG_LEVEL_WARNING
    }
}
