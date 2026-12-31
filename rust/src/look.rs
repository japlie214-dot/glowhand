//! `look`: one numbered list of what can be clicked in a window, from everything there is to go by: the controls the
//! app reports, what the picture shows, and the words read off it. `click --seen N` then clicks one, after checking
//! that the place still looks as it did.
use crate::error::{Fail, R};
use crate::ocr;
use crate::spots::{self, Spot};
use crate::x::Rect;

#[derive(Clone, Debug, PartialEq)]
pub struct Thing { pub kind: String, pub name: String, pub area: Rect, pub note: String, /** What a field has in it, whole. */ pub holds: String }

/// Joins what the app reports with what is seen. A thing seen inside a reported control is that control.
pub fn merge(reported: Vec<Thing>, plain: &[Rect], seen: &[Spot], lines: &[Vec<ocr::Word>]) -> Vec<Thing> {
    let centre = |r: &Rect| (r.x + r.w / 2, r.y + r.h / 2);
    let mut out = reported;
    let known = out.len();
    // words that belong to no control yet, and the box each of them is in
    let mut used: Vec<Vec<bool>> = lines.iter().map(|l| vec![false; l.len()]).collect();
    let mut words_in = |r: &Rect| {
        let mut got = vec![];
        for (l, u) in lines.iter().zip(&mut used) { for (w, u) in l.iter().zip(u) {
            let (x, y) = centre(&w.area);
            if !*u && r.has(x, y) { *u = true; got.push(w.text.as_str()) }
        } }
        got.join(" ")
    };
    for t in out.iter_mut() {
        let there = words_in(&t.area);
        if t.name.is_empty() && !matches!(t.kind.as_str(), "input" | "password") { t.name = there }
    }
    for p in plain { words_in(p); }
    // small ones first, so that words go to the button they are on and not to the panel around it
    let mut order: Vec<&Spot> = seen.iter().collect();
    order.sort_by_key(|s| s.area.w as i64 * s.area.h as i64);
    for s in order {
        let (x, y) = centre(&s.area);
        // a control is small next to what it holds, but the app's labels are often as wide as the window
        // a button holds nothing but its own drawing and words, however small they are on it
        let whole = |t: &Thing| matches!(t.kind.as_str(), "btn" | "toggle" | "check" | "radio" | "tab" | "menu" | "input" | "spin");
        let taken = out[..known].iter().any(|t| t.kind != "label" && t.area.has(x, y) && (t.area.w as i64 * t.area.h as i64) < if whole(t) { 60 } else { 12 } * (s.area.w as i64 * s.area.h as i64).max(400))
            || plain.iter().any(|r| r.has(x, y) && s.area.h <= r.h + 4);
        if taken { continue }
        let mut name = words_in(&s.area);
        // a symbol read as a letter or a sign is still a symbol; a key such as 7 on a calculator has a face of its own
        let letters = name.chars().filter(|c| c.is_alphanumeric()).count();
        // a plain face or a round one is sometimes read as a row of one letter
        let row = letters > 1 && name.chars().all(|c| Some(c) == name.chars().next());
        if row || letters == 0 || letters < 2 && (!s.framed || name.chars().count() > 1) { name.clear() }
        let kind = match (s.framed, name.is_empty()) { (true, _) => "box", (false, true) => "icon", _ => "words" };
        out.push(Thing { kind: kind.into(), name, area: s.area, note: String::new(), holds: String::new() });
    }
    // read, but not part of anything seen
    for (l, u) in lines.iter().zip(&used) {
        let rest: Vec<ocr::Word> = l.iter().zip(u).filter(|(_, u)| !**u).map(|(w, _)| w.clone()).collect();
        let real = ocr::joined(&rest).chars().filter(|c| c.is_alphanumeric()).count() >= 2;
        if real { out.push(Thing { kind: "words".into(), name: ocr::joined(&rest), area: ocr::around(&rest), note: String::new(), holds: String::new() }) }
    }
    in_reading_order(&mut out);
    out
}

/// Top to bottom in rows, left to right within one.
fn in_reading_order(v: &mut Vec<Thing>) {
    v.sort_by_key(|t| (t.area.y + t.area.h / 2, t.area.x));
    let mut rows: Vec<Vec<Thing>> = vec![];
    for t in v.drain(..) {
        let y = t.area.y + t.area.h / 2;
        match rows.last_mut() {
            Some(r) if y - (r[0].area.y + r[0].area.h / 2) <= (r[0].area.h.min(t.area.h) / 2).max(4) => r.push(t),
            _ => rows.push(vec![t]),
        }
    }
    for mut r in rows { r.sort_by_key(|t| t.area.x); v.extend(r) }
}

