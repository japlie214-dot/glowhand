//! Whether a point read off a picture still shows what it showed there. The agent looks, thinks for a while, and then clicks:
//! meanwhile a page may have loaded, a list have moved up, or a dialog have come.
use crate::x::Rect;
use std::path::PathBuf;

/// A picture kept small: one value for every square of this many pixels.
const CELL: i32 = 2;
/// How much of the surroundings of a point has to be the same, in pixels to each side.
const WIDE: i32 = 40;
const HIGH: i32 = 24;
/// A square counts as changed from this difference on, once a change that is the same everywhere is left out: a
/// highlight or a shadow over it makes nothing else of a button.
const DIFFERENT: i32 = 32;
/// More than this of the whole is another thing.
const PART: f64 = 0.05;
/// How long a line is at least, and how thick at most, in squares.
const LINE: usize = 14;
const THIN: usize = 2;
/// What was covered in the picture. No square of a picture is likely to have it, and nothing is known of what lies there.
pub const COVERED: [u8; 3] = [1, 2, 3];

#[derive(Clone)]
pub struct Kept { w: i32, h: i32, px: Vec<[u8; 3]> }

pub fn keep(pic: &image::RgbImage) -> Kept {
    let (w, h) = (pic.width() as i32 / CELL, pic.height() as i32 / CELL);
    let mut px = Vec::with_capacity((w * h).max(0) as usize);
    for cy in 0..h { for cx in 0..w {
        let mut sum = [0u32; 3];
        let mut covered = false;
        for y in 0..CELL { for x in 0..CELL {
            let p = pic.get_pixel((cx * CELL + x) as u32, (cy * CELL + y) as u32).0;
            covered |= p == COVERED;
            for i in 0..3 { sum[i] += u32::from(p[i]) }
        }}
        px.push(if covered { COVERED } else { sum.map(|s| (s / (CELL * CELL) as u32) as u8) });
    }}
    Kept { w, h, px }
}

/// The part of a picture, `w` by `h` pixels, that has to be looked at again for this point of it.
pub fn around(x: i32, y: i32, w: i32, h: i32) -> Rect {
    let (l, t) = (((x - WIDE).max(0) / CELL) * CELL, ((y - HIGH).max(0) / CELL) * CELL);
    Rect { x: l, y: t, w: (x + WIDE).min(w) - l, h: (y + HIGH).min(h) - t }
}

/// `wide`: how many squares there are to a row.
fn differ(all: &[([u8; 3], [u8; 3])], wide: usize) -> bool {
    let pairs: Vec<_> = all.iter().filter(|p| p.0 != COVERED).collect();
    if pairs.is_empty() { return false }
    // the change most squares share, in each colour
    let shift: Vec<i32> = (0..3).map(|i| { let mut d: Vec<i32> = pairs.iter().map(|(a, b)| i32::from(b[i]) - i32::from(a[i])).collect(); d.sort_unstable(); d[d.len() / 2] }).collect();
    // so much of a change is another thing even when it is even
    if shift.iter().any(|s| s.abs() > 70) { return true }
    let new: Vec<bool> = all.iter().map(|(a, b)| *a != COVERED && (0..3).any(|i| (i32::from(b[i]) - i32::from(a[i]) - shift[i]).abs() > DIFFERENT)).collect();
    // a thin line, across or upright, is a focus ring, an underline or the text cursor
    let run = |at: usize, step: usize, room: usize, before: usize| 1 + (1..=before).take_while(|i| new[at - i * step]).count() + (1..=room).take_while(|i| new[at + i * step]).count();
    let high = new.len() / wide.max(1);
    let changed = (0..new.len()).filter(|&i| new[i]).filter(|&i| {
        let (x, y) = (i % wide, i / wide);
        let (across, upright) = (run(i, 1, wide - 1 - x, x), run(i, wide, high - 1 - y, y));
        !(across >= LINE && upright <= THIN || upright >= LINE / 2 && across <= THIN)
    }).count();
    changed as f64 > PART * pairs.len() as f64
}

impl Kept {
    /// Whether `now`, a new picture of `part`, shows something else than this one did there.
    pub fn changed(&self, part: &Rect, now: &Kept) -> bool {
        let (ox, oy) = (part.x / CELL, part.y / CELL);
        let pairs: Vec<_> = (0..now.h).flat_map(|y| (0..now.w).map(move |x| (x, y))).filter(|(x, y)| ox + x < self.w && oy + y < self.h)
            .map(|(x, y)| (self.px[((oy + y) * self.w + ox + x) as usize], now.px[(y * now.w + x) as usize])).collect();
        differ(&pairs, (now.w.min(self.w - ox)).max(1) as usize)
    }
    pub fn same_as(&self, o: &Kept) -> bool { !differ(&self.px.iter().copied().zip(o.px.iter().copied()).collect::<Vec<_>>(), self.w.max(1) as usize) }
}

