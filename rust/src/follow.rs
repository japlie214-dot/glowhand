//! Working so that the person can follow it: what is worked on is brought into view and framed, the pointer travels instead
//! of jumping, text is written where it can be read. It is the same on every screen, so that a fault shows wherever it is
//! tried. `hand pace quick` leaves it out. The way, its pace, the spot on a button and the length of a press differ a little each
//! time, as they do with a hand: that is pleasant to watch, and apps get to deal with more than one exact middle. It is no way
//! past a check for robots; those are the person's to answer.
use crate::error::{Fail, R};
use crate::x::{sleep, Rect, X};
use crate::{a11y, glow};
use std::path::PathBuf;
use std::sync::OnceLock;

/// The eye needs about this long to find what has just come into view.
const FIND_MS: u64 = 600;
/// So many letters are typed however they were asked for; only what is longer than that is pasted when `paste` says so.
pub const TYPED: usize = 10_000;
/// The letters of a text that is typed line by line, as its pace goes by all of it.
pub static WHOLE: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn file() -> PathBuf { PathBuf::from(crate::screen::real_home()).join(".config/glowhand/pace") }

/// Whether to work at a pace that can be followed. HAND_PACE goes before what was set for good.
pub fn calm() -> bool {
    static CALM: OnceLock<bool> = OnceLock::new();
    *CALM.get_or_init(|| std::env::var("HAND_PACE").ok().or_else(|| std::fs::read_to_string(file()).ok()).is_none_or(|p| p.trim() != "quick"))
}

pub fn command(args: &[String]) -> R<()> {
    match args.first().map(String::as_str) {
        None => {}
        Some(p @ ("calm" | "quick")) if args.len() == 1 => {
            let to = file();
            std::fs::create_dir_all(to.parent().unwrap_or(&to)).and_then(|_| std::fs::write(&to, p)).map_err(|e| Fail::new("NOT_SAVED", format!("could not write {}", to.display())).found(e.to_string()))?;
            println!("PACE {p}"); return Ok(());
        }
        _ => return Err(Fail::new("PACE_USAGE", "usage: hand pace [calm|quick]").next("calm can be followed on the screen, quick is as fast as the apps allow")),
    }
    println!("PACE {}", if calm() { "calm" } else { "quick" });
    Ok(())
}

/// Chance, for what differs a little each time. The same seed gives the same again.
pub struct Dice(u64);
impl Dice {
    pub fn new() -> Dice {
        let mut b = [0u8; 8];
        unsafe { libc::getrandom(b.as_mut_ptr().cast(), b.len(), 0) };
        Dice(u64::from_ne_bytes(b) | 1)
    }
    fn one(&mut self) -> f64 {
        self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17;
        (self.0 >> 11) as f64 / (1u64 << 53) as f64
    }
    pub fn between(&mut self, a: f64, b: f64) -> f64 { a + (b - a) * self.one() }
    /// Mostly near 0, and never beyond 2 either way.
    fn bell(&mut self) -> f64 { ((-2.0 * self.one().max(1e-12).ln()).sqrt() * (std::f64::consts::TAU * self.one()).cos()).clamp(-2.0, 2.0) }
}

/// Ways to speed up and slow down. The last one all but jumps in the middle, so it is for short ways only.
type Ease = fn(f64) -> f64;
const EASES: [Ease; 5] = [
    |t| if t < 0.5 { 2.0 * t * t } else { 1.0 - (2.0 - 2.0 * t).powi(2) / 2.0 },
    |t| 1.0 - (1.0 - t) * (1.0 - t),
    |t| (1.0 - (std::f64::consts::PI * t).cos()) / 2.0,
    |t| if t < 0.5 { 4.0 * t.powi(3) } else { 1.0 - (2.0 - 2.0 * t).powi(3) / 2.0 },
    |t| if t < 0.5 { 16.0 * t.powi(5) } else { 1.0 - (2.0 - 2.0 * t).powi(5) / 2.0 },
];
fn ease(d: f64, dice: &mut Dice) -> Ease { EASES[dice.between(0.0, if d < 500.0 { 5.0 } else { 4.0 }) as usize] }

