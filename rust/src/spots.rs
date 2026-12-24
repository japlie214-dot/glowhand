//! Finding what can be clicked from the picture alone, for apps that do not say what they show: games, canvases,
//! Electron windows. No model and no library: words and icons are edges joined over small gaps, buttons and fields are
//! areas of one colour. Chosen on 33 windows of 16 real apps by comparing with the controls the apps do report: it
//! found 91% of them in the dark windows it was not tuned on, against 83% for the next best way tried.
use crate::x::Rect;

/// A map of the picture, true where something is.
struct Map { w: usize, h: usize, on: Vec<bool> }

/// The strongest colour step to the left or above, at every point.
fn steps(pic: &image::RgbImage) -> Vec<u8> {
    let (w, h, p) = (pic.width() as usize, pic.height() as usize, pic.as_raw());
    let mut out = vec![0u8; w * h];
    let far = |a: usize, b: usize| (0..3).map(|c| p[a + c].abs_diff(p[b + c])).max().unwrap_or(0);
    for y in 0..h { for x in 0..w {
        let i = (y * w + x) * 3;
        let left = if x > 0 { far(i, i - 3) } else { 0 };
        let above = if y > 0 { far(i, i - w * 3) } else { 0 };
        out[y * w + x] = left.max(above);
    } }
    out
}

/// Calls `each(start, end, on)` for every stretch of equal points along one row or column.
fn stretches(n: usize, at: impl Fn(usize) -> bool, mut each: impl FnMut(usize, usize, bool)) {
    let mut from = 0;
    for i in 1..=n { if i == n || at(i) != at(from) { each(from, i, at(from)); from = i; } }
}

impl Map {
    /// Frames and rules are long straight lines: not content, and they would join everything they touch.
    fn without_lines(&mut self, long: usize) {
        let (w, h) = (self.w, self.h);
        let mut gone = vec![];
        for y in 0..h { stretches(w, |x| self.on[y * w + x], |a, b, on| if on && b - a >= long { gone.extend((a..b).map(|x| y * w + x)) }); }
        for x in 0..w { stretches(h, |y| self.on[y * w + x], |a, b, on| if on && b - a >= long { gone.extend((a..b).map(|y| y * w + x)) }); }
        for i in gone { self.on[i] = false }
    }
    /// Joins what is less than `x` apart sideways and less than `y` apart up and down: letters into words.
    fn joined(&self, gx: usize, gy: usize) -> Map {
        let (w, h) = (self.w, self.h);
        let mut on = self.on.clone();
        for y in 0..h { stretches(w, |x| self.on[y * w + x], |a, b, is| if !is && a > 0 && b < w && b - a < gx { on[y * w + a..y * w + b].fill(true) }); }
        let first = on.clone();
        for x in 0..w { stretches(h, |y| first[y * w + x], |a, b, is| if !is && a > 0 && b < h && b - a < gy { for y in a..b { on[y * w + x] = true } }); }
        Map { w, h, on }
    }
    /// The box around each connected part, and how many points it has.
    fn parts(&self, corners: bool) -> Vec<(Rect, usize)> {
        let (w, h) = (self.w as i32, self.h as i32);
        let (mut left, mut out, mut todo) = (self.on.clone(), vec![], vec![]);
        for start in 0..left.len() {
            if !left[start] { continue }
            left[start] = false;
            todo.push(start as i32);
            let (mut x0, mut y0, mut x1, mut y1, mut n) = (w, h, 0, 0, 0);
            while let Some(i) = todo.pop() {
                let (x, y) = (i % w, i / w);
                (x0, y0, x1, y1, n) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y), n + 1);
                for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)].into_iter().take(if corners { 8 } else { 4 }) {
                    let (nx, ny) = (x + dx, y + dy);
                    if nx < 0 || ny < 0 || nx >= w || ny >= h { continue }
                    let j = ny * w + nx;
                    if left[j as usize] { left[j as usize] = false; todo.push(j); }
                }
            }
            out.push((Rect { x: x0, y: y0, w: x1 - x0 + 1, h: y1 - y0 + 1 }, n));
        }
        out
    }
    /// Rows glued into one part are cut apart where a row of points is all but empty.
    fn cut(&self, r: Rect, unit: f32) -> Vec<Rect> {
        if (r.h as f32) < unit * 1.6 || (r.w as f32) <= unit * 1.6 { return vec![r] }
        let few = (r.w as f32 * 0.02).max(1.0) as usize;
        let busy: Vec<bool> = (r.y..r.y + r.h).map(|y| { let i = y as usize * self.w + r.x as usize; self.on[i..i + r.w as usize].iter().filter(|p| **p).count() > few }).collect();
        let mut out = vec![];
        stretches(busy.len(), |i| busy[i], |a, b, on| if on && (b - a) as f32 >= unit * 0.35 { out.push(Rect { x: r.x, y: r.y + a as i32, w: r.w, h: (b - a) as i32 }) });
        if out.len() > 1 { out } else { vec![r] }
    }
}

