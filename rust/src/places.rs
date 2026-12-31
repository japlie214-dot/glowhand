//! Where controls are really drawn. GTK 4 tells the size of a control exactly, but adds up its place without the padding of the
//! boxes around it, so that a click by name can land on the control above. The picture settles it: a frame of just that size,
//! no further off than those boxes have room for, and the same step for all that stand in one box. A margin it may count twice, and then they are drawn
//! before the place it tells.
use crate::a11y::Node;

/// The controls whose frame the picture has, just where they were put by the last look.
static SURE: std::sync::Mutex<Vec<(i32, i32, i32, i32)>> = std::sync::Mutex::new(vec![]);
pub fn sure(r: (i32, i32, i32, i32)) -> bool { SURE.lock().unwrap_or_else(|e| e.into_inner()).contains(&r) }

/// Marks the rows of dots where the brightness jumps, summed up so that any stretch can be asked for at once.
struct Edges { w: usize, h: usize, across: Vec<u32>, down: Vec<u32> }
impl Edges {
    fn of(pic: &image::RgbImage) -> Edges {
        let (w, h) = (pic.width() as usize, pic.height() as usize);
        let light: Vec<i32> = pic.pixels().map(|p| (i32::from(p.0[0]) * 3 + i32::from(p.0[1]) * 6 + i32::from(p.0[2])) / 10).collect();
        let (mut across, mut down) = (vec![0u32; (w + 1) * h], vec![0u32; w * (h + 1)]);
        // a line may be drawn a dot beside where it is said to be
        let jump = |i: usize, step: usize, at: usize, far: usize| (at > 0 && (light[i] - light[i - step]).abs() > 9) || (at + 1 < far && (light[i + step] - light[i]).abs() > 9);
        for y in 0..h { for x in 0..w { across[y * (w + 1) + x + 1] = across[y * (w + 1) + x] + u32::from(jump(y * w + x, w, y, h)); } }
        for y in 0..h { for x in 0..w { down[(y + 1) * w + x] = down[y * w + x] + u32::from(jump(y * w + x, 1, x, w)); } }
        Edges { w, h, across, down }
    }
    /// How much of a frame is there, by its poorest side: 0 to 1. The corners may be round and do not count.
    fn framed(&self, x: i32, y: i32, w: i32, h: i32) -> f64 {
        if x < 0 || y < 0 || x + w > self.w as i32 || y + h > self.h as i32 { return 0.0 }
        let (cut_x, cut_y) = (w / 5, h / 4);
        let (x0, x1, y0, y1) = ((x + cut_x) as usize, (x + w - cut_x) as usize, (y + cut_y) as usize, (y + h - cut_y) as usize);
        if x1 <= x0 || y1 <= y0 { return 0.0 }
        let row = |y: i32| { let r = y as usize * (self.w + 1); f64::from(self.across[r + x1] - self.across[r + x0]) / (x1 - x0) as f64 };
        let col = |x: i32| { let x = x as usize; f64::from(self.down[y1 * self.w + x] - self.down[y0 * self.w + x]) / (y1 - y0) as f64 };
        row(y).min(row(y + h - 1)).min(col(x)).min(col(x + w - 1))
    }
}

/// Whether a control stands in this box, at any depth.
fn inside(parent: &[Option<usize>], mut i: usize, of: usize) -> bool { while let Some(p) = parent[i] { if p == of { return true } i = p } false }

