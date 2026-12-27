//! The end of a job, for the person: a card in the corner that says what was done and how long it took. One click on it keeps a film of the job.
//! It takes no focus, goes by itself, and a click beside the button sends it away.
use crate::error::R;
use crate::film;
use crate::glow::dir;
use crate::mark;
use crate::sign::{self, Kit, Plate, Sheet, Work};
use crate::x::{Rect, X};
use std::io::Read;
use std::process::{Child, Command, Stdio};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;

/// So long it stays when nobody touches it, and after they did.
const STAYS: Duration = Duration::from_secs(25);
const AFTER: Duration = Duration::from_secs(8);

enum State { Offer, Making(Child), Saved(String), Failed }
pub struct Farewell { work: Work, took: f64, plate: Plate, button: Rect, state: State, until: Instant, over: bool }

impl Farewell {
    /// None when there is nothing to tell: no step, or only looking about.
    pub fn new() -> Option<Farewell> {
        let mut work = Work::read();
        if work.job.is_empty() || work.done.is_empty() { return None }
        // the command that ends the job is no step of it
        (work.now, work.next) = (String::new(), vec![]);
        let took = film::took()?;
        Some(Farewell { work, took, plate: Plate::default(), button: Rect { x: 0, y: 0, w: 0, h: 0 }, state: State::Offer, until: Instant::now() + STAYS, over: false })
    }
    /// Shows it and hears what they do with it. False when it is gone.
    pub fn step(&mut self, k: &Kit, monitor: &Rect) -> bool {
        while let Ok(Some(e)) = k.s.c.poll_for_event() {
            match e {
                Event::EnterNotify(e) if self.plate.is(e.event) => self.over = true,
                Event::LeaveNotify(e) if self.plate.is(e.event) => { self.over = false; self.until = self.until.max(Instant::now() + AFTER) }
                Event::ButtonPress(e) if self.plate.is(e.event) && e.detail == 1 => if !self.pressed(self.button.has(e.event_x.into(), e.event_y.into())) { self.gone(k); return false },
                _ => {}
            }
        }
        if let State::Making(child) = &mut self.state {
            if let Ok(Some(done)) = child.try_wait() {
                let mut said = String::new();
                if let Some(mut o) = child.stdout.take() { let _ = o.read_to_string(&mut said); }
                self.state = match said.lines().find_map(|l| l.strip_prefix("FILM ")).and_then(|l| l.rsplit_once(" (").map(|p| p.0.to_string())).filter(|_| done.success()) { Some(p) => State::Saved(p), None => State::Failed };
                self.until = Instant::now() + STAYS;
            }
        }
        // the last command may have been a step and the end in one: then the step is ticked a moment later
        if matches!(self.state, State::Offer) { let done = Work::read().done; if done.len() > self.work.done.len() { self.work.done = done; } }
        if Instant::now() > self.until && !self.over && !matches!(self.state, State::Making(..)) { self.gone(k); return false }
        if self.show(k, monitor).is_err() { return false }
        true
    }
    /// False when the card is to go.
    fn pressed(&mut self, on: bool) -> bool {
        match &self.state {
            State::Making(..) => true,
            State::Offer if on => {
                let Ok(exe) = std::env::current_exe() else { return false };
                match Command::new(exe).arg("film").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).spawn() { Ok(c) => self.state = State::Making(c), Err(_) => self.state = State::Failed }
                true
            }
            State::Saved(p) if on => { if let Ok(mut c) = Command::new("xdg-open").arg(p).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn() { std::thread::spawn(move || { let _ = c.wait(); }); } false }
            _ => false,
        }
    }
    fn show(&mut self, k: &Kit, monitor: &Rect) -> R<()> {
        let (tells, button) = match &self.state {
            State::Offer if film::can_be_made() => ("The film is saved only when you ask".to_string(), "Keep a film of it".to_string()),
            State::Offer => (String::new(), String::new()),
            State::Making(_) => (String::new(), match film::progress() { 0 => "Making the film".into(), p => format!("Making the film: {p} %") }),
            State::Saved(p) => { let p = std::path::Path::new(p); (format!("Saved in {}", p.parent().and_then(|d| d.file_name()).map(|d| d.to_string_lossy().into_owned()).unwrap_or_default()), "Play it".into()) }
            State::Failed => ("The film could not be made".to_string(), String::new()),
        };
        let em = sign::em(monitor);
        let mut at = Rect { x: 0, y: 0, w: 0, h: 0 };
        let area = k.s.workarea();
        let new = self.plate.put(k, format!("{}{tells}{button}", self.work.done.len()), || { let (s, b) = draw(&self.work, self.took, &tells, &button, em)?; at = b; Ok(s) }, |w, h| {
            let gap = em * 3 / 2;
            let (x, y) = ((area.x + area.w).min(monitor.x + monitor.w) - gap - w, (area.y + area.h).min(monitor.y + monitor.h) - gap - h);
            // the answer that the person waits for stands in the pane: beside it, not over it
            match k.s.pane().filter(|(_, p)| x < p.x + p.w && p.x < x + w && y < p.y + p.h && p.y < y + h) {
                Some((_, p)) if p.x - gap - w >= monitor.x => (p.x - gap - w, y),
                Some((_, p)) if p.x + p.w + gap + w <= monitor.x + monitor.w => (p.x + p.w + gap, y),
                _ => (x, y),
            }
        })?;
        if let (true, Some(w)) = (new, self.plate.window()) {
            self.button = at;
            let hears = EventMask::BUTTON_PRESS | EventMask::ENTER_WINDOW | EventMask::LEAVE_WINDOW;
            let _ = k.s.c.change_window_attributes(w, &ChangeWindowAttributesAux::new().event_mask(hears));
            let _ = k.s.c.shape_mask(shape::SO::SET, shape::SK::INPUT, w, 0, 0, x11rb::NONE);
        }
        self.plate.raise(k);
        let _ = k.s.c.flush();
        Ok(())
    }
    pub fn gone(&mut self, k: &Kit) { self.plate.gone(k); let _ = k.s.c.flush(); }
}

