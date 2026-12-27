//! What the person beside the agent sees of its work: a name tag that goes with the pointer and says what it does, as in a document that
//! two write in at once, and a card with what was done, what is done now and what comes next. While the person has the mouse, a pointer of the agent's own
//! holds its place. All of it lets clicks through, and none of it is in the agent's pictures.
use crate::error::{x, R};
use crate::glow::{self, dir, TITLE};
use crate::mark::{self, Words};
use crate::x::{Rect, X};
use std::time::Duration;
use x11rb::connection::Connection;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

type Colour = [u8; 3];
pub const GROUND: Colour = [27, 29, 33];
pub const BLUE: Colour = [24, 104, 200];
pub const AMBER: Colour = [168, 92, 12];
pub const GREY: Colour = [84, 90, 100];
pub const WHITE: Colour = [250, 250, 250];
pub const PALE: Colour = [160, 166, 176];
pub const BRIGHT: Colour = [122, 190, 255];

/// A picture with see-through parts, as the compositor wants it: BGRA, colours already dimmed by how see-through they are.
pub struct Sheet { pub w: i32, pub h: i32, pub px: Vec<u8> }
impl Sheet {
    pub fn new(w: i32, h: i32) -> Sheet { Sheet { w: w.max(1), h: h.max(1), px: vec![0; (w.max(1) * h.max(1) * 4) as usize] } }
    fn blend(&mut self, x: i32, y: i32, c: Colour, a: f64) {
        if x < 0 || y < 0 || x >= self.w || y >= self.h || a <= 0.0 { return }
        let i = ((y * self.w + x) * 4) as usize;
        for (n, v) in [c[2], c[1], c[0], 255].into_iter().enumerate() { let p = &mut self.px[i + n]; *p = (f64::from(*p) * (1.0 - a) + f64::from(v) * a).round() as u8; }
    }
    /// A box with round corners, each with its own: top left, top right, bottom left, bottom right.
    pub fn plate(&mut self, r: &Rect, corners: [i32; 4], c: Colour, a: f64) {
        for y in r.y.max(0)..(r.y + r.h).min(self.h) { for x in r.x.max(0)..(r.x + r.w).min(self.w) {
            let (left, top) = (2 * (x - r.x) < r.w, 2 * (y - r.y) < r.h);
            let k = f64::from(corners[match (top, left) { (true, true) => 0, (true, false) => 1, (false, true) => 2, _ => 3 }].clamp(0, r.w.min(r.h) / 2));
            let from = |v: i32, start: i32, size: i32| { let v = f64::from(v - start) + 0.5; (k - v).max(v - (f64::from(size) - k)).max(0.0) };
            self.blend(x, y, c, a * (k + 0.5 - from(x, r.x, r.w).hypot(from(y, r.y, r.h))).clamp(0.0, 1.0));
        } }
    }
    pub fn words(&mut self, t: &Words, x: i32, y: i32) {
        for row in 0..t.h { for col in 0..t.w {
            let (tx, ty, i) = (x + col, y + row, ((row * t.w + col) * 4) as usize);
            if tx >= 0 && ty >= 0 && tx < self.w && ty < self.h { let o = ((ty * self.w + tx) * 4) as usize; self.px[o..o + 4].copy_from_slice(&t.px[i..i + 4]); }
        } }
    }
    /// Strokes of a pen this thick, with smooth edges and round ends. Where they cross, the colour is not doubled.
    pub fn line(&mut self, lines: &[Vec<(f64, f64)>], thick: f64, c: Colour, a: f64) {
        let half = thick / 2.0;
        let mut on = vec![0f32; (self.w * self.h) as usize];
        for p in lines { for k in 0..p.len().saturating_sub(1).max(1) {
            let (Some(&a), Some(&b)) = (p.get(k), p.get(k + 1).or(p.get(k))) else { continue };
            let (dx, dy) = (b.0 - a.0, b.1 - a.1);
            let far = dx * dx + dy * dy;
            for y in (a.1.min(b.1) - half - 1.0).max(0.0) as i32..((a.1.max(b.1) + half + 2.0) as i32).clamp(0, self.h) { for x in (a.0.min(b.0) - half - 1.0).max(0.0) as i32..((a.0.max(b.0) + half + 2.0) as i32).clamp(0, self.w) {
                let (px, py) = (f64::from(x) + 0.5 - a.0, f64::from(y) + 0.5 - a.1);
                let t = if far > 0.0 { ((px * dx + py * dy) / far).clamp(0.0, 1.0) } else { 0.0 };
                let v = (half + 0.5 - (px - t * dx).hypot(py - t * dy)).clamp(0.0, 1.0) as f32;
                let o = &mut on[(y * self.w + x) as usize]; if v > *o { *o = v }
            } }
        } }
        for y in 0..self.h { for x in 0..self.w { let v = on[(y * self.w + x) as usize]; if v > 0.0 { self.blend(x, y, c, a * f64::from(v)) } } }
    }
    /// Another picture on top of this one, see-through where it is.
    pub fn lay(&mut self, t: &Sheet, x: i32, y: i32) {
        for row in 0..t.h { for col in 0..t.w {
            let (tx, ty, i) = (x + col, y + row, ((row * t.w + col) * 4) as usize);
            if tx < 0 || ty < 0 || tx >= self.w || ty >= self.h { continue }
            let (o, left) = (((ty * self.w + tx) * 4) as usize, 255 - u32::from(t.px[i + 3]));
            for n in 0..4 { self.px[o + n] = (u32::from(t.px[i + n]) + u32::from(self.px[o + n]) * left / 255).min(255) as u8 }
        } }
    }
    /// The dark ground of a card, all over it.
    pub fn panel(&mut self, em: i32) {
        let (all, round, rim) = (Rect { x: 0, y: 0, w: self.w, h: self.h }, em * 3 / 4, (em / 16).max(1));
        self.plate(&all, [round; 4], [70, 78, 92], 1.0);
        self.plate(&Rect { x: rim, y: rim, w: all.w - 2 * rim, h: all.h - 2 * rim }, [round - rim; 4], GROUND, 1.0);
    }
    /// A filled shape with smooth edges, its corners given in dots.
    fn shape(&mut self, p: &[(f64, f64)], c: Colour) {
        let inside = |x: f64, y: f64| { let mut odd = false; for i in 0..p.len() { let (a, b) = (p[i], p[(i + 1) % p.len()]); if (a.1 > y) != (b.1 > y) && x < (b.0 - a.0) * (y - a.1) / (b.1 - a.1) + a.0 { odd = !odd } } odd };
        let ends = |v: &dyn Fn(&(f64, f64)) -> f64, most: i32| (p.iter().map(v).fold(f64::MAX, f64::min).floor().max(0.0) as i32, (p.iter().map(v).fold(0.0, f64::max).ceil() as i32 + 1).min(most));
        let ((left, right), (top, bottom)) = (ends(&|p| p.0, self.w), ends(&|p| p.1, self.h));
        for y in top..bottom { for x in left..right {
            let n = (0..16).filter(|k| inside(f64::from(x) + f64::from(k % 4) / 4.0 + 0.125, f64::from(y) + f64::from(k / 4) / 4.0 + 0.125)).count();
            self.blend(x, y, c, n as f64 / 16.0);
        } }
    }
}

