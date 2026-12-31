//! Native X11: windows, input, clipboard and screenshots.
use crate::error::{x, Fail, R};
use crate::held::{self, Held};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::xproto::*;
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::protocol::Event;
use x11rb::rust_connection::RustConnection;

pub fn sleep(ms: u64) { std::thread::sleep(Duration::from_millis(ms)) }

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rect { pub x: i32, pub y: i32, pub w: i32, pub h: i32 }
impl Rect {
    pub fn has(&self, px: i32, py: i32) -> bool { px >= self.x && px < self.x + self.w && py >= self.y && py < self.y + self.h }
    pub fn text(&self) -> String { format!("{},{} {}x{}", self.x, self.y, self.w, self.h) }
}

pub struct X {
    pub c: RustConnection, pub root: Window, pub screen: usize,
    /// A window that is never shown, to ask who has the keyboard.
    probe: std::sync::atomic::AtomicU32,
    /// The window worked in, once it is certain that no other program had the keyboard: from then on nobody may take it unnoticed.
    ours: std::sync::atomic::AtomicU32,
}

/// A question to a window, "are you still there?" (`_NET_WM_PING`), put behind the input just sent.
/// Silence is proof that its program is not done with that input yet, or has not even got to it. An answer proves nothing: a browser or a terminal
/// answers at once while the page or the program inside it is still busy.
pub struct Ping { c: RustConnection, root: Window, asks: Window, says: [u32; 2], answered: bool }
impl Ping {
    pub fn silent(&mut self) -> bool {
        while let (false, Ok(Some(e))) = (self.answered, self.c.poll_for_event()) {
            if let Event::ClientMessage(m) = e {
                let d = m.data.as_data32();
                self.answered = m.window == self.root && m.format == 32 && d[..2] == self.says && d[2] == self.asks;
            }
        }
        !self.answered
    }
}

/// A window that is left out of the pictures of the screen, or 0.
pub static WITHOUT: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);

impl X {
    pub fn open() -> R<X> { X::open_on(None) }
    /// A named display, or the one this command runs on.
    pub fn open_on(named: Option<&str>) -> R<X> {
        if crate::run::no_screen() { return Err(crate::run::needs_screen()) }
        let display = std::env::var("DISPLAY").unwrap_or_default();
        let session = std::env::var("XDG_SESSION_TYPE").unwrap_or_default();
        if session == "wayland" {
            return Err(Fail::new("WAYLAND_SESSION", "this tool only works on X11; Wayland forbids controlling other apps")
                .found("XDG_SESSION_TYPE=wayland")
                .next("ask the user to log out and choose \"Xfce Session\" (not the Wayland one) on the login screen"));
        }
        match x11rb::connect(named) {
            Ok((c, screen)) => { let root = c.setup().roots[screen].root; Ok(X { c, root, screen, probe: Default::default(), ours: Default::default() }) }
            Err(e) => {
                let mut f = Fail::new("NO_DISPLAY", "could not connect to the X display").found(format!("connect error: {e}"));
                if display.is_empty() {
                    let socks: Vec<String> = std::fs::read_dir("/tmp/.X11-unix").map(|d| d.filter_map(|e| e.ok())
                        .map(|e| e.file_name().to_string_lossy().replacen('X', ":", 1)).collect()).unwrap_or_default();
                    f = f.found("DISPLAY is not set (typical for SSH, cron or a TTY)");
                    f = match socks.first() {
                        Some(s) => f.found(format!("running X displays: {}", socks.join(" "))).next(format!("export DISPLAY={s} and retry")),
                        None => f.found("no X display is running").next("ask the user to log in to the Xfce desktop"),
                    };
                } else {
                    f = f.found(format!("DISPLAY={display}"))
                        .next("check XAUTHORITY points to the desktop user's cookie (usually ~/.Xauthority) and that you run as that user, not root");
                }
                Err(f)
            }
        }
    }

    pub fn atom(&self, name: &str) -> R<u32> {
        Ok(x(x(self.c.intern_atom(false, name.as_bytes()), "naming an atom")?.reply(), "naming an atom")?.atom)
    }
    fn prop32(&self, w: Window, name: &str) -> Vec<u32> {
        let Ok(a) = self.atom(name) else { return vec![] };
        self.c.get_property(false, w, a, AtomEnum::ANY, 0, 1024).ok().and_then(|c| c.reply().ok())
            .and_then(|r| r.value32().map(|v| v.collect())).unwrap_or_default()
    }
    fn prop_bytes(&self, w: Window, atom: u32) -> Vec<u8> {
        self.c.get_property(false, w, atom, AtomEnum::ANY, 0, 1024).ok().and_then(|c| c.reply().ok())
            .map(|r| r.value).unwrap_or_default()
    }
    pub fn owner(&self, selection: u32) -> Window {
        self.c.get_selection_owner(selection).ok().and_then(|c| c.reply().ok()).map(|r| r.owner).unwrap_or(0)
    }
    pub fn title(&self, w: Window) -> String {
        let mut v = self.atom("_NET_WM_NAME").map(|a| self.prop_bytes(w, a)).unwrap_or_default();
        if v.is_empty() { v = self.prop_bytes(w, AtomEnum::WM_NAME.into()); }
        String::from_utf8_lossy(&v).into_owned()
    }
    pub fn class(&self, w: Window) -> String {
        String::from_utf8_lossy(&self.prop_bytes(w, AtomEnum::WM_CLASS.into())).to_lowercase().replace('\0', " ")
    }
    /// A dialog or other helper window, rather than a program's main one.
    pub fn is_dialog(&self, w: Window) -> bool {
        if self.prop32(w, "WM_TRANSIENT_FOR").first().is_some_and(|&p| p != 0 && p != self.root) { return true }
        let kinds = self.prop32(w, "_NET_WM_WINDOW_TYPE");
        !kinds.is_empty() && !self.atom("_NET_WM_WINDOW_TYPE_NORMAL").is_ok_and(|n| kinds.contains(&n))
    }
    /// The desktop behind the windows, or a panel.
    pub fn is_backdrop(&self, w: Window) -> bool {
        let of = self.prop32(w, "_NET_WM_WINDOW_TYPE");
        ["DESKTOP", "DOCK"].iter().any(|t| self.atom(&format!("_NET_WM_WINDOW_TYPE_{t}")).is_ok_and(|t| of.contains(&t)))
    }
    pub fn is_tooltip(&self, w: Window) -> bool { self.atom("_NET_WM_WINDOW_TYPE_TOOLTIP").is_ok_and(|t| self.prop32(w, "_NET_WM_WINDOW_TYPE").contains(&t)) }
    /// A menu or the list of a combo box, by its own word.
    pub fn is_menu(&self, w: Window) -> bool {
        let of = self.prop32(w, "_NET_WM_WINDOW_TYPE");
        ["DROPDOWN_MENU", "POPUP_MENU", "MENU", "COMBO"].iter().any(|t| self.atom(&format!("_NET_WM_WINDOW_TYPE_{t}")).is_ok_and(|t| of.contains(&t)))
    }
    /// The open menus of the program that has this window, topmost first.
    pub fn menus_of(&self, w: Window) -> Vec<Window> {
        let pid = self.pid(w);
        let mut all: Vec<Window> = self.popups().into_iter().filter(|&p| p != w && pid != 0 && self.pid(p) == pid).collect();
        all.reverse();
        all
    }
    pub fn pid(&self, w: Window) -> u32 { self.prop32(w, "_NET_WM_PID").first().copied().unwrap_or(0) }
    pub fn windows(&self) -> Vec<Window> { self.prop32(self.root, "_NET_CLIENT_LIST") }
    pub fn is_popup(&self, w: Window) -> bool {
        self.c.get_window_attributes(w).ok().and_then(|c| c.reply().ok())
            .map(|a| a.override_redirect && a.map_state == MapState::VIEWABLE).unwrap_or(false)
    }
    /// Menus and launchers that bypass the window manager, topmost last.
    pub fn popups(&self) -> Vec<Window> {
        let Some(tree) = self.c.query_tree(self.root).ok().and_then(|c| c.reply().ok()) else { return vec![] };
        tree.children.into_iter().filter(|&w| self.is_popup(w)).collect()
    }
    /// The window this one says it stands before, as dialogs and most menus do.
    pub fn transient_for(&self, w: Window) -> Option<Window> { self.prop32(w, "WM_TRANSIENT_FOR").first().copied().filter(|&o| o != 0 && o != self.root) }
    pub fn active(&self) -> Window { self.prop32(self.root, "_NET_ACTIVE_WINDOW").first().copied().unwrap_or(0) }
    /// The monitor a point is on.
    pub fn monitor_at(&self, px: i32, py: i32) -> Option<Rect> {
        use x11rb::protocol::randr::ConnectionExt as _;
        let all = self.c.randr_get_monitors(self.root, true).ok()?.reply().ok()?.monitors;
        all.iter().map(|m| Rect { x: m.x.into(), y: m.y.into(), w: m.width.into(), h: m.height.into() }).find(|m| m.has(px, py))
    }
    /// The window of the desktop itself in which this one stands: its frame, or itself where it has none.
    pub fn top_of(&self, w: Window) -> Window {
        let mut at = w;
        for _ in 0..8 { match self.c.query_tree(at).ok().and_then(|c| c.reply().ok()) { Some(t) if t.parent != self.root && t.parent != 0 => at = t.parent, _ => break } }
        at
    }
    /// The windows from the lowest to the one on top.
    pub fn stacked(&self) -> Vec<Window> { self.prop32(self.root, "_NET_CLIENT_LIST_STACKING") }
    /// What a program calls this window among its own, where it says so.
    pub fn role(&self, w: Window) -> String { self.atom("WM_WINDOW_ROLE").map(|a| String::from_utf8_lossy(&self.prop_bytes(w, a)).into_owned()).unwrap_or_default() }
    pub fn screen_size(&self) -> (i32, i32) {
        let s = &self.c.setup().roots[self.screen];
        match self.c.get_geometry(self.root).ok().and_then(|c| c.reply().ok()) {
            Some(g) => (g.width as i32, g.height as i32),
            None => (s.width_in_pixels as i32, s.height_in_pixels as i32),
        }
    }
    /// Client area in screen pixels.
    /// Client area minus the invisible shadow that client-side-decorated (GTK) windows add.
    pub fn content(&self, w: Window) -> R<Rect> {
        let g = self.geometry(w)?;
        let v = self.prop32(w, "_GTK_FRAME_EXTENTS");
        Ok(if v.len() == 4 { let [l, r, t, b] = [v[0] as i32, v[1] as i32, v[2] as i32, v[3] as i32]; Rect { x: g.x + l, y: g.y + t, w: g.w - l - r, h: g.h - t - b } } else { g })
    }
    pub fn geometry(&self, w: Window) -> R<Rect> {
        let g = x(x(self.c.get_geometry(w), "reading a window's size")?.reply(), "reading a window's size")?;
        let p = x(x(self.c.translate_coordinates(w, self.root, 0, 0), "reading a window's position")?.reply(), "reading a window's position")?;
        Ok(Rect { x: p.dst_x as i32, y: p.dst_y as i32, w: g.width as i32, h: g.height as i32 })
    }
    /// left, right, top, bottom decoration sizes
    pub fn frame(&self, w: Window) -> [i32; 4] {
        let v = self.prop32(w, "_NET_FRAME_EXTENTS");
        if v.len() == 4 { [v[0] as i32, v[1] as i32, v[2] as i32, v[3] as i32] } else { [0; 4] }
    }
    pub fn outer(&self, w: Window) -> R<Rect> {
        let g = self.geometry(w)?; let [l, r, t, b] = self.frame(w);
        Ok(Rect { x: g.x - l, y: g.y - t, w: g.w + l + r, h: g.h + t + b })
    }
    /// Rectangles that belong to the target: its frame plus the same process's menus and dialogs.
    pub fn own_rects(&self, w: Window) -> R<Vec<Rect>> {
        let mut rects = vec![self.outer(w)?];
        let pid = self.pid(w);
        if pid != 0 {
            if let Some(tree) = self.c.query_tree(self.root).ok().and_then(|c| c.reply().ok()) {
                for child in tree.children {
                    let Some(a) = self.c.get_window_attributes(child).ok().and_then(|c| c.reply().ok()) else { continue };
                    if a.map_state == MapState::VIEWABLE && a.override_redirect && self.pid(child) == pid {
                        if let Ok(g) = self.geometry(child) { rects.push(g) }
                    }
                }
            }
            for o in self.windows() { if o != w && self.pid(o) == pid { if let Ok(g) = self.outer(o) { rects.push(g) } } }
        }
        Ok(rects)
    }
    pub fn window_at(&self, px: i32, py: i32) -> Option<Window> {
        let a = self.atom("_NET_CLIENT_LIST_STACKING").ok()?;
        let list: Vec<u32> = self.c.get_property(false, self.root, a, AtomEnum::ANY, 0, 1024).ok()?.reply().ok()?.value32()?.collect();
        list.into_iter().rev().find(|&w| self.c.get_window_attributes(w).ok().and_then(|c| c.reply().ok())
            .map(|a| a.map_state == MapState::VIEWABLE).unwrap_or(false) && self.outer(w).map(|r| r.has(px, py)).unwrap_or(false))
    }

