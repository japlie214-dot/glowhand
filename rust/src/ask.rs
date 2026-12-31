//! A question to the person, on their screen, beside what it is about: yes or no, or a choice of answers, without going to the
//! chat. Nothing takes the keyboard from them until they click the field for their own words. Only a mouse, a touchpad, a finger or a
//! keyboard can answer: what a program presses does not count, so an agent cannot answer itself. No answer means no.
use crate::error::{x, Fail, R};
use crate::field::{Field, Laid, Way};
use crate::glow;
use crate::mark;
use crate::typed::{Key, Reader};
use crate::x::{sleep, Rect, X};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xinput::{self as xi, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::wrapper::ConnectionExt as _;

pub const TITLE: &str = "glowhand-question";
/// How long a question waits: somebody who is at the computer sees it soon, somebody who is away has to come back first.
const HERE: u64 = 120;
const AWAY: u64 = 300;
/// So long without a touch of their own mouse and keyboard, they count as away.
const AWAY_AFTER: Duration = Duration::from_secs(120);
/// While they write or tick, there is always at least this left.
const BUSY: u64 = 120;
/// Nobody is waited for longer than this, also not while they write.
pub const LONGEST_WAIT: u64 = 600;
/// Longer than this nobody reads before pressing a button.
const LONGEST: usize = 400;
/// So long an answer of their own can be, and so many lines of it are seen at once.
const LONG: usize = 2000;
const LINES: i32 = 6;
/// An answer this soon was a click meant for what was there before.
const TOO_SOON_MS: u128 = 800;
type Colour = [u8; 3];
const GROUND: Colour = [30, 31, 34];
const EDGE: Colour = [59, 158, 255];
const WHITE: Colour = [250, 250, 250];
const PALE: Colour = [168, 172, 180];
const TILE: Colour = [54, 56, 61];
const OVER: Colour = [45, 48, 54];
const BLUE: Colour = [28, 108, 200];
/// Behind words that are marked.
const MARKED: Colour = [38, 92, 158];
const BLUE_OVER: Colour = [44, 128, 224];
const BADGE: Colour = [27, 48, 78];
const BADGE_INK: Colour = [122, 182, 255];

/// What can be pressed.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Spot { Yes, No, Choice(usize), Field, Send, Close, Fold }
#[derive(PartialEq, Debug)]
enum Answer { Yes, No, Chosen(Vec<usize>, Option<String>) }

/// One answer to choose from.
#[derive(PartialEq, Debug)]
pub struct Choice { pub label: String, note: String, best: bool }

/// "Label", "Label=what it means"; a label that ends in "(Recommended)" gets a badge.
pub fn choices(given: &str) -> R<Vec<Choice>> {
    let all: Vec<Choice> = given.split('\u{1f}').map(|c| {
        let (label, note) = c.split_once('=').unwrap_or((c, ""));
        let label = plain(label);
        let short = label.strip_suffix("(Recommended)").or_else(|| label.strip_suffix("(recommended)")).map(|l| l.trim().to_string());
        Choice { best: short.is_some(), label: short.unwrap_or(label), note: plain(note) }
    }).collect();
    let bad = |what: String| Err(Fail::new("BAD_CHOICES", format!("{what}; nothing was asked")).next("--choice \"Label=what it means\", two to four times; the last row is always for an answer of their own. What needs more room goes into the chat"));
    if !(2..=4).contains(&all.len()) { return bad(format!("a question has two to four choices, not {}", all.len())) }
    if let Some(c) = all.iter().find(|c| c.label.is_empty() || c.label.chars().count() > 60 || c.note.chars().count() > 160) { return bad(format!("a choice has a label of up to 60 characters and a note of up to 160, unlike {:?}", crate::brief::name(&c.label, 60))) }
    if (1..all.len()).any(|i| all[..i].iter().any(|c| c.label == all[i].label)) { return bad("two choices have the same label".into()) }
    Ok(all)
}
fn plain(t: &str) -> String { t.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).collect() }
fn letter(i: usize) -> char { (b'A' + i as u8) as char }

/// How long to wait for this person now.
pub fn patience(s: &X) -> u64 { waits(idle(s)) }
fn waits(idle: Option<Duration>) -> u64 { if idle.is_some_and(|i| i >= AWAY_AFTER) { AWAY } else { HERE } }

/// Since when the person has not touched a mouse or a keyboard of theirs. What programs press, the agent too, is left out.
pub fn idle(s: &X) -> Option<Duration> {
    use x11rb::protocol::sync::ConnectionExt as _;
    s.c.sync_initialize(3, 1).ok()?.reply().ok()?;
    s.c.xinput_xi_query_version(2, 2).ok()?.reply().ok()?;
    let theirs: Vec<String> = s.c.xinput_xi_query_device(xi::Device::ALL).ok()?.reply().ok()?.infos.iter()
        .filter(|d| matches!(d.type_, xi::DeviceType::SLAVE_POINTER | xi::DeviceType::SLAVE_KEYBOARD) && !String::from_utf8_lossy(&d.name).contains("XTEST"))
        .map(|d| format!("DEVICEIDLETIME {}", d.deviceid)).collect();
    s.c.sync_list_system_counters().ok()?.reply().ok()?.counters.iter().filter(|k| theirs.iter().any(|t| t.as_bytes() == &k.name[..]))
        .filter_map(|k| s.c.sync_query_counter(k.counter).ok()?.reply().ok())
        .map(|r| Duration::from_millis((u64::from(r.counter_value.hi.max(0) as u32) << 32) | u64::from(r.counter_value.lo))).min()
}

/// The file that says which command is waiting for the person, so that its time limit does not run meanwhile.
const ASKING: &str = "asking";
/// Whether a question is on the screen now.
pub fn open() -> bool { glow::noted(ASKING) }
/// Whether a command of this process group is showing a question.
pub fn waiting_in(group: i32) -> bool {
    std::fs::read_to_string(glow::dir().join(ASKING)).ok().and_then(|p| p.trim().parse::<i32>().ok()).is_some_and(|p| p > 0 && unsafe { libc::getpgid(p) } == group)
}