/// The size of the letters on this monitor.
pub fn em(monitor: &Rect) -> i32 { (monitor.w / 98).min(monitor.h / 59).clamp(13, 34) }

/// The agent's own pointer: an arrow in its colour with a light edge.
fn arrow(em: i32) -> Sheet {
    let k = f64::from(em) * 1.5 / 20.0;
    let form: [(f64, f64); 7] = [(0.0, 0.0), (0.0, 17.2), (4.1, 13.4), (7.0, 20.0), (9.9, 18.8), (7.1, 12.3), (12.6, 12.3)];
    let at = |grow: f64| form.iter().map(|p| ((p.0 + (p.0 - 4.5).signum() * grow + 2.0) * k, (p.1 + (p.1 - 9.0).signum() * grow + 2.0) * k)).collect::<Vec<_>>();
    let mut s = Sheet::new((17.0 * k) as i32, (25.0 * k) as i32);
    s.shape(&at(1.2), WHITE);
    s.shape(&at(0.0), BLUE);
    s
}

/// The tag beside the pointer.
pub fn tag(text: &str, em: i32, ground: Colour) -> R<Sheet> { plaque(text, em, ground, 26 * em, em / 8) }
/// The same without the corner that points at something, for a film.
/// What a film says in the middle of the picture, as wide as there is room.
pub fn notice(text: &str, em: i32, wide: i32) -> R<Sheet> { plaque(text, em, BLUE, (40 * em).min(wide * 8 / 10), em * 3 / 5) }
/// The card as the lower part of a tall film: the job, what has just been done, what is done now, and what comes next.
pub fn band(k: &Work, wide: i32, high: i32) -> R<Sheet> {
    let mut s = Sheet::new(wide, high);
    s.plate(&Rect { x: 0, y: 0, w: wide, h: high }, [0; 4], GROUND, 1.0);
    let (em, pad) = (wide / 24, wide / 18);
    // it has to fit: the least important lines go first
    let (mut before, mut after) = (2, 3);
    loop {
        let part = Work { job: k.job.clone(), done: k.done.iter().skip(k.done.len().saturating_sub(before)).cloned().collect(), now: k.now.clone(), next: k.next.iter().take(after).cloned().collect() };
        let (c, _) = lines(&part, em, wide - 2 * pad, "", false)?;
        if c.h > high - em / 2 && (before, after) != (0, 0) { if after > 1 { after -= 1 } else if before > 1 { before -= 1 } else if after > 0 { after = 0 } else { before = 0 } continue }
        for y in 0..c.h { for x in 0..c.w { let i = ((y * c.w + x) * 4) as usize; let (tx, ty) = (x + pad - em, y + em / 4); if tx >= 0 && tx < wide && ty < high && c.px[i + 3] > 0 { let o = ((ty * wide + tx) * 4) as usize; s.px[o..o + 4].copy_from_slice(&c.px[i..i + 4]) } } }
        return Ok(s)
    }
}
pub fn caption(text: &str, em: i32, ground: Colour) -> R<Sheet> { plaque(text, em, ground, 40 * em, em * 3 / 5) }
fn plaque(text: &str, em: i32, ground: Colour, wrap: i32, corner: i32) -> R<Sheet> {
    let t = mark::words(text, f64::from(em), wrap, false, ground, WHITE)?;
    let (px, py) = (em * 3 / 5, em * 3 / 10);
    let mut s = Sheet::new(t.w + 2 * px, t.h + 2 * py);
    let round = em * 3 / 5;
    s.plate(&Rect { x: 0, y: 0, w: s.w, h: s.h }, [corner, round, round, round], ground, 1.0);
    s.words(&t, px, py);
    Ok(s)
}