    /// A notification bubble: it closes by itself in a few seconds, and while it is up it takes clicks meant for what is under it.
    pub fn is_notification(&self, w: Window) -> bool {
        self.atom("_NET_WM_WINDOW_TYPE_NOTIFICATION").is_ok_and(|n| self.prop32(w, "_NET_WM_WINDOW_TYPE").contains(&n))
    }

    /// None when the window does not take part, as those of older toolkits.
    pub fn ping(&self, w: Window) -> Option<Ping> {
        let (protocols, ping) = (self.atom("WM_PROTOCOLS").ok()?, self.atom("_NET_WM_PING").ok()?);
        if !self.prop32(w, "WM_PROTOCOLS").contains(&ping) { return None }
        // the server has taken the input before the question comes, which goes over a connection of its own: no event that
        // somebody else waits for gets lost
        self.c.get_input_focus().ok()?.reply().ok()?;
        let (c, _) = x11rb::connect(None).ok()?;
        let hear = ChangeWindowAttributesAux::new().event_mask(EventMask::SUBSTRUCTURE_NOTIFY | EventMask::STRUCTURE_NOTIFY);
        c.change_window_attributes(self.root, &hear).ok()?.check().ok()?;
        let number = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).ok()?.as_millis() as u32 | 1;
        c.send_event(false, w, EventMask::NO_EVENT, ClientMessageEvent::new(32, w, protocols, [ping, number, w, 0, 0])).ok()?.check().ok()?;
        Some(Ping { c, root: self.root, asks: w, says: [ping, number], answered: false })
    }

    fn tell_wm(&self, w: Window, kind: &str, data: [u32; 5]) -> R<()> {
        let ev = ClientMessageEvent::new(32, w, self.atom(kind)?, data);
        x(self.c.send_event(false, self.root, EventMask::SUBSTRUCTURE_REDIRECT | EventMask::SUBSTRUCTURE_NOTIFY, ev), "asking the window manager")?;
        x(self.c.flush(), "asking the window manager")
    }
    /// To the front, also when it is the one in use already.
    pub fn raise(&self, w: Window) -> R<()> { self.tell_wm(w, "_NET_ACTIVE_WINDOW", [2, 0, 0, 0, 0]) }
    /// The keyboard goes back to this window at once, without waiting to see it there.
    pub fn give_back(&self, w: Window) {
        let _ = self.c.set_input_focus(InputFocus::PARENT, w, x11rb::CURRENT_TIME);
        let _ = self.tell_wm(w, "_NET_ACTIVE_WINDOW", [2, 0, 0, 0, 0]);
        let _ = self.c.flush();
    }
    pub fn focus(&self, w: Window) -> R<()> {
        // an open menu already holds the keyboard; activating anything would close it
        crate::film::worked_in(w);
        if self.active() == w || self.is_popup(w) { return Ok(()) }
        // what they write would go into another window
        if crate::turn::theirs() { return Err(crate::turn::fail()) }
        self.tell_wm(w, "_NET_ACTIVE_WINDOW", [2, 0, 0, 0, 0])?;
        for _ in 0..40 { sleep(25); if self.active() == w { sleep(150); return Ok(()) } }
        let a = self.active();
        if a != 0 && a != w && self.pid(w) != 0 && self.pid(a) == self.pid(w) {
            return Err(Fail::new("DIALOG_IN_FRONT", format!("window {w} is blocked by its own dialog; nothing was sent"))
                .found(format!("in front: {a} ({:?})", self.title(a)))
                .next(format!("deal with the dialog first: tree --id {a} --compact")));
        }
        Err(Fail::new("FOCUS_FAILED", format!("window {w} ({:?}) did not come to the front, so nothing was sent", self.title(w)))
            .found(if a == 0 { "no window currently has focus".into() } else { format!("focus is on {a} ({:?})", self.title(a)) })
            .found("usual causes: a fullscreen app or an open menu holds focus, or the person is clicking elsewhere")
            .next("run `shot` with no --id to see what is in the way, then retry; if the person is using the computer, stop and tell them"))
    }
    /// A modal dialog of the same app. Accessibility actions reach past it, to places the person cannot.
    pub fn modal_over(&self, w: Window) -> Option<Window> {
        let modal = self.atom("_NET_WM_STATE_MODAL").ok()?;
        let pid = self.pid(w);
        if pid == 0 || self.prop32(w, "_NET_WM_STATE").contains(&modal) { return None }
        self.windows().into_iter().find(|&o| o != w && self.pid(o) == pid && self.prop32(o, "_NET_WM_STATE").contains(&modal))
    }
    pub fn maximized(&self, w: Window) -> bool {
        self.atom("_NET_WM_STATE_MAXIMIZED_VERT").map(|a| self.prop32(w, "_NET_WM_STATE").contains(&a)).unwrap_or(false)
    }
    pub fn minimized(&self, w: Window) -> bool {
        self.atom("_NET_WM_STATE_HIDDEN").map(|a| self.prop32(w, "_NET_WM_STATE").contains(&a)).unwrap_or(false)
    }
    pub fn set_maximized(&self, w: Window, on: bool) -> R<()> {
        let (v, h) = (self.atom("_NET_WM_STATE_MAXIMIZED_VERT")?, self.atom("_NET_WM_STATE_MAXIMIZED_HORZ")?);
        self.tell_wm(w, "_NET_WM_STATE", [on as u32, v, h, 2, 0])?; sleep(350); Ok(())
    }
    pub fn place(&self, w: Window, outer: Rect) -> R<Rect> {
        self.focus(w)?;
        if self.maximized(w) { self.set_maximized(w, false)?; }
        let [l, r, t, b] = self.frame(w);
        let aux = ConfigureWindowAux::new().x(outer.x).y(outer.y)
            .width((outer.w - l - r).max(1) as u32).height((outer.h - t - b).max(1) as u32);
        x(self.c.configure_window(w, &aux), "moving a window")?; x(self.c.flush(), "moving a window")?;
        sleep(350);
        self.geometry(w)
    }
    pub fn workarea(&self) -> Rect {
        let v = self.prop32(self.root, "_NET_WORKAREA");
        if v.len() >= 4 { Rect { x: v[0] as i32, y: v[1] as i32, w: v[2] as i32, h: v[3] as i32 } }
        else { let (w, h) = self.screen_size(); Rect { x: 0, y: 0, w, h } }
    }
    /// The pane of Right Hand, glowhand's own assistant, and where it stands. It lies over everything, so the signs keep clear of it, and it makes way for a click.
    pub fn pane(&self) -> Option<(Window, Rect)> {
        self.windows().into_iter().find(|&w| self.is_pane(w)).and_then(|w| Some((w, self.geometry(w).ok()?)))
    }
    pub fn is_pane(&self, w: Window) -> bool { self.class(w).split(' ').next() == Some("righthand") && self.c.get_window_attributes(w).ok().and_then(|c| c.reply().ok()).is_some_and(|a| a.map_state == MapState::VIEWABLE) }
    /// No longer over everything. It lifts itself up again when it has something to say, or when the person asks for it.
    /// GTK does not hear of it from the window manager, so a mark is left for it.
    pub fn let_behind(&self, w: Window) -> R<()> { let _ = std::fs::write(crate::glow::dir().join("pane-behind"), ""); self.tell_wm(w, "_NET_WM_STATE", [0, self.atom("_NET_WM_STATE_ABOVE")?, 0, 2, 0]) }
    pub fn minimize(&self, w: Window) -> R<()> { self.tell_wm(w, "WM_CHANGE_STATE", [3, 0, 0, 0, 0]) }
    /// What is on screen where the window is, 4 bytes a pixel, and whether the glow and its signs may be in it; None when it is wholly off screen.
    pub fn image(&self, w: Window) -> R<Option<(Rect, Vec<u8>, bool)>> {
        let g = self.geometry(w)?;
        let (sw, sh) = self.screen_size();
        let (px, py) = (g.x.max(0), g.y.max(0));
        let (wd, h) = ((g.x + g.w).min(sw) - px, (g.y + g.h).min(sh) - py);
        if wd <= 0 || h <= 0 { return Ok(None) }
        let area = Rect { x: px, y: py, w: wd, h };
        // the screen itself is painted a little later than the windows, and has the signs of glowhand where they were until then
        if let Some(pic) = self.without_glow(&area, true) { return Ok(Some((area, pic, false))) }
        let img = x(x(self.c.get_image(ImageFormat::Z_PIXMAP, self.root, px as i16, py as i16, wd as u16, h as u16, !0), "watching the window")?.reply(), "watching the window")?;
        Ok((img.data.len() >= wd as usize * h as usize * 4).then_some((area, img.data, true)))
    }
    /// Where the shown windows of this title are.
    pub fn windows_titled(&self, title: &str) -> Vec<Rect> {
        let children = self.c.query_tree(self.root).ok().and_then(|c| c.reply().ok()).map(|t| t.children).unwrap_or_default();
        children.into_iter().filter(|&w| self.c.get_window_attributes(w).ok().and_then(|c| c.reply().ok()).is_some_and(|a| a.map_state == MapState::VIEWABLE))
            .filter(|&w| self.title(w) == title).filter_map(|w| self.geometry(w).ok()).collect()
    }
    pub fn close(&self, w: Window) -> R<()> { crate::held::mark_sent(); self.tell_wm(w, "_NET_CLOSE_WINDOW", [0, 2, 0, 0, 0]) }
    pub fn desktops(&self) -> u32 { self.prop32(self.root, "_NET_NUMBER_OF_DESKTOPS").first().copied().unwrap_or(1) }
    pub fn set_desktop(&self, n: u32) -> R<()> { self.tell_wm(self.root, "_NET_CURRENT_DESKTOP", [n, 0, 0, 0, 0]) }

    pub fn set_fullscreen(&self, w: Window, on: bool) -> R<()> {
        self.tell_wm(w, "_NET_WM_STATE", [on as u32, self.atom("_NET_WM_STATE_FULLSCREEN")?, 0, 2, 0])?; sleep(350); Ok(())
    }
    pub fn fullscreen(&self, w: Window) -> bool {
        self.atom("_NET_WM_STATE_FULLSCREEN").map(|a| self.prop32(w, "_NET_WM_STATE").contains(&a)).unwrap_or(false)
    }
    /// The workspace a window is on, from 1, where it is on just one and not the current one.
    pub fn elsewhere(&self, w: Window) -> Option<u32> {
        let on = self.prop32(w, "_NET_WM_DESKTOP").first().copied().filter(|&d| d != u32::MAX)?;
        (Some(&on) != self.prop32(self.root, "_NET_CURRENT_DESKTOP").first()).then_some(on + 1)
    }
    /// The child of the root that holds this window: its frame, where the window manager gave it one.
    pub fn top(&self, w: Window) -> Window {
        let mut top = w;
        for _ in 0..8 {
            match self.c.query_tree(top).ok().and_then(|c| c.reply().ok()) { Some(t) if t.parent != self.root && t.parent != 0 => top = t.parent, _ => break }
        }
        top
    }
    pub fn pointer_at(&self) -> Option<(i32, i32)> {
        self.c.query_pointer(self.root).ok()?.reply().ok().map(|p| (i32::from(p.root_x), i32::from(p.root_y)))
    }
    /// Asked after the pointer has moved and before anything is pressed: is it where it was sent, and over the target?
    /// A window can have appeared there since the first look, and the person may have moved the mouse. From conux.
    pub fn still_over(&self, w: Window, px: i32, py: i32) -> R<()> {
        let p = x(x(self.c.query_pointer(self.root), "reading the pointer")?.reply(), "reading the pointer")?;
        let (ax, ay) = (i32::from(p.root_x), i32::from(p.root_y));
        if (ax - px).abs() > 3 || (ay - py).abs() > 3 {
            if crate::turn::theirs_soon() { return Err(crate::turn::fail()) }
            return Err(Fail::new("POINTER_MOVED", format!("the pointer was sent to {px},{py} but is at {ax},{ay}; nothing was pressed"))
                .next("the person is probably using the mouse: wait, or ask them").next("if they are not, check that the point is on the screen"));
        }
        let under = p.child;
        if under == 0 || under == w || under == self.top(w) { return Ok(()) }
        // a menu or dialog of the same program, or a popup that does not say whose it is
        let pid = self.pid(w);
        let window = self.windows().into_iter().find(|&o| self.top(o) == under);
        let owner = window.unwrap_or(under);
        // a whole window that does not say whose it is may be a stranger's: only a dialog of this one will do
        let known = pid != 0 && self.pid(owner) == pid;
        if known || self.prop32(owner, "WM_TRANSIENT_FOR").contains(&w) || window.is_none() && self.pid(owner) == 0 { return Ok(()) }
        Err(Fail::new("COVERED", format!("another window came up over {px},{py}; nothing was pressed"))
            .found(format!("on top: {owner} ({:?})", self.title(owner))).next("look with `shot`, deal with that window, then try again"))
    }
    /// Whether the window manager or the desktop has taken this shortcut for itself, so that no app ever sees it.
    /// Tried by taking it too, for the instant between two requests. From conux.
    pub fn taken_by_desktop(&self, syms: &[u32]) -> bool {
        let Ok(map) = self.keymap() else { return false };
        let Some((&last, held)) = syms.split_last() else { return false };
        let Some((code, shifted)) = Self::shortcut_key(&map, last, self.group().unwrap_or(0)) else { return false };
        let mut mask = if shifted { ModMask::SHIFT } else { ModMask::from(0u16) };
        for m in held { mask |= match m { 0xffe1 => ModMask::SHIFT, 0xffe3 => ModMask::CONTROL, 0xffe9 => ModMask::M1, 0xffeb => ModMask::M4, _ => return false } }
        let grab = self.c.grab_key(false, self.root, mask, code, GrabMode::ASYNC, GrabMode::ASYNC);
        let free = self.c.ungrab_key(code, self.root, mask);
        let refused = matches!(grab.map(|g| g.check()), Ok(Err(x11rb::errors::ReplyError::X11Error(e))) if e.error_kind == x11rb::protocol::ErrorKind::Access);
        let _ = free.map(|f| f.check());
        refused
    }

    // ----- who has the keyboard -----
    /// Whether some program has seized the keyboard or the mouse, so that everything goes to it, whatever window is in front: a prompt for a
    /// password, an open menu, a remote desktop. Asked by trying to seize it with a window that is not shown: the server says
    /// who comes first, and nothing else happens.
    pub fn seized(&self) -> bool {
        let Some(w) = self.unseen_window() else { return false };
        let keys = self.c.grab_keyboard(false, w, x11rb::CURRENT_TIME, GrabMode::ASYNC, GrabMode::ASYNC);
        keys.ok().and_then(|k| k.reply().ok()).is_some_and(|r| r.status == GrabStatus::ALREADY_GRABBED)
    }
    /// The same for the mouse: the list of a browser takes that alone.
    pub fn mouse_seized(&self) -> bool {
        let Some(w) = self.unseen_window() else { return false };
        let mouse = self.c.grab_pointer(false, w, EventMask::NO_EVENT, GrabMode::ASYNC, GrabMode::ASYNC, x11rb::NONE, x11rb::NONE, x11rb::CURRENT_TIME);
        mouse.ok().and_then(|k| k.reply().ok()).is_some_and(|r| r.status == GrabStatus::ALREADY_GRABBED)
    }
    fn unseen_window(&self) -> Option<Window> {
        use std::sync::atomic::Ordering::Relaxed;
        let mut w = self.probe.load(Relaxed);
        if w == 0 { w = self.helper_window().ok()?; self.probe.store(w, Relaxed); }
        Some(w)
    }
    /// The same, but not for a moment only, as when the window manager looks at a shortcut.
    fn stays_seized(&self) -> bool { (0..6).all(|i| { if i > 0 { sleep(50) } self.seized() }) }
    /// The menus that may have seized it for this window: those of its program, or of one that does not say who it is.
    fn own_menu(&self, w: Window) -> bool {
        let pid = self.pid(w);
        self.is_popup(w) || self.popups().into_iter().any(|p| { let of = self.pid(p); (of == 0 && self.is_menu(p) || of != 0 && of == pid) && !self.is_notification(p) && !self.is_tooltip(p) })
    }
    /// A menu of this window's program that is open and has the keyboard. The list under a field one writes in is none: that field goes on hearing the letters.
    pub fn open_menu(&self, w: Window) -> Option<Window> {
        if self.is_popup(w) || !self.stays_seized() { return None }
        let list = |p: Window| self.atom("_NET_WM_WINDOW_TYPE_COMBO").is_ok_and(|t| self.prop32(p, "_NET_WM_WINDOW_TYPE").contains(&t));
        self.menus_of(w).into_iter().find(|&p| self.is_menu(p) && !list(p) && self.on_show(p))
    }
    /// Before keys or clicks are sent to a window: does another program get them? When it cannot be told whose hold it is, the window's
    /// own is assumed, as before.
    pub fn unseized(&self, w: Window) -> R<()> {
        use std::sync::atomic::Ordering::Relaxed;
        self.ours.store(0, Relaxed);
        if !self.stays_seized() { self.ours.store(w, Relaxed); return Ok(()) }
        if self.own_menu(w) { return Ok(()) }
        match self.seizer(w) { Some(by) => Err(self.taken(w, by)), None => Ok(()) }
    }
    /// Large enough to be seen, and on the screen: window managers keep hidden helpers beside it.
    fn on_show(&self, w: Window) -> bool { let (sw, sh) = self.screen_size(); self.geometry(w).is_ok_and(|g| g.w > 30 && g.h > 20 && g.x < sw && g.y < sh && g.x + g.w > 0 && g.y + g.h > 0) }
    /// Most likely the window in front, or else what lies above this one.
    fn seizer(&self, w: Window) -> Option<Window> {
        let (pid, front) = (self.pid(w), self.active());
        let other = |o: Window| o != 0 && o != w && (pid == 0 || self.pid(o) != pid) && !self.is_backdrop(o) && !self.is_notification(o) && !self.is_tooltip(o) && !crate::glow::ours(&self.title(o));
        if other(front) { return Some(front) }
        // a menu of the desktop; the frames round windows are popups too, but say nothing about themselves
        if let Some(p) = self.popups().into_iter().rev().find(|&p| other(p) && (self.pid(p) != 0 || self.is_menu(p)) && self.on_show(p)) { return Some(p) }
        let above = self.prop32(self.root, "_NET_CLIENT_LIST_STACKING");
        let at = above.iter().position(|&o| o == w)?;
        above[at + 1..].iter().rev().copied().find(|&o| other(o) && !self.minimized(o) && self.elsewhere(o).is_none())
    }
    fn taken(&self, w: Window, by: Window) -> Fail {
        Fail::new("KEYBOARD_TAKEN", format!("another window has taken the keyboard and the mouse for itself, so what is meant for window {w} would go there"))
            .found(format!("most likely {by} ({:?})", if self.title(by).is_empty() { self.class(by).split(' ').next().unwrap_or("").to_string() } else { self.title(by) }))
            .next(format!("see what it wants: tree --id {by} --compact, or `shot`. A password is the person's to type: ask them, then go on"))
    }
    /// Just before something is pressed, never in the middle of it: it is still the agent's turn, and nobody has come between.
    fn may_press(&self) -> R<()> { if crate::turn::theirs() { return Err(crate::turn::fail()) } self.still_ours() }
    /// Nobody has seized the keyboard since `unseized`.
    fn still_ours(&self) -> R<()> {
        let w = self.ours.load(std::sync::atomic::Ordering::Relaxed);
        if w == 0 || !self.seized() || self.own_menu(w) || !self.stays_seized() { return Ok(()) }
        // it opened while we worked: whoever it is, it is not ours
        let by = self.seizer(w).or_else(|| self.windows().into_iter().rev().find(|&o| o != w && !self.is_backdrop(o))).unwrap_or(0);
        Err(self.taken(w, by))
    }

    // ----- input -----
    fn fake(&self, kind: u8, detail: u8, px: i32, py: i32) -> R<()> {
        // record a press before it is sent, forget a release after
        let press = match kind { KEY_PRESS_EVENT => Some(Held::Key(detail)), BUTTON_PRESS_EVENT => Some(Held::Button(detail)), _ => None };
        if let Some(h) = press { held::mark_sent(); held::set(h, true); }
        x(self.c.xtest_fake_input(kind, detail, 0, self.root, px as i16, py as i16, 0), "sending input")?;
        x(x(self.c.get_input_focus(), "sending input")?.reply(), "sending input")?;
        match kind { KEY_RELEASE_EVENT => held::set(Held::Key(detail), false), BUTTON_RELEASE_EVENT => held::set(Held::Button(detail), false), _ => {} }
        Ok(())
    }
    pub fn pointer(&self, px: i32, py: i32) -> R<()> { self.fake(MOTION_NOTIFY_EVENT, 0, px, py) }
    pub fn button(&self, b: u8, down: bool) -> R<()> {
        if down { self.may_press()?; }
        self.fake(if down { BUTTON_PRESS_EVENT } else { BUTTON_RELEASE_EVENT }, b, 0, 0)
    }
    /// Ends a drag as if it had never begun.
    pub fn put_back(&self, b: u8) -> R<()> {
        held::put_back(&self.c, self.root, b);
        x(x(self.c.get_input_focus(), "letting go")?.reply(), "letting go")?;
        held::set(Held::Button(b), false);
        Ok(())
    }
    /// One notch of the wheel, which nobody can hold down.
    pub fn wheel(&self, b: u8) -> R<()> { self.button(b, true)?; self.button(b, false) }
    pub fn click(&self, b: u8, ms: u64) -> R<()> { self.button(b, true)?; sleep(ms); self.button(b, false) }

    /// The keyboard as eight columns a key: for each of the four layouts, what it types without Shift and with it.
    /// From the XKB map, which knows every layout; without XKB from the core map, which knows the first two.
    fn keymap(&self) -> R<(u8, u8, Vec<u32>)> {
        if let Some(m) = self.xkb_keymap() { return Ok(m) }
        let s = self.c.setup(); let (min, max) = (s.min_keycode, s.max_keycode);
        let m = x(x(self.c.get_keyboard_mapping(min, max - min + 1), "reading the keyboard layout")?.reply(), "reading the keyboard layout")?;
        Ok((min, 8, from_core(m.keysyms_per_keycode as usize, &m.keysyms)))
    }
    fn xkb_keymap(&self) -> Option<(u8, u8, Vec<u32>)> {
        use x11rb::protocol::xkb::{ConnectionExt as _, MapPart, ID};
        self.c.xkb_use_extension(1, 0).ok()?.reply().ok().filter(|r| r.supported)?;
        let r = self.c.xkb_get_map(ID::USE_CORE_KBD.into(), MapPart::KEY_TYPES | MapPart::KEY_SYMS, 0u16.into(),
            0, 0, 0, 0, 0, 0, 0, 0, 0u16.into(), 0, 0, 0, 0, 0, 0).ok()?.reply().ok()?;
        let (types, keys) = (r.map.types_rtrn?, r.map.syms_rtrn?);
        // the level Shift alone reaches in each key type, if any
        let shift: Vec<Option<usize>> = types.iter().map(|t| t.map.iter().find(|e| e.active && u16::from(e.mods_mask) == u16::from(ModMask::SHIFT)).map(|e| usize::from(e.level))).collect();
        let keys: Vec<(u8, [u8; 4], usize, &[u32])> = keys.iter().map(|k| (k.group_info & 0x0f, k.kt_index, usize::from(k.width), &k.syms[..])).collect();
        Some((r.min_key_code, 8, from_xkb(usize::from(r.min_key_code), usize::from(r.max_key_code), usize::from(r.first_key_sym), &shift, &keys)))
    }
    /// keycode and whether Shift is needed, in keyboard layout `group` (0 is the first); None if that layout has no
    /// such key.
    fn lookup(map: &(u8, u8, Vec<u32>), sym: u32, group: u8) -> Option<(u8, bool)> {
        let first = 2 * usize::from(group.min(3));
        for col in [first, first + 1] {
            if let Some(i) = map.2.chunks(8).position(|k| k[col] == sym) { return Some((map.0 + i as u8, col == first + 1)) }
        }
        None
    }
    /// The keys that give this keysym on any layout.
    pub fn codes_of(&self, sym: u32) -> Vec<u8> {
        let Ok((min, per, syms)) = self.keymap() else { return vec![] };
        syms.chunks(usize::from(per).max(1)).enumerate().filter(|(_, k)| k.contains(&sym)).map(|(i, _)| min + i as u8).collect()
    }
    /// The keyboard layout in use, 0 for the first.
    pub fn group(&self) -> R<u8> {
        let p = x(x(self.c.query_pointer(self.root), "reading the keyboard layout")?.reply(), "reading the keyboard layout")?;
        Ok(((u16::from(p.mask) >> 13) & 3) as u8)
    }
    /// A key for a shortcut: in the layout in use, or else where it is on the first layout, as a person would press
    /// ctrl+c on a Cyrillic layout.
    fn shortcut_key(map: &(u8, u8, Vec<u32>), sym: u32, group: u8) -> Option<(u8, bool)> {
        Self::lookup(map, sym, group).or_else(|| Self::lookup(map, sym, 0))
    }
    /// Hold these keys down, or let them go (in reverse order). Anything held is released if we are stopped.
    pub fn hold(&self, syms: &[u32], down: bool) -> R<()> {
        if syms.is_empty() { return Ok(()) }
        if down { self.may_press()?; self.check_keyboard()?; }
        if syms.contains(&0xff1b) { crate::glow::own_escape() }
        let (map, group) = (self.keymap()?, self.group()?);
        let mut codes = vec![];
        for &s in syms {
            let (code, shifted) = Self::shortcut_key(&map, s, group).ok_or_else(|| Fail::new("KEY_NOT_ON_LAYOUT", format!("keysym {s:#x} is not on the current keyboard layout")))?;
            if shifted && !syms.contains(&0xffe1) { if let Some((shift, _)) = Self::lookup(&map, 0xffe1, group) { if !codes.contains(&shift) { codes.push(shift) } } }
            if !codes.contains(&code) { codes.push(code) }
        }
        if !down { codes.reverse(); }
        for k in codes { self.fake(if down { KEY_PRESS_EVENT } else { KEY_RELEASE_EVENT }, k, 0, 0)?; }
        Ok(())
    }
    /// Press the last keysym while holding the ones before it.
    pub fn chord(&self, syms: &[u32]) -> R<()> {
        self.may_press()?;
        self.check_keyboard()?;
        let (map, group) = (self.keymap()?, self.group()?);
        let mut codes = vec![];
        // without Ctrl, Alt or Super a key types its character, so its place on the first layout would type another
        let shortcut = syms.iter().any(|s| matches!(s, 0xffe3 | 0xffe4 | 0xffe9 | 0xffea | 0xffeb | 0xffec));
        if let Some(&last) = syms.last().filter(|_| !shortcut) {
            if Self::lookup(&map, last, group).is_none() && Self::lookup(&map, last, 0).is_some() {
                return Err(Fail::new("KEY_NOT_ON_LAYOUT", format!("that key is not on keyboard layout {}, which is in use, so it would type something else; no key was sent", group + 1))
                    .next("type characters with `type`, which works in any layout"));
            }
        }
        for (i, &s) in syms.iter().enumerate() {
            let (code, shift) = Self::shortcut_key(&map, s, group).ok_or_else(|| Fail::new("KEY_NOT_ON_LAYOUT", format!("keysym {s:#x} is not on the current keyboard layout"))
                .next("use `type` or `paste` for text; `key` is for shortcuts and named keys"))?;
            if shift && i == syms.len() - 1 && !syms[..i].contains(&0xffe1) { if let Some((sh, _)) = Self::lookup(&map, 0xffe1, group) { codes.push(sh) } }
            codes.push(code);
        }
        if syms.contains(&0xff1b) { crate::glow::own_escape() }
        for &k in &codes { self.fake(KEY_PRESS_EVENT, k, 0, 0)?; }
        sleep(20);
        for &k in codes.iter().rev() { self.fake(KEY_RELEASE_EVENT, k, 0, 0)?; }
        Ok(())
    }
    /// Another layout or a held modifier would turn the keys into other characters or shortcuts, and releasing
    /// a key the person is holding would be interfering with them. Caps Lock is handled separately.
    fn check_keyboard(&self) -> R<()> {
        let p = x(x(self.c.query_pointer(self.root), "reading the keyboard state")?.reply(), "reading the keyboard state")?;
        let mask = u16::from(p.mask);
        let Some(why) = keyboard_busy(mask) else { return Ok(()) };
        Err(Fail::new("KEYBOARD_BUSY", format!("{why}, so keys would mean something else; no key was sent"))
            .next("the person may be typing: wait, or ask them to release it; `set` writes a field without keys"))
    }
    /// Caps Lock would invert the case of typed letters: switch it off and say whether it was on.
    fn caps_off(&self) -> R<bool> {
        let p = x(x(self.c.query_pointer(self.root), "reading Caps Lock")?.reply(), "reading Caps Lock")?;
        let on = u16::from(p.mask) & u16::from(KeyButMask::LOCK) != 0;
        if on { self.tap_caps()?; }
        Ok(on)
    }
    fn tap_caps(&self) -> R<()> {
        if let Some((code, _)) = Self::lookup(&self.keymap()?, 0xffe5, self.group()?) { self.fake(KEY_PRESS_EVENT, code, 0, 0)?; self.fake(KEY_RELEASE_EVENT, code, 0, 0)?; sleep(30); }
        Ok(())
    }
    /// `typed` is called after each character with its place in the text, and may hold the next one back, or end it.
    pub fn type_text(&self, w: Window, text: &str, typed: &dyn Fn(usize) -> R<()>) -> R<usize> { self.type_seen(w, text, typed, &|_| None) }
    /// `landed`: whether the space that is down now stands in the field, asked with the milliseconds since it was pressed; nothing when that cannot be known.
    pub fn type_seen(&self, w: Window, text: &str, typed: &dyn Fn(usize) -> R<()>, landed: &dyn Fn(u128) -> Option<bool>) -> R<usize> {
        self.check_keyboard()?;
        let caps = self.caps_off()?;
        if caps { held::set(Held::CapsOff, true); }
        let r = self.type_chars(w, text, typed, landed);
        if caps { self.tap_caps()?; held::set(Held::CapsOff, false); }
        r
    }
    /// Characters not on the layout each get their own free keycode for the whole text: a key that changes
    /// meaning while its events are still queued is how toolkits end up typing the wrong character.
    fn type_chars(&self, w: Window, text: &str, typed: &dyn Fn(usize) -> R<()>, landed: &dyn Fn(u128) -> Option<bool>) -> R<usize> {
        let (map, group) = (self.keymap()?, self.group()?);
        let spares: Vec<u8> = map.2.chunks(map.1 as usize).enumerate().rev()
            .filter(|(_, k)| k.iter().all(|&s| s == 0)).map(|(i, _)| map.0 + i as u8).collect();
        let mut used = std::collections::HashMap::new();
        let r = self.type_each(w, text, &map, group, &spares, &mut used, typed, landed);
        let back = self.restore_spares(&mut used);
        r.and_then(|n| back.map(|_| n))
    }
    fn restore_spares(&self, used: &mut std::collections::HashMap<u32, u8>) -> R<()> {
        if used.is_empty() { return Ok(()) }
        sleep(80); // let the app read the queued keys first
        for &code in used.values() {
            x(self.c.change_keyboard_mapping(1, code, 2, &[0, 0]), "returning a key")?; x(self.c.flush(), "returning a key")?;
            held::set(Held::Borrowed(code), false);
        }
        used.clear();
        Ok(())
    }
    #[allow(clippy::too_many_arguments)]
    fn type_each(&self, w: Window, text: &str, map: &(u8, u8, Vec<u32>), group: u8, spares: &[u8], used: &mut std::collections::HashMap<u32, u8>, typed: &dyn Fn(usize) -> R<()>, landed: &dyn Fn(u128) -> Option<bool>) -> R<usize> {
        let shift = Self::lookup(map, 0xffe1, group).map(|k| k.0).unwrap_or(50);
        let total = text.chars().count();
        let pace = crate::follow::letter_ms(total);
        for (n, ch) in text.chars().enumerate() {
            if n > 0 { if let Err(e) = self.still_ours() {
                return Err(Fail { code: "KEYBOARD_TAKEN_MIDSEND", what: format!("after {n} of {total} characters another window took the keyboard; typing stopped there"), ..e }
                    .next(format!("then read the field, and type only what is missing of the {total} characters")));
            } }
            if self.active() != w {
                return Err(Fail::new("FOCUS_LOST_MIDSEND", format!("focus moved after {n} of {total} characters; typing stopped"))
                    .found(format!("focus is now on {:?}", self.title(self.active())))
                    .found("the person is probably using the computer, or a popup appeared")
                    .next(format!("take a `shot`, then send only the remaining {} characters; do not resend the whole text", total - n)));
            }
            // the person may have pressed a modifier or changed the layout since the start
            let changed = self.check_keyboard().err().map(|e| e.what)
                .or_else(|| self.group().ok().filter(|&g| g != group).map(|g| format!("the keyboard layout changed to layout {}", g + 1)));
            if let Some(why) = changed {
                return Err(Fail::new("KEYBOARD_CHANGED_MIDSEND", format!("after {n} of {total} characters: {why}; typing stopped"))
                    .next(format!("take a `shot`, then send only the remaining {} characters; do not resend the whole text", total - n)));
            }
            let sym = match ch as u32 { 9 => 0xff09, 10 => 0xff0d, c @ 0x20..=0x7e | c @ 0xa0..=0xff => c, c => 0x0100_0000 | c };
            let (code, shifted) = match Self::lookup(map, sym, group) {
                Some(found) => found,
                None => {
                    if !used.contains_key(&sym) {
                        if used.len() == spares.len() { self.restore_spares(used)?; }
                        let code = *spares.get(used.len()).ok_or_else(|| Fail::new("NO_SPARE_KEY", format!("cannot type {ch:?}: the layout has no free key to borrow"))
                            .next("use `paste`, which handles any character"))?;
                        held::set(Held::Borrowed(code), true);
                        x(self.c.change_keyboard_mapping(1, code, 2, &[sym, sym]), "borrowing a key")?; x(self.c.flush(), "borrowing a key")?;
                        used.insert(sym, code);
                        sleep(30);
                    }
                    (used[&sym], false)
                }
            };
            // a line break with shift is one everywhere, and sends nothing
            let shifted = shifted || ch == '\n';
            if shifted { self.fake(KEY_PRESS_EVENT, shift, 0, 0)?; }
            self.fake(KEY_PRESS_EVENT, code, 0, 0)?;
            let down = Instant::now();
            if ch == ' ' { self.let_go_seen(code, landed)?; } else { self.fake(KEY_RELEASE_EVENT, code, 0, 0)?; }
            if shifted { self.fake(KEY_RELEASE_EVENT, shift, 0, 0)?; }
            sleep(pace.saturating_sub(down.elapsed().as_millis() as u64));
            typed(n)?;
        }
        Ok(total)
    }

    /// A button is pressed by the space that is let go over it, in a page as in most apps, and a window can open under a space that is on its way. So the key stays
    /// down until the space stands in the field. If it does not, the key comes up where no app hears it, and a button that took it stays unpressed.
    fn let_go_seen(&self, code: u8, landed: &dyn Fn(u128) -> Option<bool>) -> R<()> {
        let down = Instant::now();
        loop {
            let waited = down.elapsed().as_millis();
            if landed(waited).unwrap_or(true) { return self.fake(KEY_RELEASE_EVENT, code, 0, 0) }
            if waited >= Self::HELD { break }
            sleep(4);
        }
        let doing = "letting go of a key";
        let had = x(x(self.c.get_input_focus(), doing)?.reply(), doing)?;
        let aside = x(self.c.generate_id(), doing)?;
        x(self.c.create_window(0, aside, self.root, -9, -9, 1, 1, 0, WindowClass::INPUT_ONLY, 0, &CreateWindowAux::new().override_redirect(1)), doing)?;
        x(self.c.map_window(aside), doing)?;
        x(self.c.set_input_focus(InputFocus::POINTER_ROOT, aside, x11rb::CURRENT_TIME), doing)?;
        let r = self.fake(KEY_RELEASE_EVENT, code, 0, 0);
        x(self.c.set_input_focus(had.revert_to, had.focus, x11rb::CURRENT_TIME), doing)?;
        x(self.c.destroy_window(aside), doing)?; x(self.c.flush(), doing)?;
        r
    }
    /// So long, in milliseconds, a space is held at most: a key that is down longer begins to repeat.
    pub const HELD: u128 = 150;

    // ----- clipboard -----
    fn helper_window(&self) -> R<Window> {
        let w = x(self.c.generate_id(), "creating a helper window")?;
        x(self.c.create_window(0, w, self.root, 0, 0, 1, 1, 0, WindowClass::INPUT_ONLY, 0, &CreateWindowAux::new()), "creating a helper window")?;
        x(self.c.flush(), "creating a helper window")?;
        Ok(w)
    }
    pub fn clipboard_clear(&self) -> R<()> {
        x(self.c.set_selection_owner(0u32, self.atom("CLIPBOARD")?, x11rb::CURRENT_TIME), "clearing the clipboard")?;
        x(self.c.flush(), "clearing the clipboard")?;
        Ok(())
    }
    pub fn clipboard_get(&self) -> R<Option<String>> { self.held_text("CLIPBOARD") }
    /// What was marked last, in whatever app: the desktop hands that on without a copy, and the clipboard is not touched.
    pub fn primary_get(&self) -> R<Option<String>> { self.held_text("PRIMARY") }
    pub fn primary_clear(&self) -> R<()> {
        x(self.c.set_selection_owner(0u32, u32::from(AtomEnum::PRIMARY), x11rb::CURRENT_TIME), "forgetting what was marked")?;
        x(self.c.flush(), "forgetting what was marked")
    }
    fn held_text(&self, which: &str) -> R<Option<String>> {
        let (clip, utf8, dest) = (self.atom(which)?, self.atom("UTF8_STRING")?, self.atom("GLOWHAND_PASTE")?);
        let w = self.helper_window()?;
        x(self.c.convert_selection(w, clip, utf8, dest, x11rb::CURRENT_TIME), "reading the clipboard")?;
        x(self.c.flush(), "reading the clipboard")?;
        let end = Instant::now() + Duration::from_millis(1500);
        while Instant::now() < end {
            match x(self.c.poll_for_event(), "reading the clipboard")? {
                Some(Event::SelectionNotify(e)) if e.requestor == w => {
                    if e.property == 0 { return Ok(None) }
                    let r = x(x(self.c.get_property(true, w, dest, AtomEnum::ANY, 0, 1 << 22), "reading the clipboard")?.reply(), "reading the clipboard")?;
                    return Ok((r.type_ == utf8).then(|| String::from_utf8_lossy(&r.value).into_owned()));
                }
                _ => sleep(5),
            }
        }
        Ok(None)
    }
    // ----- screenshots -----
    /// Another app's window lying over `w`.
    pub fn covered_by(&self, w: Window) -> Option<Window> { self.covered_at(w, self.geometry(w).ok()?) }
    /// The same for a part of the screen: a panel over the edge of a window covers nothing of what is in its middle.
    pub fn covered_at(&self, w: Window, g: Rect) -> Option<Window> {
        let a = self.atom("_NET_CLIENT_LIST_STACKING").ok()?;
        let list: Vec<u32> = self.c.get_property(false, self.root, a, AtomEnum::ANY, 0, 1024).ok()?.reply().ok()?.value32()?.collect();
        let pid = self.pid(w);
        let at = list.iter().position(|&o| o == w)?;
        // a window that does not say whose it is (Tk) may be anybody's
        list[at + 1..].iter().copied().find(|&o| (pid == 0 || self.pid(o) != pid) && !self.minimized(o)
            && self.c.get_window_attributes(o).ok().and_then(|c| c.reply().ok()).map(|a| a.map_state == MapState::VIEWABLE).unwrap_or(false)
            && self.outer(o).map(|r| r.x < g.x + g.w && g.x < r.x + r.w && r.y < g.y + g.h && g.y < r.y + r.h).unwrap_or(false))
    }
    /// The window's own pixels, which a compositor keeps even where something covers it.
    /// Returns the pixmap and where the screen area starts inside it.
    pub fn own_pixmap(&self, w: Window, area: Rect) -> Option<(u32, i32, i32)> {
        use x11rb::protocol::composite::ConnectionExt as _;
        if self.owner(self.atom(&format!("_NET_WM_CM_S{}", self.screen)).ok()?) == 0 { return None }
        let mut top = w;
        for _ in 0..8 {
            let tree = self.c.query_tree(top).ok()?.reply().ok()?;
            if tree.parent == self.root { break }
            top = tree.parent;
        }
        self.c.composite_query_version(0, 4).ok()?.reply().ok()?;
        let pixmap = self.c.generate_id().ok()?;
        self.c.composite_name_window_pixmap(top, pixmap).ok()?.check().ok()?;
        let g = self.geometry(top).ok()?;
        Some((pixmap, area.x - g.x, area.y - g.y))
    }
    /// This part of the screen put together from the windows' own pictures, which a compositor keeps, without those of the glow: it need not go away for
    /// it. None when that cannot be done faithfully; shadows are the one thing that is missing. `always`: also when no sign of the glow is there.
    fn without_glow(&self, a: &Rect, always: bool) -> Option<Vec<u8>> {
        if self.owner(self.atom(&format!("_NET_WM_CM_S{}", self.screen)).ok()?) == 0 { return None }
        // a window that comes, goes or changes its size meanwhile spoils it: then once more
        (0..3).find_map(|n| { if n > 0 { sleep(15) } self.put_together(a, always) })?.ok()
    }
    /// The window that the desktop has put around this one, or itself: a child of the root.
    fn outermost(&self, w: Window) -> Window {
        let mut top = w;
        for _ in 0..8 { match self.c.query_tree(top).ok().and_then(|c| c.reply().ok()) { Some(t) if t.parent != self.root && t.parent != 0 => top = t.parent, _ => break } }
        top
    }
    /// Four bytes a dot, as the screen gives them. Err when there is no need for it.
    fn put_together(&self, a: &Rect, always: bool) -> Option<Result<Vec<u8>, ()>> {
        use x11rb::protocol::{composite::ConnectionExt as _, shape::{self, ConnectionExt as _}};
        self.c.composite_query_version(0, 4).ok()?.reply().ok()?;
        let mut stack: Vec<(Window, Rect, bool, u32, Vec<Rect>)> = vec![];
        let mut lit = false;
        let without = match WITHOUT.load(std::sync::atomic::Ordering::Relaxed) { 0 => 0, w => self.outermost(w) };
        // from the top down, until one covers it all
        for w in self.c.query_tree(self.root).ok()?.reply().ok()?.children.into_iter().rev() {
            let Some(at) = self.c.get_window_attributes(w).ok()?.reply().ok() else { continue };
            if at.map_state != MapState::VIEWABLE || at.class == WindowClass::INPUT_ONLY { continue }
            let g = self.c.get_geometry(w).ok()?.reply().ok()?;
            let r = Rect { x: i32::from(g.x), y: i32::from(g.y), w: i32::from(g.width), h: i32::from(g.height) };
            if r.x >= a.x + a.w || a.x >= r.x + r.w || r.y >= a.y + a.h || a.y >= r.y + r.h { continue }
            if w == without && w != 0 { continue }
            if self.title(w) == crate::glow::TITLE { lit = true; continue }
            if g.border_width != 0 || !matches!(g.depth, 24 | 32) { return None }
            // a window may be faint as a whole, such as one that is being moved
            let strong = self.prop32(w, "_NET_WM_WINDOW_OPACITY").first().map_or(255, |o| *o >> 24);
            let parts: Vec<Rect> = self.c.shape_get_rectangles(w, shape::SK::BOUNDING).ok()?.reply().ok()?.rectangles.iter().map(|p| Rect { x: r.x + i32::from(p.x), y: r.y + i32::from(p.y), w: i32::from(p.width), h: i32::from(p.height) }).collect();
            let all = g.depth == 24 && strong == 255 && parts.iter().any(|p| p.x <= a.x && p.y <= a.y && p.x + p.w >= a.x + a.w && p.y + p.h >= a.y + a.h);
            stack.push((w, r, g.depth == 32, strong, parts));
            if all { break }
        }
        if !lit && !always { return Some(Err(())) }
        let mut out: Vec<u8> = vec![];
        for (w, r, clear, strong, parts) in stack.into_iter().rev() {
            let pixmap = self.c.generate_id().ok()?;
            self.c.composite_name_window_pixmap(w, pixmap).ok()?.check().ok()?;
            let part = Rect { x: r.x.max(a.x), y: r.y.max(a.y), w: (r.x + r.w).min(a.x + a.w) - r.x.max(a.x), h: (r.y + r.h).min(a.y + a.h) - r.y.max(a.y) };
            let img = self.c.get_image(ImageFormat::Z_PIXMAP, pixmap, (part.x - r.x) as i16, (part.y - r.y) as i16, part.w as u16, part.h as u16, !0).ok().and_then(|c| c.reply().ok());
            let _ = self.c.free_pixmap(pixmap);
            let img = img?;
            // the lowest one mostly covers all of it, and is taken as it is
            if out.is_empty() {
                if !clear && strong == 255 && part.w == a.w && part.h == a.h && parts.iter().any(|p| p.x <= a.x && p.y <= a.y && p.x + p.w >= a.x + a.w && p.y + p.h >= a.y + a.h) { out = img.data; continue }
                out = vec![0; a.w as usize * a.h as usize * 4];
            }
            for p in parts {
                let (x0, x1, y0, y1) = (p.x.max(part.x), (p.x + p.w).min(part.x + part.w), p.y.max(part.y), (p.y + p.h).min(part.y + part.h));
                for y in y0..y1 {
                    let (from, to) = ((((y - part.y) * part.w + x0 - part.x) * 4) as usize, (((y - a.y) * a.w + x0 - a.x) * 4) as usize);
                    let many = (x1 - x0).max(0) as usize;
                    for (s, d) in img.data[from..from + many * 4].chunks_exact(4).zip(out[to..to + many * 4].chunks_exact_mut(4)) {
                        // what is see-through lets as much of what is below come through
                        let through = 255 - if clear { u32::from(s[3]) * strong / 255 } else { strong };
                        for (d, s) in d.iter_mut().zip([s[0], s[1], s[2]]) { *d = (u32::from(s) * strong / 255 + u32::from(*d) * through / 255).min(255) as u8 }
                    }
                }
            }
        }
        (out.len() == a.w as usize * a.h as usize * 4).then_some(Ok(out))
    }
    /// The screen as it is there, at full size, without the glow.
    pub fn picture(&self, area: Rect, own: Option<(u32, i32, i32)>) -> R<(Rect, image::RgbImage)> {
        let (sw, sh) = self.screen_size();
        let (x0, y0) = (area.x.max(0), area.y.max(0));
        let a = Rect { x: x0, y: y0, w: (area.x + area.w).min(sw) - x0, h: (area.y + area.h).min(sh) - y0 };
        if a.w <= 0 || a.h <= 0 {
            return Err(Fail::new("WINDOW_OFFSCREEN", "that window is entirely outside the screen")
                .found(format!("window {}, screen {sw}x{sh}", area.text()))
                .next("`move` or `tile` it onto the screen, or `workspace` to where it is"));
        }
        let rgb = |four: &[u8]| { let mut rgb = Vec::with_capacity(a.w as usize * a.h as usize * 3); for p in four.chunks_exact(4) { rgb.extend_from_slice(&[p[2], p[1], p[0]]) } image::RgbImage::from_raw(a.w as u32, a.h as u32, rgb) };
        let without = WITHOUT.load(std::sync::atomic::Ordering::Relaxed) != 0;
        if own.is_none() { if let Some(pic) = self.without_glow(&a, without || !crate::glow::gone()).and_then(|d| rgb(&d)) { return Ok((a, pic)) } }
        if without {
            return Err(Fail::new("CANNOT_LEAVE_OUT", "the picture could not be put together without that window, so none was taken")
                .next("switch on the compositor (Settings, Window Manager Tweaks), or take the picture with the window in it"))
        }
        let grab = |from: u32, px: i32, py: i32| self.c.get_image(ImageFormat::Z_PIXMAP, from, px as i16, py as i16, a.w as u16, a.h as u16, !0).ok().and_then(|c| c.reply().ok());
        let kept = own.and_then(|(pixmap, dx, dy)| { let i = grab(pixmap, dx + a.x - area.x, dy + a.y - area.y); let _ = self.c.free_pixmap(pixmap); i });
        let img = match kept {
            Some(i) => i,
            None => {
                let _unlit = crate::glow::out_of_picture(self, &a);
                if own.is_some() { println!("NOTE the window's own picture could not be read: whatever covers it is in the shot"); }
                x(x(self.c.get_image(ImageFormat::Z_PIXMAP, self.root, a.x as i16, a.y as i16, a.w as u16, a.h as u16, !0), "capturing the screen")?.reply(), "capturing the screen")?
            }
        };
        let pic = rgb(&img.data).ok_or_else(|| Fail::new("UNSUPPORTED_DEPTH", "the screen is not in 24/32-bit colour")
            .found(format!("image depth {}", img.depth)).next("ask the user to set 24-bit colour in display settings"))?;
        Ok((a, pic))
    }
    /// A picture already taken of `a`, shrunk and marked.
    pub fn save_picture(&self, a: Rect, mut pic: image::RgbImage, path: &str, max_width: u32, marks: &[crate::mark::Mark], pointer: bool) -> R<(Rect, f64)> {
        let k = (max_width as f64 / a.w as f64).min(1.0);
        if k < 1.0 { pic = image::imageops::resize(&pic, max_width, (a.h as f64 * k).round() as u32, image::imageops::FilterType::Triangle); }
        if let Some((px, py)) = if pointer { self.pointer_at() } else { None } {
            let size = pic.dimensions();
            crate::view::dot(size, ((px - a.x) as f64 * k) as i32, ((py - a.y) as f64 * k) as i32, |x, y, c| pic.put_pixel(x, y, image::Rgb([c[2], c[1], c[0]])));
        }
        if !marks.is_empty() {
            let (pw, ph) = (pic.width() as i32, pic.height() as i32);
            crate::mark::draw(&mut pic, pw, ph, (a.x, a.y), k, marks, crate::mark::RED)?;
        }
        let saved = std::fs::File::create(path).map_err(image::ImageError::IoError).and_then(|f| {
            use image::codecs::png::{CompressionType, FilterType, PngEncoder};
            pic.write_with_encoder(PngEncoder::new_with_quality(std::io::BufWriter::new(f), CompressionType::Fast, FilterType::Adaptive))
        });
        saved.map_err(|e| Fail::new("SHOT_NOT_SAVED", format!("could not write {path}")).found(e.to_string())
            .next("pass --out with a .png path in a folder that exists and is writable"))?;
        Ok((a, k))
    }
}