/// In how many places the pointer is shown on its way: more for a longer one.
fn steps(d: f64, dice: &mut Dice) -> usize { ((30.0 + d / 2200.0 * 60.0).min(100.0) * dice.between(0.9, 1.1)) as usize }

/// The places the pointer passes, the last being where it is to go. Inside `room` the way is a slight bow with a little
/// tremor; without room it is straight.
fn way(from: (i32, i32), to: (i32, i32), room: Option<Rect>, dice: &mut Dice) -> Vec<(i32, i32)> {
    let (a, b) = ((f64::from(from.0), f64::from(from.1)), (f64::from(to.0), f64::from(to.1)));
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let d = dx.hypot(dy);
    let (n, eased) = (steps(d, dice), ease(d, dice));
    // a hand bows to one side, more on a longer way; the curve itself comes about half as far out as its knots
    let across = (-dy / d.max(1.0), dx / d.max(1.0));
    let side = if dice.one() < 0.5 { -1.0 } else { 1.0 };
    let knots = match dice.one() { r if r < 0.3 => 1, r if r < 0.8 => 2, _ => 3 };
    let mut line = vec![a];
    if room.is_some() { for k in 1..=knots {
        let (t, out) = (f64::from(k) / f64::from(knots + 1), side * dice.between(0.2, 1.0) * (d * 0.18).min(200.0));
        line.push((a.0 + dx * t + across.0 * out, a.1 + dy * t + across.1 * out));
    } }
    line.push(b);
    let mut points: Vec<(i32, i32)> = (1..n).map(|i| {
        let i = i as f64 / n as f64;
        let t = eased(i);
        // de Casteljau: a curve through any number of knots
        let mut p = line.clone();
        while p.len() > 1 { p = p.windows(2).map(|q| (q[0].0 + (q[1].0 - q[0].0) * t, q[0].1 + (q[1].1 - q[0].1) * t)).collect() }
        let shake = if room.is_some() && d > 60.0 && (0.1..0.9).contains(&i) && dice.one() < 0.5 { dice.bell() } else { 0.0 };
        let at = ((p[0].0 + across.0 * shake).round() as i32, (p[0].1 + across.1 * shake).round() as i32);
        // never over an edge that the way itself does not touch: things open there by themselves
        match room { None => at, Some(r) => {
            let keep = |v: i32, low: i32, high: i32, p: i32, q: i32| v.clamp((low + 2).min(p).min(q), (high - 3).max(p).max(q));
            (keep(at.0, r.x, r.x + r.w, from.0, to.0), keep(at.1, r.y, r.y + r.h, from.1, to.1))
        } }
    }).collect();
    points.push(to);
    points
}