/// The sign at the top of the screen, for what concerns the person: whose turn it is, and what is about to happen. Its size and its pixels.
pub fn banner(text: &str, monitor_w: i32, theirs: bool, bar: i32) -> R<(u16, u16, Vec<u8>)> {
    let em = (monitor_w / 86).clamp(14, 38);
    // as high as the bar of the desktop, where it has room there and still can be read
    let slim = theirs && (24..=em * 5 / 2).contains(&bar);
    let em = if slim { em.min(bar * 11 / 20) } else { em };
    let (ground, rim) = if theirs { (GROUND, [70, 78, 92]) } else { (BLUE, [90, 160, 240]) };
    // the first sentence is the message, the rest explains it
    let (head, rest) = text.split_once(". ").map_or((text, ""), |(h, r)| (h, r));
    let a = mark::words(head, f64::from(em) * 1.05, monitor_w * 3 / 5, true, ground, WHITE)?;
    let b = if rest.is_empty() { None } else { Some(mark::words(&line(rest), f64::from(em) * 0.95, monitor_w * 3 / 5, false, ground, if theirs { PALE } else { [214, 230, 250] })?) };
    let (px, py, gap) = (em * 6 / 5, if slim { em / 8 } else { em * 3 / 5 }, em * 4 / 5);
    let w = a.w + b.as_ref().map_or(0, |b| b.w + gap) + 2 * px;
    let h = a.h.max(b.as_ref().map_or(0, |b| b.h)) + 2 * py;
    let mut s = Sheet::new(w, h);
    let line_w = (em / 14).max(1);
    s.plate(&Rect { x: 0, y: 0, w, h }, [h / 2; 4], rim, 1.0);
    s.plate(&Rect { x: line_w, y: line_w, w: w - 2 * line_w, h: h - 2 * line_w }, [h / 2; 4], ground, 1.0);
    s.words(&a, px, (h - a.h) / 2);
    if let Some(b) = &b { s.words(b, px + a.w + gap, (h - b.h) / 2) }
    Ok((w as u16, h as u16, s.px))
}