/// Words read across two cells go when each is also there as a thing of its own.
pub fn drop_read_twice(things: &mut Vec<Thing>) {
    let bare = |s: &str| s.chars().filter(|c| c.is_alphanumeric()).collect::<String>().to_lowercase();
    let boxes: Vec<(Rect, String)> = things.iter().filter(|t| t.kind == "box" && !t.name.is_empty()).map(|t| (t.area, bare(&t.name))).filter(|b| !b.1.is_empty()).collect();
    things.retain(|t| {
        if t.kind != "words" { return true }
        let (y, name) = (t.area.y + t.area.h / 2, bare(&t.name));
        !boxes.iter().any(|(b, n)| y >= b.y && y < b.y + b.h && b.x < t.area.x + t.area.w && t.area.x < b.x + b.w && name.contains(n.as_str()) && name.len() <= n.len() + 3)
    });
}

/// The empty cells of a spreadsheet or a calendar become one line, "23x28": a thousand numbers would hide the rest. Cells
/// with something in them stay, each with its number.
pub fn fold_grids(pic: &image::RgbImage, things: &mut Vec<Thing>) {
    let blank = |r: &Rect| {
        let (x0, y0, x1, y1) = ((r.x + 4).max(0), (r.y + 4).max(0), (r.x + r.w - 4).min(pic.width() as i32), (r.y + r.h - 4).min(pic.height() as i32));
        let mut ends = (255u8, 0u8);
        for y in y0..y1 { for x in x0..x1 { let p = pic.get_pixel(x as u32, y as u32).0[1]; ends = (ends.0.min(p), ends.1.max(p)); } }
        ends.1.saturating_sub(ends.0) < 16
    };
    let near = |a: i32, b: i32| (a - b).abs() <= 3;
    let mut done = vec![];
    while things.len() >= 30 {
        let empty: Vec<usize> = (0..things.len()).filter(|&i| { let t = &things[i]; t.name.is_empty() && t.kind == "box" && t.area.w >= 12 && t.area.h >= 12 && !done.contains(&(t.area.w, t.area.h)) }).collect();
        // the commonest size
        let like = |i: usize| empty.iter().copied().filter(|&j| near(things[i].area.w, things[j].area.w) && near(things[i].area.h, things[j].area.h)).collect::<Vec<_>>();
        let mut sizes: Vec<(i32, i32, usize)> = vec![];
        for &i in &empty { let a = things[i].area; if !sizes.iter().any(|s| (s.0, s.1) == (a.w, a.h)) { sizes.push((a.w, a.h, i)) } }
        let Some((size, group)) = sizes.iter().map(|s| ((s.0, s.1), like(s.2))).max_by_key(|g| g.1.len()).filter(|g| g.1.len() >= 30) else { return };
        done.push(size);
        let lanes = |v: Vec<i32>| { let mut v = v; v.sort_unstable(); v.dedup_by(|a, b| near(*a, *b)); v };
        let (xs, ys) = (lanes(group.iter().map(|&i| things[i].area.x).collect()), lanes(group.iter().map(|&i| things[i].area.y).collect()));
        // evenly spaced; one that is full, and so not among them, leaves a gap of twice the step
        let step = |v: &[i32]| { let mut g: Vec<i32> = v.windows(2).map(|p| p[1] - p[0]).collect(); g.sort_unstable(); let s = *g.get(g.len() / 2)?; g.iter().all(|d| { let n = (d + s / 2) / s.max(1); n >= 1 && (d - n * s).abs() <= 3 * n }).then_some(s) };
        let (Some(dx), Some(dy)) = (step(&xs), step(&ys)) else { continue };
        let (cols, rows) = ((xs[xs.len() - 1] - xs[0] + dx / 2) / dx + 1, (ys[ys.len() - 1] - ys[0] + dy / 2) / dy + 1);
        if cols < 3 || rows < 3 || (group.len() as i32) * 2 < cols * rows { continue }
        let all = Rect { x: xs[0], y: ys[0], w: cols * dx, h: rows * dy };
        let gone: std::collections::HashSet<usize> = group.into_iter().filter(|&i| blank(&things[i].area)).collect();
        let mut i = 0;
        things.retain(|t| {
            i += 1;
            // the lines between the cells are nothing to click either
            let (mx, my) = (t.area.x + t.area.w / 2, t.area.y + t.area.h / 2);
            let line = t.name.is_empty() && t.area.w.min(t.area.h) < dy / 3 && mx >= all.x && mx < all.x + all.w + dx && my >= all.y && my < all.y + all.h + dy;
            // nor worth a line: cells cut off at the right and at the bottom
            let cut = t.name.is_empty() && t.kind == "box" && ((t.area.x - all.x - all.w).abs() <= 4 && t.area.w < dx && near(t.area.h, size.1) || (t.area.y - all.y - all.h).abs() <= 4 && t.area.h < dy && (near(t.area.w, size.0) || t.area.w < dx)) && blank(&t.area);
            // and cells half under a menu or a picture
            let half = t.name.is_empty() && t.kind == "box" && t.area.w <= dx + 3 && t.area.h <= dy + 3 && all.has(mx, my) && blank(&t.area);
            !gone.contains(&(i - 1)) && !line && !cut && !half
        });
        things.push(Thing { kind: "grid".into(), name: format!("{cols}x{rows}"), area: all, note: String::new(), holds: String::new() });
        in_reading_order(things);
    }
}
/// The middle of a cell of such a grid, counted from 1.
pub fn cell(grid: &Thing, col: i32, row: i32) -> Option<(i32, i32)> {
    let (cols, rows) = grid.name.split_once('x').and_then(|(c, r)| Some((c.parse::<i32>().ok()?, r.parse::<i32>().ok()?))).filter(|_| grid.kind == "grid")?;
    ((1..=cols).contains(&col) && (1..=rows).contains(&row)).then(|| (grid.area.x + (2 * col - 1) * grid.area.w / (2 * cols), grid.area.y + (2 * row - 1) * grid.area.h / (2 * rows)))
}