pub fn inside(a: &Rect, b: &Rect, slack: i32) -> bool {
    a.x >= b.x - slack && a.y >= b.y - slack && a.x + a.w <= b.x + b.w + slack && a.y + a.h <= b.y + b.h + slack
}

/// One thing seen. `framed`: it has a face of its own, as a button or a field has.
#[derive(Clone, Copy, Debug)]
pub struct Spot { pub area: Rect, pub framed: bool }

/// The height of a line of text with its spacing, measured on the picture: about 20 on an ordinary screen and 40 at
/// double scale, whatever the app thinks its scale is.
pub fn unit(pic: &image::RgbImage) -> f32 {
    let (w, h) = (pic.width() as usize, pic.height() as usize);
    if w < 8 || h < 8 { return 20.0 }
    let mut marks = Map { w, h, on: steps(pic).iter().map(|s| *s > 24).collect() };
    marks.without_lines(60);
    // letters joined into words: wider than high, and there are many of about the same height
    let mut high: Vec<(i32, i32)> = marks.joined(6, 1).parts(true).into_iter().filter(|(r, n)| (6..=60).contains(&r.h) && r.w > r.h && r.w < r.h * 20 && *n as i32 * 5 > r.w * r.h).map(|(r, _)| (r.h, r.w)).collect();
    high.sort();
    // a little under the middle, as icons and headings are higher than text
    let middle = high.get(high.len() * 2 / 5).map(|p| p.0);
    if high.len() < 4 { return 20.0 }
    middle.map_or(20.0, |m| (m as f32 * 1.4).clamp(14.0, 80.0))
}