/// What the card tells.
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Work { pub job: String, pub done: Vec<(bool, String)>, pub now: String, pub next: Vec<String> }
/// So many of the steps before are shown.
const SHOWN: usize = 3;
/// So many of the steps to come are shown.
const AHEAD: usize = 5;
impl Work {
    fn file() -> std::path::PathBuf { dir().join("work") }
    pub fn read() -> Work { std::fs::read_to_string(Work::file()).map(|t| Work::from(&t)).unwrap_or_default() }
    pub fn from(t: &str) -> Work {
        let mut w = Work::default();
        for (kind, text) in t.lines().filter_map(|l| l.split_once('\t')) { let text = text.to_string(); match kind {
            "job" => w.job = text, "done" => w.done.push((true, text)), "not" => w.done.push((false, text)), "now" => w.now = text, "next" => w.next.push(text), _ => {} } }
        w
    }
    fn text(&self) -> String {
        let mut t = format!("job\t{}\n", self.job);
        for (well, d) in &self.done { t += &format!("{}\t{d}\n", if *well { "done" } else { "not" }) }
        t += &format!("now\t{}\n", self.now);
        for n in &self.next { t += &format!("next\t{n}\n") }
        t
    }
    pub fn write(&self) { let _ = std::fs::create_dir_all(dir()); let tmp = dir().join(format!("work.{}", std::process::id())); if std::fs::write(&tmp, self.text()).is_ok() { let _ = std::fs::rename(tmp, Work::file()); } }
    pub fn forget() { let _ = std::fs::remove_file(Work::file()); }
    pub fn is_empty(&self) -> bool { self.job.is_empty() && self.now.is_empty() && self.done.is_empty() && self.next.is_empty() }
}
/// How a line on the card begins that holds what the person told the agent.
pub const SAID: &str = "You said: ";
/// And one that holds what the person changed with their own hands.
pub const CHANGED: &str = "You changed ";
/// One line, not too long, for the person to read.
pub fn line(t: &str) -> String {
    let t = t.split_whitespace().collect::<Vec<_>>().join(" ");
    let t = t.trim_end_matches('.');
    let short: String = t.chars().filter(|c| !c.is_control()).take(90).collect();
    let mut c = short.chars();
    c.next().map(|f| f.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() + if t.chars().count() > 90 { "…" } else { "" }
}

/// What the person can press on the card while the computer is theirs.
const TELL: &str = "Tell the agent something";

/// The card, and where on it the button is, if it has one.
fn card(k: &Work, em: i32, hint: &str, tell: bool) -> R<(Sheet, Option<Rect>)> { lines(k, em, 21 * em, hint, tell) }
fn lines(k: &Work, em: i32, wrap: i32, hint: &str, tell: bool) -> R<(Sheet, Option<Rect>)> {
    let (pad, small) = (em, f64::from(em) * 0.8);
    let size = f64::from(em) * 0.92;
    // what stands before a line, the line, and the room above it
    let mut rows: Vec<(&str, Colour, Words, i32)> = vec![];
    let w = |t: &str, size: f64, bold: bool, ink: Colour| mark::words(t, size, wrap, bold, GROUND, ink);
    if !k.job.is_empty() { rows.push(("", WHITE, w(&k.job, size, true, WHITE)?, 0)); }
    for (well, d) in k.done.iter().skip(k.done.len().saturating_sub(SHOWN)) { rows.push((if *well { "tick" } else { "cross" }, PALE, w(d, size, false, PALE)?, em / 3)); }
    if !k.now.is_empty() { rows.push(("now", BRIGHT, w(&k.now, size, true, WHITE)?, em / 3)); }
    for n in k.next.iter().take(AHEAD) { rows.push(("next", PALE, w(n, size, false, PALE)?, em / 3)); }
    if k.next.len() > AHEAD { rows.push(("more", PALE, w(&format!("and {} more", k.next.len() - AHEAD), small, false, PALE)?, em / 4)); }
    if crate::said::waits() { rows.push(("next", PALE, w("What you said is read first", size, false, PALE)?, em / 3)); }
    let words = if tell { Some(mark::words(TELL, size, wrap, true, BLUE, WHITE)?) } else { None };
    let room = words.as_ref().map_or(0, |b| b.h + em * 3 / 2);
    if !hint.is_empty() || tell { rows.push(("", PALE, w(hint, small, false, PALE)?, em * 2 / 3)); }
    let lead = em * 3 / 2;
    let left = |mark: &str| if mark.is_empty() { 0 } else { lead };
    let wide = rows.iter().map(|r| r.2.w + left(r.0)).max().unwrap_or(1).max(15 * em);
    let high: i32 = rows.iter().map(|r| r.2.h + r.3).sum::<i32>() + room;
    let mut s = Sheet::new(wide + 2 * pad, high + 2 * pad * 4 / 5);
    if !hint.is_empty() { s.panel(em); }
    let mut y = pad * 4 / 5;
    let (mut at, end) = (None, rows.len() - 1);
    for (n, (mark, ink, t, above)) in rows.iter().enumerate() {
        if let (true, Some(b)) = (n == end, &words) {
            let r = Rect { x: pad, y: y + em * 2 / 3, w: wide, h: b.h + em * 3 / 4 };
            s.plate(&r, [em / 2; 4], BLUE, 1.0);
            s.words(b, r.x + (r.w - b.w) / 2, r.y + (r.h - b.h) / 2);
            y = r.y + r.h;
            at = Some(r);
        }
        y += above;
        let (mx, my, e) = (f64::from(pad), f64::from(y) + size * 0.22, size);
        let thick = e * 0.13;
        match *mark {
            "tick" | "cross" => check(&mut s, *mark == "tick", (mx, my), e),
            "now" => s.shape(&[(mx + e * 0.1, my), (mx + e * 0.68, my + e * 0.4), (mx + e * 0.1, my + e * 0.8)], *ink),
            "next" => { let d = (e * 0.5) as i32; let r = Rect { x: pad + (e * 0.12) as i32, y: my as i32 + (e * 0.15) as i32, w: d, h: d }; let t = (thick as i32).max(1); s.plate(&r, [d; 4], *ink, 1.0); s.plate(&Rect { x: r.x + t, y: r.y + t, w: d - 2 * t, h: d - 2 * t }, [d; 4], GROUND, 1.0); }
            _ => {}
        }
        s.words(t, pad + left(mark), y);
        y += t.h;
    }
    Ok((s, at))
}

/// The first and the last picture of a film: the job in large letters; at the end what was done as well, and how long it took.
pub fn poster(job: &str, end: Option<(&Work, &str)>, em: i32, w: i32) -> R<Sheet> {
    let ground = GROUND;
    let wrap = w * 7 / 10;
    let mut parts: Vec<(Option<bool>, Words, i32)> = vec![];
    let big = f64::from(em) * if end.is_some() { 1.7 } else { 2.3 };
    if !job.is_empty() { parts.push((None, mark::words(job, big, wrap, true, ground, WHITE)?, 0)); }
    if let Some((k, took)) = end {
        let many = k.done.len();
        for (well, d) in k.done.iter().skip(many.saturating_sub(6)) { parts.push((Some(*well), mark::words(d, f64::from(em) * 1.15, wrap, false, ground, PALE)?, em * 3 / 5)); }
        parts.push((None, mark::words(took, f64::from(em) * 1.15, wrap, true, ground, BRIGHT)?, em * 8 / 5));
    }
    parts.push((None, mark::words(if end.is_some() { "glowhand" } else { "done by an agent, with glowhand" }, f64::from(em), wrap, false, ground, PALE)?, em * 6 / 5));
    let high: i32 = parts.iter().map(|p| p.1.h + p.2).sum();
    let wide = parts.iter().map(|p| p.1.w + if p.0.is_some() { em * 2 } else { 0 }).max().unwrap_or(1);
    let (left, mut y) = (em * 2, em * 2);
    let mut s = Sheet::new(wide + em * 4, high + em * 4);
    let all = Rect { x: 0, y: 0, w: s.w, h: s.h };
    s.plate(&all, [em; 4], ground, 1.0);
    for (mark, t, above) in &parts {
        y += above;
        if let Some(well) = mark { let e = f64::from(em) * 1.1; check(&mut s, *well, (f64::from(left), f64::from(y) + e * 0.25), e); }
        s.words(t, left + if mark.is_some() { em * 2 } else { 0 }, y);
        y += t.h;
    }
    Ok(s)
}
/// A tick for what went well, a cross for what did not.
pub fn check(s: &mut Sheet, well: bool, (x, y): (f64, f64), e: f64) {
    let thick = e * 0.13;
    let stroke = |a: (f64, f64), b: (f64, f64)| { let (dx, dy) = (b.0 - a.0, b.1 - a.1); let l = dx.hypot(dy).max(0.01); let (nx, ny) = (-dy / l * thick / 2.0, dx / l * thick / 2.0);
        [(x + a.0 + nx, y + a.1 + ny), (x + b.0 + nx, y + b.1 + ny), (x + b.0 - nx, y + b.1 - ny), (x + a.0 - nx, y + a.1 - ny)] };
    let (lines, ink) = if well { ([((0.05, 0.42), (0.3, 0.68)), ((0.26, 0.68), (0.72, 0.12))], BRIGHT) } else { ([((0.12, 0.16), (0.6, 0.64)), ((0.6, 0.16), (0.12, 0.64))], [232, 160, 84]) };
    for (a, b) in lines { s.shape(&stroke((a.0 * e, a.1 * e), (b.0 * e, b.1 * e)), ink) }
}

/// What is needed to put a picture on the screen as a window.
pub struct Kit<'a> { pub s: &'a X, pub depth: u8, pub visual: u32, pub cmap: u32, pub gc: Gcontext, pub composited: bool }