/// Which part of a thing is meant. Without a word about it, somewhere on it, as a hand does it: a little elsewhere each time.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Part { Somewhere, Middle, At(f64, f64) }
static PART: std::sync::Mutex<Part> = std::sync::Mutex::new(Part::Somewhere);
pub fn part() -> Part { *PART.lock().unwrap_or_else(|e| e.into_inner()) }
pub fn mean(p: Part) { *PART.lock().unwrap_or_else(|e| e.into_inner()) = p }
/// `middle`, or how far along and how far down: `90%,50%`.
pub fn part_named(t: &str) -> R<Part> {
    if t.trim().eq_ignore_ascii_case("middle") { return Ok(Part::At(0.5, 0.5)) }
    let of = |v: &str| v.trim().trim_end_matches('%').parse::<f64>().ok().filter(|v| (0.0..=100.0).contains(v)).map(|v| v / 100.0);
    t.split_once(',').and_then(|(x, y)| Some(Part::At(of(x)?, of(y)?))).ok_or_else(|| Fail::new("BAD_VALUE", format!("{t:?} is no part of a thing")).next("say `middle`, or how far along and how far down it, such as 90%,50%"))
}
/// Which way from the middle is as good: -1 to the left or up, 1 to the right or down, 0 both.
pub type Lean = (i32, i32);
/// Where on a thing to press. `free` says whether a spot is really its own.
pub fn spot_in(r: &Rect, lean: Lean, free: impl Fn(i32, i32) -> bool) -> (i32, i32) {
    match part() {
        Part::Somewhere if calm() => spot_by(r, lean, free, &mut Dice::new()),
        Part::Somewhere | Part::Middle => near_middle(r, free),
        Part::At(x, y) => (r.x + ((r.w - 1).max(0) as f64 * x).round() as i32, r.y + ((r.h - 1).max(0) as f64 * y).round() as i32),
    }
}
/// The middle, or the nearest place that is free with some room round it. Where another control fills all but the rim, as in the menu
/// buttons of GTK 4, that is how this one is meant to be pressed: then the middle all the same.
fn near_middle(r: &Rect, free: impl Fn(i32, i32) -> bool) -> (i32, i32) {
    let middle = (r.x + r.w / 2, r.y + r.h / 2);
    if free(middle.0, middle.1) { return middle }
    let room = (r.w.min(r.h) / 8).max(3);
    let mut all: Vec<(i32, i32)> = (1..20).flat_map(|i| (1..10).map(move |k| (r.x + r.w * i / 20, r.y + r.h * k / 10))).collect();
    all.sort_by_key(|p| (p.0 - middle.0).pow(2) + (p.1 - middle.1).pow(2));
    let roomy = |x: i32, y: i32| [(0, 0), (-room, 0), (room, 0), (0, -room), (0, room)].iter().all(|d| r.has(x + d.0, y + d.1) && free(x + d.0, y + d.1));
    all.into_iter().find(|p| roomy(p.0, p.1)).unwrap_or(middle)
}
fn spot_by(r: &Rect, lean: Lean, free: impl Fn(i32, i32) -> bool, dice: &mut Dice) -> (i32, i32) {
    // never more than a third of it from the middle, so that the rim is left alone, where a press may count for what is beside it
    let mut off = |long: i32, lean: i32| { let d = (f64::from(long) * dice.bell() * 0.165) as i32; if lean == 0 { d } else { d.abs() * lean } };
    // on something very long one aims at the words in the middle, not at its ends
    (0..6).map(|_| (r.x + r.w / 2 + off(r.w.min(4 * r.h), lean.0), r.y + r.h / 2 + off(r.h.min(4 * r.w), lean.1))).find(|p| free(p.0, p.1)).unwrap_or_else(|| near_middle(r, free))
}

/// How long a button is down in a click, and the pause between the clicks of a double one: that has to stay well under the
/// 400 ms in which apps take two for one.
pub fn press_ms(several: bool) -> u64 { if !calm() { 30 } else { let (a, b) = if several { (45.0, 80.0) } else { (70.0, 140.0) }; Dice::new().between(a, b) as u64 } }
pub fn between_ms() -> u64 { if calm() { Dice::new().between(60.0, 110.0) as u64 } else { 80 } }

/// How long the pointer is on its way: longer for a longer way, but never long.
fn travel_ms(d: f64) -> f64 { if d < 4.0 { 0.0 } else { (140.0 + 85.0 * (d / 50.0 + 1.0).log2()).min(650.0) } }
/// Slow at both ends, so that the eye sees it leave and arrive. `t` from 0 to 1.
pub fn eased(t: f64) -> f64 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// Where the pointer was last sent to.
static AIM: std::sync::Mutex<Option<(i32, i32)>> = std::sync::Mutex::new(None);
pub fn aim() -> Option<(i32, i32)> { *AIM.lock().unwrap_or_else(|e| e.into_inner()) }