struct Card { w: i32, h: i32, px: Vec<u8> }
impl Card {
    fn new(w: i32, h: i32, line: i32, corner: i32) -> Card {
        let mut c = Card { w, h, px: [EDGE[2], EDGE[1], EDGE[0], 255].repeat((w * h) as usize) };
        c.fill(&Rect { x: line, y: line, w: w - 2 * line, h: h - 2 * line }, corner - line, GROUND);
        c
    }
    /// A box with round corners, smooth at the edge.
    fn fill(&mut self, r: &Rect, corner: i32, colour: Colour) {
        let k = f64::from(corner.clamp(0, r.w.min(r.h).max(0) / 2));
        for y in r.y.max(0)..(r.y + r.h).min(self.h) { for x in r.x.max(0)..(r.x + r.w).min(self.w) {
            let from = |v: i32, start: i32, size: i32| { let v = f64::from(v - start) + 0.5; (k - v).max(v - (f64::from(size) - k)).max(0.0) };
            let a = if k == 0.0 { 1.0 } else { (k + 0.5 - from(x, r.x, r.w).hypot(from(y, r.y, r.h))).clamp(0.0, 1.0) };
            let i = ((y * self.w + x) * 4) as usize;
            for (n, c) in [colour[2], colour[1], colour[0]].into_iter().enumerate() { let p = &mut self.px[i + n]; *p = (f64::from(*p) * (1.0 - a) + f64::from(c) * a).round() as u8; }
        }}
    }
    /// The buttons at the top: fold it or open it again, and close it.
    fn corner_buttons(&mut self, fold: &Rect, close: &Rect, now: &Now, em: i32) -> R<()> {
        let on = |s: Spot| if now.over == Some(s) { TILE } else { GROUND };
        self.button(fold, em / 2, if now.look.folded { "+" } else { "\u{2013}" }, f64::from(em) * 1.5, on(Spot::Fold), PALE)?;
        self.button(close, em / 2, "\u{00d7}", f64::from(em) * 1.5, on(Spot::Close), PALE)
    }
    /// Three dots in the corner: here it can be pulled larger.
    fn grip(&mut self, em: i32) {
        let d = (em / 7).max(2);
        for (i, j) in [(0, 0), (1, 0), (0, 1)] { self.fill(&Rect { x: self.w - em * 3 / 4 - i * 2 * d, y: self.h - em * 3 / 4 - j * 2 * d, w: d, h: d }, d / 2, [100, 104, 112]) }
    }
    fn put(&mut self, b: &mark::Words, x: i32, y: i32) { self.put_part(b, x, y, 0) }
    /// Without its first `skip` columns.
    fn put_part(&mut self, b: &mark::Words, x: i32, y: i32, skip: i32) {
        for row in 0..b.h.min(self.h - y) { for col in 0..(b.w - skip).min(self.w - x) {
            let (i, j) = (((y + row) * self.w + x + col) as usize * 4, (row * b.w + col + skip) as usize * 4);
            self.px[i..i + 4].copy_from_slice(&b.px[j..j + 4]);
        }}
    }
    /// Only the rows of it from `from` on, and so many.
    fn put_rows(&mut self, b: &mark::Words, x: i32, y: i32, from: i32, rows: i32) {
        for row in from..(from + rows).min(b.h) { for col in 0..b.w.min(self.w - x) {
            let (i, j) = (((y + row - from) * self.w + x + col) as usize * 4, (row * b.w + col) as usize * 4);
            self.px[i..i + 4].copy_from_slice(&b.px[j..j + 4]);
        }}
    }
    /// What stands before an answer: its letter, or a box that is ticked or not.
    fn sign(&mut self, r: &Rect, em: i32, line: i32, ticked: Option<bool>, i: usize, ground: Colour) -> R<()> {
        let size = f64::from(em);
        let small = Rect { x: r.x + em / 2, y: r.y + em / 2, w: r.w - em, h: r.h - em };
        match ticked {
            None => self.button(r, em / 2, &letter(i).to_string(), size, TILE, WHITE),
            Some(true) => self.button(&small, em / 4, "\u{2713}", size, BLUE, WHITE),
            Some(false) => {
                self.fill(&small, em / 4, PALE);
                self.fill(&Rect { x: small.x + line, y: small.y + line, w: small.w - 2 * line, h: small.h - 2 * line }, em / 4 - line, ground);
                Ok(())
            }
        }
    }
    /// A box with a word in its middle.
    fn button(&mut self, r: &Rect, corner: i32, word: &str, size: f64, colour: Colour, ink: Colour) -> R<()> {
        self.fill(r, corner, colour);
        let t = mark::words(word, size, r.w, true, colour, ink)?;
        self.put(&t, r.x + (r.w - t.w) / 2, r.y + (r.h - t.h) / 2);
        Ok(())
    }
}
struct View { card: Card, spots: Vec<(Rect, Spot)>, page: Option<Page> }
/// Where the text of the field is on the card, and how it is laid out there.
struct Page { at: Rect, size: f64, wrap: i32, top: i32 }
impl Page {
    fn laid(&self, t: &str) -> R<Laid> { Laid::new(t, self.size, self.wrap) }
}
/// How it looks right now: what the pointer is on, and what is written in the field, if there is one.
#[derive(Clone, PartialEq)]
struct Now { left: u64, over: Option<Spot>, ticked: Vec<bool>, written: Option<Field>, writing: bool, look: Look }
/// How they have made it: so wide, at least so tall, and folded to a bar that leaves what is under it free.
#[derive(Clone, Copy, PartialEq, Default)]
struct Look { wide: Option<i32>, tall: i32, folded: bool }
impl Look { fn width(&self, own: i32, least: i32, widest: i32) -> i32 { self.wide.unwrap_or(own).max(least).min(widest) } }

/// What they do with the card itself: drag it, or pull at a side (-1 left, 1 right) or the lower edge.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Hold { Move, Size(i32, bool) }
/// The edge under the pointer, if it is one that can be pulled.
fn edge(x: i32, y: i32, w: i32, h: i32, em: i32) -> Option<Hold> {
    let near = (em / 2).max(6);
    // a corner is easier to hit than a line
    let side = |by: i32| if x < by { -1 } else if x >= w - by { 1 } else { 0 };
    let low = y >= h - near;
    match (side(if y >= h - 2 * near { 2 * near } else { near }), low || y >= h - 2 * near && side(near * 2) != 0) { (0, false) => None, (s, b) => Some(Hold::Size(s, b)) }
}

/// Where they last put a question, and how wide: in ten-thousandths of the monitor and hundredths of a letter, so that it holds on another screen.
fn kept() -> std::path::PathBuf { crate::notes::data("question", "place") }
fn keep(m: &Rect, at: (i32, i32), wide: Option<i32>, em: i32) {
    let part = |v: i32, from: i32, size: i32| (v - from) * 10_000 / size.max(1);
    if let Some(d) = kept().parent() { let _ = std::fs::create_dir_all(d); }
    let _ = std::fs::write(kept(), format!("{} {} {}", part(at.0, m.x, m.w), part(at.1, m.y, m.h), wide.map_or(0, |w| w * 100 / em)));
}
fn as_kept(m: &Rect, em: i32) -> Option<((i32, i32), Option<i32>)> { read_kept(&std::fs::read_to_string(kept()).ok()?, m, em) }
fn read_kept(t: &str, m: &Rect, em: i32) -> Option<((i32, i32), Option<i32>)> {
    let v: Vec<i32> = t.split_whitespace().map(|n| n.parse().ok().filter(|n| (0..=100_000).contains(n))).collect::<Option<_>>()?;
    let [x, y, w] = v[..] else { return None };
    let at = |v: i32, from: i32, size: i32| from + (i64::from(v) * i64::from(size) / 10_000) as i32;
    Some(((at(x, m.x, m.w), at(y, m.y, m.h)), (w > 0).then(|| w * em / 100)))
}

