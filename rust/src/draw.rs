//! `hand draw`: circles, boxes and arrows on the live screen, for the person: press here, then there. They let every click through, stay out of the
//! agent's own pictures, follow what they are drawn round, and go when it is pressed. A process of its own keeps them, as they outlive the glow.
use crate::error::{x, Fail, R};
use crate::glow::{self, dir};
use crate::mark;
use crate::sign::{self, Kit, Plate, Sheet};
use crate::x::{sleep, Rect, X};
use std::fs;
use std::os::fd::AsRawFd;
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, Receiver, Sender};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};
use x11rb::connection::Connection;
use x11rb::protocol::xinput::{self as xi, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;

/// Not the blue of the glow, which means hands off: these are for the person's hand.
const INK: [u8; 3] = [236, 108, 16];
const GROUND: [u8; 3] = [178, 74, 6];
/// More than this at once nobody follows.
const MOST: usize = 9;
const LONGEST_NOTE: usize = 90;
pub const STAYS: u64 = 120;
pub const LONGEST: u64 = 600;
/// What is to be shown, and what became of it.
const WANTED: &str = "draw";
const STATE: &str = "draw.state";
/// The strokes are drawn in so many steps.
const STEPS: u32 = 6;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Shape { Circle, Box, Arrow }
impl Shape {
    fn name(self) -> &'static str { match self { Shape::Circle => "circle", Shape::Box => "box", Shape::Arrow => "arrow" } }
    pub fn read(t: &str) -> R<Shape> {
        [Shape::Circle, Shape::Box, Shape::Arrow].into_iter().find(|s| s.name() == t.trim())
            .ok_or_else(|| Fail::new("BAD_SHAPE", format!("there is no shape {t:?}; nothing was drawn")).next("--shape circle, box or arrow; without it the fitting one is taken"))
    }
    /// A point has no size to go round, and a circle round something long, such as a line of a menu, goes through its neighbours.
    fn fitting(r: &Rect) -> Shape { if r.w < 4 || r.h < 4 { Shape::Arrow } else if r.w > 5 * r.h || r.w > 700 || r.h > 260 { Shape::Box } else { Shape::Circle } }
}

/// Whether another control begins this near to it, as in a row of menus. What it stands in, or what stands in it, is no neighbour.
fn crowded(r: &Rect, others: &[Rect], near: i32) -> bool {
    let inside = |a: &Rect, b: &Rect| a.x >= b.x - 2 && a.y >= b.y - 2 && a.x + a.w <= b.x + b.w + 2 && a.y + a.h <= b.y + b.h + 2;
    others.iter().any(|o| over(&grown(r, near), o) > 0 && !inside(o, r) && !inside(r, o))
}
/// One thing to be shown: in which window (0: none), round what, the name by which it is found again when it moves, and the words beside it.
#[derive(Clone, PartialEq, Debug)]
pub struct Item { pub w: u32, pub shape: Shape, pub r: Rect, pub name: String, pub note: String }
impl Item {
    pub fn new(w: u32, r: Rect, name: &str, note: &str, shape: Option<Shape>) -> Item { Item { w, shape: shape.unwrap_or_else(|| Shape::fitting(&r)), r, name: plain(name), note: plain(note) } }
    /// A circle would go through close neighbours: then a box, on the edge of the thing itself. `others`: as `others` gives them, from the corner `from`.
    pub fn among(mut self, others: &[Rect], from: (i32, i32)) -> Item {
        let here: Vec<Rect> = others.iter().map(|r| Rect { x: r.x + from.0, y: r.y + from.1, ..*r }).collect();
        if self.shape == Shape::Circle && crowded(&self.r, &here, (self.r.h / 3).clamp(4, 16)) { self.shape = Shape::Box }
        self
    }
    fn line(&self) -> String { format!("{}\t{}\t{}\t{}\t{}\t{}\t{}\t{}", self.w, self.shape.name(), self.r.x, self.r.y, self.r.w, self.r.h, self.name, self.note) }
    fn read(t: &str) -> Option<Item> {
        let p: Vec<&str> = t.split('\t').collect();
        let [w, shape, x, y, wide, high, name, note] = p[..] else { return None };
        let n = |t: &str| t.parse::<i32>().ok();
        Some(Item { w: w.parse().ok()?, shape: Shape::read(shape).ok()?, r: Rect { x: n(x)?, y: n(y)?, w: n(wide)?, h: n(high)? }, name: name.into(), note: note.into() })
    }
}
fn plain(t: &str) -> String { t.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).collect() }
fn now() -> f64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64()) }
/// Written whole or not at all, as the other side reads it at any moment.
fn put(name: &str, text: &str) {
    let _ = fs::create_dir_all(dir());
    let tmp = dir().join(format!("{name}.{}", std::process::id()));
    if fs::write(&tmp, text).is_ok() { let _ = fs::rename(&tmp, dir().join(name)); }
}
fn lock() -> Option<fs::File> {
    let f = fs::OpenOptions::new().create(true).append(true).open(dir().join("draw.lock")).ok()?;
    (unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(f)
}

// ----- the command -----
pub fn clear() -> bool { fs::remove_file(dir().join(WANTED)).is_ok() }

/// Where a control of this name is now: the usable ones first, then anything else that is called so. `was`: which of several, the one nearest to there.
pub fn whereabouts(s: &X, w: u32, wanted: &str, was: Option<&Rect>) -> R<Vec<Rect>> {
    let (ax, nodes) = crate::access_drawn(s, w)?;
    let area = s.geometry(w)?;
    let wanted = wanted.to_lowercase();
    let (found, _) = crate::controls(&ax, &nodes, area);
    let mut all: Vec<Rect> = found.iter().filter(|c| c.2.to_lowercase() == wanted).map(|c| nodes[c.0].rect).map(|r| Rect { x: r.0, y: r.1, w: r.2, h: r.3 }).collect();
    if all.is_empty() {
        all = nodes.iter().filter(|n| n.name.trim().to_lowercase() == wanted).map(|n| n.rect).map(|r| Rect { x: r.0, y: r.1, w: r.2, h: r.3 }).filter(|r| r.w > 0 && r.h > 0).collect();
    }
    all.retain(|r| area.has(r.x + r.w / 2, r.y + r.h / 2));
    all.dedup_by(|a, b| a.text() == b.text());
    if let Some(o) = was { all.sort_by_key(|r| (r.x - o.x).abs() + (r.y - o.y).abs()); all.truncate(1); }
    Ok(all)
}

/// Where the other controls of a window are, so that no words are put over them. Large ones, such as a page, are ground and not in it.
pub fn others(s: &X, w: u32) -> Vec<Rect> {
    let (Ok((ax, nodes)), Ok(area)) = (crate::access_drawn(s, w), s.geometry(w)) else { return vec![] };
    let (found, _) = crate::controls(&ax, &nodes, area);
    found.iter().map(|c| nodes[c.0].rect).filter(|r| i64::from(r.2) * i64::from(r.3) < i64::from(area.w) * i64::from(area.h) / 12).take(150).map(|r| Rect { x: r.0 - area.x, y: r.1 - area.y, w: r.2, h: r.3 }).collect()
}

/// Shows them, and with `wait` stays until all are pressed. What to print.
pub fn show(s: &X, items: &[Item], clear_of: &(u32, Vec<Rect>), seconds: u64, wait: bool) -> R<String> {
    let fail = |code, what: String, next: &str| Err(Fail::new(code, format!("{what}; nothing was drawn")).next(next));
    if items.is_empty() { return fail("NOTHING_TO_DRAW", "no place was given".into(), "--mark \"Control name=what to do there\" with --id, or --mark x,y,width,height=note") }
    if items.len() > MOST { return fail("TOO_MANY", format!("{} marks at once are too many to follow, {MOST} is the most", items.len()), "show the first steps, and the others when these are done") }
    if let Some(i) = items.iter().find(|i| i.note.chars().count() > LONGEST_NOTE) { return fail("NOTE_TOO_LONG", format!("a note has {LONGEST_NOTE} characters at most, not {}", i.note.chars().count()), "a few words on the screen, the rest in the chat") }
    if crate::screen::private() { return fail("NOBODY_THERE", "this is the second screen, where nobody sees it".into(), "draw with `hand draw`, without `hand screen --`, on a window of the person's screen") }
    if glow::locked_screen() { return fail("SCREEN_LOCKED", "the screen is locked, so nobody would see it".into(), "say it in the chat") }
    if glow::stopped() { return Err(glow::stopped_fail()) }
    for (n, i) in items.iter().enumerate() {
        let (cx, cy) = (i.r.x + i.r.w / 2, i.r.y + i.r.h / 2);
        if s.monitor_at(cx, cy).is_none() { return fail("NOT_ON_SCREEN", format!("mark {} at {cx},{cy} is on no screen", n + 1), "take the place from `tree` or `look`") }
        if i.w == 0 { continue }
        if s.minimized(i.w) { return fail("WINDOW_HIDDEN", "the window is minimized".into(), &format!("hand focus --id {}", i.w)) }
        if let Some(o) = s.covered_at(i.w, i.r) { return fail("WINDOW_COVERED", format!("mark {} would be on {:?}, which covers that place", n + 1, s.title(o)), &format!("hand focus --id {}", i.w)) }
    }
    let id = format!("{}-{:.3}", std::process::id(), now());
    put(WANTED, &format!("{id}\t{:.3}\n{}\n", now() + seconds as f64, items.iter().map(Item::line).chain(clear_of.1.iter().map(|r| format!("{}\t{}\t{}\t{}\t{}", clear_of.0, r.x, r.y, r.w, r.h))).collect::<Vec<_>>().join("\n")));
    // one that is just leaving no longer reads it, so it is asked for until it answers
    let begun = Instant::now();
    let mut tried: Option<Instant> = None;
    let state = |id: &str| fs::read_to_string(dir().join(STATE)).ok().and_then(|t| t.strip_prefix(id).map(String::from));
    while state(&id).is_none() {
        if begun.elapsed() > Duration::from_secs(5) { clear(); return Err(Fail::new("CANNOT_DRAW", "the drawing did not come up").found(fs::read_to_string(dir().join("draw.err")).unwrap_or_default().trim().to_string()).next("run `hand doctor`; meanwhile `shot --mark` draws on a picture")) }
        if tried.is_none_or(|t| t.elapsed() > Duration::from_millis(400)) {
            if let Some(free) = lock() {
                drop(free);
                let err = fs::File::create(dir().join("draw.err")).map(Stdio::from).unwrap_or_else(|_| Stdio::null());
                let exe = std::env::current_exe().map_err(|e| Fail::new("CANNOT_DRAW", "cannot find this program").found(e.to_string()))?;
                let _ = Command::new(exe).arg("__draw").stdin(Stdio::null()).stdout(Stdio::null()).stderr(err).spawn();
            }
            tried = Some(Instant::now());
        }
        sleep(20);
    }
    let what = |i: &Item| if !i.note.is_empty() { format!("{:?}", i.note) } else if !i.name.is_empty() { format!("{:?}", i.name) } else { i.r.text() };
    let list = items.iter().enumerate().map(|(n, i)| format!("{} {} {}", n + 1, i.shape.name(), what(i))).collect::<Vec<_>>().join(", ");
    if !wait { return Ok(format!("DRAWN {list}\nEach goes when it is pressed; all go after {seconds} s, when the person presses Esc, or with `hand draw --clear`. Pictures you take do not show them.")) }
    crate::held::watch_stop();
    crate::ask::while_asking("Your turn: press where it is marked", || loop {
        if glow::stopped() { clear(); return Err(glow::stopped_fail()) }
        let t = state(&id).unwrap_or_else(|| " end replaced".into());
        if let Some(why) = t.lines().find_map(|l| l.trim().strip_prefix("end ")) {
            let pressed: Vec<usize> = t.lines().filter_map(|l| l.strip_suffix(" pressed")?.trim().parse().ok()).collect();
            if pressed.len() == items.len() { return Ok(format!("DONE the person pressed {}", if items.len() == 1 { "it".into() } else { format!("all {}", items.len()) })) }
            let left = (1..=items.len()).filter(|n| !pressed.contains(n)).map(|n| format!("{n} {}", what(&items[n - 1]))).collect::<Vec<_>>().join(", ");
            return Ok(format!("NOT_DONE {} of {} pressed, not: {left}\nThe drawing went because {}.", pressed.len(), items.len(), match why {
                "time" => "the time was over", "escape" => "the person pressed Esc", "gone" => "the place is not there any more: the window was closed, or the page has moved on", "replaced" => "another drawing took its place", _ => "it was cleared" }));
        }
        sleep(60);
    })
}

// ----- the picture -----
fn grown(r: &Rect, by: i32) -> Rect { Rect { x: r.x - by, y: r.y - by, w: r.w + 2 * by, h: r.h + 2 * by } }
fn over(a: &Rect, b: &Rect) -> i64 { let (w, h) = ((a.x + a.w).min(b.x + b.w) - a.x.max(b.x), (a.y + a.h).min(b.y + b.h) - a.y.max(b.y)); if w > 0 && h > 0 { i64::from(w) * i64::from(h) } else { 0 } }
fn around(a: &Rect, b: &Rect) -> Rect { let (x, y) = (a.x.min(b.x), a.y.min(b.y)); Rect { x, y, w: (a.x + a.w).max(b.x + b.w) - x, h: (a.y + a.h).max(b.y + b.h) - y } }

/// What is small and has close neighbours gets a smaller sign.
fn pen(r: &Rect, em: i32) -> i32 { if r.w < 4 || r.h < 4 { em } else { em.min((r.w.min(r.h) * 9 / 10).max(em * 2 / 5)) } }
/// The line itself, as one stroke of a pen; for an arrow from `tail`.
fn stroke(shape: Shape, r: &Rect, em: i32, tail: (f64, f64), tight: bool) -> Vec<Vec<(f64, f64)>> {
    let e = f64::from(em);
    let (cx, cy) = (f64::from(r.x) + f64::from(r.w) / 2.0, f64::from(r.y) + f64::from(r.h) / 2.0);
    match shape {
        Shape::Circle => {
            // as by hand: it begins outside, comes round and crosses itself
            let (rx, ry) = (f64::from(r.w) / 2.0 * 1.08 + e * 0.4, f64::from(r.h) / 2.0 * 1.2 + e * 0.35);
            vec![(0..=72).map(|i| { let t = f64::from(i) / 72.0; let a = -2.25 + t * std::f64::consts::TAU * 1.09; let k = 1.07 - 0.09 * t; (cx + rx * k * a.cos(), cy + ry * k * a.sin()) }).collect()]
        }
        Shape::Box => {
            let g = grown(r, if tight { 0 } else { em / 4 });
            let (l, t, w, h) = (f64::from(g.x), f64::from(g.y), f64::from(g.w), f64::from(g.h));
            let k = (e * 0.5).min(w / 2.0).min(h / 2.0);
            let mut p = vec![];
            for (x, y, from) in [(l + k, t + k, 180.0f64), (l + w - k, t + k, 270.0), (l + w - k, t + h - k, 0.0), (l + k, t + h - k, 90.0)] {
                for i in 0..=6 { let a = (from + 15.0 * f64::from(i)).to_radians(); p.push((x + k * a.cos(), y + k * a.sin())) }
            }
            p.push(p[0]);
            vec![p]
        }
        Shape::Arrow => {
            // to the nearest place at the edge of it, not into it; a little bent, upwards
            let near = |v: f64, from: i32, size: i32| { let k = (e * 2.0).min(f64::from(size) / 2.0); v.clamp(f64::from(from) + k, (f64::from(from + size) - k).max(f64::from(from) + k)) };
            let (cx, cy) = if r.w > 6 * em { (near(tail.0, r.x, r.w), cy) } else { (cx, cy) };
            let (dx, dy) = (tail.0 - cx, tail.1 - cy);
            let (hw, hh) = ((f64::from(r.x + r.w) - cx).min(cx - f64::from(r.x)) + e * 0.35, f64::from(r.h) / 2.0 + e * 0.35);
            let k = (hw / dx.abs().max(0.01)).min(hh / dy.abs().max(0.01)).min(1.0);
            let tip = (cx + dx * k, cy + dy * k);
            let (vx, vy) = (tip.0 - tail.0, tip.1 - tail.1);
            let far = vx.hypot(vy).max(1.0);
            let up = if vx > 0.0 { 1.0 } else { -1.0 };
            let mid = ((tail.0 + tip.0) / 2.0 + up * vy / far * far * 0.18, (tail.1 + tip.1) / 2.0 - up * vx / far * far * 0.18);
            let line = (0..=24).map(|i| { let t = f64::from(i) / 24.0; let u = 1.0 - t; (u * u * tail.0 + 2.0 * u * t * mid.0 + t * t * tip.0, u * u * tail.1 + 2.0 * u * t * mid.1 + t * t * tip.1) }).collect();
            let a = (tip.1 - mid.1).atan2(tip.0 - mid.0);
            let head = |d: f64| (tip.0 - (a + d).cos() * e * 1.05, tip.1 - (a + d).sin() * e * 1.05);
            vec![line, vec![head(0.52), tip, head(-0.52)]]
        }
    }
}
fn bounds(lines: &[Vec<(f64, f64)>]) -> Rect {
    let (mut a, mut b) = ((f64::MAX, f64::MAX), (f64::MIN, f64::MIN));
    for p in lines.iter().flatten() { a = (a.0.min(p.0), a.1.min(p.1)); b = (b.0.max(p.0), b.1.max(p.1)); }
    Rect { x: a.0.floor() as i32, y: a.1.floor() as i32, w: (b.0 - a.0).ceil() as i32 + 1, h: (b.1 - a.1).ceil() as i32 + 1 }
}
/// The first part of a line, by its length.
fn begun(p: &[(f64, f64)], part: f64) -> Vec<(f64, f64)> {
    let all: f64 = p.windows(2).map(|p| (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1)).sum();
    let mut left = all * part;
    let mut out = vec![p[0]];
    for p in p.windows(2) {
        let d = (p[1].0 - p[0].0).hypot(p[1].1 - p[0].1);
        if d >= left { let k = if d > 0.0 { left / d } else { 1.0 }; out.push((p[0].0 + (p[1].0 - p[0].0) * k, p[0].1 + (p[1].1 - p[0].1) * k)); break }
        left -= d; out.push(p[1]);
    }
    out
}

/// The words with their number before them; None when there is neither.
fn tag(number: Option<usize>, note: &str, em: i32) -> R<Option<Sheet>> {
    if number.is_none() && note.is_empty() { return Ok(None) }
    let t = if note.is_empty() { None } else { Some(mark::words(note, f64::from(em) * 1.05, 17 * em, true, GROUND, sign::WHITE)?) };
    let (gap, ball) = (em / 2, em * 8 / 5);
    let high = t.as_ref().map_or(0, |t| t.h).max(if number.is_some() { ball } else { 0 }) + 2 * (em / 3);
    let words = t.as_ref().map_or(0, |t| t.w + if number.is_some() { gap } else { em / 3 });
    let mut s = Sheet::new(2 * (em / 3) + if number.is_some() { ball } else { 0 } + words + if t.is_some() { em / 3 } else { 0 }, high);
    let round = (high / 2).min(em);
    s.plate(&Rect { x: 0, y: 0, w: s.w, h: s.h }, [round; 4], sign::WHITE, 0.95);
    let rim = (em / 9).max(1);
    s.plate(&Rect { x: rim, y: rim, w: s.w - 2 * rim, h: s.h - 2 * rim }, [round - rim; 4], GROUND, 1.0);
    let mut x = em / 3;
    if let Some(n) = number {
        s.plate(&Rect { x, y: (high - ball) / 2, w: ball, h: ball }, [ball / 2; 4], sign::WHITE, 1.0);
        let d = mark::words(&n.to_string(), f64::from(em) * 1.05, ball, true, sign::WHITE, GROUND)?;
        s.words(&d, x + (ball - d.w) / 2, (high - d.h) / 2);
        x += ball + if t.is_some() { gap } else { 0 };
    } else { x += em / 3 }
    if let Some(t) = &t { s.words(t, x, (high - t.h) / 2); }
    Ok(Some(s))
}

/// Where the words stand: on the screen, clear of everything in `taken`, as near as that can be.
fn beside(shape: Shape, r: &Rect, (w, h): (i32, i32), em: i32, m: &Rect, (taken, others): (&[Rect], &[Rect])) -> Rect {
    let (cx, cy) = (r.x + r.w / 2, r.y + r.h / 2);
    let mut spots = vec![];
    if shape == Shape::Arrow {
        for far in [3, 5, 8] { let d = far * em; for (dx, dy) in [(-1, -1), (1, -1), (-1, 1), (1, 1)] {
            spots.push((if dx < 0 { r.x - d - w } else { r.x + r.w + d }, if dy < 0 { r.y - d - h } else { r.y + r.h + d }));
            spots.push((cx + dx * d / 2 - if dx < 0 { w } else { 0 }, if dy < 0 { r.y - d - h } else { r.y + r.h + d }));
        } }
    } else {
        for d in [em / 2, em * 2, em * 4] {
            spots.extend([(r.x + r.w + d, cy - h / 2), (cx - w / 2, r.y + r.h + d), (cx - w / 2, r.y - d - h), (r.x - d - w, cy - h / 2), (r.x, r.y + r.h + d), (r.x + r.w - w, r.y + r.h + d), (r.x, r.y - d - h), (r.x + r.w - w, r.y - d - h)]);
        }
    }
    let at = |(x, y): (i32, i32)| Rect { x: x.clamp(m.x + em / 2, (m.x + m.w - w - em / 2).max(m.x + em / 2)), y: y.clamp(m.y + em / 2, (m.y + m.h - h - em / 2).max(m.y + em / 2)), w, h };
    spots.into_iter().map(at).enumerate().min_by_key(|(n, t)| (4 * taken.iter().map(|o| over(t, o)).sum::<i64>() + 12 * over(t, r) + others.iter().map(|o| over(t, o)).sum::<i64>(), *n)).map(|t| t.1).unwrap_or(Rect { x: m.x, y: m.y, w, h })
}

/// Everything that is shown for one item: the strokes, where the words are, and all of its place on the screen.
struct Plan { lines: Vec<Vec<(f64, f64)>>, words: Option<Rect>, all: Rect, pen: i32 }
fn plan(i: &Item, size: Option<(i32, i32)>, em: i32, m: &Rect, taken: (&[Rect], &[Rect])) -> Plan {
    let (cx, cy) = (f64::from(i.r.x) + f64::from(i.r.w) / 2.0, f64::from(i.r.y) + f64::from(i.r.h) / 2.0);
    let pen = if i.shape == Shape::Arrow { em } else { pen(&i.r, em) };
    let tight = crowded(&i.r, taken.1, em / 4 + 4);
    let near = if i.shape == Shape::Arrow { i.r } else { bounds(&stroke(i.shape, &i.r, pen, (cx, cy), tight)) };
    let words = size.map(|s| beside(i.shape, &near, s, em, m, taken));
    // an arrow comes from its words, or else from where there is room
    let tail = match &words {
        // from the middle of them, as they lie on top of it
        Some(t) => (f64::from(t.x) + f64::from(t.w) / 2.0, f64::from(t.y) + f64::from(t.h) / 2.0),
        None => { let d = f64::from(5 * em); (if cx - d < f64::from(m.x) { cx + d } else { cx - d }, if cy - d < f64::from(m.y) { cy + d } else { cy - d }) }
    };
    let lines = stroke(i.shape, &i.r, pen, tail, tight);
    let all = grown(&words.iter().fold(bounds(&lines), |a, t| around(&a, t)), em / 2);
    Plan { lines, words, all, pen }
}
fn paint(p: &Plan, words: Option<&Sheet>, part: f64) -> Sheet {
    let mut s = Sheet::new(p.all.w, p.all.h);
    let (dx, dy) = (f64::from(p.all.x), f64::from(p.all.y));
    let here = |l: &Vec<(f64, f64)>| l.iter().map(|p| (p.0 - dx, p.1 - dy)).collect::<Vec<_>>();
    let all: f64 = p.lines.len() as f64;
    let lines: Vec<_> = p.lines.iter().enumerate().filter_map(|(n, l)| { let k = (part * all - n as f64).clamp(0.0, 1.0); (k > 0.0).then(|| begun(&here(l), k)) }).collect();
    let thick = (f64::from(p.pen) * 0.2).max(3.0);
    // a pale rim, so that it stands out on any ground
    s.line(&lines, thick + (f64::from(p.pen) * 0.14).max(2.0), sign::WHITE, 0.9);
    s.line(&lines, thick, INK, 1.0);
    if let (Some(t), Some(r)) = (words, &p.words) { s.lay(t, r.x - p.all.x, r.y - p.all.y); }
    s
}

// ----- the process that keeps them -----
struct Shown { item: Item, plate: Plate, base: Option<Rect>, since: Option<Instant>, state: &'static str, hidden: bool, rolled: u32 }

/// Which drawing, which of its items, how often its window had been rolled by then, and what to look for or what was found.
type Asked = (String, usize, u32, u32, String, Rect);
type Found = (String, usize, u32, Option<Rect>, Duration);
/// Looks for the controls again, apart from the rest: an app may take its time to answer, and a click must not wait for that.
fn finder(asked: Receiver<Asked>, tell: Sender<Found>) {
    let Ok(s) = X::open() else { return };
    while let Ok((id, n, rolled, w, name, was)) = asked.recv() {
        let start = Instant::now();
        // an app that does not answer now has not lost the control
        let Ok(found) = whereabouts(&s, w, &name, Some(&was)) else { let _ = tell.send((id, n, rolled, Some(was), start.elapsed())); continue };
        if tell.send((id, n, rolled, found.into_iter().next(), start.elapsed())).is_err() { return }
    }
}

pub fn run() -> R<()> {
    let Some(_lock) = lock() else { return Ok(()) };
    unsafe { libc::setsid() };
    let s = X::open()?;
    let c = &s.c;
    let doing = "drawing on the screen";
    let screen = &c.setup().roots[s.screen];
    let argb = screen.allowed_depths.iter().find(|d| d.depth == 32).and_then(|d| d.visuals.iter().find(|v| v.class == VisualClass::TRUE_COLOR));
    let composited = argb.is_some() && s.owner(s.atom(&format!("_NET_WM_CM_S{}", s.screen))?) != 0;
    let (depth, visual) = match argb { Some(v) if composited => (32, v.visual_id), _ => (screen.root_depth, screen.root_visual) };
    let (cmap, gc, dot) = (x(c.generate_id(), doing)?, x(c.generate_id(), doing)?, x(c.generate_id(), doing)?);
    x(c.create_colormap(ColormapAlloc::NONE, cmap, s.root, visual), doing)?;
    x(c.create_pixmap(depth, dot, s.root, 1, 1), doing)?;
    x(c.create_gc(gc, dot, &CreateGCAux::new()), doing)?;
    let kit = Kit { s: &s, depth, visual, cmap, gc, composited };
    x(x(c.xinput_xi_query_version(2, 2), doing)?.reply(), doing)?;
    x(x(c.xinput_xi_select_events(s.root, &[xi::EventMask { deviceid: xi::Device::ALL_MASTER.into(), mask: vec![xi::XIEventMask::RAW_KEY_PRESS | xi::XIEventMask::RAW_BUTTON_PRESS] }]), doing)?.check(), doing)?;
    let escape = s.codes_of(0xff1b);
    let (ask, asked) = channel();
    let (tell, told) = channel();
    std::thread::spawn(move || finder(asked, tell));

    let (mut text, mut id, mut until) = (String::new(), String::new(), 0.0);
    let mut all: Vec<Shown> = vec![];
    let mut around: (u32, Vec<Rect>) = (0, vec![]);
    // when the controls are looked for next, and how many answers are still to come
    let (mut look, mut open, mut stack, mut wheel) = (Instant::now(), 0usize, Instant::now(), None::<Instant>);
    let state = |id: &str, all: &[Shown], end: &str| put(STATE, &format!("{id}\n{}{end}\n", all.iter().enumerate().filter(|(_, i)| !i.state.is_empty()).map(|(n, i)| format!("{} {}\n", n + 1, i.state)).collect::<String>()));
    loop {
        let wanted = fs::read_to_string(dir().join(WANTED)).unwrap_or_default();
        if wanted != text {
            for i in &mut all { i.plate.gone(&kit) }
            if wanted.is_empty() { state(&id, &all, "end cleared"); let _ = c.flush(); return Ok(()) }
            let mut lines = wanted.lines();
            around = (0, vec![]);
            for l in wanted.lines().skip(1) { let n: Vec<i64> = l.split('\t').filter_map(|n| n.parse().ok()).collect(); if let [w, x, y, wide, high] = n[..] { if l.split('\t').count() == 5 { around.0 = w as u32; around.1.push(Rect { x: x as i32, y: y as i32, w: wide as i32, h: high as i32 }) } } }
            let first = lines.next().unwrap_or_default().split_once('\t').unwrap_or_default();
            (id, until) = (first.0.into(), first.1.parse().unwrap_or(0.0));
            all = lines.filter_map(Item::read).map(|item| Shown { base: s.geometry(item.w).ok().filter(|_| item.w != 0), item, plate: Plate::default(), since: None, state: "", hidden: false, rolled: 0 }).collect();
            (text, look, open) = (wanted, Instant::now() + Duration::from_secs(2), 0);
            state(&id, &all, "");
        }
        let mut end = "";
        while let Ok(Some(e)) = c.poll_for_event() {
            match e {
                Event::XinputRawKeyPress(k) => { if escape.contains(&(k.detail as u8)) { end = "escape" } look = look.min(Instant::now() + Duration::from_millis(300)); }
                Event::XinputRawButtonPress(b) => {
                    let Some((px, py)) = s.pointer_at() else { continue };
                    look = look.min(Instant::now() + Duration::from_millis(300));
                    if b.detail <= 3 {
                        let hit = all.iter().position(|i| i.state.is_empty() && !i.hidden && grown(&i.item.r, if i.item.r.w < 4 { 24 } else { 2 }).has(px, py));
                        if let Some(n) = hit { all[n].state = "pressed"; all[n].plate.gone(&kit); state(&id, &all, ""); }
                    } else {
                        // the page goes on under it: a point has lost its place, and a control is shown again when it has been found where it is now
                        let w = s.window_at(px, py).unwrap_or(0);
                        for i in all.iter_mut().filter(|i| i.state.is_empty() && i.item.w == w && !i.item.name.is_empty()) { i.rolled += 1; i.hidden = true; i.plate.gone(&kit); wheel = Some(Instant::now()); }
                        for i in all.iter_mut().filter(|i| i.state.is_empty() && i.item.w == w && i.item.name.is_empty()) { i.state = "gone"; i.plate.gone(&kit); }
                    }
                }
                _ => {}
            }
        }
        while let Ok((of, n, rolled, r, took)) = told.try_recv() {
            if of != id { continue }
            open = open.saturating_sub(1);
            // after a turn of the wheel some go on rolling for a while
            if open == 0 { look = Instant::now() + if wheel.is_some_and(|w| w.elapsed() < Duration::from_millis(2500)) { Duration::from_millis(350) } else { (took * 8).clamp(Duration::from_millis(1500), Duration::from_secs(8)) }; }
            let Some(i) = all.get_mut(n).filter(|i| i.state.is_empty() && i.rolled == rolled) else { continue };
            // still on its way: two looks have to agree
            if i.hidden && wheel.is_some_and(|w| w.elapsed() < Duration::from_millis(2500)) && r.is_some_and(|r| r != i.item.r) { i.item.r = r.unwrap_or(i.item.r); i.base = s.geometry(i.item.w).ok(); continue }
            i.hidden = r.is_none();
            if let Some(r) = r { i.item.r = r; i.base = s.geometry(i.item.w).ok(); }
        }
        if end.is_empty() && now() > until { end = "time" }
        if end.is_empty() && all.iter().all(|i| !i.state.is_empty()) { end = if all.iter().all(|i| i.state == "pressed") { "done" } else { "gone" } }
        if !end.is_empty() || glow::stopped()  {
            for i in &mut all { i.plate.gone(&kit) }
            // a new one that has just been asked for is not thrown away with it
            if fs::read_to_string(dir().join(WANTED)).is_ok_and(|t| t == text) { clear(); state(&id, &all, &format!("end {}", if end.is_empty() { "cleared" } else { end })); let _ = c.flush(); return Ok(()) }
            continue;
        }
        if open == 0 && Instant::now() > look {
            for (n, i) in all.iter().enumerate().filter(|(_, i)| i.state.is_empty() && i.item.w != 0 && !i.item.name.is_empty()) { if ask.send((id.clone(), n, i.rolled, i.item.w, i.item.name.clone(), i.item.r)).is_ok() { open += 1 } }
            look = Instant::now() + Duration::from_secs(2);
        }
        let many = all.len() > 1;
        let from = s.geometry(around.0).map_or((0, 0), |g| (g.x, g.y));
        let others: Vec<Rect> = around.1.iter().map(|r| Rect { x: r.x + from.0, y: r.y + from.1, ..*r }).collect();
        // the panels of the desktop stay free, where that leaves a screen
        let free = s.workarea();
        let mut taken: Vec<Rect> = all.iter().filter(|i| i.state.is_empty()).map(|i| grown(&i.item.r, 6)).collect();
        for n in 0..all.len() {
            let i = &mut all[n];
            if !i.state.is_empty() { continue }
            let mut away = i.hidden;
            if i.item.w != 0 {
                match s.geometry(i.item.w) {
                    Err(_) => { i.state = "gone"; i.plate.gone(&kit); continue }
                    Ok(g) => { if let Some(b) = i.base.replace(g) { i.item.r.x += g.x - b.x; i.item.r.y += g.y - b.y; } }
                }
                away = away || s.minimized(i.item.w) || s.covered_at(i.item.w, i.item.r).is_some();
            }
            let at = (i.item.r.x + i.item.r.w / 2, i.item.r.y + i.item.r.h / 2);
            let Some(m) = s.monitor_at(at.0, at.1).filter(|_| !away) else { i.plate.gone(&kit); continue };
            let em = sign::em(&m) * 11 / 10;
            let (l, t) = (m.x.max(free.x), m.y.max(free.y));
            let m = Some(Rect { x: l, y: t, w: (m.x + m.w).min(free.x + free.w) - l, h: (m.y + m.h).min(free.y + free.h) - t }).filter(|f| f.w > 20 * em && f.h > 10 * em).unwrap_or(m);
            let words = tag(many.then_some(n + 1), &i.item.note, em)?;
            let p = plan(&i.item, words.as_ref().map(|s| (s.w, s.h)), em, &m, (&taken, &others));
            if let Some(t) = &p.words { taken.push(*t); }
            let part = STEPS.min(1 + i.since.get_or_insert_with(Instant::now).elapsed().as_millis() as u32 / 55);
            let rel = p.words.as_ref().map(|t| (t.x - p.all.x, t.y - p.all.y));
            let shows = format!("{:?} {}x{} {}x{} {rel:?} {part}", i.item.shape, p.all.w, p.all.h, i.item.r.w, i.item.r.h);
            i.plate.put(&kit, shows, || Ok(paint(&p, words.as_ref(), f64::from(part) / f64::from(STEPS))), |_, _| (p.all.x, p.all.y))?;
        }
        if stack.elapsed() > Duration::from_millis(250) {
            stack = Instant::now();
            // a window that was raised lies over them now
            let order = x(x(c.query_tree(s.root), doing)?.reply(), doing)?.children;
            let place = |w: Window| order.iter().position(|o| *o == w);
            let top = all.iter().filter(|i| i.item.w != 0).filter_map(|i| place(s.top_of(i.item.w))).max();
            for i in &all { if let Some(w) = i.plate.window() { if place(w) < top { i.plate.raise(&kit) } } }
        }
        let _ = c.flush();
        sleep(30);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const M: Rect = Rect { x: 0, y: 0, w: 1920, h: 1200 };
    #[test]
    fn an_item_reads_back() {
        let i = Item::new(7, Rect { x: -3, y: 4, w: 50, h: 20 }, "Save", " Press \t this\nfirst ", None);
        assert_eq!((i.shape, i.note.as_str()), (Shape::Circle, "Press this first"));
        assert_eq!(Item::read(&i.line()), Some(i));
        assert!(Item::read("7\tcircle\t1").is_none() && Shape::read("star").is_err());
    }
    #[test]
    fn the_shape_fits_what_it_goes_round() {
        let of = |w, h| Shape::fitting(&Rect { x: 0, y: 0, w, h });
        assert_eq!((of(0, 0), of(90, 30), of(208, 28), of(300, 400)), (Shape::Arrow, Shape::Circle, Shape::Box, Shape::Box));
    }
    #[test]
    fn a_box_where_neighbours_are_close() {
        let r = |x, w| Rect { x, y: 0, w, h: 27 };
        let of = |others: &[Rect]| Item::new(1, r(100, 50), "View", "", None).among(others, (0, 0)).shape;
        assert_eq!((of(&[r(50, 50), r(100, 50), r(150, 80)]), of(&[r(20, 50), r(100, 50), r(180, 80)]), of(&[r(0, 900)])), (Shape::Box, Shape::Circle, Shape::Circle));
    }
    #[test]
    fn words_never_lie_on_what_they_are_about() {
        for shape in [Shape::Circle, Shape::Box, Shape::Arrow] { for (x, y) in [(0, 0), (1860, 0), (0, 1170), (1860, 1170), (900, 600)] {
            let i = Item { w: 0, shape, r: Rect { x, y, w: 60, h: 30 }, name: String::new(), note: "x".into() };
            let p = plan(&i, Some((300, 50)), 24, &M, (&[], &[]));
            let t = p.words.unwrap();
            assert!(over(&t, &i.r) == 0 && t.x >= 0 && t.y >= 0 && t.x + t.w <= M.w && t.y + t.h <= M.h, "{shape:?} {x},{y}: {}", t.text());
        } }
    }
    #[test]
    fn a_stroke_grows_to_its_whole_length() {
        let p = [(0.0, 0.0), (10.0, 0.0), (10.0, 10.0)];
        assert_eq!(begun(&p, 0.75), vec![(0.0, 0.0), (10.0, 0.0), (10.0, 5.0)]);
        assert_eq!(begun(&p, 1.0).last(), Some(&(10.0, 10.0)));
    }
}