/// One such window: it is drawn anew only when it shows something else.
#[derive(Default)]
pub struct Plate { win: Option<Window>, shows: String, at: (i32, i32), size: (i32, i32) }
impl Plate {
    pub fn is(&self, w: Window) -> bool { self.win == Some(w) }
    pub fn window(&self) -> Option<Window> { self.win }
    /// Whether it had to be drawn, as a new window.
    pub fn put(&mut self, k: &Kit, shows: String, make: impl FnOnce() -> R<Sheet>, place: impl FnOnce(i32, i32) -> (i32, i32)) -> R<bool> {
        let c = &k.s.c;
        if self.win.is_none() || self.shows != shows {
            let doing = "drawing a sign";
            let sheet = make()?;
            let at = place(sheet.w, sheet.h);
            let win = x(c.generate_id(), doing)?;
            let pix = x(c.generate_id(), doing)?;
            x(c.create_pixmap(k.depth, pix, k.s.root, sheet.w as u16, sheet.h as u16), doing)?;
            // a request holds only so much: a few rows at a time
            let rows = ((200_000 / (sheet.w * 4)).max(1)) as usize;
            for (n, part) in sheet.px.chunks(rows * sheet.w as usize * 4).enumerate() {
                x(c.put_image(ImageFormat::Z_PIXMAP, pix, k.gc, sheet.w as u16, (part.len() / (sheet.w as usize * 4)) as u16, 0, (n * rows) as i16, 0, k.depth, part), doing)?;
            }
            let aux = CreateWindowAux::new().override_redirect(1).border_pixel(0).colormap(k.cmap).background_pixmap(pix);
            x(c.create_window(k.depth, win, k.s.root, at.0 as i16, at.1 as i16, sheet.w as u16, sheet.h as u16, 0, WindowClass::INPUT_OUTPUT, k.visual, &aux), doing)?;
            x(c.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, TITLE.as_bytes()), doing)?;
            x(c.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, win, 0, 0, &[]), doing)?;
            if !k.composited {
                // without a compositor nothing is see-through, so what is outside the shape is cut away
                let spans: Vec<Rectangle> = (0..sheet.h).filter_map(|y| { let row = &sheet.px[(y * sheet.w * 4) as usize..((y + 1) * sheet.w * 4) as usize]; let on = |x: &i32| row[(x * 4 + 3) as usize] > 127; let a = (0..sheet.w).find(on)?; let b = (0..sheet.w).rev().find(on)?; Some(Rectangle { x: a as i16, y: y as i16, width: (b - a + 1) as u16, height: 1 }) }).collect();
                x(c.shape_rectangles(shape::SO::SET, shape::SK::BOUNDING, ClipOrdering::UNSORTED, win, 0, 0, &spans), doing)?;
            }
            let _ = c.free_pixmap(pix);
            // the new one stands before the old one goes, so that nothing flickers
            x(c.map_window(win), doing)?;
            if let Some(old) = self.win.replace(win) { let _ = c.destroy_window(old); }
            (self.shows, self.at, self.size) = (shows, at, (sheet.w, sheet.h));
            return Ok(true);
        } else {
            let at = place(self.size.0, self.size.1);
            if at != self.at { if let Some(w) = self.win { let _ = c.configure_window(w, &ConfigureWindowAux::new().x(at.0).y(at.1)); } self.at = at; }
        }
        Ok(false)
    }
    pub fn raise(&self, k: &Kit) { if let Some(w) = self.win { let _ = k.s.c.map_window(w); let _ = k.s.c.configure_window(w, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE)); } }
    pub fn gone(&mut self, k: &Kit) { if let Some(w) = self.win.take() { let _ = k.s.c.destroy_window(w); } }
}