/// Folded: one line with the question, how long it still waits, and the way back.
fn bar(text: &str, now: &Now, em: i32, w: i32) -> R<View> {
    let (tile, pad, size) = (em * 12 / 5, em, |k: f64| f64::from(em) * k);
    let h = tile + em * 4 / 5;
    let mut c = Card::new(w, h, (em / 9).max(2), em * 3 / 4);
    let close = Rect { x: w - pad / 2 - tile, y: (h - tile) / 2, w: tile, h: tile };
    let fold = Rect { x: close.x - tile, ..close };
    let time = mark::words(&format!("{}:{:02}", now.left / 60, now.left % 60), size(0.85), 9 * em, false, GROUND, PALE)?;
    let room = fold.x - em / 2 - time.w - 2 * pad;
    let mut n = text.chars().count();
    let words = loop {
        let t = if n == text.chars().count() { text.to_string() } else { format!("{}\u{2026}", text.chars().take(n).collect::<String>().trim_end()) };
        let t = mark::words(&t, size(1.0), 400 * em, true, GROUND, WHITE)?;
        if t.w <= room || n <= 4 { break t }
        n = (n * room.max(1) as usize / t.w as usize).clamp(4, n - 1);
    };
    c.put(&words, pad, (h - words.h) / 2);
    c.put(&time, fold.x - em / 2 - time.w, (h - time.h) / 2);
    c.corner_buttons(&fold, &close, now, em)?;
    Ok(View { card: c, spots: vec![(close, Spot::Close), (fold, Spot::Fold)], page: None })
}

/// The question as a picture, and where its buttons are on it.
fn yes_no(who: &str, text: &str, now: &Now, em: i32, widest: i32) -> R<View> {
    let w = now.look.width(32 * em, 27 * em, widest);
    let (pad, tile) = (em, em * 12 / 5);
    let size = |k: f64| f64::from(em) * k;
    let who = mark::words(who, size(0.85), w - 2 * pad - 2 * tile, false, GROUND, PALE)?;
    let text = mark::words(text, size(1.1), w - 2 * pad, true, GROUND, WHITE)?;
    let (bw, bh) = (8 * em, em * 12 / 5);
    let foot = mark::words(&format!("Esc means no, and so does\nno answer within {} s", now.left), size(0.75), w - 2 * bw - 4 * pad, false, GROUND, PALE)?;
    let top = pad + who.h + em / 2 + text.h + em;
    let h = top + bh.max(foot.h) + pad;
    let mut c = Card::new(w, h, (em / 9).max(2), em * 3 / 4);
    c.put(&who, pad, pad);
    c.put(&text, pad, pad + who.h + em / 2);
    c.put(&foot, pad, top + (bh.max(foot.h) - foot.h) / 2);
    let yes = Rect { x: w - pad - bw, y: h - pad - bh, w: bw, h: bh };
    let no = Rect { x: yes.x - pad - bw, ..yes };
    let on = |s: Spot, plain: Colour, over: Colour| if now.over == Some(s) { over } else { plain };
    c.button(&no, em / 2, "No", size(1.0), on(Spot::No, TILE, [74, 77, 84]), WHITE)?;
    c.button(&yes, em / 2, "Yes", size(1.0), on(Spot::Yes, BLUE, BLUE_OVER), WHITE)?;
    let close = Rect { x: w - pad / 2 - tile, y: pad / 2, w: tile, h: tile };
    let fold = Rect { x: close.x - tile, ..close };
    c.corner_buttons(&fold, &close, now, em)?;
    c.grip(em);
    Ok(View { card: c, spots: vec![(no, Spot::No), (yes, Spot::Yes), (close, Spot::Close), (fold, Spot::Fold)], page: None })
}

/// The question with a row for each answer, the last one for an answer of their own. With `many` the rows have boxes to tick.
/// What kind of question it is. `Write` has no answers to choose from. `Tell` is none: they want to say something themselves.
#[derive(Clone, Copy, PartialEq)]
enum Kind { YesNo, Choose, Write, Tell }