/// Moves the controls to where the picture shows them. `at` is the corner of the picture on the screen. What the picture does
/// not show clearly stays where the app says it is, moved along with the box it stands in.
pub fn correct(pic: &image::RgbImage, at: (i32, i32), nodes: &mut [Node], control: impl Fn(&str) -> bool) {
    let mut parent: Vec<Option<usize>> = vec![None; nodes.len()];
    let mut open: Vec<usize> = vec![];
    let mut children: Vec<Vec<usize>> = vec![vec![]; nodes.len()];
    for i in 0..nodes.len() {
        while open.last().is_some_and(|&o| nodes[o].depth >= nodes[i].depth) { open.pop(); }
        parent[i] = open.last().copied();
        if let Some(p) = parent[i] { children[p].push(i) }
        open.push(i);
    }
    let edges = Edges::of(pic);
    // frames that are where a control says it is are that control's, and no other's
    let own: Vec<(usize, (i32, i32, i32, i32))> = (0..nodes.len()).filter(|&i| control(&nodes[i].role) && nodes[i].rect.2 >= 16 && nodes[i].rect.3 >= 12)
        .filter(|&i| { let c = nodes[i].rect; edges.framed(c.0 - at.0, c.1 - at.1, c.2, c.3) >= 0.7 }).map(|i| (i, nodes[i].rect)).collect();
    // for the children of each: how far they are off, and how much further they could be
    let mut off: Vec<((i32, i32), (i32, i32))> = vec![((0, 0), (0, 0)); nodes.len()];
    for p in 0..nodes.len() {
        if children[p].is_empty() { continue }
        let (base, more) = parent[p].map_or(((0, 0), (0, 0)), |g| off[g]);
        let r = nodes[p].rect;
        let used = children[p].iter().map(|&c| nodes[c].rect).filter(|c| c.2 > 1 && c.3 > 1).fold((r.0, r.1), |u, c| (u.0.max(c.0 + c.2), u.1.max(c.1 + c.3)));
        let room = ((more.0 + (r.0 + r.2 - used.0).max(0)).min(200), (more.1 + (r.1 + r.3 - used.1).max(0)).min(200));
        let framed: Vec<(i32, i32, i32, i32)> = children[p].iter().filter(|&&c| control(&nodes[c].role)).map(|&c| nodes[c].rect).filter(|c| c.2 >= 16 && c.3 >= 12).take(40).collect();
        off[p] = (base, room);
        if framed.is_empty() { continue }
        let others: Vec<(i32, i32, i32, i32)> = own.iter().filter(|o| parent[o.0] != Some(p) && !inside(&parent, o.0, p)).map(|o| o.1).collect();
        let taken = |x: i32, y: i32, c: &(i32, i32, i32, i32)| others.iter().any(|o| (o.0 - x).abs() <= 2 && (o.1 - y).abs() <= 2 && (o.2 - c.2).abs() <= 2 && (o.3 - c.3).abs() <= 2);
        let score = |d: (i32, i32)| framed.iter().map(|c| { let f = edges.framed(c.0 - at.0 + base.0 + d.0, c.1 - at.1 + base.1 + d.1, c.2, c.3); if f >= 0.7 && !taken(c.0 + base.0 + d.0, c.1 + base.1 + d.1, c) { f } else { 0.0 } }).sum::<f64>();
        let (mut best, mut step) = (score((0, 0)), (0, 0));
        // the nearest first: something further off has to fit clearly better
        for far in 1..=room.0 + room.1 { for dx in (far - room.1).max(0)..=far.min(room.0) {
            let now = score((dx, far - dx));
            if now > best + 0.3 || now > best && best > 0.0 && far <= step.0 + step.1 + 2 { best = now; step = (dx, far - dx) }
        } }
        // the other way, by a margin that was counted twice: no more than half of what the box stands away from the one round it. One frame alone may be
        // something else, so most of several have to fit
        let g = parent[p].map_or(r, |g| nodes[g].rect);
        let twice = (((r.0 - g.0) / 2).clamp(0, 60), ((r.1 - g.1) / 2).clamp(0, 60));
        if best < framed.len() as f64 * 0.35 && framed.len() > 1 {
            for dx in -twice.0..=0 { for dy in -twice.1..=0 {
                let now = score((dx, dy));
                if now > best + 0.3 && now >= framed.len() as f64 * 0.35 { best = now; step = (dx, dy) }
            } }
        }
        if best > 0.0 { off[p] = ((base.0 + step.0, base.1 + step.1), (0, 0)) }
    }
    for i in 0..nodes.len() { if let Some(p) = parent[i] { nodes[i].rect.0 += off[p].0.0; nodes[i].rect.1 += off[p].0.1; } }
    *SURE.lock().unwrap_or_else(|e| e.into_inner()) = nodes.iter().filter(|n| control(&n.role) && edges.framed(n.rect.0 - at.0, n.rect.1 - at.1, n.rect.2, n.rect.3) >= 0.7).map(|n| n.rect).collect();
}

