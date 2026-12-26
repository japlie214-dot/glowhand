//! Red boxes and notes drawn on a screenshot, to show the person something. Text is laid out by Pango, which
//! every GTK desktop has, so any script comes out right.
use crate::error::{Fail, R};
use crate::x::Rect;
use std::ffi::CString;
use std::os::raw::{c_char, c_double, c_int, c_void};

/// In screen pixels. A mark with no size is a note on its own.
#[derive(Debug, PartialEq)]
pub struct Mark {
    pub area: Rect,
    pub label: String,
}

/// What `--mark` asks for: a place given as numbers, or the name of a control still to be found.
#[derive(Debug, PartialEq)]
pub enum Asked { At(Mark), Control(String, String) }

pub fn parse(spec: &str) -> R<Asked> {
    let (place, label) = spec.split_once('=').unwrap_or((spec, ""));
    let parts: Vec<&str> = place.split(',').map(str::trim).collect();
    let numbers: Vec<i32> = parts.iter().filter_map(|n| n.parse().ok()).collect();
    let bad = || Fail::new("BAD_MARK", format!("cannot read the mark {spec:?}"))
        .next("use --mark x,y,width,height=note, --mark x,y=note, or --mark \"Control name=note\" with --id");
    if numbers.len() != parts.len() {
        return if place.trim().is_empty() { Err(bad()) } else { Ok(Asked::Control(place.trim().into(), label.into())) };
    }
    match numbers[..] {
        [x, y, w, h] if w > 0 && h > 0 => Ok(Asked::At(Mark { area: Rect { x, y, w, h }, label: label.into() })),
        [x, y] if !label.is_empty() => Ok(Asked::At(Mark { area: Rect { x, y, w: 0, h: 0 }, label: label.into() })),
        _ => Err(bad()),
    }
}

type P = *mut c_void;

/// Draw on an RGB picture of the screen area starting at `origin`, shrunk by `k`.
pub const RED: (f64, f64, f64) = (0.9, 0.05, 0.05);

/// A short line of white text on a coloured label: its size, and its pixels as BGRA.
pub fn pill(text: &str, screen_width: i32, colour: (f64, f64, f64)) -> R<(u16, u16, Vec<u8>)> {
    let (w, h) = (screen_width.max(200), 90);
    let mut canvas = vec![0u8; (w * h * 3) as usize];
    draw(&mut canvas, w, h, (0, 0), 1.0, &[Mark { area: Rect { x: 0, y: 0, w: 0, h: 0 }, label: text.into() }], colour)?;
    let lit = |x: i32, y: i32| canvas[((y * w + x) * 3) as usize..][..3] != [0, 0, 0];
    let wide = (0..w).rev().find(|&x| lit(x, 0)).map_or(1, |x| x + 1);
    let high = (0..h).rev().find(|&y| lit(0, y)).map_or(1, |y| y + 1);
    let pixels = (0..high).flat_map(|y| (0..wide).map(move |x| ((y * w + x) * 3) as usize)).flat_map(|i| [canvas[i + 2], canvas[i + 1], canvas[i], 255]).collect();
    Ok((wide as u16, high as u16, pixels))
}