fn form(who: &str, text: &str, (all, many, kind): (&[Choice], bool, Kind), now: &Now, em: i32, (widest, lines, more): (i32, i32, i32)) -> R<View> {
    let w = now.look.width(if kind == Kind::Write { 40 } else { 34 } * em, 24 * em, widest);
    let pad = em * 5 / 4;
    let line = (em / 9).max(2);
    let size = |k: f64| f64::from(em) * k;
    let tile = em * 12 / 5;
    let who = mark::words(who, size(0.85), w - 3 * pad - 2 * tile, false, GROUND, PALE)?;
    let text = mark::words(text, size(1.1), w - 2 * pad, true, GROUND, WHITE)?;
    let mut y = pad + who.h + em / 2 + text.h + em * 3 / 4;
    let tells = all.is_empty();
    let (tx, tw) = if tells { (pad, w - 2 * pad) } else { (pad + tile + em, w - 2 * pad - tile - em) };
    let mut rows = vec![];
    for (i, c) in all.iter().enumerate() {
        let ground = if now.over == Some(Spot::Choice(i)) { OVER } else { GROUND };
        let badge = if c.best { Some(mark::words("Recommended", size(0.75), tw, false, BADGE, BADGE_INK)?) } else { None };
        let room = badge.as_ref().map_or(0, |b| b.w + em * 2);
        let label = mark::words(&c.label, size(1.0), tw - room, true, ground, WHITE)?;
        let note = if c.note.is_empty() { None } else { Some(mark::words(&c.note, size(0.9), tw, false, ground, PALE)?) };
        let words = label.h + note.as_ref().map_or(0, |n| n.h + em / 8);
        let h = words.max(tile) + em;
        rows.push((Rect { x: pad / 2, y, w: w - pad, h }, ground, label, badge, note, words));
        y += h + em / 8;
    }
    let send_w = 5 * em;
    // one answer: Send belongs to the field. Several: it is for all of them, at the foot
    let mut page = None;
    let field = match &now.written {
        None => None,
        Some(own) => {
            let f = Rect { x: tx, y: y + em / 2, w: if many { tw } else { tw - send_w - em / 2 }, h: tile };
            let mut p = Page { at: Rect { x: f.x + em / 2, y: 0, w: f.w - em, h: 0 }, size: size(0.95), wrap: f.w - em - line, top: 0 };
            let laid = p.laid(own.text())?;
            // it grows with what they write, up to so many lines; then it moves, so that the cursor is always seen
            let (cursor, all) = (laid.cursor(own.at()), laid.height());
            let least = if kind == Kind::Write { 3.min(lines) } else { 1 };
            p.at.h = all.clamp(least * cursor.h, (lines * cursor.h).max(least * cursor.h)) + more;
            p.top = own.top.clamp((cursor.y + cursor.h - p.at.h).max(0), cursor.y).min((all - p.at.h).max(0));
            let edge = (tile - cursor.h).max(em / 2);
            p.at.y = f.y + edge / 2;
            let f = Rect { h: p.at.h + edge, ..f };
            page = Some((p, laid, cursor));
            Some(f)
        }
    };
    if let Some(f) = &field { y = f.y + f.h; }
    let foot_w = if many { w - 3 * pad - send_w } else { w - 2 * pad };
    let foot = mark::words(&if kind == Kind::Tell { "Enter sends it. The agent reads it before it does anything else. Esc closes this.".to_string() }
        else if now.writing { format!("Enter sends it, Shift+Enter begins a new line. Esc closes this. Without an answer it closes in {} s.", now.left) }
        else { format!("Esc closes this. Without an answer it closes in {} s, and the agent asks in the chat.", now.left) }, size(0.75), foot_w, false, GROUND, PALE)?;
    let foot_h = if many { foot.h.max(tile) } else { foot.h };
    let h = y + em * 3 / 4 + foot_h + pad * 3 / 4;
    let mut c = Card::new(w, h, line, em * 3 / 4);
    let mut spots = vec![];
    c.put(&who, pad, pad);
    c.put(&text, pad, pad + who.h + em / 2);
    let close = Rect { x: w - pad * 3 / 4 - tile, y: pad / 2, w: tile, h: tile };
    let fold = Rect { x: close.x - tile, ..close };
    c.corner_buttons(&fold, &close, now, em)?;
    c.grip(em);
    spots.extend([(close, Spot::Close), (fold, Spot::Fold)]);
    for (i, (r, ground, label, badge, note, words)) in rows.into_iter().enumerate() {
        c.fill(&r, em / 2, ground);
        c.sign(&Rect { x: pad, y: r.y + (r.h - tile) / 2, w: tile, h: tile }, em, line, many.then(|| now.ticked[i]), i, ground)?;
        let top = r.y + (r.h - words) / 2;
        c.put(&label, tx, top);
        if let Some(b) = badge {
            let place = Rect { x: tx + label.w + em / 2, y: top + (label.h.min(em * 3 / 2) - b.h) / 2 - em / 8, w: b.w + em, h: b.h + em / 4 };
            c.fill(&place, place.h / 2, BADGE);
            c.put(&b, place.x + em / 2, place.y + em / 8);
        }
        if let Some(n) = note { c.put(&n, tx, top + label.h + em / 8); }
        spots.push((r, Spot::Choice(i)));
    }
    let own = now.written.as_ref().is_some_and(|t| !t.text().trim().is_empty());
    if let Some(f) = field {
        if !tells { c.sign(&Rect { x: pad, y: f.y, w: tile, h: tile }, em, line, many.then_some(own), all.len(), GROUND)?; }
        c.fill(&f, em / 2, if now.writing { EDGE } else if now.over == Some(Spot::Field) { PALE } else { TILE });
        c.fill(&Rect { x: f.x + line, y: f.y + line, w: f.w - 2 * line, h: f.h - 2 * line }, em / 2 - line, GROUND);
        if let (Some((p, laid, cursor)), Some(t)) = (&page, &now.written) {
            if t.text().is_empty() && !now.writing {
                let hint = match kind { Kind::Tell => "Not there, here / make it Thursday / stop after this", Kind::Write => "Click here and write", _ => "Something else" };
                c.put_rows(&mark::words(hint, p.size, p.wrap, false, GROUND, PALE)?, p.at.x, p.at.y, 0, p.at.h);
            } else {
                c.put_rows(&laid.draw(t.marked().filter(|_| now.writing), GROUND, WHITE, MARKED)?, p.at.x, p.at.y, p.top, p.at.h);
                if now.writing { c.fill(&Rect { x: p.at.x + cursor.x, y: p.at.y + cursor.y - p.top, w: line.max(2), h: cursor.h.min(p.at.h) }, 0, WHITE) }
            }
        }
        if !many { spots.push((Rect { x: f.x + f.w + em / 2, y: f.y + f.h - tile, w: send_w, h: tile }, Spot::Send)); }
        spots.push((f, Spot::Field));
    }
    let foot_y = y + em * 3 / 4;
    if many { spots.push((Rect { x: w - pad - send_w, y: foot_y + (foot_h - tile) / 2, w: send_w, h: tile }, Spot::Send)); }
    if let Some((r, _)) = spots.iter().find(|s| s.1 == Spot::Send) {
        let ready = own || now.ticked.contains(&true);
        c.button(r, em / 2, "Send", size(0.95), if !ready { OVER } else if now.over == Some(Spot::Send) { BLUE_OVER } else { BLUE }, if ready { WHITE } else { PALE })?;
    }
    c.put(&foot, pad, foot_y + (foot_h - foot.h) / 2);
    Ok(View { card: c, spots, page: page.map(|p| p.0) })
}

/// Below what it is about, else above it, else in the middle; always whole on the monitor.
fn place(monitor: &Rect, near: Option<&Rect>, w: i32, h: i32, gap: i32) -> (i32, i32) {
    let fit = |v: i32, from: i32, room: i32| v.clamp(from, from + room.max(0));
    let Some(r) = near else { return (monitor.x + (monitor.w - w) / 2, monitor.y + (monitor.h - h) / 3) };
    let px = fit(r.x + (r.w - w) / 2, monitor.x + gap / 2, monitor.w - w - gap);
    let below = r.y + r.h + gap;
    let above = r.y - gap - h;
    let py = if below + h <= monitor.y + monitor.h { below } else if above >= monitor.y { above } else { fit(r.y + (r.h - h) / 2, monitor.y, monitor.h - h) };
    (px, py)
}

/// So that all of it is on the monitor.
fn whole(m: &Rect, at: (i32, i32), w: i32, h: i32) -> (i32, i32) { (at.0.min(m.x + m.w - w).max(m.x), at.1.min(m.y + m.h - h).max(m.y)) }

/// Ok when the person says yes. `who`: what glowhand itself knows of it, so that the agent's own words are not all they see.
pub fn question(s: &X, who: &str, text: &str, near: Option<Rect>, seconds: u64) -> R<()> {
    match ask(s, who, text, ((&[], false), Kind::YesNo), near, seconds, "say in one sentence what will happen if they press Yes")? {
        Answer::Yes => { sleep(120); Ok(()) } // what was under it is drawn again
        _ => Err(Fail::new("DECLINED", "the person said no; nothing was sent").next("do not do it by another way either; ask in the chat what they want instead")),
    }
}

/// One question of several that are asked right after each other.
pub struct Asked { pub text: String, pub all: Vec<Choice>, pub many: bool }
/// So many at once: more is an interrogation, and belongs in the chat.
pub const SEVERAL: usize = 6;
/// Each on its own card, one after the other, and each answer is printed as it comes: what was answered before they had enough still counts.
pub fn several(s: &X, them: &[Asked], seconds: impl Fn() -> u64) -> R<()> {
    // all of it is looked at before the first is shown
    for q in them { fits(&plain(&q.text), DECIDE, if q.all.is_empty() { Kind::Write } else { Kind::Choose })? }
    let n = them.len();
    for (i, q) in them.iter().enumerate() {
        match choose(s, &format!("{} of {n}: ", i + 1), &q.text, &q.all, q.many, seconds()) {
            Ok(line) => println!("{} of {n} {:?} {line}", i + 1, brief(&plain(&q.text))),
            Err(e) if i == 0 => return Err(e),
            Err(e) => return Err(e.found(format!("{i} of {n} were answered, and those answers stand; the rest was not"))),
        }
    }
    Ok(())
}
fn brief(t: &str) -> String { crate::brief::name(t, 60) }
const DECIDE: &str = "say in one or two sentences what they are to decide";