/// The card, and where on it the button is.
fn draw(k: &Work, took: f64, tells: &str, button: &str, em: i32) -> R<(Sheet, Rect)> {
    let size = f64::from(em) * 0.92;
    let (pad, wrap) = (em * 6 / 5, 22 * em);
    let well = k.done.last().is_none_or(|d| d.0);
    let job = mark::words(&k.job, f64::from(em) * 1.05, wrap, true, sign::GROUND, sign::WHITE)?;
    let many = k.done.len();
    let steps = k.done.iter().skip(many.saturating_sub(5)).map(|(w, d)| Ok((*w, mark::words(d, size, wrap - em * 3 / 2, false, sign::GROUND, sign::PALE)?))).collect::<R<Vec<_>>>()?;
    let end = mark::words(&format!("{} {}", if well { "Done in" } else { "It took" }, film::spell(took)), size, wrap, true, sign::GROUND, sign::BRIGHT)?;
    let press = if button.is_empty() { None } else { Some(mark::words(button, f64::from(em), wrap, true, sign::BLUE, sign::WHITE)?) };
    let small = if tells.is_empty() { None } else { Some(mark::words(tells, size * 0.88, wrap, false, sign::GROUND, sign::PALE)?) };
    let wide = steps.iter().map(|s| s.1.w + em * 3 / 2).chain([job.w, end.w, 16 * em]).chain(press.iter().map(|p| p.w + 2 * em)).chain(small.iter().map(|s| s.w)).max().unwrap_or(1);
    let high = job.h + steps.iter().map(|s| s.1.h + em / 3).sum::<i32>() + em * 4 / 5 + end.h + press.as_ref().map_or(0, |p| em + p.h + em) + small.as_ref().map_or(0, |s| s.h + em / 2);
    let mut s = Sheet::new(wide + 2 * pad, high + 2 * pad);
    s.panel(em);
    let mut y = pad;
    s.words(&job, pad, y); y += job.h;
    for (w, t) in &steps { y += em / 3; sign::check(&mut s, *w, (f64::from(pad), f64::from(y) + size * 0.22), size); s.words(t, pad + em * 3 / 2, y); y += t.h; }
    y += em * 4 / 5; s.words(&end, pad, y); y += end.h;
    let mut at = Rect { x: 0, y: 0, w: 0, h: 0 };
    if let Some(p) = &press {
        y += em;
        at = Rect { x: pad, y, w: wide, h: p.h + em };
        s.plate(&at, [em / 2; 4], sign::BLUE, 1.0);
        s.words(p, pad + (wide - p.w) / 2, y + em / 2); y += at.h;
    }
    if let Some(t) = &small { y += em / 2; s.words(t, pad, y); }
    Ok((s, at))
}

/// The agent hears that there is a film, so that it can answer "send me that".
pub const KEEP: &str = "NOTE the person can keep a film of this job from the card in the corner. When they ask you for it: `hand film`";
pub fn tell(_: &X) { if dir().join("film").exists() && film::can_be_made() { println!("{KEEP}") } }