/// Everything that looks like a control, a word or an icon. `unit` is the height of a line of text with its spacing:
/// 20 on an ordinary screen, 40 at double scale.
pub fn find(pic: &image::RgbImage, unit: f32) -> Vec<Spot> {
    let (w, h) = (pic.width() as usize, pic.height() as usize);
    if w < 8 || h < 8 { return vec![] }
    let step = steps(pic);
    let widest = w as f32 * 0.75;
    let faces = Map { w, h, on: step.iter().map(|s| *s <= 3).collect() };
    let (some, wide): (Vec<_>, Vec<_>) = faces.parts(false).into_iter().filter(|(r, n)| {
        let (rw, rh) = (r.w as f32, r.h as f32);
        rh >= unit * 0.7 && rh <= unit * 2.6 && rw >= unit * 0.7 && *n as f32 >= 0.45 * rw * rh
    }).partition(|(r, _)| r.w as f32 <= widest);
    let mut all: Vec<Spot> = some.into_iter().map(|(area, _)| Spot { area, framed: true }).collect();
    let mut marks = Map { w, h, on: step.iter().map(|s| *s > 24).collect() };
    marks.without_lines((unit * 2.2) as usize);
    for (r, _) in marks.joined((unit * 0.45) as usize, ((unit * 0.1) as usize).max(1)).parts(true) {
        let (rw, rh) = (r.w as f32, r.h as f32);
        if rw < unit * 0.35 || rh < unit * 0.12 || rw.max(rh) < unit * 0.4 || rw > widest { continue }
        all.extend(marks.cut(r, unit).into_iter().filter(|q| q.h as f32 <= unit * 3.2).map(|area| Spot { area, framed: false }));
    }
    // a word in the middle of its button is the button
    all.sort_by_key(|s| -(s.area.w as i64 * s.area.h as i64));
    let mut out: Vec<Spot> = vec![];
    for s in all {
        let (cx, cy) = (s.area.x * 2 + s.area.w, s.area.y * 2 + s.area.h);
        // faces side by side, such as colours to pick from, are not one thing though their edges touch
        let same = out.iter().any(|o| !(s.framed && !o.framed && s.area.w * s.area.h * 2 < o.area.w * o.area.h) && inside(&s.area, &o.area, 3)
            && (cx - o.area.x * 2 - o.area.w).abs() as f32 <= o.area.w as f32 * 0.7 && (cy - o.area.y * 2 - o.area.h).abs() as f32 <= o.area.h as f32 * 0.7);
        if !same { out.push(s) }
    }
    let faces: Vec<Rect> = out.iter().filter(|s| s.framed).map(|s| s.area).collect();
    out.retain(|s| s.framed || faces.iter().filter(|f| inside(f, &s.area, 1)).count() < 2);
    // a bar across the window is nothing to click, but a field may be nearly as wide: it stands clear of both edges and
    // holds little. What is in it stays a thing of its own
    let fields: Vec<Rect> = wide.into_iter().filter(|(r, n)| r.x > 3 && r.x + r.w < w as i32 - 3 && *n as f32 >= 0.8 * r.w as f32 * r.h as f32).map(|p| p.0)
        .filter(|r| out.iter().filter(|s| inside(&s.area, r, 2)).count() <= 3).collect();
    out.extend(fields.into_iter().map(|area| Spot { area, framed: true }));
    out
}

/// Empty faces too high for one line of text: where several are written, as in the notes of a form.
pub fn panels(pic: &image::RgbImage, unit: f32) -> Vec<Rect> {
    let (w, h) = (pic.width() as usize, pic.height() as usize);
    if w < 8 || h < 8 { return vec![] }
    let faces = Map { w, h, on: steps(pic).iter().map(|s| *s <= 3).collect() };
    faces.parts(false).into_iter().filter(|(r, n)| {
        let (rw, rh) = (r.w as f32, r.h as f32);
        rh > unit * 2.6 && rh <= h as f32 * 0.6 && rw >= unit * 4.0 && r.x + r.w < w as i32 - 2 && *n as f32 >= 0.8 * rw * rh && r.x > 1 && r.y > 1
    }).map(|p| p.0).collect()
}

/// The square or circle in front of the words of a check box, where it is so close that it was read as a part of them.
pub fn mark_before(pic: &image::RgbImage, label: &Rect) -> Option<Rect> {
    let h = label.h;
    let (x0, y0) = ((label.x - h * 5 / 2).max(0), (label.y - h / 2).max(0));
    let (x1, y1) = ((label.x + h * 5 / 2).min(pic.width() as i32), (label.y + h * 3 / 2).min(pic.height() as i32));
    if x1 - x0 < 8 || y1 - y0 < 8 { return None }
    let cut = image::imageops::crop_imm(pic, x0 as u32, y0 as u32, (x1 - x0) as u32, (y1 - y0) as u32).to_image();
    let on = Map { w: cut.width() as usize, h: cut.height() as usize, on: steps(&cut).iter().map(|s| *s > 12).collect() };
    let mut parts: Vec<Rect> = on.parts(true).into_iter().map(|p| p.0).filter(|r| r.h * 5 >= h && r.w * 5 >= h).collect();
    parts.sort_by_key(|r| r.x);
    // what is drawn inside a box is a part of it
    let mut whole: Vec<Rect> = vec![];
    for r in parts { if !whole.iter().any(|o| r.x < o.x + o.w + 1 && r.y >= o.y - 2 && r.y + r.h <= o.y + o.h + 2) { whole.push(r) } }
    let middle = label.y - y0 + h / 2;
    let i = whole.iter().position(|r| r.w * 3 >= r.h * 2 && r.h * 3 >= r.w * 2 && r.h * 10 >= h * 3 && r.h <= h * 2 && (r.y + r.h / 2 - middle).abs() <= h / 2)?;
    // letters stand closer together than a box and its words
    let next = whole.iter().skip(i + 1).map(|r| r.x).min()?;
    let b = whole[i];
    (i == 0 && next - b.x - b.w >= h / 4).then_some(Rect { x: b.x + x0, y: b.y + y0, w: b.w, h: b.h })
}