/// What the person chose or wrote, as a line to print. `which` is the number of the question, where there are several.
pub fn choose(s: &X, which: &str, text: &str, all: &[Choice], many: bool, seconds: u64) -> R<String> {
    match ask(s, &format!("{which}{}", if many { "The agent asks, and more than one may be right:" } else { "The agent asks:" }), text, ((all, many), if all.is_empty() { Kind::Write } else { Kind::Choose }), None, seconds, DECIDE)? {
        Answer::Chosen(which, own) => Ok(format!("ANSWER {}", which.iter().map(|i| format!("{} {:?}", letter(*i), all[*i].label)).chain(own.map(|t| format!("in their own words: {t:?}"))).collect::<Vec<_>>().join(", "))),
        _ => Err(Fail::new("DECLINED", "the person closed the question without an answer; nothing was chosen").next("do not choose for them; ask in the chat what they want")),
    }
}

fn ask(s: &X, who: &str, text: &str, (all, kind): ((&[Choice], bool), Kind), near: Option<Rect>, seconds: u64, say: &str) -> R<Answer> {
    let text = plain(text);
    fits(&text, say, kind)?;
    if crate::screen::private() { return Err(Fail::new("NOBODY_THERE", "this is the second screen, where nobody sees a question; nothing was sent").next("ask with `hand ask`, without `hand screen --`, or in the chat")) }
    if glow::locked_screen() { return Err(Fail::new("SCREEN_LOCKED", "the screen is locked, so nobody would see the question; nothing was sent").next("ask in the chat, and wait for their answer")) }
    if glow::stopped() { return Err(glow::stopped_fail()) }
    crate::held::watch_stop();
    while_asking("The agent waits for your answer", || put(s, who, &text, all, near, seconds, kind))
}
/// Whether it can be asked like this at all.
fn fits(text: &str, say: &str, kind: Kind) -> R<()> {
    if text.is_empty() { return Err(Fail::new("NO_QUESTION", "there is nothing to ask; nothing was sent").next(say)) }
    if text.chars().count() > LONGEST { return Err(Fail::new("QUESTION_TOO_LONG", format!("a question has {LONGEST} characters at most, as it has to be read before it is answered; nothing was sent")).next("put the details in the chat, and ask here in one sentence")) }
    if kind == Kind::Write && crate::fill::refuse_secret(text).is_err() {
        return Err(Fail::new("SECRET_ASKED", "a password, a card number or a one-time code is not asked for: they type it themselves where it belongs. Nothing was asked").next("show them the field: hand draw --id ID --mark \"Password=Yours to type\" --wait. A question about it, not for it, goes with --choice"))
    }
    Ok(())
}
/// While the agent waits for something it has asked for: what the person does then is their answer, and not yet their turn.
pub fn while_asking<T>(says: &str, f: impl FnOnce() -> R<T>) -> R<T> {
    let was = glow::said();
    glow::doing(says);
    glow::note(ASKING);
    let r = f();
    let _ = std::fs::remove_file(glow::dir().join(ASKING));
    glow::doing(&was);
    r
}

/// What the person wants to tell the agent, if they send anything. They have pressed for it, so the field has the keyboard at once.
pub fn tell(s: &X, near: Rect) -> R<Option<String>> {
    match put(s, "To the agent", "What should it know?", (&[], false), Some(near), AWAY, Kind::Tell) {
        Ok(Answer::Chosen(_, t)) => Ok(t),
        Ok(_) => Ok(None),
        Err(e) if e.code == "NO_ANSWER" => Ok(None),
        Err(e) => Err(e),
    }
}