/// Eight columns a key from the core map. It lists layout 1 in columns 0 and 1 and layout 2 in 2 and 3, repeating a key
/// that is the same in both; layouts 3 and 4 cannot be found in it, so only such keys are trusted for them, and the
/// rest is typed on borrowed keys.
fn from_core(per: usize, syms: &[u32]) -> Vec<u32> {
    syms.chunks(per.max(1)).flat_map(|k| {
        let col = |i: usize| k.get(i).copied().unwrap_or(0);
        let (one, two) = ([col(0), col(1)], if per >= 4 { [col(2), col(3)] } else { [col(0), col(1)] });
        let rest = if per < 4 || one == two { one } else { [0, 0] };
        [one, two, rest, rest].concat()
    }).collect()
}

/// Eight columns a key from the XKB map: for each layout the key's symbol at level 1 and at the level Shift reaches.
/// A key with fewer layouts wraps round, as XKB does by default. `keys` is (layouts, type of each, width, symbols).
fn from_xkb(min: usize, max: usize, first: usize, shift: &[Option<usize>], keys: &[(u8, [u8; 4], usize, &[u32])]) -> Vec<u32> {
    let mut out = vec![0; (max + 1 - min) * 8];
    for (i, &(groups, types, width, syms)) in keys.iter().enumerate() {
        let Some(row) = (first + i).checked_sub(min).filter(|r| r * 8 < out.len()) else { continue };
        if groups == 0 || width == 0 { continue }
        for g in 0..4 {
            let own = g % usize::from(groups);
            let at = |level: usize| syms.get(own * width + level).copied().unwrap_or(0);
            // the level Shift reaches; for a type without one (the keypad's, which Num Lock moves) its second level,
            // as the core map lists it
            let up = shift.get(usize::from(types[own])).copied().flatten().or((width > 1).then_some(1)).filter(|&l| l > 0 && l < width);
            out[row * 8 + 2 * g] = at(0);
            out[row * 8 + 2 * g + 1] = up.map_or(0, at);
        }
    }
    out
}