/// How large one cell of a grid is.
pub fn cell_size(grid: &Thing) -> (i32, i32) {
    let (c, r) = grid.name.split_once('x').and_then(|(c, r)| Some((c.parse::<i32>().ok()?, r.parse::<i32>().ok()?))).unwrap_or((1, 1));
    (grid.area.w / c.max(1), grid.area.h / r.max(1))
}

/// Things with no words read on them get a second look: each is cut out, turned to dark on light by its own colours and
/// enlarged, and all are read at once from one long sheet. This finds a light button's words in a dark window.
pub fn name_the_rest(pic: &image::RgbImage, things: &mut [Thing], unit: f32) {
    use image::imageops::{replace, resize, FilterType::CatmullRom};
    const GAP: u32 = 24;
    let k = if unit < 30.0 { 3 } else { 2 };
    // a lone icon would only be read as made-up letters: words are wider than they are high
    let some: Vec<usize> = (0..things.len()).filter(|&i| { let t = &things[i]; t.name.is_empty() && matches!(t.kind.as_str(), "box" | "icon" | "btn" | "toggle" | "tab") && t.area.w * 2 > t.area.h * 3 && t.area.h as f32 <= unit * 2.6 }).take(60).collect();
    if some.is_empty() { return }
    let mut cuts = vec![];
    for &i in &some {
        let r = &things[i].area;
        let inset = if things[i].kind == "box" { 2 } else { -2 };
        let (x, y) = ((r.x + inset).max(0) as u32, (r.y + inset).max(0) as u32);
        let (w, h) = (((r.w - 2 * inset).max(4) as u32).min(pic.width().saturating_sub(x)), ((r.h - 2 * inset).max(4) as u32).min(pic.height().saturating_sub(y)));
        if w == 0 || h == 0 { cuts.push(image::GrayImage::new(1, 1)); continue }
        let mut cut = image::imageops::grayscale(&image::imageops::crop_imm(pic, x, y, w, h).to_image());
        // stretched so that the commonest grey, its face, is white and what is drawn on it black
        let mut count = [0u32; 256];
        for p in cut.pixels() { count[p.0[0] as usize] += 1 }
        let face = (0..256).max_by_key(|&g| count[g]).unwrap_or(255) as i32;
        let far = cut.pixels().map(|p| (p.0[0] as i32 - face).abs()).max().unwrap_or(1).max(40);
        for p in cut.pixels_mut() { p.0[0] = (255 - (p.0[0] as i32 - face).abs() * 255 / far) as u8 }
        cuts.push(resize(&cut, w * k, h * k, CatmullRom));
    }
    let width = cuts.iter().map(|c| c.width()).max().unwrap_or(1) + 2 * GAP;
    let height = cuts.iter().map(|c| c.height() + GAP).sum::<u32>() + GAP;
    let mut sheet = image::GrayImage::from_pixel(width, height, image::Luma([255]));
    let (mut y, mut at) = (GAP, vec![]);
    for c in &cuts { replace(&mut sheet, c, GAP as i64, y as i64); at.push((y as i32, (y + c.height()) as i32)); y += c.height() + GAP; }
    let Ok(lines) = ocr::read_sheet(&sheet) else { return };
    for (&i, (top, bottom)) in some.iter().zip(at) {
        let words: Vec<&ocr::Word> = lines.iter().flatten().filter(|w| { let y = w.area.y + w.area.h / 2; y >= top && y < bottom && w.sure >= 60.0 }).collect();
        let name = words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ");
        if name.chars().filter(|c| c.is_alphanumeric()).count() >= 2 { things[i].name = name; if things[i].kind == "icon" { things[i].kind = "words".into() } }
    }
}