fn put(s: &X, who: &str, text: &str, (all, many): (&[Choice], bool), near: Option<Rect>, seconds: u64, kind: Kind) -> R<Answer> {
    let c = &s.c;
    let doing = "showing the question";
    x(x(c.xinput_xi_query_version(2, 2), doing)?.reply(), doing)?;
    let devices = x(x(c.xinput_xi_query_device(xi::Device::ALL), doing)?.reply(), doing)?;
    // what programs press comes through these
    let made: Vec<u16> = devices.infos.iter().filter(|d| String::from_utf8_lossy(&d.name).contains("XTEST")).map(|d| d.deviceid).collect();
    let (sw, sh) = s.screen_size();
    let pointer = x(x(c.query_pointer(s.root), doing)?.reply(), doing)?;
    let at = near.map_or((i32::from(pointer.root_x), i32::from(pointer.root_y)), |r| (r.x + r.w / 2, r.y + r.h / 2));
    let mut monitor = c.randr_get_monitors(s.root, true).ok().and_then(|k| k.reply().ok())
        .and_then(|r| r.monitors.iter().map(|m| Rect { x: i32::from(m.x), y: i32::from(m.y), w: i32::from(m.width), h: i32::from(m.height) }).find(|m| m.has(at.0, at.1)))
        .unwrap_or(Rect { x: 0, y: 0, w: sw, h: sh });
    // as large as the text of an app at the size this screen is used at, and always whole on it
    let mut em = (monitor.w / 80).min(monitor.h / 48).clamp(14, 44);
    // under a question about passwords there is no field to write one in
    let reader = if kind == Kind::YesNo || kind == Kind::Choose && std::iter::once(text).chain(all.iter().map(|c| c.label.as_str())).any(|t| crate::fill::refuse_secret(t).is_err()) { None } else { Reader::new(s) };
    if kind == Kind::Write && reader.is_none() { return Err(Fail::new("NO_KEYBOARD", "the keys they press cannot be read here, so there is no field to write in; nothing was asked").next("ask in the chat; for later: install libxkbcommon0")) }
    let mut now = Now { left: seconds, over: None, ticked: vec![false; all.len()], written: reader.as_ref().map(|_| Field::new(LONG)), writing: false, look: Look::default() };
    let sized = |now: &Now, em: i32, monitor: &Rect| if now.look.folded { bar(text, now, em, now.look.width(if kind == Kind::Write { 40 } else { 34 } * em, 24 * em, monitor.w - 2 * em)) } else if kind == Kind::YesNo { yes_no(who, text, now, em, monitor.w - 2 * em) } else { {
        // fewer lines of what they write, where the card would not fit
        let mut v = form(who, text, (all, many, kind), now, em, (monitor.w - 2 * em, LINES, 0))?;
        for lines in (1..LINES).rev() { if v.card.h <= monitor.h - em { break } v = form(who, text, (all, many, kind), now, em, (monitor.w - 2 * em, lines, 0))?; }
        // pulled taller: the room is for what they write
        let more = now.look.tall.min(monitor.h - em) - v.card.h;
        if more > 0 && now.written.is_some() { v = form(who, text, (all, many, kind), now, em, (monitor.w - 2 * em, LINES, more))?; }
        Ok(v)
    } };
    // what they have ticked and written, once there is something
    let given = |now: &Now| {
        let which: Vec<usize> = (0..now.ticked.len()).filter(|i| now.ticked[*i]).collect();
        let own = now.written.as_ref().map(|t| t.text().trim()).filter(|t| !t.is_empty()).map(String::from);
        (!which.is_empty() || own.is_some()).then_some(Answer::Chosen(which, own))
    };
    // as they had the last one, unless this one belongs beside something
    let before = if near.is_none() { as_kept(&monitor, em) } else { None };
    now.look.wide = before.and_then(|b| b.1);
    let mut view = sized(&now, em, &monitor)?;
    while view.card.h > monitor.h - em && em > 9 { em -= 1; view = sized(&now, em, &monitor)?; }
    let (mut w, mut h) = (view.card.w, view.card.h);
    let (mut px, mut py) = before.map_or_else(|| place(&monitor, near.as_ref(), w, h, em * 3 / 2), |b| whole(&monitor, b.0, w, h));
    let win = x(c.generate_id(), doing)?;
    let aux = CreateWindowAux::new().override_redirect(1).background_pixel(0).border_pixel(0).bit_gravity(Gravity::NORTH_WEST);
    x(c.create_window(x11rb::COPY_DEPTH_FROM_PARENT, win, s.root, px as i16, py as i16, w as u16, h as u16, 0, WindowClass::INPUT_OUTPUT, 0, &aux), doing)?;
    x(c.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, TITLE.as_bytes()), doing)?;
    x(c.shape_rectangles(shape::SO::SET, shape::SK::BOUNDING, ClipOrdering::UNSORTED, win, 0, 0, &rounded(w, h, em * 3 / 4)), doing)?;
    let gc = x(c.generate_id(), doing)?;
    x(c.create_gc(gc, win, &CreateGCAux::new()), doing)?;
    let master = |mask: xi::XIEventMask| xi::EventMask { deviceid: xi::Device::ALL_MASTER.into(), mask: vec![mask] };
    x(x(c.xinput_xi_select_events(win, &[master(xi::XIEventMask::BUTTON_PRESS | xi::XIEventMask::BUTTON_RELEASE | xi::XIEventMask::MOTION | xi::XIEventMask::LEAVE | xi::XIEventMask::KEY_PRESS)]), doing)?.check(), doing)?;
    // Esc is heard wherever it is pressed, and taken from nobody
    x(x(c.xinput_xi_select_events(s.root, &[master(xi::XIEventMask::RAW_KEY_PRESS)]), doing)?.check(), doing)?;
    let escape = s.codes_of(0xff1b);
    x(c.map_window(win), doing)?;
    let depth = c.setup().roots[s.screen].root_depth;
    let start = Instant::now();
    let (mut end, last) = (start + Duration::from_secs(seconds), start + Duration::from_secs(LONGEST_WAIT.max(seconds)));
    let (mut shown, mut looked): (Option<Now>, Instant) = (None, start);
    let (mut pressed, mut by_program, mut had) = (None, false, None);
    // the card itself, held by the person: what with, where the pointer was, how the card was, and whether it has moved
    let mut hold: Option<(Hold, (i32, i32), Rect, bool)> = None;
    let mut drawn = start;
    let mut more = false;
    let shapes = x11rb::resource_manager::new_from_default(c).ok().and_then(|db| x11rb::cursor::Handle::new(c, s.screen, &db).ok()?.reply().ok());
    let mut pointer = "";
    let (mut dragging, mut clicks): (Option<()>, (u32, u32, i32, i32)) = (None, (0, 0, 0, 0));
    let glowing = glow::held() || glow::running("until");
    if kind == Kind::Tell {
        had = c.get_input_focus().ok().and_then(|r| r.reply().ok()).map(|f| f.focus);
        let _ = c.set_input_focus(InputFocus::POINTER_ROOT, win, x11rb::CURRENT_TIME);
        now.writing = true;
        // it is there when it is seen
        for _ in 0..10 { if c.get_input_focus().ok().and_then(|r| r.reply().ok()).is_some_and(|f| f.focus == win) { break } let _ = c.set_input_focus(InputFocus::POINTER_ROOT, win, x11rb::CURRENT_TIME); sleep(20); }
    }
    let answer = loop {
        let left = end.saturating_duration_since(Instant::now());
        if left.is_zero() { break None }
        now.left = left.as_secs() + 1;
        // of many movements in a row only the last is drawn, or it would lag behind the hand
        if shown.as_ref() != Some(&now) && (!more || drawn.elapsed().as_millis() > 60) {
            drawn = Instant::now();
            view = sized(&now, em, &monitor)?;
            if (view.card.w, view.card.h) != (w, h) {
                // it grows and shrinks with what they write, and stays whole on the monitor
                // pulled at its left side, the right one stays where it is
                if matches!(hold, Some((Hold::Size(-1, _), ..))) { px += w - view.card.w }
                (w, h) = (view.card.w, view.card.h);
                (px, py) = whole(&monitor, (px, py), w, h);
                x(c.shape_rectangles(shape::SO::SET, shape::SK::BOUNDING, ClipOrdering::UNSORTED, win, 0, 0, &rounded(w, h, em * 3 / 4)), doing)?;
                x(c.configure_window(win, &ConfigureWindowAux::new().x(px).y(py).width(w as u32).height(h as u32)), doing)?;
            }
            if let (Some(p), Some(t)) = (&view.page, now.written.as_mut()) { t.top = p.top }
            x(c.put_image(ImageFormat::Z_PIXMAP, win, gc, w as u16, h as u16, 0, 0, 0, depth, &view.card.px), doing)?;
            if glowing && shown.as_ref().is_none_or(|s| s.left != now.left) { let _ = glow::stamp("until", glow::LINGER * 3.0); if glow::held() { let _ = glow::stamp("hold", glow::HOLD); } }
            shown = Some(now.clone());
        }
        if looked.elapsed().as_millis() > 200 {
            let _ = c.configure_window(win, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
            if now.writing { now.writing = c.get_input_focus().ok().and_then(|r| r.reply().ok()).is_some_and(|f| f.focus == win); }
            looked = Instant::now();
        }
        x(c.flush(), doing)?;
        let on = |ex: i32, ey: i32| view.spots.iter().find(|(r, _)| r.has(ex >> 16, ey >> 16)).map(|(_, s)| *s);
        let early = start.elapsed().as_millis() <= TOO_SOON_MS;
        let event = x(c.poll_for_event(), doing)?;
        let was_more = std::mem::replace(&mut more, event.is_some());
        match event {
            Some(Event::XinputMotion(e)) if e.event == win && hold.is_some() => if let Some((how, from, was, moved)) = hold.as_mut() {
                let at = (e.root_x >> 16, e.root_y >> 16);
                let (dx, dy) = (at.0 - from.0, at.1 - from.1);
                if !*moved && dx.abs() + dy.abs() <= em / 4 { continue }
                *moved = true;
                match *how {
                    Hold::Move => {
                        if !monitor.has(at.0, at.1) { if let Some(m) = s.monitor_at(at.0, at.1) { monitor = m } }
                        (px, py) = whole(&monitor, (was.x + dx, was.y + dy), w, h);
                        x(c.configure_window(win, &ConfigureWindowAux::new().x(px).y(py)), doing)?;
                    }
                    Hold::Size(side, low) => {
                        // no wider than there is room on that side
                        let room = if side < 0 { was.x + was.w - monitor.x } else { monitor.x + monitor.w - was.x };
                        if side != 0 { now.look.wide = Some((was.w + side * dx).clamp(em, room.max(em))) }
                        if low { now.look.tall = (was.h + dy).clamp(em, (monitor.y + monitor.h - was.y).max(em)) }
                    }
                }
            },
            Some(Event::XinputMotion(e)) if e.event == win => {
                let want = match on(e.event_x, e.event_y) {
                    Some(Spot::Field) => "xterm",
                    Some(_) => "hand2",
                    None => match edge(e.event_x >> 16, e.event_y >> 16, w, h, em).filter(|k| !now.look.folded || !matches!(k, Hold::Size(0, _))) {
                        Some(Hold::Size(0, _)) => "sb_v_double_arrow", Some(Hold::Size(_, false)) => "sb_h_double_arrow",
                        Some(Hold::Size(-1, _)) => "bottom_left_corner", Some(Hold::Size(..)) => "bottom_right_corner", _ => "left_ptr",
                    },
                };
                if want != pointer { if let Some(k) = shapes.as_ref().and_then(|t| t.load_cursor(c, want).ok()) { let _ = c.change_window_attributes(win, &ChangeWindowAttributesAux::new().cursor(k)); } pointer = want; }
                now.over = on(e.event_x, e.event_y);
                // drawn over the words with the button down: they are marked
                if let (Some(_), Some(p), Some(t)) = (dragging, &view.page, now.written.as_mut()) { t.put(p.laid(t.text())?.nearest((e.event_x >> 16) - p.at.x, (e.event_y >> 16) - p.at.y + p.top), true) }
            }
            Some(Event::XinputLeave(e)) if e.event == win => now.over = None,
            Some(Event::XinputButtonPress(e)) if e.event == win && e.detail == 1 => pressed = match on(e.event_x, e.event_y) {
                // no is no, whoever says it
                Some(s @ (Spot::No | Spot::Close)) => Some(s),
                Some(_) if made.contains(&e.sourceid) => { by_program = true; None }
                Some(_) if early => None,
                Some(Spot::Field) => {
                    let before = c.get_input_focus().ok().and_then(|r| r.reply().ok()).map(|f| f.focus);
                    if before != Some(win) { had = before; }
                    x(c.set_input_focus(InputFocus::POINTER_ROOT, win, e.time), doing)?;
                    now.writing = true;
                    looked = Instant::now();
                    end = end.max(looked + Duration::from_secs(BUSY)).min(last);
                    if let (Some(p), Some(t)) = (&view.page, now.written.as_mut()) {
                        let laid = p.laid(t.text())?;
                        let (px, py) = (e.event_x >> 16, e.event_y >> 16);
                        let at = laid.nearest(px - p.at.x, py - p.at.y + p.top);
                        // twice for a word, three times for all of it
                        clicks = if clicks.1.wrapping_add(400) > e.time && (clicks.2 - px).abs() + (clicks.3 - py).abs() < em / 2 { (clicks.0 % 3 + 1, e.time, px, py) } else { (1, e.time, px, py) };
                        match clicks.0 { 2 => t.word(&laid, at), 3 => t.all(), _ => t.put(at, e.mods.base & 1 != 0) }
                        dragging = (clicks.0 == 1).then_some(());
                    }
                    None
                }
                // not on anything that can be pressed: they take hold of the card itself
                None if made.contains(&e.sourceid) => None,
                None => {
                    let how = edge(e.event_x >> 16, e.event_y >> 16, w, h, em).unwrap_or(Hold::Move);
                    hold = Some((if now.look.folded && matches!(how, Hold::Size(0, _)) { Hold::Move } else { how }, (e.root_x >> 16, e.root_y >> 16), Rect { x: px, y: py, w, h }, false));
                    None
                }
                other => other,
            },
            Some(Event::XinputButtonRelease(e)) if e.event == win && e.detail == 1 => {
                dragging = None;
                if let Some((_, _, _, moved)) = hold.take() {
                    if moved { if near.is_none() { keep(&monitor, (px, py), now.look.wide, em) } }
                    // a click on the folded one opens it
                    else if now.look.folded { now.look.folded = false; }
                    end = end.max(Instant::now() + Duration::from_secs(BUSY)).min(last);
                    continue
                }
                let Some(spot) = pressed.take().filter(|p| on(e.event_x, e.event_y) == Some(*p)) else { continue };
                match spot {
                    Spot::No | Spot::Close => break Some(Answer::No),
                    _ if made.contains(&e.sourceid) => by_program = true,
                    Spot::Yes => break Some(Answer::Yes),
                    // put aside for a moment, to look at something first: then it waits as long as it can
                    Spot::Fold => { now.look.folded = !now.look.folded; now.over = None; end = last; }
                    Spot::Choice(i) if many => { now.ticked[i] = !now.ticked[i]; end = end.max(Instant::now() + Duration::from_secs(BUSY)).min(last); }
                    Spot::Choice(i) => break Some(Answer::Chosen(vec![i], None)),
                    Spot::Send => if let Some(a) = given(&now) { break Some(a) },
                    Spot::Field => {}
                }
            }
            Some(Event::XinputKeyPress(e)) if e.event == win && now.writing => {
                if made.contains(&e.sourceid) { by_program = true; continue }
                let (Some(r), Some(t)) = (&reader, now.written.as_mut()) else { continue };
                end = end.max(Instant::now() + Duration::from_secs(BUSY)).min(last);
                match r.key(e.detail, (e.mods.base, e.mods.latched, e.mods.locked), e.group.effective.into()) {
                    Key::Text(k) => t.write(&k, true),
                    Key::Go(way, mark) => if let Some(p) = &view.page { t.go(&p.laid(t.text())?, way, mark) },
                    Key::Back => if let Some(p) = &view.page { t.erase(&p.laid(t.text())?, Way::Left) },
                    Key::Erase(way) => if let Some(p) = &view.page { t.erase(&p.laid(t.text())?, way) },
                    // asked for on a line of its own: here the keys they press meanwhile would be lost
                    Key::Paste => t.write(X::open()?.clipboard_get()?.unwrap_or_default().replace("\r\n", "\n").replace('\t', " ").trim_end_matches('\n'), false),
                    Key::All => t.all(),
                    Key::Copy => copy(s, t)?,
                    Key::Cut => { copy(s, t)?; if t.marked().is_some() { if let Some(p) = &view.page { t.erase(&p.laid(t.text())?, Way::Left) } } }
                    Key::Undo => t.undo(false),
                    Key::Redo => t.undo(true),
                    Key::Enter => { if let Some(a) = given(&now) { break Some(a) } continue }
                    Key::Nothing => {}
                }
            }
            Some(Event::XinputRawKeyPress(e)) if e.detail <= 255 && escape.contains(&(e.detail as u8)) => break Some(Answer::No),
            Some(_) => {}
            None => if !was_more { sleep(15) },
        }
    };
    // the keyboard goes back to where they had it
    let focus = c.get_input_focus().ok().and_then(|r| r.reply().ok()).map(|f| f.focus);
    if let Some(had) = had.filter(|_| focus == Some(win)) { let _ = c.set_input_focus(InputFocus::POINTER_ROOT, had, x11rb::CURRENT_TIME); }
    let _ = c.destroy_window(win);
    let _ = c.get_input_focus().ok().and_then(|r| r.reply().ok());
    answer.ok_or_else(|| {
        let f = Fail::new("NO_ANSWER", format!("nobody answered within {} s, which means no; nothing was sent", start.elapsed().as_secs())).next("they may be away: ask in the chat, and wait");
        if by_program { f.found("an answer was pressed by a program, which does not count: only the person's own mouse and keyboard can give one") } else { f }
    })
}