pub fn draw(rgb: &mut [u8], width: i32, height: i32, origin: (i32, i32), k: f64, marks: &[Mark], tint: (f64, f64, f64)) -> R<()> {
    let missing = |e: String| Fail::new("CANNOT_DRAW", "the drawing libraries are not available").found(e).next("install libpangocairo-1.0-0");
    // BGRA, which is cairo's RGB24
    let mut pixels: Vec<u8> = rgb.chunks_exact(3).flat_map(|p| [p[2], p[1], p[0], 255]).collect();
    unsafe {
        let cairo = libloading::Library::new("libcairo.so.2").map_err(|e| missing(e.to_string()))?;
        let pango = libloading::Library::new("libpango-1.0.so.0").map_err(|e| missing(e.to_string()))?;
        let pc = libloading::Library::new("libpangocairo-1.0.so.0").map_err(|e| missing(e.to_string()))?;
        macro_rules! f { ($l:ident, $n:literal, $t:ty) => { *$l.get::<$t>($n).map_err(|e| missing(e.to_string()))? } }
        let surface = f!(cairo, b"cairo_image_surface_create_for_data", unsafe extern "C" fn(*mut u8, c_int, c_int, c_int, c_int) -> P)(pixels.as_mut_ptr(), 1, width, height, width * 4);
        let cr = f!(cairo, b"cairo_create", unsafe extern "C" fn(P) -> P)(surface);
        let colour = f!(cairo, b"cairo_set_source_rgb", unsafe extern "C" fn(P, c_double, c_double, c_double));
        let rect = f!(cairo, b"cairo_rectangle", unsafe extern "C" fn(P, c_double, c_double, c_double, c_double));
        let stroke = f!(cairo, b"cairo_stroke", unsafe extern "C" fn(P));
        let fill = f!(cairo, b"cairo_fill", unsafe extern "C" fn(P));
        let thickness = f!(cairo, b"cairo_set_line_width", unsafe extern "C" fn(P, c_double));
        let move_to = f!(cairo, b"cairo_move_to", unsafe extern "C" fn(P, c_double, c_double));
        let layout = f!(pc, b"pango_cairo_create_layout", unsafe extern "C" fn(P) -> P)(cr);
        let show = f!(pc, b"pango_cairo_show_layout", unsafe extern "C" fn(P, P));
        let set_text = f!(pango, b"pango_layout_set_text", unsafe extern "C" fn(P, *const c_char, c_int));
        let measure = f!(pango, b"pango_layout_get_pixel_size", unsafe extern "C" fn(P, *mut c_int, *mut c_int));
        let wrap_at = f!(pango, b"pango_layout_set_width", unsafe extern "C" fn(P, c_int));
        // many marks are numbers on a busy window: small, thin and beside what they mark, so that it stays readable
        let fine = marks.len() > 12;
        let size = if fine { 12.0 } else { (width as f64 / 80.0).clamp(14.0, 36.0) };
        let font = f!(pango, b"pango_font_description_from_string", unsafe extern "C" fn(*const c_char) -> P)(c"Sans Bold".as_ptr());
        f!(pango, b"pango_font_description_set_absolute_size", unsafe extern "C" fn(P, c_double))(font, size * 1024.0);
        f!(pango, b"pango_layout_set_font_description", unsafe extern "C" fn(P, P))(layout, font);
        wrap_at(layout, (width as f64 * 0.6) as c_int * 1024);
        let line = if fine { 1.0 } else { (size / 5.0).max(3.0) };
        for m in marks {
            let (x, y) = ((m.area.x - origin.0) as f64 * k, (m.area.y - origin.1) as f64 * k);
            let (w, h) = (m.area.w as f64 * k, m.area.h as f64 * k);
            colour(cr, tint.0, tint.1, tint.2);
            if w > 0.0 { thickness(cr, line); rect(cr, x, y, w, h); stroke(cr); }
            if m.label.is_empty() { continue }
            let text = CString::new(m.label.replace('\0', "")).unwrap_or_default();
            set_text(layout, text.as_ptr(), -1);
            let (mut tw, mut th) = (0, 0);
            measure(layout, &mut tw, &mut th);
            let (bw, bh) = if fine { (tw as f64 + 3.0, th as f64 - 2.0) } else { (tw as f64 + size * 0.6, th as f64 + size * 0.2) };
            // above the box, or below it where there is no room, and always on the picture
            let top = if w == 0.0 { y } else if y - bh >= 0.0 { y - bh } else { y + h };
            let (bx, by) = if fine && x >= bw { (x - bw, y.min(height as f64 - bh)) } else { ((x - line / 2.0).min(width as f64 - bw).max(0.0), top.min(height as f64 - bh).max(0.0)) };
            rect(cr, bx, by, bw, bh);
            fill(cr);
            colour(cr, 1.0, 1.0, 1.0);
            if fine { move_to(cr, bx + 1.5, by - 1.0) } else { move_to(cr, bx + size * 0.3, by + size * 0.1) }
            show(cr, layout);
        }
        f!(cairo, b"cairo_surface_flush", unsafe extern "C" fn(P))(surface);
        f!(cairo, b"cairo_destroy", unsafe extern "C" fn(P))(cr);
        f!(cairo, b"cairo_surface_destroy", unsafe extern "C" fn(P))(surface);
        // the libraries keep state of their own, so they stay loaded until the command ends
        std::mem::forget((cairo, pango, pc));
    }
    for (out, p) in rgb.chunks_exact_mut(3).zip(pixels.chunks_exact(4)) { out.copy_from_slice(&[p[2], p[1], p[0]]) }
    Ok(())
}