#[cfg(test)]
mod tests {
    use super::*;
    fn node(depth: usize, role: &str, rect: (i32, i32, i32, i32)) -> Node { Node { obj: std::ptr::null_mut(), depth, role: role.into(), name: String::new(), rect } }
    fn frame(p: &mut image::RgbImage, (x, y, w, h): (i32, i32, i32, i32)) {
        for i in 0..w { for l in [y, y + h - 1] { p.put_pixel((x + i) as u32, l as u32, image::Rgb([90; 3])) } }
        for i in 0..h { for l in [x, x + w - 1] { p.put_pixel(l as u32, (y + i) as u32, image::Rgb([90; 3])) } }
    }
    #[test]
    fn padding_that_was_left_out_is_found() {
        let mut p = image::RgbImage::from_pixel(400, 300, image::Rgb([250; 3]));
        // two fields of one size, drawn 25,33 from where they are said to be, and a button in a box without padding
        for r in [(85, 121, 184, 34), (85, 161, 184, 34), (10, 250, 120, 40)] { frame(&mut p, r) }
        let mut n = vec![node(0, "dialog", (1000, 500, 400, 300)), node(1, "panel", (1000, 500, 300, 240)), node(2, "text", (1060, 588, 184, 34)), node(2, "combo box", (1060, 628, 184, 34)),
            node(3, "label", (1060, 628, 40, 20)), node(1, "panel", (1010, 750, 120, 40)), node(2, "button", (1010, 750, 120, 40))];
        correct(&p, (1000, 500), &mut n, |r| r != "panel" && r != "label");
        let near = |r: (i32, i32, i32, i32), x: i32, y: i32| (r.0 - x).abs() <= 1 && (r.1 - y).abs() <= 1;
        assert!(near(n[2].rect, 1085, 621) && near(n[3].rect, 1085, 661) && near(n[4].rect, 1085, 661), "{:?} {:?}", n[2].rect, n[4].rect);
        assert_eq!(n[6].rect, (1010, 750, 120, 40));
    }
    #[test]
    fn a_margin_that_was_counted_twice_is_taken_back() {
        let mut p = image::RgbImage::from_pixel(360, 300, image::Rgb([250; 3]));
        // six buttons, drawn 12 dots before where they are said to be; and one alone, which might be any frame
        let at = |i: i32| (12 + i % 3 * 68, 112 + i / 3 * 48, 64, 44);
        for i in 0..6 { frame(&mut p, at(i)) }
        let mut n = vec![node(0, "frame", (0, 0, 360, 300)), node(1, "panel", (0, 100, 360, 200)), node(2, "panel", (24, 124, 336, 176))];
        for i in 0..6 { let r = at(i); n.push(node(3, "button", (r.0 + 12, r.1 + 12, r.2, r.3))) }
        correct(&p, (0, 0), &mut n, |r| r == "button");
        for i in 0..6 { let (r, t) = (n[3 + i].rect, at(i as i32)); assert!((r.0 - t.0).abs() <= 1 && (r.1 - t.1).abs() <= 1, "{r:?} {t:?}"); assert!(sure(r)) }
        assert!(!sure((24, 124, 64, 44)));
    }
    #[test]
    fn what_shows_no_frame_stays_and_takes_no_other_one() {
        let mut p = image::RgbImage::from_pixel(300, 200, image::Rgb([40; 3]));
        frame(&mut p, (50, 90, 100, 30));
        // a flat button right above a framed one of the same size, in a box that has no room to spare
        let mut n = vec![node(0, "frame", (0, 0, 300, 200)), node(1, "panel", (50, 50, 100, 30)), node(2, "button", (50, 50, 100, 30)), node(1, "panel", (50, 90, 100, 30)), node(2, "button", (50, 90, 100, 30))];
        correct(&p, (0, 0), &mut n, |r| r == "button");
        assert_eq!((n[2].rect, n[4].rect), ((50, 50, 100, 30), (50, 90, 100, 30)));
    }
}