/// What they marked goes to the clipboard, as from any app.
fn copy(s: &X, t: &Field) -> R<()> { if let Some(m) = t.copied() { let _ = crate::serve_clipboard(&s.clipboard_text_items(m)?)?; } Ok(()) }

/// The window's outline with round corners, row by row.
fn rounded(w: i32, h: i32, corner: i32) -> Vec<Rectangle> {
    let k = corner.clamp(0, w.min(h) / 2);
    let mut out = vec![Rectangle { x: 0, y: k as i16, width: w as u16, height: (h - 2 * k) as u16 }];
    for row in 0..k {
        let up = f64::from(k - row) - 0.5;
        let cut = (f64::from(k) - (f64::from(k * k) - up * up).sqrt()).round() as i32;
        for y in [row, h - 1 - row] { out.push(Rectangle { x: cut as i16, y: y as i16, width: (w - 2 * cut) as u16, height: 1 }) }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn it_stands_beside_what_it_is_about_and_whole_on_the_monitor() {
        let m = Rect { x: 1000, y: 0, w: 1920, h: 1080 };
        assert_eq!(place(&m, Some(&Rect { x: 1900, y: 300, w: 100, h: 40 }), 600, 200, 24), (1650, 364), "below, in line with it");
        assert_eq!(place(&m, Some(&Rect { x: 1900, y: 1000, w: 100, h: 40 }), 600, 200, 24).1, 776, "above where there is no room below");
        assert_eq!(place(&m, Some(&Rect { x: 1000, y: 300, w: 100, h: 40 }), 600, 200, 24).0, 1012, "not over the left edge");
        assert_eq!(place(&m, Some(&Rect { x: 2900, y: 300, w: 20, h: 40 }), 600, 200, 24).0, 2308, "nor over the right one");
        let (x, y) = place(&m, Some(&Rect { x: 1000, y: 0, w: 1920, h: 1080 }), 600, 200, 24);
        assert!(m.has(x, y) && m.has(x + 599, y + 199));
        assert_eq!(place(&m, None, 600, 200, 24), (1660, 293));
    }
    #[test]
    fn yes_and_no_stay_at_the_foot_however_long_the_note_is() {
        for (widest, left) in [(5000, 5), (5000, 120), (300, 300)] {
            let now = Now { left, over: None, ticked: vec![], written: None, writing: false, look: Look::default() };
            let Ok(v) = yes_no("who", "what", &now, 14, widest) else { return }; // no drawing libraries here
            for (r, s) in v.spots.iter().filter(|s| matches!(s.1, Spot::Yes | Spot::No)) { assert!(r.y + r.h == v.card.h - 14 && r.x >= 0, "{s:?} at {left} s"); }
        }
    }
    #[test]
    fn somebody_who_is_away_is_waited_for_longer() {
        assert_eq!([None, Some(0), Some(119), Some(120), Some(9000)].map(|s| waits(s.map(Duration::from_secs))), [120, 120, 120, 300, 300]);
    }
    #[test]
    fn choices_are_read_and_held_to_what_can_be_shown() {
        let two = choices("Ann (Recommended)=her new address\u{1f}Budi").unwrap();
        assert_eq!(two, [Choice { label: "Ann".into(), note: "her new address".into(), best: true }, Choice { label: "Budi".into(), note: "".into(), best: false }]);
        for bad in ["one", "same\u{1f}same", "=no label\u{1f}b", "a\u{1f}b\u{1f}c\u{1f}d\u{1f}e"] { assert_eq!(choices(bad).unwrap_err().code, "BAD_CHOICES", "{bad}"); }
    }
    #[test]
    fn everything_that_can_be_pressed_lies_inside_and_apart() {
        let all = choices(&["A label that is rather long and takes the whole width here (Recommended)", "Short=note"].join("\u{1f}")).unwrap_or_else(|_| choices("Long enough a label to need two lines when narrow (Recommended)=n\u{1f}Short=note").unwrap());
        let now = Now { left: 9, over: None, ticked: vec![true, false], written: Some({ let mut f = Field::new(LONG); f.write(&"word ".repeat(40), false); f }), writing: true, look: Look::default() };
        for (widest, many) in [(500, false), (4000, false), (500, true), (4000, true)] {
            let Ok(v) = form("who", "what", (&all, many, Kind::Choose), &now, 14, (widest, LINES, 0)) else { return }; // no drawing libraries here
            assert_eq!(v.spots.len(), 6);
            for (i, (r, s)) in v.spots.iter().enumerate() {
                assert!(r.x >= 0 && r.y >= 0 && r.x + r.w <= v.card.w && r.y + r.h <= v.card.h, "{s:?}");
                for (o, other) in &v.spots[..i] { assert!(r.x >= o.x + o.w || o.x >= r.x + r.w || r.y >= o.y + o.h || o.y >= r.y + r.h, "{s:?} on {other:?}"); }
            }
        }
    }
    #[test]
    fn it_comes_back_where_it_was_put_on_any_screen() {
        let (one, other) = (Rect { x: 0, y: 0, w: 2880, h: 1800 }, Rect { x: 2880, y: 0, w: 1920, h: 1080 });
        assert_eq!(read_kept("5000 2500 4000", &one, 36), Some(((1440, 450), Some(1440))));
        assert_eq!(read_kept("5000 2500 0", &other, 22), Some(((3840, 270), None)));
        for bad in ["", "1 2", "a b c", "-5 0 0", "1 2 3 4", "999999999999 0 0"] { assert_eq!(read_kept(bad, &one, 36), None, "{bad}") }
        assert_eq!(whole(&other, (9000, -40), 700, 300), (4100, 0));
    }
    #[test]
    fn the_edges_can_be_pulled_and_the_rest_moves_it() {
        assert_eq!([(300, 200), (2, 200), (597, 200), (300, 397), (595, 395), (3, 398)].map(|p| edge(p.0, p.1, 600, 400, 20)),
            [None, Some(Hold::Size(-1, false)), Some(Hold::Size(1, false)), Some(Hold::Size(0, true)), Some(Hold::Size(1, true)), Some(Hold::Size(-1, true))]);
    }
    #[test]
    fn a_password_is_not_asked_for_but_may_be_asked_about() {
        for t in ["Type your bank password and card number", "Which PIN?", "The one-time code from the SMS?", "Kata sandi?"] { assert_eq!(fits(t, "", Kind::Write).unwrap_err().code, "SECRET_ASKED", "{t}") }
        for t in ["Your father: name, age, job?", "Which pass for the season?"] { assert!(fits(t, "", Kind::Write).is_ok(), "{t}") }
        assert!(fits("Shall I press Forgot password?", "", Kind::YesNo).is_ok() && fits("Where is your password kept?", "", Kind::Choose).is_ok());
    }
}
