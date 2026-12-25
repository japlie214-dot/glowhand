//! Working so that the person can follow it: what is worked on is brought into view and framed, the pointer travels instead
//! of jumping, text is written where it can be read. It is the same on every screen, so that a fault shows wherever it is
//! tried. `hand pace quick` leaves it out. Nothing here is random: it is there to be watched, not to pass for a person.
use crate::error::{Fail, R};
use crate::x::{sleep, Rect, X};
use crate::{a11y, glow};
use std::path::PathBuf;
use std::sync::OnceLock;

/// The eye needs about this long to find what has just come into view.
const FIND_MS: u64 = 600;
/// Text longer than this is pasted by `fill`: watching it being typed tells nothing more.
pub const TYPED: usize = 200;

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

/// How long the pointer is on its way: longer for a longer way, but never long.
fn travel_ms(d: f64) -> f64 { if d < 4.0 { 0.0 } else { (140.0 + 85.0 * (d / 50.0 + 1.0).log2()).min(650.0) } }
/// Slow at both ends, so that the eye sees it leave and arrive. `t` from 0 to 1.
pub fn eased(t: f64) -> f64 { let t = t.clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

/// Takes the pointer to a point. When the person moves the mouse meanwhile it is theirs, and nothing more is sent.
pub fn glide(s: &X, w: u32, px: i32, py: i32) -> R<()> {
    let from = s.pointer_at();
    let Some((x, y)) = from.filter(|_| calm()) else { return s.pointer(px, py) };
    // over an open menu the straight way would cross other entries, which open their own menu and close this one
    let in_menu = |x: i32, y: i32| s.menus_of(w).into_iter().chain([w].into_iter().filter(|&w| s.is_popup(w))).any(|m| s.geometry(m).is_ok_and(|g| g.has(x, y)));
    let corner = if !in_menu(px, py) { None } else if in_menu(x, y) { Some((px, y)) } else { Some((x, py)).filter(|c| in_menu(c.0, c.1)) };
    let mut at = (x, y);
    for to in corner.into_iter().chain([(px, py)]) { line(s, at, to)?; at = to; }
    s.pointer(px, py)
}

/// One straight stretch.
fn line(s: &X, from: (i32, i32), to: (i32, i32)) -> R<()> {
    let (dx, dy) = (f64::from(to.0 - from.0), f64::from(to.1 - from.1));
    let long = travel_ms(dx.hypot(dy));
    let start = std::time::Instant::now();
    let mut sent = from;
    while (start.elapsed().as_millis() as f64) < long {
        let e = eased(start.elapsed().as_secs_f64() * 1000.0 / long);
        let next = (from.0 + (dx * e).round() as i32, from.1 + (dy * e).round() as i32);
        if let Some(now) = s.pointer_at().filter(|p| (p.0 - sent.0).abs() > 3 || (p.1 - sent.1).abs() > 3) {
            return Err(Fail::new("POINTER_MOVED", format!("the mouse was moved while the pointer was on its way to {},{}; it is at {},{} now", to.0, to.1, now.0, now.1))
                .next("the person is probably using the mouse: wait, or ask them").next("nothing was pressed at the end of the way"));
        }
        if next != sent { s.pointer(next.0, next.1)?; sent = next; }
        sleep(10);
    }
    s.pointer(to.0, to.1)
}

/// From one point to the other with the button down. conux measured that GTK follows 20 moves, 30 ms apart.
pub fn carry(s: &X, from: (i32, i32), to: (i32, i32)) -> R<()> {
    let steps = if calm() { 40 } else { 20 };
    let mut sent = from;
    for i in 1..=steps {
        sleep(if calm() { 20 } else { 30 });
        if calm() && s.pointer_at().is_some_and(|p| (p.0 - sent.0).abs() > 3 || (p.1 - sent.1).abs() > 3) {
            return Err(Fail::new("POINTER_MOVED", "the mouse was moved during the drag, so the button was let go where it is").next("the person is probably using the mouse: wait, or ask them").next("look with `shot`: something may have been dropped there"));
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
    glow::acquire()?;
    for way in 0..2 {
        if way == 0 { crate::quietly(|| ax.reveal(n, (view.x, view.y, view.w, view.h))) } else if !ax.focus(n) { break }
        sleep(if calm() { FIND_MS } else { 250 });
        if let Some(at) = now() { return Ok(Some(at)) }
    }
    Ok(None)
}

/// Milliseconds between letters: a pace to read along with, but a long text does not take forever.
pub fn letter_ms(letters: usize) -> u64 { if calm() { (4000 / letters.max(1) as u64).clamp(8, 35) } else { 8 } }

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
    fn a_longer_way_takes_longer_but_not_long() {
        assert_eq!(travel_ms(2.0), 0.0);
        assert!(travel_ms(50.0) < travel_ms(500.0) && travel_ms(5000.0) <= 650.0);
    }
}