/// How things stand, as the glow sees it.
#[derive(Clone, Copy, PartialEq)]
pub enum Turn { Agent, Theirs(Duration), Nobody }

/// What the agent does, in words for the person. `doing` is what the command calls itself.
pub fn words(doing: &str, field: &str, for_s: u64) -> String {
    let quoted = |t: &str| t.trim().trim_matches('"').to_string();
    let (verb, rest) = doing.split_once(' ').unwrap_or((doing, ""));
    match verb {
        "click" | "press" if rest.starts_with('"') => format!("Pressing “{}”", quoted(rest)),
        "click" => "Pressing here".into(),
        "press" => format!("Pressing {rest}"),
        "hover" => if rest.starts_with('"') { format!("Pointing at “{}”", quoted(rest)) } else { "Pointing here".into() },
        "set" => format!("Setting “{}”", quoted(rest)),
        "typing" | "pasting" if rest.ends_with("character") || rest.ends_with("characters") => { let v = if verb == "typing" { "Typing" } else { "Pasting" }; if field.is_empty() { v.into() } else { format!("{v} into “{field}”") } }
        "open" => format!("Opening {rest}"),
        "scroll" => "Scrolling".into(), "drag" => "Dragging".into(), "focus" => "Going to a window".into(), "close" => "Closing a window".into(),
        "maximize" | "unmaximize" | "fullscreen" | "minimize" | "tile" | "move" => "Arranging a window".into(),
        "waiting" => { let t = line(doing); if for_s >= 2 { format!("{t}  ·  {for_s} s") } else { t } }
        _ => line(doing),
    }
}