/// Icons the agent has given a name, one file for each app, so that they are known again in every later session.
/// A line is the name, the size and the print.
pub struct Memory { path: std::path::PathBuf, known: Vec<(String, i32, i32, Vec<u8>)> }
impl Memory {
    pub fn of(app: &str) -> Memory {
        let path = crate::notes::data("icons", app);
        let known = std::fs::read_to_string(&path).unwrap_or_default().lines().filter_map(|l| {
            let f: Vec<&str> = l.split('\t').collect();
            let [name, w, h, print] = f[..] else { return None };
            Some((name.to_string(), w.parse().ok()?, h.parse().ok()?, bytes(print)))
        }).collect();
        Memory { path, known }
    }
    /// The name of what looks like this: nearly the same size, and the closest of those that look the same.
    fn name(&self, r: &Rect, print: &[u8]) -> Option<&str> {
        let near = |a: i32, b: i32| (a - b).abs() <= 2 + a.max(b) / 12;
        self.known.iter().filter(|k| near(k.1, r.w) && near(k.2, r.h)).map(|k| (spots::likeness(&k.3, print), k)).filter(|k| k.0 >= 0.9)
            .max_by(|a, b| a.0.total_cmp(&b.0)).map(|k| k.1.0.as_str())
    }
    pub fn learn(&mut self, name: &str, (w, h, print): (i32, i32, &[u8])) -> std::io::Result<()> {
        let name = name.replace(['\t', '\n'], " ");
        // a new name for something known replaces the old one
        let r = &Rect { x: 0, y: 0, w, h };
        let old = self.name(r, print).map(String::from);
        self.known.retain(|k| k.0 != name && Some(&k.0) != old.as_ref());
        self.known.push((name, r.w, r.h, print.to_vec()));
        std::fs::create_dir_all(self.path.parent().unwrap_or(&self.path))?;
        let text: String = self.known.iter().map(|k| format!("{}\t{}\t{}\t{}\n", k.0, k.1, k.2, hex(&k.3))).collect();
        std::fs::write(&self.path, text)
    }
    /// Puts the names it knows on things that have none.
    pub fn recognise(&self, pic: &image::RgbImage, things: &mut [Thing]) {
        if self.known.is_empty() { return }
        for t in things.iter_mut().filter(|t| t.name.is_empty()) {
            let core = spots::drawing(pic, &t.area);
            if let Some(n) = self.name(&core, &spots::print_of(pic, &core)) { t.name = n.into() }
        }
    }
}