fn file(w: u32) -> PathBuf { crate::glow::dir().join(format!("pic-{w}.px")) }
/// Keeps it beside the note on that picture; those of windows that are gone are removed.
pub fn save(w: u32, k: &Kept, open: &dyn Fn(u32) -> bool) {
    use std::os::unix::fs::OpenOptionsExt;
    for f in std::fs::read_dir(crate::glow::dir()).into_iter().flatten().flatten() {
        let name = f.file_name().to_string_lossy().into_owned();
        let Some(of) = name.strip_prefix("pic-").and_then(|n| n.strip_suffix(".px")).and_then(|n| n.parse::<u32>().ok()) else { continue };
        if of != 0 && of != w && !open(of) { let _ = std::fs::remove_file(f.path()); }
    }
    let mut out = [k.w.to_le_bytes(), k.h.to_le_bytes()].concat();
    out.extend(k.px.iter().flatten());
    let _ = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(file(w)).and_then(|mut f| std::io::Write::write_all(&mut f, &out));
}
pub fn load(w: u32) -> Option<Kept> {
    let t = std::fs::read(file(w)).ok()?;
    let n = |i: usize| t.get(i..i + 4).map(|b| i32::from_le_bytes([b[0], b[1], b[2], b[3]]));
    let (w, h) = (n(0)?, n(4)?);
    let px: Vec<[u8; 3]> = t[8..].chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
    (w > 0 && h > 0 && px.len() as i64 == i64::from(w) * i64::from(h)).then_some(Kept { w, h, px })
}

#[cfg(test)]
mod tests {
    use super::*;
    use image::{Rgb, RgbImage};
    /// A button with strokes on it, as a word has.
    fn button(ground: u8, face: u8, strokes: &[i32]) -> RgbImage {
        RgbImage::from_fn(300, 200, |x, y| { let (x, y) = (x as i32, y as i32);
            let on = (110..190).contains(&x) && (85..115).contains(&y);
            let ink = on && (92..108).contains(&y) && strokes.iter().any(|s| (*s..s + 4).contains(&x));
            let v = if ink { 20 } else if on { face } else { ground }; Rgb([v, v, v]) })
    }
    fn changed(a: &RgbImage, b: &RgbImage) -> bool {
        let part = around(150, 100, 300, 200);
        let cut = image::imageops::crop_imm(b, part.x as u32, part.y as u32, part.w as u32, part.h as u32).to_image();
        keep(a).changed(&part, &keep(&cut))
    }
    #[test]
    fn a_highlight_or_a_text_cursor_is_no_other_thing() {
        let was = button(240, 220, &[125, 135, 150, 165]);
        assert!(!changed(&was, &was));
        assert!(!changed(&was, &button(240, 200, &[125, 135, 150, 165])), "the pointer over it");
        assert!(!changed(&was, &button(200, 180, &[125, 135, 150, 165])), "a light shadow over all");
        let mut caret = was.clone(); for y in 90..110 { for x in 172..174 { caret.put_pixel(x, y, Rgb([0, 0, 0])) } }
        assert!(!changed(&was, &caret), "a text cursor");
        let mut ring = was.clone();
        for x in 110..190 { for y in [83, 84, 115, 116] { ring.put_pixel(x, y, Rgb([40, 90, 220])) } }
        assert!(!changed(&was, &ring), "a focus ring");
    }
    #[test]
    fn another_word_another_place_or_nothing_there_is() {
        let was = button(240, 220, &[125, 135, 150, 165]);
        assert!(changed(&was, &button(240, 220, &[120, 129, 143, 157, 172])), "another word on the button");
        assert!(changed(&was, &RgbImage::from_pixel(300, 200, Rgb([240, 240, 240]))), "it is gone");
        assert!(changed(&RgbImage::from_pixel(300, 200, Rgb([240, 240, 240])), &was), "it has come");
        assert!(changed(&RgbImage::from_pixel(300, 200, Rgb([240, 240, 240])), &RgbImage::from_pixel(300, 200, Rgb([30, 30, 30]))), "all dark");
    }
    #[test]
    fn what_was_covered_is_not_judged() {
        let mut was = button(240, 220, &[125, 135]);
        for p in was.pixels_mut() { *p = Rgb(COVERED) }
        assert!(!changed(&was, &button(240, 220, &[150, 170])));
    }
    #[test]
    fn the_edge_of_the_picture_is_no_trouble() {
        for (x, y) in [(0, 0), (299, 199), (299, 0)] { let r = around(x, y, 300, 200); assert!(r.x >= 0 && r.y >= 0 && r.w > 0 && r.h > 0 && r.x + r.w <= 300 && r.y + r.h <= 200); }
    }
}