/// Takes the pointer to a point. When the person moves the mouse meanwhile it is theirs, and nothing more is sent.
pub fn glide(s: &X, w: u32, px: i32, py: i32) -> R<()> {
    *AIM.lock().unwrap_or_else(|e| e.into_inner()) = Some((px, py));
    if crate::turn::theirs() { return Err(crate::turn::fail()) }
    let from = s.pointer_at();
    let Some((x, y)) = from.filter(|_| calm()) else { return s.pointer(px, py) };
    // over an open menu the straight way would cross other entries, which open their own menu and close this one
    let in_menu = |x: i32, y: i32| s.menus_of(w).into_iter().chain([w].into_iter().filter(|&w| s.is_popup(w))).any(|m| s.geometry(m).is_ok_and(|g| g.has(x, y)));
    // over an open menu it goes straight; so does it from one monitor to another, as between them there may be nothing
    let by_menu = in_menu(px, py) || in_menu(x, y);
    let room = s.monitor_at(x, y).filter(|m| !by_menu && m.has(px, py));
    let corner = if !in_menu(px, py) { None } else if in_menu(x, y) { Some((px, y)) } else { Some((x, py)).filter(|c| in_menu(c.0, c.1)) };
    let mut at = (x, y);
    for to in corner.into_iter().chain([(px, py)]) { line(s, at, to, room)?; at = to; }
    s.pointer(px, py)
}

/// One stretch.
fn line(s: &X, from: (i32, i32), to: (i32, i32), room: Option<Rect>) -> R<()> {
    let d = f64::from(to.0 - from.0).hypot(f64::from(to.1 - from.1));
    let mut dice = Dice::new();
    let long = travel_ms(d) * dice.between(0.9, 1.1);
    if long == 0.0 { return s.pointer(to.0, to.1) }
    let start = std::time::Instant::now();
    let mut sent = from;
    let points = way(from, to, room, &mut dice);
    let each = long / points.len() as f64;
    for (i, &next) in points.iter().enumerate() {
        let (due, now) = (each * (i + 1) as f64, start.elapsed().as_secs_f64() * 1000.0);
        // a busy computer gets fewer places, not a slower pointer
        if now > due + each && i + 1 < points.len() { continue }
        if now < due { std::thread::sleep(std::time::Duration::from_secs_f64((due - now) / 1000.0)) }
        if crate::turn::theirs() { return Err(crate::turn::fail()) }
        if let Some(now) = s.pointer_at().filter(|p| (p.0 - sent.0).abs() > 3 || (p.1 - sent.1).abs() > 3) {
            if crate::turn::theirs_soon() { return Err(crate::turn::fail()) }
            return Err(Fail::new("POINTER_MOVED", format!("the mouse was moved while the pointer was on its way to {},{}; it is at {},{} now", to.0, to.1, now.0, now.1))
                .next("the person is probably using the mouse: wait, or ask them").next("nothing was pressed at the end of the way"));
        }
        if next != sent { s.pointer(next.0, next.1)?; sent = next; }
    }
    s.pointer(to.0, to.1)
}

/// From one point to the other with the button down. conux measured that GTK follows 20 moves, 30 ms apart.
/// Always straight: with the button down the way counts too, as in a drawing.
pub fn carry(s: &X, from: (i32, i32), to: (i32, i32)) -> R<()> {
    let (d, mut dice) = (f64::from(to.0 - from.0).hypot(f64::from(to.1 - from.1)), Dice::new());
    let steps = if calm() { steps(d, &mut dice).clamp(30, 55) as i32 } else { 20 };
    let eased = ease(d, &mut dice);
    let mut sent = from;
    for i in 1..=steps {
        sleep(if calm() { 20 } else { 30 });
        if crate::turn::theirs() { return Err(crate::turn::fail()) }
        if calm() && s.pointer_at().is_some_and(|p| (p.0 - sent.0).abs() > 3 || (p.1 - sent.1).abs() > 3) {
            if crate::turn::theirs_soon() { return Err(crate::turn::fail()) }
            return Err(Fail::new("POINTER_MOVED", "the mouse was moved during the drag, so what was dragged was put back where it was taken").next("the person is probably using the mouse: wait, or ask them").next("look with `shot` before you drag again"));
        }
        let t = f64::from(i) / f64::from(steps);
        let e = if calm() { eased(t) } else { t };
        sent = (from.0 + (f64::from(to.0 - from.0) * e).round() as i32, from.1 + (f64::from(to.1 - from.1) * e).round() as i32);
        s.pointer(sent.0, sent.1)?;
    }
    Ok(())
}