/// What an icon looks like, short enough for a script: "16x14:" and its print.
pub fn looks(pic: &image::RgbImage, unit: f32, (x, y): (i32, i32)) -> Option<String> {
    let on = spots::find(pic, unit).into_iter().filter(|s| s.area.has(x, y)).min_by_key(|s| s.area.w * s.area.h)?;
    let core = spots::drawing(pic, &on.area);
    // a plain face looks like any other
    let print = spots::print_of(pic, &core);
    let (low, high) = (print.iter().min()?, print.iter().max()?);
    (high - low >= 24 && core.w <= 120 && core.h <= 120).then(|| format!("{}x{}:{}", core.w, core.h, hex(&print)))
}
pub fn wide(looks: &str) -> bool { looks.split_once(':').and_then(|(s, _)| s.split_once('x')).and_then(|(w, h)| Some(w.parse::<i32>().ok()? > 2 * h.parse::<i32>().ok()?)).unwrap_or(false) }
/// Every place that looks like that, whatever its brightness.
pub fn like(pic: &image::RgbImage, looks: &str) -> Option<Vec<Rect>> {
    let (size, print) = looks.split_once(':')?;
    let (w, h) = size.split_once('x').and_then(|(w, h)| Some((w.parse::<i32>().ok()?, h.parse::<i32>().ok()?)))?;
    let print = bytes(print);
    if print.len() != 64 { return None }
    let near = |a: i32, b: i32| (a - b).abs() <= 2 + a.max(b) / 12;
    Some(spots::find(pic, spots::unit(pic)).iter().filter_map(|s| {
        let core = spots::drawing(pic, &s.area);
        (near(core.w, w) && near(core.h, h) && spots::likeness(&spots::print_of(pic, &core), &print) >= 0.9).then_some(s.area)
    }).collect())
}
/// The words in the row of a thing, by which it is told from others that look the same: the longest run of them.
pub fn beside(lines: &[Vec<ocr::Word>], thing: &Rect) -> String {
    let (top, bottom) = (thing.y - 4, thing.y + thing.h + 4);
    let mut runs: Vec<String> = vec![];
    for l in lines {
        let mut run: Vec<ocr::Word> = vec![];
        for w in l {
            let y = w.area.y + w.area.h / 2;
            let apart = run.last().is_some_and(|p| w.area.x - p.area.x - p.area.w > w.area.h * 3 / 2);
            if y < top || y > bottom || w.sure < 60.0 || w.area.x < thing.x + thing.w && thing.x < w.area.x + w.area.w || apart { runs.push(ocr::joined(&run)); run.clear() }
            if y >= top && y <= bottom && w.sure >= 60.0 && !(w.area.x < thing.x + thing.w && thing.x < w.area.x + w.area.w) { run.push(w.clone()) }
        }
        runs.push(ocr::joined(&run));
    }
    // a small drawing at either end is read as a sign or two: no word
    let real = |w: &&str| w.chars().filter(|c| c.is_alphanumeric()).count() >= 2;
    let runs = runs.into_iter().map(|r| { let w: Vec<&str> = r.split(' ').collect(); let (a, b) = (w.iter().position(|w| real(&w)), w.iter().rposition(|w| real(&w))); a.zip(b).map(|(a, b)| w[a..=b].join(" ")).unwrap_or_default() });
    runs.map(|r| (r.chars().filter(|c| c.is_alphabetic()).count(), r)).filter(|r| r.0 >= 3).max_by_key(|r| r.0).map(|r| r.1.chars().take(60).collect()).unwrap_or_default()
}

fn hex(b: &[u8]) -> String { b.iter().map(|b| format!("{b:02x}")).collect() }
fn bytes(p: &str) -> Vec<u8> { (0..p.len() / 2).filter_map(|i| u8::from_str_radix(p.get(i * 2..i * 2 + 2)?, 16).ok()).collect() }

/// What `click --seen` needs to find a listed thing again: where it is within the window, and what it looks like.
pub fn save(path: &std::path::Path, things: &[Thing], pic: &image::RgbImage, (dx, dy): (i32, i32)) {
    let text: String = things.iter().map(|t| {
        let r = &t.area;
        let print = hex(&spots::print_of(pic, r));
        let core = spots::drawing(pic, r);
        format!("{}\t{},{},{},{}\t{print}\t{}\t{}\t{}\t{}\n", t.kind, r.x + dx, r.y + dy, r.w, r.h, t.name.replace(['\t', '\n'], " "), core.w, core.h, hex(&spots::print_of(pic, &core)))
    }).collect();
    let _ = std::fs::write(path, text);
}

/// The whole last list, if there is one.
pub fn all(path: &std::path::Path) -> Option<Vec<Thing>> {
    let n = std::fs::read_to_string(path).ok()?.lines().count();
    Some((1..=n).filter_map(|i| recall(path, i).ok()).map(|l| l.0).collect())
}

