//! `hand screen view`: a window on the person's screen that shows the second one live. It only looks: clicks and
//! keys in it go nowhere, it never takes the focus, and it closes when the second screen does.
use crate::error::{x, Fail, R};
use crate::x::{sleep, X};
use std::io::{BufRead, Read};
use std::os::fd::AsRawFd;
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::{Command, Stdio};
use x11rb::connection::{Connection, RequestConnection as _};
use x11rb::protocol::xproto::*;
use x11rb::protocol::Event;
use x11rb::wrapper::ConnectionExt as _;

const EVERY_MS: u64 = 200;
const POINTER: [u8; 3] = [255, 158, 59]; // the glow's blue, as BGR

/// Start the viewer as a process of its own and come back once its window is there.
pub fn open(display: &str, state: &Path) -> R<()> {
    let fail = |why: String| Fail::new("VIEW_FAILED", "the viewer could not be opened").found(why).next("run `doctor`; `hand screen -- hand shot` still shows the second screen as a picture");
    let exe = std::env::current_exe().map_err(|e| fail(e.to_string()))?;
    let mut c = Command::new(exe);
    c.arg("__view").arg(display).arg(state).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    unsafe { c.pre_exec(|| { libc::setsid(); Ok(()) }); }
    let mut child = c.spawn().map_err(|e| fail(e.to_string()))?;
    let mut said = String::new();
    if let Some(out) = child.stdout.take() { let _ = std::io::BufReader::new(out).read_line(&mut said); }
    match said.trim() {
        "READY" => println!("VIEWING the second screen in a window on yours (view only; close it any time)"),
        "ALREADY" => println!("ALREADY_VIEWING the viewer window is open"),
        _ => {
            let mut why = String::new();
            if let Some(mut e) = child.stderr.take() { let _ = e.read_to_string(&mut why); }
            return Err(fail(why.trim().to_string()));
        }
    }
    Ok(())
}

/// The largest size with the picture's shape that fits the window, never zero.
fn fit((w, h): (u32, u32), (room_w, room_h): (u32, u32)) -> (u32, u32) {
    let k = (f64::from(room_w) / f64::from(w)).min(f64::from(room_h) / f64::from(h));
    (((f64::from(w) * k).round() as u32).clamp(1, room_w.max(1)), ((f64::from(h) * k).round() as u32).clamp(1, room_h.max(1)))
}

/// A dot where the agent's pointer is: an X server leaves the pointer out of the pictures it gives.
pub fn dot((w, h): (u32, u32), cx: i32, cy: i32, mut put: impl FnMut(u32, u32, [u8; 3])) {
    for dy in -7i32..=7 { for dx in -7i32..=7 {
        let d = dx * dx + dy * dy;
        let (px, py) = (cx + dx, cy + dy);
        if d > 49 || px < 0 || py < 0 || px >= w as i32 || py >= h as i32 { continue }
        let c = if d > 25 { [255, 255, 255] } else { POINTER };
        put(px as u32, py as u32, c);
    } }
}