/// Lets the eye arrive before something is pressed.
pub fn rest(ms: u64) { if calm() { sleep(ms) } }

/// Frames what is being worked on, and gives the eye time to find it.
pub fn point_out(area: &Rect) { if calm() && glow::frame(area) { sleep(FIND_MS / 2) } }

/// The same for a point of which only the place is known: a small frame round it.
pub fn point_at(s: &X, px: i32, py: i32) {
    let half = (s.screen_size().1 / 60).clamp(14, 40);
    point_out(&Rect { x: px - half, y: py - half, w: 2 * half, h: 2 * half });
}

/// Before a control is changed without the pointer: into view with it, and framed. What nothing brings into view is still
/// done; but when the glow cannot warn of it, or the window is gone, that is the error, and it is not done.
pub fn show(s: &X, w: u32, ax: &a11y::A11y, n: &a11y::Node) -> R<()> {
    if calm() { if let Some(at) = bring(s, w, ax, n)? { point_out(&at) } }
    Ok(())
}

/// Where a control is on the screen, brought into view when it is not there. None when nothing brings it.
/// To scroll is to change what the person sees, so the glow comes first.
pub fn bring(s: &X, w: u32, ax: &a11y::A11y, n: &a11y::Node) -> R<Option<Rect>> {
    let view = s.content(w)?;
    let area = |r: (i32, i32, i32, i32)| Rect { x: r.0, y: r.1, w: r.2, h: r.3 };
    let seen = |r: &Rect| r.w > 1 && r.h > 1 && view.has(r.x + r.w / 2, r.y + r.h / 2);
    // where it is now, as the window tells it afresh; what is scrolled away is not told, or lies outside
    let now = || crate::access_drawn(s, w).ok().and_then(|(_, all)| all.into_iter().find(|m| m.obj == n.obj)).map(|m| area(m.rect)).filter(&seen);
    if let Some(at) = Some(area(n.rect)).filter(&seen).or_else(now) { return Ok(Some(at)) }
    if ax.closed_menu(n).is_some() { return Ok(None) }
    glow::acquire()?;
    for way in 0..2 {
        if way == 0 { crate::quietly(|| ax.reveal(n, (view.x, view.y, view.w, view.h))) } else if !ax.focus(n) { break }
        sleep(if calm() { FIND_MS } else { 250 });
        if let Some(at) = now() { return Ok(Some(at)) }
    }
    Ok(None)
}