/// Why keys would not mean what they say, from the core state mask: a held modifier. The layout is no reason:
/// keys are looked up in the one in use.
fn keyboard_busy(mask: u16) -> Option<String> {
    let held: Vec<&str> = [(1, "Shift"), (4, "Control"), (8, "Alt"), (64, "Super"), (128, "AltGr")].iter()
        .filter(|(bit, _)| mask & bit != 0).map(|(_, n)| *n).collect();
    (!held.is_empty()).then(|| format!("{} is being held down", held.join(" + ")))
}

#[cfg(test)]
mod tests {
    use super::{keyboard_busy, X};
    #[test]
    fn locks_and_layouts_do_not_block_typing_but_modifiers_do() {
        assert_eq!(keyboard_busy(0), None);
        assert_eq!(keyboard_busy(2 | 16), None); // Caps Lock, Num Lock
        assert_eq!(keyboard_busy(1 << 13), None); // the second layout
        assert_eq!(keyboard_busy(1 | 4).unwrap(), "Shift + Control is being held down");
    }
    #[test]
    fn keys_are_found_in_the_layout_in_use() {
        // us,ru as the core map lists it: q/й, a/ф, Return the same in both
        let map = (24u8, 8u8, super::from_core(4, &[0x71, 0x51, 0x6ca, 0x6ea,  0xff0d, 0, 0xff0d, 0,  0x61, 0x41, 0x6c6, 0x6e6]));
        assert_eq!(X::lookup(&map, 0x71, 0), Some((24, false)));
        assert_eq!(X::lookup(&map, 0x71, 1), None, "q is not on the Russian layout");
        assert_eq!(X::lookup(&map, 0x6ea, 1), Some((24, true)), "Й is Shift on the q key");
        assert_eq!(X::lookup(&map, 0xff0d, 1), Some((25, false)));
        assert_eq!(X::lookup(&map, 0xff0d, 2), Some((25, false)), "Return is the same everywhere");
        assert_eq!(X::lookup(&map, 0x61, 2), None, "a third layout is unknown for keys that differ");
        assert_eq!(X::shortcut_key(&map, 0x61, 1), Some((26, false)), "ctrl+a where a is on the first layout");
    }
    #[test]
    fn the_xkb_map_knows_the_third_layout() {
        // us,ru,de: the key of q types q, й, q; the key of y types y, н, z; Return has one layout and wraps
        let shift = [Some(1), None, None];
        let q: &[u32] = &[0x71, 0x51, 0x6ca, 0x6ea, 0x71, 0x51];
        let y: &[u32] = &[0x79, 0x59, 0x6ce, 0x6ee, 0x7a, 0x5a];
        let ret: &[u32] = &[0xff0d];
        let kp5: &[u32] = &[0xff9d, 0xffb5];   // KP_Begin, and KP_5 with Num Lock
        let keys = [(3, [0, 0, 0, 0], 2, q), (3, [0, 0, 0, 0], 2, y), (1, [1, 0, 0, 0], 1, ret), (1, [2, 0, 0, 0], 2, kp5)];
        let map = (24u8, 8u8, super::from_xkb(24, 27, 24, &shift, &keys));
        assert_eq!(X::lookup(&map, 0xffb5, 0), Some((27, true)), "KP_5 is on its key's second level");
        assert_eq!(X::lookup(&map, 0x7a, 2), Some((25, false)), "z is on the y key in German");
        assert_eq!(X::lookup(&map, 0x5a, 2), Some((25, true)));
        assert_eq!(X::lookup(&map, 0x7a, 0), None);
        assert_eq!(X::lookup(&map, 0xff0d, 3), Some((26, false)), "Return wraps to every layout");
        assert_eq!(X::lookup(&map, 0x6ea, 1), Some((24, true)));
    }
}