/// What is gone from the old list, and the places in the new one of what was not there. Something is the same if it has
/// its name, or none, and is within a few pixels; text that only moved, as when a page scrolls, is no news either.
pub fn changes(old: &[Thing], new: &[Thing]) -> (Vec<Thing>, Vec<usize>) {
    let near = |a: &Thing, b: &Thing| (a.area.x - b.area.x).abs() <= 6 && (a.area.y - b.area.y).abs() <= 6 && (a.area.w - b.area.w).abs() <= 12 && (a.area.h - b.area.h).abs() <= 12;
    let mut left: Vec<&Thing> = old.iter().collect();
    let mut fresh = vec![];
    let mut take = |fits: &dyn Fn(&Thing) -> bool| left.iter().position(|o| fits(o)).map(|i| left.remove(i)).is_some();
    let mut rest = vec![];
    for (i, t) in new.iter().enumerate() { if !take(&|o| o.name == t.name && near(o, t)) { rest.push(i) } }
    for i in rest { let t = &new[i]; if t.name.chars().count() < 3 || !take(&|o| o.name == t.name) { fresh.push(i) } }
    // reading is not quite the same twice, and a sign without a name says little: not worth a line when they go
    (left.into_iter().filter(|t| !t.name.is_empty()).cloned().collect(), fresh)
}

/// A listed thing: itself, its print, and the size and print of the drawing on it, by which an icon is remembered.
pub type Listed = (Thing, Vec<u8>, (i32, i32, Vec<u8>));
pub fn recall(path: &std::path::Path, n: usize) -> R<Listed> {
    let gone = |why: String| Fail::new("NOT_LISTED", why).next("run `look --id` on this window, and use a number from it");
    let text = std::fs::read_to_string(path).map_err(|_| gone("nothing has been listed for this window".into()))?;
    let line = n.checked_sub(1).and_then(|n| text.lines().nth(n)).ok_or_else(|| gone(format!("the last list has no #{n}: it ends at #{}", text.lines().count())))?;
    let f: Vec<&str> = line.split('\t').collect();
    let v: Vec<i32> = f.get(1).unwrap_or(&"").split(',').filter_map(|n| n.parse().ok()).collect();
    let print = f.get(2).map(|p| bytes(p)).unwrap_or_default();
    let [x, y, w, h] = v[..] else { return Err(gone("the list could not be read".into())) };
    Ok((Thing { kind: f[0].into(), name: f.get(3).unwrap_or(&"").to_string(), area: Rect { x, y, w, h }, note: String::new(), holds: String::new() }, print,
        (f.get(4).and_then(|n| n.parse().ok()).unwrap_or(w), f.get(5).and_then(|n| n.parse().ok()).unwrap_or(h), f.get(6).map(|p| bytes(p)).unwrap_or_default())))
}