/// Whether a check box or a radio button is on, by its look: its middle is not the colour of what is around it.
pub fn ticked(pic: &image::RgbImage, r: &Rect) -> bool {
    let at = |x: i32, y: i32| pic.get_pixel(x.clamp(0, pic.width() as i32 - 1) as u32, y.clamp(0, pic.height() as i32 - 1) as u32).0;
    let around = at(r.x - r.w / 3 - 2, r.y + r.h / 2);
    let (mut off, mut all) = (0, 0);
    for y in r.y + r.h * 3 / 10..r.y + r.h * 7 / 10 { for x in r.x + r.w * 3 / 10..r.x + r.w * 7 / 10 {
        all += 1;
        if at(x, y).iter().zip(around).any(|(p, q)| p.abs_diff(q) > 60) { off += 1 }
    } }
    off * 5 >= all && all > 0
}

/// The colour most of a place has, by name, where it is a real colour and not a grey.
pub fn colour_of(pic: &image::RgbImage, r: &Rect) -> Option<&'static str> {
    let mut count = std::collections::HashMap::new();
    for y in r.y.max(0)..(r.y + r.h).min(pic.height() as i32) { for x in r.x.max(0)..(r.x + r.w).min(pic.width() as i32) {
        let p = pic.get_pixel(x as u32, y as u32).0;
        *count.entry([p[0] >> 3, p[1] >> 3, p[2] >> 3]).or_insert(0) += 1;
    } }
    let all: i32 = count.values().sum();
    let (c, n) = count.into_iter().max_by_key(|c| (c.1, c.0))?;
    if n * 5 < all * 2 { return None }
    let [r, g, b] = c.map(|v| v as i32 * 8 + 4);
    let (hi, lo) = (r.max(g).max(b), r.min(g).min(b));
    if hi - lo < 40 { return None }
    let hue = if hi == r { 60 * (g - b) / (hi - lo) } else if hi == g { 120 + 60 * (b - r) / (hi - lo) } else { 240 + 60 * (r - g) / (hi - lo) }.rem_euclid(360);
    Some(match hue.rem_euclid(360) {
        15..=40 if hi < 200 => "brown", 0..=14 | 346..=360 if lo > 130 => "pink", 0..=14 | 346..=360 if hi < 160 => "dark red", 0..=14 | 346..=360 => "red",
        15..=40 => "orange", 41..=68 => "yellow", 69..=95 => "lime", 96..=165 => "green", 166..=195 => "light blue", 196..=255 if lo > 110 => "light blue", 196..=255 => "blue",
        256..=300 => "purple", _ => "pink",
    })
}

