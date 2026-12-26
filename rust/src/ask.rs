//! A question to the person, on their screen, beside what it is about: yes or no, without going to the chat. Nothing takes the
//! keyboard from them. Only a mouse, a touchpad or a finger can say yes: a press that a program sends does not count, so an
//! agent cannot answer itself. No answer means no.
use crate::error::{x, Fail, R};
use crate::glow;
use crate::mark;
use crate::x::{sleep, Rect, X};
use std::time::Instant;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xinput::{self as xi, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::wrapper::ConnectionExt as _;

pub const TITLE: &str = "glowhand-question";
pub const SECONDS: u64 = 60;
/// Longer than this nobody reads before pressing a button.
const LONGEST: usize = 400;
/// A yes this soon was a click meant for what was there before.
const TOO_SOON_MS: u128 = 800;
type Colour = [u8; 3];
const GROUND: Colour = [24, 40, 64];
const EDGE: Colour = [59, 158, 255];
const WHITE: Colour = [255, 255, 255];
const PALE: Colour = [172, 192, 216];

struct Card { w: i32, h: i32, px: Vec<u8> }
impl Card {
    fn fill(&mut self, r: &Rect, c: Colour) { for y in r.y.max(0)..(r.y + r.h).min(self.h) { for x in r.x.max(0)..(r.x + r.w).min(self.w) { let i = ((y * self.w + x) * 4) as usize; self.px[i..i + 4].copy_from_slice(&[c[2], c[1], c[0], 255]); } } }
    fn put(&mut self, b: &mark::Words, x: i32, y: i32) {
        for row in 0..b.h.min(self.h - y) { for col in 0..b.w.min(self.w - x) {
            let (i, j) = (((y + row) * self.w + x + col) as usize * 4, (row * b.w + col) as usize * 4);
            self.px[i..i + 4].copy_from_slice(&b.px[j..j + 4]);
        }}
    }
}

/// The question as a picture, and where its two buttons are on it: (picture, no, yes).
fn card(who: &str, text: &str, left: u64, em: i32, widest: i32) -> R<(Card, Rect, Rect)> {
    let w = (30 * em).min(widest);
    let (pad, line) = (em, (em / 9).max(2));
    let size = |k: f64| f64::from(em) * k;
    let who = mark::words(who, size(0.85), w - 2 * pad, false, GROUND, PALE)?;
    let text = mark::words(text, size(1.1), w - 2 * pad, true, GROUND, WHITE)?;
    let (bw, bh) = (8 * em, em * 12 / 5);
    let foot = mark::words(&format!("Esc means no, and so does\nno answer within {left} s"), size(0.75), w - 2 * bw - 4 * pad, false, GROUND, PALE)?;
    let top = pad + who.h + em / 2 + text.h + em;
    let h = top + bh.max(foot.h) + pad;
    let mut c = Card { w, h, px: vec![255; (w * h * 4) as usize] };
    c.fill(&Rect { x: 0, y: 0, w, h }, EDGE);
    c.fill(&Rect { x: line, y: line, w: w - 2 * line, h: h - 2 * line }, GROUND);
    c.put(&who, pad, pad);
    c.put(&text, pad, pad + who.h + em / 2);
    c.put(&foot, pad, top + (bh - foot.h).max(0) / 2);
    let yes = Rect { x: w - pad - bw, y: top, w: bw, h: bh };
    let no = Rect { x: yes.x - pad - bw, ..yes };
    for (r, word, colour) in [(&no, "No", [84, 98, 120]), (&yes, "Yes", [28, 108, 200])] {
        c.fill(r, colour);
        let t = mark::words(word, size(1.0), bw, true, colour, WHITE)?;
        c.put(&t, r.x + (bw - t.w) / 2, r.y + (bh - t.h) / 2);
    }
    Ok((c, no, yes))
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

/// Ok when the person says yes. `who`: what glowhand itself knows of it, so that the agent's own words are not all they see.
pub fn question(s: &X, who: &str, text: &str, near: Option<Rect>, seconds: u64) -> R<()> {
    let text: String = text.split_whitespace().collect::<Vec<_>>().join(" ").chars().filter(|c| !c.is_control()).collect();
    if text.is_empty() { return Err(Fail::new("NO_QUESTION", "there is nothing to ask; nothing was sent").next("say in one sentence what will happen if they press Yes")) }
    if text.chars().count() > LONGEST { return Err(Fail::new("QUESTION_TOO_LONG", format!("a question has {LONGEST} characters at most, as it has to be read before it is answered; nothing was sent")).next("put the details in the chat, and ask here in one sentence")) }
    if crate::screen::private() { return Err(Fail::new("NOBODY_THERE", "this is the second screen, where nobody sees a question; nothing was sent").next("ask with `hand ask`, without `hand screen --`, or in the chat")) }
    if glow::locked_screen() { return Err(Fail::new("SCREEN_LOCKED", "the screen is locked, so nobody would see the question; nothing was sent").next("ask in the chat, and wait for their answer")) }
    if glow::stopped() { return Err(glow::stopped_fail()) }
    crate::held::watch_stop();
    let was = glow::said();
    glow::doing("The agent waits for your answer");
    let r = put(s, who, &text, near, seconds);
    glow::doing(&was);
    r
}

fn put(s: &X, who: &str, text: &str, near: Option<Rect>, seconds: u64) -> R<()> {
    let c = &s.c;
    let doing = "showing the question";
    x(x(c.xinput_xi_query_version(2, 2), doing)?.reply(), doing)?;
    let devices = x(x(c.xinput_xi_query_device(xi::Device::ALL), doing)?.reply(), doing)?;
    // what programs press comes through these
    let made: Vec<u16> = devices.infos.iter().filter(|d| String::from_utf8_lossy(&d.name).contains("XTEST")).map(|d| d.deviceid).collect();
    let (sw, sh) = s.screen_size();
    let pointer = x(x(c.query_pointer(s.root), doing)?.reply(), doing)?;
    let at = near.map_or((i32::from(pointer.root_x), i32::from(pointer.root_y)), |r| (r.x + r.w / 2, r.y + r.h / 2));
    let monitor = c.randr_get_monitors(s.root, true).ok().and_then(|k| k.reply().ok())
        .and_then(|r| r.monitors.iter().map(|m| Rect { x: i32::from(m.x), y: i32::from(m.y), w: i32::from(m.width), h: i32::from(m.height) }).find(|m| m.has(at.0, at.1)))
        .unwrap_or(Rect { x: 0, y: 0, w: sw, h: sh });
    let em = (monitor.w / 110).clamp(14, 30);
    let (first, no, yes) = card(who, text, seconds, em, monitor.w - 2 * em)?;
    let (px, py) = place(&monitor, near.as_ref(), first.w, first.h, em * 3 / 2);
    let win = x(c.generate_id(), doing)?;
    let aux = CreateWindowAux::new().override_redirect(1).background_pixel(0).border_pixel(0);
    x(c.create_window(x11rb::COPY_DEPTH_FROM_PARENT, win, s.root, px as i16, py as i16, first.w as u16, first.h as u16, 0, WindowClass::INPUT_OUTPUT, 0, &aux), doing)?;
    x(c.change_property8(PropMode::REPLACE, win, AtomEnum::WM_NAME, AtomEnum::STRING, TITLE.as_bytes()), doing)?;
    let gc = x(c.generate_id(), doing)?;
    x(c.create_gc(gc, win, &CreateGCAux::new()), doing)?;
    let master = |mask: xi::XIEventMask| xi::EventMask { deviceid: xi::Device::ALL_MASTER.into(), mask: vec![mask] };
    x(x(c.xinput_xi_select_events(win, &[master(xi::XIEventMask::BUTTON_PRESS | xi::XIEventMask::BUTTON_RELEASE)]), doing)?.check(), doing)?;
    // Esc is heard wherever it is pressed, and taken from nobody
    x(x(c.xinput_xi_select_events(s.root, &[master(xi::XIEventMask::RAW_KEY_PRESS)]), doing)?.check(), doing)?;
    let escape = s.codes_of(0xff1b);
    x(c.map_window(win), doing)?;
    let depth = c.setup().roots[s.screen].root_depth;
    let (start, mut shown, mut raised) = (Instant::now(), None, Instant::now());
    let (mut pressed, mut by_program) = (None, false);
    let glowing = glow::held() || glow::running("until");
    let answer = loop {
        let gone = start.elapsed().as_secs();
        if gone >= seconds { break None }
        if shown != Some(gone) {
            let (now, ..) = if shown.is_none() { card(who, text, seconds, em, monitor.w - 2 * em)? } else { card(who, text, seconds - gone, em, monitor.w - 2 * em)? };
            x(c.put_image(ImageFormat::Z_PIXMAP, win, gc, now.w as u16, now.h.min(first.h) as u16, 0, 0, 0, depth, &now.px[..(now.w * now.h.min(first.h) * 4) as usize]), doing)?;
            if glowing { let _ = glow::stamp("until", glow::LINGER * 3.0); if glow::held() { let _ = glow::stamp("hold", glow::HOLD); } }
            shown = Some(gone);
        }
        if raised.elapsed().as_millis() > 200 { let _ = c.configure_window(win, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE)); raised = Instant::now(); }
        x(c.flush(), doing)?;
        let on = |r: &Rect, ex: i32, ey: i32| r.has(ex >> 16, ey >> 16);
        match x(c.poll_for_event(), doing)? {
            Some(Event::XinputButtonPress(e)) if e.event == win && e.detail == 1 => {
                let program = made.contains(&e.sourceid);
                if on(&yes, e.event_x, e.event_y) {
                    if program { by_program = true } else if start.elapsed().as_millis() > TOO_SOON_MS { pressed = Some(true) }
                } else if on(&no, e.event_x, e.event_y) { pressed = Some(false) }
            }
            Some(Event::XinputButtonRelease(e)) if e.event == win && e.detail == 1 => match pressed.take() {
                Some(true) if on(&yes, e.event_x, e.event_y) && !made.contains(&e.sourceid) => break Some(true),
                Some(false) if on(&no, e.event_x, e.event_y) => break Some(false),
                _ => {}
            },
            Some(Event::XinputRawKeyPress(e)) if e.detail <= 255 && escape.contains(&(e.detail as u8)) => break Some(false),
            Some(_) => {}
            None => sleep(15),
        }
    };
    let _ = c.destroy_window(win);
    let _ = c.get_input_focus().ok().and_then(|r| r.reply().ok());
    match answer {
        Some(true) => { sleep(120); Ok(()) } // what was under it is drawn again
        Some(false) => Err(Fail::new("DECLINED", "the person said no; nothing was sent").next("do not do it by another way either; ask in the chat what they want instead")),
        None => {
            let f = Fail::new("NO_ANSWER", format!("nobody answered within {seconds} s, which means no; nothing was sent")).next("they may be away: ask in the chat, and wait");
            Err(if by_program { f.found("Yes was pressed by a program, which does not count: only the person's own mouse can say yes") } else { f })
        }
    }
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
}