#[cfg(test)]
mod tests {
    use super::*;
    fn r(x: i32, y: i32, w: i32, h: i32) -> Rect { Rect { x, y, w, h } }
    fn word(t: &str, a: Rect) -> ocr::Word { ocr::Word { text: t.into(), area: a, sure: 90.0 } }
    #[test]
    fn empty_cells_become_one_grid() {
        let mut pic = image::RgbImage::from_pixel(700, 400, image::Rgb([255, 255, 255]));
        let mut things: Vec<Thing> = (0..60).map(|i| Thing { kind: "box".into(), name: if i == 7 { "Rent".into() } else { String::new() }, area: r(20 + i % 10 * 60, 100 + i / 10 * 30, 58, 28), note: String::new(), holds: String::new() }).collect();
        things.push(Thing { kind: "box".into(), name: "OK".into(), area: r(20, 20, 58, 28), note: String::new(), holds: String::new() });
        // something in the third cell of the second row that could not be read
        for x in 160..170 { pic.put_pixel(x, 145, image::Rgb([0, 0, 0])) }
        fold_grids(&pic, &mut things);
        let got: Vec<String> = things.iter().map(|t| format!("{} {}", t.kind, t.name)).collect();
        assert_eq!(got, ["box OK", "box Rent", "box ", "grid 10x6"]);
        assert_eq!(cell(&things[3], 1, 1), Some((50, 115)));
        assert_eq!(cell(&things[3], 10, 6), Some((590, 265)));
        assert_eq!(cell(&things[3], 11, 1), None);
    }
    #[test]
    fn what_is_reported_and_what_is_seen_become_one_list() {
        let reported = vec![Thing { kind: "btn".into(), name: "Save".into(), area: r(10, 10, 60, 20), note: String::new(), holds: String::new() },
                            Thing { kind: "toggle".into(), name: String::new(), area: r(80, 10, 60, 20), note: String::new(), holds: String::new() }];
        let seen = [Spot { area: r(20, 13, 30, 12), framed: false }, Spot { area: r(200, 12, 16, 16), framed: false },
                    Spot { area: r(10, 60, 90, 24), framed: true }, Spot { area: r(300, 10, 50, 14), framed: false }];
        let lines = [vec![word("Save", r(20, 13, 30, 12)), word("Bold", r(90, 13, 30, 12))], vec![word("Go", r(30, 65, 20, 12)), word("on", r(55, 65, 20, 12))], vec![word("Note", r(305, 12, 40, 10))]];
        // the last one is a label of the app's own, which is no control
        let got: Vec<String> = merge(reported, &[r(300, 8, 60, 18)], &seen, &lines).iter().map(|t| format!("{} {}", t.kind, t.name)).collect();
        assert_eq!(got, ["btn Save", "toggle Bold", "icon ", "box Go on"]);
    }
    #[test]
    fn only_what_came_and_went_is_told() {
        let t = |n: &str, x, y| Thing { kind: "words".into(), name: n.into(), area: r(x, y, 60, 14), note: String::new(), holds: String::new() };
        let old = [t("Open", 0, 0), t("Untitled", 0, 50), t("Line one", 0, 100), t("", 90, 0)];
        let new = [t("Open", 3, 1), t("Saved", 0, 50), t("Line one", 0, 60), t("", 92, 0), t("", 200, 0)];
        let (gone, came) = changes(&old, &new);
        assert_eq!((gone.iter().map(|t| t.name.as_str()).collect::<Vec<_>>(), came), (vec!["Untitled"], vec![1, 4]));
    }
    #[test]
    fn a_named_icon_is_known_again() {
        let dir = std::env::temp_dir().join(format!("hand-icons-{}", std::process::id()));
        let mut m = Memory { path: dir.join("app"), known: vec![] };
        let pic = image::RgbImage::from_fn(60, 20, |x, y| image::Rgb([if x < 20 { (x * 12) as u8 } else if (x + y) % 8 < 4 { 250 } else { 5 }; 3]));
        let (a, b) = (r(0, 0, 20, 20), r(22, 0, 20, 20));
        for (n, r) in [("Pencil", &a), ("Fill", &b), ("Pen", &a)] { let c = spots::drawing(&pic, r); m.learn(n, (c.w, c.h, &spots::print_of(&pic, &c))).unwrap(); }
        let thing = |a: &Rect| Thing { kind: "icon".into(), name: String::new(), area: *a, note: String::new(), holds: String::new() };
        let mut t = [thing(&a), thing(&b), thing(&r(0, 0, 40, 20))];
        m.recognise(&pic, &mut t);
        let lines = std::fs::read_to_string(dir.join("app")).unwrap().lines().count();
        let _ = std::fs::remove_dir_all(&dir);
        assert_eq!((t[0].name.as_str(), t[1].name.as_str(), t[2].name.as_str(), lines), ("Pen", "Fill", "", 2));
    }
    #[test]
    fn a_listed_thing_is_found_again() {
        let dir = std::env::temp_dir().join(format!("hand-look-{}", std::process::id()));
        let pic = image::RgbImage::from_fn(100, 40, |x, _| image::Rgb([x as u8 * 2; 3]));
        let t = Thing { kind: "box".into(), name: "Go\ton".into(), area: r(-4, 5, 30, 20), note: String::new(), holds: String::new() };
        save(&dir, std::slice::from_ref(&t), &pic, (0, 0));
        let (back, print, _) = recall(&dir, 1).unwrap_or_else(|e| panic!("{}", e.code));
        let none = [recall(&dir, 0), recall(&dir, 2)].iter().all(|r| r.is_err());
        let _ = std::fs::remove_file(&dir);
        assert!(back.name == "Go on" && back.area == t.area && spots::alike(&print, &spots::print_of(&pic, &t.area)) && none);
    }
}