/// The drawing on a place without the face around it, so that an icon is the same whether its button is chosen or not.
pub fn drawing(pic: &image::RgbImage, r: &Rect) -> Rect {
    // no icon is that large, and counting the colours of half a screen takes seconds
    if r.w > 240 || r.h > 240 { return *r }
    let at = |x: i32, y: i32| pic.get_pixel(x as u32, y as u32).0;
    // from a little outside inwards, until what is drawn is clear of the edge: a frame or a highlight reaches it
    for edge in (-r.w.min(r.h) / 4..=3).rev() {
        let (x0, y0, x1, y1) = ((r.x - edge).max(0), (r.y - edge).max(0), (r.x + r.w + edge).min(pic.width() as i32), (r.y + r.h + edge).min(pic.height() as i32));
        if x1 - x0 < 6 || y1 - y0 < 6 { break }
        let mut count = std::collections::HashMap::new();
        for y in y0..y1 { for x in x0..x1 { *count.entry(at(x, y)).or_insert(0) += 1; } }
        let Some((face, _)) = count.into_iter().max_by_key(|c| (c.1, c.0)) else { break };
        let (mut a, mut b, mut c, mut d) = (x1, y1, x0, y0);
        for y in y0..y1 { for x in x0..x1 { if at(x, y).iter().zip(face).any(|(p, q)| p.abs_diff(q) > 24) { (a, b, c, d) = (a.min(x), b.min(y), c.max(x + 1), d.max(y + 1)) } } }
        if c - a < 4 || d - b < 4 { break }
        if a > x0 && b > y0 && c < x1 && d < y1 { return Rect { x: a, y: b, w: c - a, h: d - b } }
    }
    *r
}

/// What a place looks like, small enough to write down: 8 by 8 greys. To see later whether it is still the same thing.
pub fn print_of(pic: &image::RgbImage, r: &Rect) -> Vec<u8> {
    let (w, h) = (pic.width() as i32, pic.height() as i32);
    (0..64).map(|i| {
        let (cx, cy) = (i % 8, i / 8);
        let span = |c: i32, from: i32, len: i32, end: i32| { let a = (from + c * len / 8).clamp(0, end - 1); (a, (from + (c + 1) * len / 8).clamp(a + 1, end)) };
        let ((x0, x1), (y0, y1)) = (span(cx, r.x, r.w, w), span(cy, r.y, r.h, h));
        let sum: u32 = (y0..y1).flat_map(|y| (x0..x1).map(move |x| (x, y))).map(|(x, y)| pic.get_pixel(x as u32, y as u32).0.iter().map(|c| *c as u32).sum::<u32>()).sum();
        (sum / (3 * ((x1 - x0) * (y1 - y0)) as u32)) as u8
    }).collect()
}
/// The same thing, give or take a hover, a focus ring or a fade: neither its face as a whole nor the drawing on it changed much.
pub fn alike(a: &[u8], b: &[u8]) -> bool {
    if a.len() != b.len() || a.is_empty() { return false }
    (mean(a) - mean(b)).abs() <= 60 && apart(a, b) <= 12 * a.len() as i32
}
fn mean(v: &[u8]) -> i32 { v.iter().map(|p| *p as i32).sum::<i32>() / v.len().max(1) as i32 }
/// How far two drawings have the same shape, from -1 to 1, whatever their brightness and contrast: an icon on a
/// highlighted button is paler than the same icon at rest.
pub fn likeness(a: &[u8], b: &[u8]) -> f32 {
    if a.len() != b.len() || a.is_empty() { return -1.0 }
    let mid = |v: &[u8]| v.iter().map(|p| *p as f32).sum::<f32>() / v.len() as f32;
    let (ma, mb) = (mid(a), mid(b));
    let (mut ab, mut aa, mut bb) = (0.0, 0.0, 0.0);
    for (p, q) in a.iter().zip(b) { let (x, y) = (*p as f32 - ma, *q as f32 - mb); ab += x * y; aa += x * x; bb += y * y; }
    if aa < 1.0 || bb < 1.0 { return if aa < 1.0 && bb < 1.0 && (ma - mb).abs() < 8.0 { 1.0 } else { -1.0 } }
    ab / (aa * bb).sqrt()
}
/// How much the drawing differs, whatever the brightness of the whole.
pub fn apart(a: &[u8], b: &[u8]) -> i32 {
    let (ma, mb) = (mean(a), mean(b));
    a.iter().zip(b).map(|(p, q)| ((*p as i32 - ma) - (*q as i32 - mb)).abs()).sum()
}