/// The viewer process itself.
pub fn run(display: &str, state: &Path) -> R<()> {
    let lock = std::fs::OpenOptions::new().create(true).append(true).open(state.join("view.lock"))
        .map_err(|e| Fail::new("STATE_NOT_WRITABLE", format!("cannot write in {}", state.display())).found(e.to_string()))?;
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 { println!("ALREADY"); return Ok(()) }
    let (there, here) = (X::open_on(Some(display))?, X::open()?);
    let (sw, sh) = there.screen_size();
    let (sw, sh) = (sw as u32, sh as u32);
    let c = &here.c;
    let screen = &c.setup().roots[here.screen];
    let area = here.workarea();
    let (w, h) = fit((sw, sh), ((area.w / 2).max(200) as u32, (area.h / 2).max(150) as u32));
    let doing = "opening the viewer";
    let win = x(c.generate_id(), doing)?;
    let aux = CreateWindowAux::new().background_pixel(screen.black_pixel).event_mask(EventMask::STRUCTURE_NOTIFY | EventMask::EXPOSURE);
    x(c.create_window(screen.root_depth, win, here.root, (area.x + area.w - w as i32) as i16, (area.y + area.h - h as i32) as i16, w as u16, h as u16, 0,
        WindowClass::INPUT_OUTPUT, screen.root_visual, &aux), doing)?;
    let (name, utf8) = (here.atom("_NET_WM_NAME")?, here.atom("UTF8_STRING")?);
    let (protocols, delete) = (here.atom("WM_PROTOCOLS")?, here.atom("WM_DELETE_WINDOW")?);
    x(c.change_property8(PropMode::REPLACE, win, AtomEnum::WM_CLASS, AtomEnum::STRING, b"glowhand-view\0glowhand-view\0"), doing)?;
    x(c.change_property32(PropMode::REPLACE, win, protocols, AtomEnum::ATOM, &[delete]), doing)?;
    x(c.change_property32(PropMode::REPLACE, win, here.atom("_NET_WM_PID")?, AtomEnum::CARDINAL, &[std::process::id()]), doing)?;
    // a user time of zero: the window manager must not give it the focus, the person may be typing
    x(c.change_property32(PropMode::REPLACE, win, here.atom("_NET_WM_USER_TIME")?, AtomEnum::CARDINAL, &[0]), doing)?;
    // out of the way, in the corner: without this the window manager puts it over what the person is doing
    let place = x11rb::properties::WmSizeHints { position: Some((x11rb::properties::WmSizeHintsSpecification::UserSpecified, area.x + area.w - w as i32, area.y + area.h - h as i32)), ..Default::default() };
    x(place.set_normal_hints(c, win), doing)?;
    let titled = |t: &str| { let _ = c.change_property8(PropMode::REPLACE, win, name, utf8, t.as_bytes()); };
    titled("Second screen (view only)");
    let gc = x(c.generate_id(), doing)?;
    x(c.create_gc(gc, win, &CreateGCAux::new().foreground(screen.black_pixel)), doing)?;
    x(c.map_window(win), doing)?;
    x(x(c.get_input_focus(), doing)?.reply(), doing)?;
    println!("READY");

    let (mut room, mut shown, mut dirty) = ((w, h), true, true);
    let (mut last, mut at, mut said) = (vec![], (0, 0), String::new());
    loop {
        loop {
            match c.poll_for_event() {
                Err(_) => return Ok(()), // the person's session ended
                Ok(None) => break,
                Ok(Some(Event::ClientMessage(e))) if e.data.as_data32()[0] == delete => return Ok(()),
                Ok(Some(Event::DestroyNotify(_))) => return Ok(()),
                Ok(Some(Event::ConfigureNotify(e))) => { let new = (u32::from(e.width), u32::from(e.height)); if new != room { room = new; dirty = true; } }
                Ok(Some(Event::Expose(_))) => dirty = true,
                Ok(Some(Event::MapNotify(_))) => { shown = true; dirty = true }
                Ok(Some(Event::UnmapNotify(_))) => shown = false,
                _ => {}
            }
        }
        // both fail once the second screen is gone, and then there is nothing left to show
        let Some(p) = there.c.query_pointer(there.root).ok().and_then(|k| k.reply().ok()) else { return Ok(()) };
        let now = std::fs::read_to_string(state.join("glowhand/doing")).unwrap_or_default();
        if now != said { titled(&format!("Second screen (view only): {now}")); let _ = c.flush(); said = now; }
        if shown {
            let Some(img) = there.c.get_image(ImageFormat::Z_PIXMAP, there.root, 0, 0, sw as u16, sh as u16, !0).ok().and_then(|k| k.reply().ok()) else { return Ok(()) };
            let pointer = (i32::from(p.root_x), i32::from(p.root_y));
            if dirty || pointer != at || img.data != last {
                let (tw, th) = fit((sw, sh), room);
                let Some(full) = image::RgbaImage::from_raw(sw, sh, img.data.clone()) else {
                    return Err(Fail::new("UNSUPPORTED_DEPTH", "the second screen is not in 24/32-bit colour"));
                };
                let mut pic = if (tw, th) == (sw, sh) { full } else { image::imageops::resize(&full, tw, th, image::imageops::FilterType::Triangle) };
                dot((tw, th), pointer.0 * tw as i32 / sw as i32, pointer.1 * th as i32 / sh as i32, |x, y, c| pic.put_pixel(x, y, image::Rgba([c[0], c[1], c[2], 255])));
                let (left, top) = ((room.0 - tw) as i16 / 2, (room.1 - th) as i16 / 2);
                if dirty { let _ = c.clear_area(false, win, 0, 0, 0, 0); }
                // one request may not be larger than the server takes
                let row = tw as usize * 4;
                let rows = ((c.maximum_request_bytes() - 64) / row).max(1);
                for (i, part) in pic.as_raw().chunks(rows * row).enumerate() {
                    x(c.put_image(ImageFormat::Z_PIXMAP, win, gc, tw as u16, (part.len() / row) as u16, left, top + (i * rows) as i16, 0, screen.root_depth, part), "drawing the viewer")?;
                }
                let _ = c.flush();
                (last, at, dirty) = (img.data, pointer, false);
            }
        }
        sleep(EVERY_MS);
    }
}

#[cfg(test)]
mod tests {
    use super::fit;
    #[test]
    fn the_picture_keeps_its_shape() {
        assert_eq!(fit((2000, 1000), (1000, 1000)), (1000, 500));
        assert_eq!(fit((2000, 1000), (4000, 1000)), (2000, 1000));
        assert_eq!(fit((2000, 1000), (1, 1)), (1, 1));
    }
}