#[derive(Default)]
pub struct Signs { tag: Plate, arrow: Plate, card: Plate, corner: Option<(u32, usize)>, held: Option<(i32, i32)>, points: bool, button: Option<Rect> }
impl Signs {
    /// All of it, as it should be now. Called a few times a second, and more often while the pointer moves.
    pub fn show(&mut self, k: &Kit, turn: Turn, monitor: &Rect, hint: &str) {
        let em = em(monitor);
        let work = Work::read();
        if turn == Turn::Nobody { self.gone(k); crate::turn::button(None); return }
        if work.is_empty() { self.card.gone(k) } else {
            let corner = self.corner(k, monitor);
            // in their turn it has a button, which is the one part of it that takes a click
            let tell = matches!(turn, Turn::Theirs(_)) && !crate::ask::open();
            let mut button = None;
            let _ = self.card.put(k, format!("{}{hint}{tell}{}", work.text(), crate::said::waits()), || card(&work, em, hint, tell).map(|(s, b)| { button = Some(b); s }), |w, h| {
                let (v, gap) = (k.s.workarea(), em * 3 / 2);
                let (l, r) = (v.x.max(monitor.x) + gap, (v.x + v.w).min(monitor.x + monitor.w) - gap - w);
                let (t, b) = (v.y.max(monitor.y) + gap, (v.y + v.h).min(monitor.y + monitor.h) - gap - h);
                [(r, b), (l, b), (r, t), (l, t)][corner]
            });
            if let (Some(b), Some(w)) = (button, self.card.win) {
                self.button = b;
                if let Some(r) = &b { let _ = k.s.c.shape_rectangles(shape::SO::SET, shape::SK::INPUT, ClipOrdering::UNSORTED, w, 0, 0, &[Rectangle { x: r.x as i16, y: r.y as i16, width: r.w as u16, height: r.h as u16 }]); }
            }
            self.card.raise(k);
        }
        let at = self.card.at;
        crate::turn::button(self.button.filter(|_| self.card.win.is_some()).map(|r| (Rect { x: at.0 + r.x, y: at.1 + r.y, w: r.w, h: r.h }, Rect { x: at.0, y: at.1, w: self.card.size.0, h: self.card.size.1 })));
        let read = |n: &str| std::fs::read_to_string(dir().join(n)).unwrap_or_default();
        let age = |n: &str| std::fs::metadata(dir().join(n)).and_then(|m| m.modified()).ok().and_then(|m| m.elapsed().ok());
        let (doing, why) = (read("doing"), read("why"));
        let busy = match (age("doing"), age("idle")) { (Some(d), Some(i)) => d < i, (Some(_), None) => true, _ => false };
        let (text, ground) = match turn {
            Turn::Theirs(_) => ("I wait here".to_string(), GREY),
            // that they were heard is no trouble
            _ if !why.is_empty() => { let ink = if why.starts_with(crate::error::HEARD) { BLUE } else { AMBER }; (why, ink) }
            // between two commands the agent reads what came of the last one, and decides
            _ if !busy && age("idle").is_some_and(|i| i.as_millis() > 900) || doing == glow::IN_CONTROL => ("Thinking".to_string(), BLUE),
            _ => (words(&doing, &read("field"), age("doing").map_or(0, |a| a.as_secs())), BLUE),
        };
        self.points = busy && matches!(doing.split(' ').next(), Some("click" | "hover" | "drag" | "scroll" | "open"));
        let Some(pointer) = self.stands(k, em) else { return };
        // in their turn the agent's pointer stays where it was, and shows that it has a place to come back to
        let at = match turn { Turn::Theirs(_) => *self.held.get_or_insert(self.last(pointer, em)), _ => { self.held = None; pointer } };
        if matches!(turn, Turn::Theirs(_)) {
            let _ = self.arrow.put(k, format!("{em}"), || Ok(arrow(em)), |_, _| (at.0 - em / 7, at.1 - em / 7));
            self.arrow.raise(k);
        } else { self.arrow.gone(k) }
        let _ = self.tag.put(k, format!("{text}{ground:?}"), || tag(&text, em, ground), |w, h| beside(at, w, h, monitor, em));
        self.tag.raise(k);
    }
    /// Where the tag belongs. That is the pointer; but when the person has left it in a window of theirs and the agent goes on with letters and keys,
    /// it is the window that these go to: the framed field, or its lower corner.
    fn stands(&self, k: &Kit, em: i32) -> Option<(i32, i32)> {
        let p = k.s.pointer_at()?;
        if self.points { return Some(p) }
        let front = k.s.active();
        let Ok(g) = k.s.geometry(front) else { return Some(p) };
        // over a menu, or the desktop, it is not in anybody's window
        let at = k.s.window_at(p.0, p.1);
        if g.has(p.0, p.1) || at.is_none_or(|w| w == front || k.s.is_popup(w) || k.s.is_backdrop(w)) || !crate::film::worked().contains(&front) { return Some(p) }
        let f = std::fs::read_to_string(dir().join("frame")).unwrap_or_default();
        let v: Vec<i32> = f.split(' ').filter_map(|n| n.parse().ok()).collect();
        if let [x, y, w, h, ..] = v[..] { if h < em * 5 && g.has(x + w / 2, y + h / 2) { return Some((x + w / 3, y + h - em)) } }
        Some((g.x + g.w * 2 / 3, g.y + g.h - em * 5))
    }
    /// Only the tag goes along with the pointer.
    pub fn follow(&mut self, k: &Kit, monitor: &Rect) {
        if self.held.is_some() || self.tag.win.is_none() { return }
        let Some(p) = self.stands(k, em(monitor)) else { return };
        let to = beside(p, self.tag.size.0, self.tag.size.1, monitor, em(monitor));
        if to != self.tag.at { if let Some(w) = self.tag.win { let _ = k.s.c.configure_window(w, &ConfigureWindowAux::new().x(to.0).y(to.1)); let _ = k.s.c.flush(); } self.tag.at = to; }
    }
    /// Where the agent's pointer was when the person took it: the tag was still beside it.
    fn last(&self, now: (i32, i32), em: i32) -> (i32, i32) { if self.tag.win.is_some() { (self.tag.at.0 - em, self.tag.at.1 - em * 5 / 4) } else { now } }
    pub fn gone(&mut self, k: &Kit) { self.tag.gone(k); self.arrow.gone(k); self.card.gone(k); self.held = None; }
    /// The corner that covers least of the window that is worked in. It stays there until another window comes to the front.
    fn corner(&mut self, k: &Kit, m: &Rect) -> usize {
        let front = k.s.active();
        if let Some((_, c)) = self.corner.filter(|c| c.0 == front) { return c }
        let Ok(g) = k.s.geometry(front) else { return self.corner.map_or(0, |c| c.1) };
        let (w, h) = if self.card.win.is_some() { self.card.size } else { (m.w / 5, m.h / 5) };
        let on = |x: i32, y: i32, g: &Rect| i64::from(((x + w).min(g.x + g.w) - x.max(g.x)).max(0)) * i64::from(((y + h).min(g.y + g.h) - y.max(g.y)).max(0));
        // the pane of the assistant is read while the work goes on
        let pane = k.s.pane().filter(|p| p.0 != front).map(|p| p.1);
        let over = |x: i32, y: i32| on(x, y, &g) + pane.as_ref().map_or(0, |p| on(x, y, p));
        let (r, b) = (m.x + m.w - w, m.y + m.h - h);
        let at = [(r, b), (m.x, b), (r, m.y), (m.x, m.y)];
        let was = self.corner.map(|c| c.1);
        // the one it is in already, as long as another is not clearly better
        let best = (0..4).min_by_key(|i| (over(at[*i].0, at[*i].1), Some(*i) != was, *i)).unwrap_or(0);
        self.corner = Some((front, best));
        best
    }
}
/// Below the pointer and a little to its right; on the other side where the screen ends.
fn beside(p: (i32, i32), w: i32, h: i32, m: &Rect, em: i32) -> (i32, i32) {
    // clear of the spot itself: what is pressed there, and its ripple, stay in sight
    let (x, y) = (p.0 + em * 8 / 5, p.1 + em * 8 / 5);
    (if x + w > m.x + m.w { (p.0 - em / 2 - w).max(m.x) } else { x }, if y + h > m.y + m.h { (p.1 - em / 2 - h).max(m.y) } else { y })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_says_what_is_done_in_plain_words() {
        for (doing, field, says) in [("click \"Save\"", "", "Pressing “Save”"), ("press ctrl+s", "", "Pressing ctrl+s"), ("typing 9 characters", "Name", "Typing into “Name”"), ("typing 1 character", "", "Typing"),
            ("click at 4,5", "", "Pressing here"), ("open mousepad", "", "Opening mousepad"), ("filling in a form", "", "Filling in a form")] { assert_eq!(words(doing, field, 0), says) }
        assert_eq!(words("waiting for “Done”", "", 7), "Waiting for “Done”  ·  7 s");
    }
    #[test]
    fn the_work_reads_back() {
        let w = Work { job: "Order pots".into(), done: vec![(true, "Open the shop".into()), (false, "Find the form".into())], now: "Fill it in".into(), next: vec!["Review it".into()] };
        assert_eq!(Work::from(&w.text()), w);
    }
    #[test]
    fn a_line_is_one_line() { assert_eq!(line("  open the\nshop. "), "Open the shop"); assert_eq!(line(&"x".repeat(200)).chars().count(), 91); }
    #[test]
    fn the_tag_stays_on_the_screen() {
        let m = Rect { x: 0, y: 0, w: 1000, h: 800 };
        for p in [(0, 0), (999, 799), (500, 790), (990, 10)] { let (x, y) = beside(p, 200, 30, &m, 16); assert!(x >= 0 && y >= 0 && x + 200 <= 1000 && y + 30 <= 800 && !(Rect { x, y, w: 200, h: 30 }).has(p.0, p.1), "{p:?} {x},{y}") }
    }
}