#[cfg(test)]
mod tests {
    use super::*;
    fn picture() -> image::RgbImage {
        let mut p = image::RgbImage::from_pixel(300, 120, image::Rgb([40, 40, 40]));
        let mut fill = |x: u32, y: u32, w: u32, h: u32, c: u8| for yy in y..y + h { for xx in x..x + w { p.put_pixel(xx, yy, image::Rgb([c; 3])) } };
        fill(20, 20, 90, 28, 230);                                       // a button ...
        for i in 0..6 { fill(40 + i * 8, 28, 5, 12, 20); }              // ... with a word on it
        fill(200, 26, 16, 16, 200); fill(204, 30, 8, 8, 40);            // an icon
        for row in 0..3 { for i in 0..8 { fill(20 + i * 8, 64 + row * 16, 5, 11, 220); } } // three rows of text
        fill(0, 56, 300, 1, 120);                                        // a rule
        p
    }
    #[test]
    fn a_button_an_icon_and_each_row_are_seen() {
        let got = find(&picture(), 20.0);
        let at = |x, y| got.iter().filter(|s| s.area.has(x, y)).collect::<Vec<_>>();
        let button = at(24, 24);
        assert!(button.len() == 1 && button[0].framed && button[0].area.w >= 86, "{got:?}");
        assert_eq!(at(208, 27).len(), 1, "{got:?}");
        for row in 0..3 { let r = at(40, 69 + row * 16); assert!(r.len() == 1 && r[0].area.h <= 14, "row {row}: {got:?}"); }
        assert_eq!(got.len(), 5, "{got:?}");
    }
    #[test]
    fn a_place_is_known_again_unless_something_else_is_there() {
        let mut p = picture();
        let r = Rect { x: 200, y: 26, w: 16, h: 16 };
        let then = print_of(&p, &r);
        assert!(alike(&then, &print_of(&p, &r)));
        for q in p.pixels_mut() { for c in &mut q.0 { *c = c.saturating_add(20) } }   // hovered
        assert!(alike(&then, &print_of(&p, &r)));
        assert!(!alike(&then, &print_of(&p, &Rect { x: 40, y: 26, w: 16, h: 16 })));
    }
}

#[cfg(test)]
mod measure {
    /// Not a check but a scoreboard: `SPOTS=folder cargo test --release scoreboard -- --nocapture` compares what is seen in
    /// `NAME.png` with the boxes in `NAME.boxes` (x,y,w,h a line).
    #[test]
    fn scoreboard() {
        let Ok(dir) = std::env::var("SPOTS") else { return };
        let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "boxes")).collect();
        files.sort();
        let (mut hit, mut all, mut useful, mut shown, mut ms) = (0, 0, 0, 0, 0);
        for f in &files {
            let boxes: Vec<Vec<i32>> = std::fs::read_to_string(f).unwrap().lines().map(|l| l.split(',').filter_map(|n| n.parse().ok()).collect()).collect();
            let pic = image::open(f.with_extension("png")).unwrap().to_rgb8();
            let t = std::time::Instant::now();
            let unit = super::unit(&pic);
            let got = super::find(&pic, unit);
            ms += t.elapsed().as_millis();
            let on = |b: &Vec<i32>, s: &super::Spot| { let (r, x, y) = (s.area, s.area.x + s.area.w / 2, s.area.y + s.area.h / 2); x >= b[0] && x <= b[0] + b[2] && y >= b[1] && y <= b[1] + b[3] && (r.w * r.h) as f32 <= 1.6 * (b[2] * b[3]) as f32 };
            let h = boxes.iter().filter(|b| got.iter().any(|s| on(b, s))).count();
            println!("{:42} unit {unit:4.0}  {h}/{} of {} seen", f.file_stem().unwrap().to_string_lossy(), boxes.len(), got.len());
            hit += h; all += boxes.len(); shown += got.len(); useful += got.iter().filter(|s| boxes.iter().any(|b| on(b, s))).count();
        }
        println!("found {hit}/{all} = {}%, useful {useful}/{shown}, {} ms a window", hit * 100 / all.max(1), ms / files.len().max(1) as u128);
    }
}