/// Milliseconds between letters: a pace to read along with, but a long text does not take forever.
pub fn letter_ms(letters: usize) -> u64 {
    let letters = letters.max(WHOLE.load(std::sync::atomic::Ordering::Relaxed)).max(1) as u64;
    if letters > 2000 { 4 } else if calm() { (4000 / letters).clamp(8, 35) } else { 8 }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_pointer_leaves_and_arrives_gently() {
        assert_eq!((eased(0.0), eased(1.0), eased(7.0)), (0.0, 1.0, 1.0));
        assert!(eased(0.1) < 0.05 && eased(0.9) > 0.95);
        assert!((1..100).all(|i| eased(i as f64 / 100.0) > eased((i - 1) as f64 / 100.0)));
    }
    #[test]
    fn every_way_of_easing_begins_at_the_start_and_ends_at_the_goal() {
        for e in EASES { assert!(e(0.0).abs() < 1e-9 && (e(1.0) - 1.0).abs() < 1e-9 && (1..=100).all(|i| e(f64::from(i) / 100.0) >= e(f64::from(i - 1) / 100.0))) }
    }
    #[test]
    fn the_way_bows_a_little_differs_each_time_and_stays_on_the_screen() {
        let room = Rect { x: 0, y: 0, w: 1920, h: 1080 };
        let mut dice = Dice(7);
        let mut before = vec![];
        for i in 0..2000 {
            let from = (dice.between(0.0, 1919.0) as i32, dice.between(0.0, 1079.0) as i32);
            let to = (dice.between(0.0, 1919.0) as i32, dice.between(0.0, 1079.0) as i32);
            let p = way(from, to, Some(room), &mut dice);
            assert_eq!(p.last(), Some(&to));
            assert!(p.iter().all(|p| room.has(p.0, p.1)), "{from:?} to {to:?}");
            let (dx, dy) = (f64::from(to.0 - from.0), f64::from(to.1 - from.1));
            let d = dx.hypot(dy).max(1.0);
            let out = p.iter().map(|p| ((f64::from(p.0 - from.0) * dy - f64::from(p.1 - from.1) * dx) / d).abs()).fold(0.0, f64::max);
            assert!(out <= (d * 0.18).min(200.0) + 4.0, "{out} off a way of {d}");
            assert!(i == 0 || p != before);
            before = p;
        }
        let bowed = (0..100).filter(|_| way((200, 500), (1500, 500), Some(room), &mut dice).iter().any(|p| (p.1 - 500).abs() > 10)).count();
        assert!(bowed > 80, "only {bowed} of 100 ways bowed");
    }
    #[test]
    fn without_room_the_way_is_straight_and_an_edge_is_not_touched_on_the_way() {
        let mut dice = Dice(3);
        for _ in 0..200 { assert!(way((10, 400), (900, 400), None, &mut dice).iter().all(|p| p.1 == 400 && (10..=900).contains(&p.0))) }
        let room = Rect { x: 0, y: 0, w: 1920, h: 1080 };
        for _ in 0..500 { assert!(way((100, 8), (1800, 8), Some(room), &mut dice).iter().all(|p| p.1 >= 2)) }
    }
    #[test]
    fn a_longer_way_has_more_steps() {
        let mut dice = Dice(5);
        let mean = |d: f64, dice: &mut Dice| (0..200).map(|_| steps(d, dice)).sum::<usize>() / 200;
        let (short, long) = (mean(100.0, &mut dice), mean(2200.0, &mut dice));
        assert!((28..38).contains(&short) && (84..96).contains(&long), "{short} {long}");
    }
    #[test]
    fn a_press_lands_well_inside_and_only_where_it_may() {
        let (r, mut dice) = (Rect { x: 100, y: 50, w: 200, h: 40 }, Dice(9));
        let all: Vec<_> = (0..500).map(|_| spot_by(&r, (0, 0), |_, _| true, &mut dice)).collect();
        assert!(all.iter().all(|p| (147..=253).contains(&p.0) && (56..=84).contains(&p.1)));
        assert!(all.iter().filter(|p| **p != (200, 70)).count() > 450);
        let wide = Rect { x: 0, y: 0, w: 2000, h: 30 };
        assert!((0..500).all(|_| (960..=1040).contains(&spot_by(&wide, (0, 0), |_, _| true, &mut dice).0)));
        assert!((0..500).all(|_| spot_by(&r, (0, 0), |x, _| x < 200, &mut dice).0 <= 200));
        assert_eq!(spot_by(&r, (0, 0), |_, _| false, &mut dice), (200, 70));
        // another control over the middle, with room left beside it; and one that leaves only a rim
        let beside = |x: i32, y: i32| !(Rect { x: 130, y: 55, w: 140, h: 30 }).has(x, y);
        for p in [spot_by(&r, (0, 0), beside, &mut dice), near_middle(&r, beside)] { assert!(r.has(p.0, p.1) && beside(p.0, p.1), "{p:?}") }
        assert_eq!(near_middle(&r, |x, y| !(Rect { x: 103, y: 53, w: 194, h: 34 }).has(x, y)), (200, 70));
        assert_eq!(spot_by(&Rect { x: 5, y: 5, w: 3, h: 3 }, (0, 0), |_, _| true, &mut dice), (6, 6));
    }
    #[test]
    fn a_longer_way_takes_longer_but_not_long() {
        assert_eq!(travel_ms(2.0), 0.0);
        assert!(travel_ms(50.0) < travel_ms(500.0) && travel_ms(5000.0) <= 650.0);
    }
}