/// Some words as a picture, BGRA, broken into lines where they are wider than `wrap`.
pub struct Words { pub w: i32, pub h: i32, pub px: Vec<u8> }
pub fn words(text: &str, size: f64, wrap: i32, bold: bool, ground: [u8; 3], ink: [u8; 3]) -> R<Words> {
    let missing = |e: String| Fail::new("CANNOT_DRAW", "the drawing libraries are not available").found(e).next("install libpangocairo-1.0-0");
    let text = CString::new(text.replace('\0', "")).unwrap_or_default();
    unsafe {
        let cairo = libloading::Library::new("libcairo.so.2").map_err(|e| missing(e.to_string()))?;
        let pango = libloading::Library::new("libpango-1.0.so.0").map_err(|e| missing(e.to_string()))?;
        let pc = libloading::Library::new("libpangocairo-1.0.so.0").map_err(|e| missing(e.to_string()))?;
        let gobject = libloading::Library::new("libgobject-2.0.so.0").map_err(|e| missing(e.to_string()))?;
        macro_rules! f { ($l:ident, $n:literal, $t:ty) => { *$l.get::<$t>($n).map_err(|e| missing(e.to_string()))? } }
        let on = f!(cairo, b"cairo_image_surface_create_for_data", unsafe extern "C" fn(*mut u8, c_int, c_int, c_int, c_int) -> P);
        let create = f!(cairo, b"cairo_create", unsafe extern "C" fn(P) -> P);
        let (end, finish) = (f!(cairo, b"cairo_destroy", unsafe extern "C" fn(P)), f!(cairo, b"cairo_surface_destroy", unsafe extern "C" fn(P)));
        let lay = f!(pc, b"pango_cairo_create_layout", unsafe extern "C" fn(P) -> P);
        let unref = f!(gobject, b"g_object_unref", unsafe extern "C" fn(P));
        let font = f!(pango, b"pango_font_description_from_string", unsafe extern "C" fn(*const c_char) -> P)(if bold { c"Sans Bold" } else { c"Sans" }.as_ptr());
        f!(pango, b"pango_font_description_set_absolute_size", unsafe extern "C" fn(P, c_double))(font, size * 1024.0);
        // laid out twice: once to know its size, once to draw it
        let (mut w, mut h, mut px) = (1, 1, vec![0u8; 4]);
        for draw in [false, true] {
            if draw { px = [ground[2], ground[1], ground[0], 255].repeat((w * h) as usize); }
            let surface = on(px.as_mut_ptr(), 1, w, h, w * 4);
            let cr = create(surface);
            let layout = lay(cr);
            f!(pango, b"pango_layout_set_font_description", unsafe extern "C" fn(P, P))(layout, font);
            f!(pango, b"pango_layout_set_width", unsafe extern "C" fn(P, c_int))(layout, wrap.max(1) * 1024);
            // a word that is wider than a line is broken as well
            f!(pango, b"pango_layout_set_wrap", unsafe extern "C" fn(P, c_int))(layout, 2);
            f!(pango, b"pango_layout_set_text", unsafe extern "C" fn(P, *const c_char, c_int))(layout, text.as_ptr(), -1);
            if draw {
                let part = |c: u8| f64::from(c) / 255.0;
                f!(cairo, b"cairo_set_source_rgb", unsafe extern "C" fn(P, c_double, c_double, c_double))(cr, part(ink[0]), part(ink[1]), part(ink[2]));
                f!(pc, b"pango_cairo_show_layout", unsafe extern "C" fn(P, P))(cr, layout);
                f!(cairo, b"cairo_surface_flush", unsafe extern "C" fn(P))(surface);
            } else {
                f!(pango, b"pango_layout_get_pixel_size", unsafe extern "C" fn(P, *mut c_int, *mut c_int))(layout, &mut w, &mut h);
                (w, h) = (w.clamp(1, wrap.max(1)), h.max(1));
            }
            unref(layout); end(cr); finish(surface);
        }
        f!(pango, b"pango_font_description_free", unsafe extern "C" fn(P))(font);
        // the libraries keep state of their own, so they stay loaded until the command ends
        std::mem::forget((cairo, pango, pc, gobject));
        Ok(Words { w, h, px })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_a_mark() {
        assert_eq!(parse("1,2,30,40=here").ok(), Some(Asked::At(Mark { area: Rect { x: 1, y: 2, w: 30, h: 40 }, label: "here".into() })));
        assert_eq!(parse("Save=press this").ok(), Some(Asked::Control("Save".into(), "press this".into())));
        assert!(parse("1,2").is_err() && parse("1,2,3=x").is_err() && parse("=x").is_err());
    }
}
