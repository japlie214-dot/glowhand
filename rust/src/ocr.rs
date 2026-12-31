//! Reading text off the screen with the `tesseract` program, for canvases, pictures and apps whose controls cannot
//! be read. Optional: nothing else needs it. The line grouping comes from the recorder in conux, glowhand's predecessor.
use crate::error::{Fail, R};
use crate::x::Rect;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

const LIMIT: Duration = Duration::from_secs(45);
/// Tesseract's own confidence, out of 100, under which a word is more likely a picture than text.
const SURE: f32 = 35.0;

#[derive(Clone, Debug, PartialEq)]
pub struct Word { pub text: String, pub area: Rect, pub sure: f32 }

/// Words in reading order, one list a line, from Tesseract's table.
fn lines_of(tsv: &str) -> Vec<Vec<Word>> {
    let mut out: Vec<(Vec<&str>, Vec<Word>)> = vec![];
    for row in tsv.lines().skip(1) {
        let f: Vec<&str> = row.split('\t').collect();
        // level, page, block, paragraph, line, word, left, top, width, height, confidence, text
        if f.len() < 12 || f[0] != "5" || f[11].trim().is_empty() { continue }
        let n = |i: usize| f[i].parse::<i32>().unwrap_or(0);
        let word = Word { text: f[11].trim().into(), area: Rect { x: n(6), y: n(7), w: n(8), h: n(9) }, sure: f[10].parse().unwrap_or(0.0) };
        if word.sure < SURE { continue }
        match out.last_mut() { Some((line, words)) if line[..] == f[1..5] => words.push(word), _ => out.push((f[1..5].to_vec(), vec![word])) }
    }
    out.into_iter().map(|l| l.1).collect()
}

pub fn joined(words: &[Word]) -> String { words.iter().map(|w| w.text.as_str()).collect::<Vec<_>>().join(" ") }

pub fn around(words: &[Word]) -> Rect {
    let (l, t) = (words.iter().map(|w| w.area.x).min().unwrap_or(0), words.iter().map(|w| w.area.y).min().unwrap_or(0));
    let (r, b) = (words.iter().map(|w| w.area.x + w.area.w).max().unwrap_or(0), words.iter().map(|w| w.area.y + w.area.h).max().unwrap_or(0));
    Rect { x: l, y: t, w: r - l, h: b - t }
}

/// The fewest neighbouring words of a line that hold `wanted`, so that the point to click is on them.
pub fn matching<'a>(words: &'a [Word], wanted: &str) -> Option<&'a [Word]> {
    let wanted = wanted.to_lowercase();
    (1..=words.len()).find_map(|n| words.windows(n).find(|w| joined(w).to_lowercase().contains(&wanted)))
}

/// Where some letters of these words are, when they are not all of them: worked out from how wide the letters are.
pub fn part_of(words: &[Word], wanted: &str) -> Rect {
    let (all, r) = (joined(words).to_lowercase(), around(words));
    let Some(i) = all.find(&wanted.to_lowercase()) else { return r };
    let (n, from) = (all.chars().count().max(1) as f64, all[..i].chars().count() as f64);
    let one = f64::from(r.w) / n;
    Rect { x: r.x + (from * one).round() as i32, w: (wanted.chars().count() as f64 * one).round() as i32, ..r }
}

/// The picture in grey, light on the whole: a dark theme's light letters on a dark ground are turned round, as
/// Tesseract reads dark letters on light best. Measured on the test app and a paragraph in Adwaita and Adwaita-dark.
fn light_grey(pic: &image::RgbImage) -> (Vec<u8>, bool) {
    let mut grey: Vec<u8> = pic.pixels().map(|p| ((u32::from(p[0]) * 3 + u32::from(p[1]) * 6 + u32::from(p[2])) / 10) as u8).collect();
    let mean = grey.iter().map(|&v| u64::from(v)).sum::<u64>() / grey.len().max(1) as u64;
    if mean < 128 { for v in &mut grey { *v = 255 - *v } }
    (grey, mean < 128)
}

pub fn installed() -> bool { crate::on_path("tesseract") }

fn scale(pic: &image::RgbImage) -> u32 { match pic.width().max(pic.height()) { 0..=500 => 3, 501..=2199 => 2, _ => 1 } }

/// Every line of text in the picture, in the picture's own pixels.
pub fn read(pic: &image::RgbImage, languages: &str) -> R<Vec<Vec<Word>>> {
    // it was made for scanned pages: letters of an ordinary screen are too small for it
    in_strips(pic, languages, scale(pic), strips(pic))
}

/// In how many strips a picture is read side by side. Measured on 49 windows: from 800 points high two or three take 35 to
/// 50 % less time and lose hardly a word; a smaller window gains little and loses more, and a fourth strip gains nothing.
fn strips(pic: &image::RgbImage) -> u32 {
    let cores = std::thread::available_parallelism().map_or(1, |n| n.get() as u32);
    (pic.height() / 400).clamp(1, (cores / 3).clamp(1, 3))
}

/// They overlap, so that no line is only seen cut: each belongs to the strip its middle is in.
fn in_strips(pic: &image::RgbImage, languages: &str, k: u32, n: u32) -> R<Vec<Vec<Word>>> {
    const LAP: u32 = 36;
    if n < 2 { return read_at(pic, languages, k) }
    let h = pic.height();
    let parts: Vec<R<Vec<Vec<Word>>>> = std::thread::scope(|s| (0..n).map(|i| s.spawn(move || {
        let (from, to) = (h * i / n, h * (i + 1) / n);
        let top = from.saturating_sub(LAP);
        let cut = image::imageops::crop_imm(pic, 0, top, pic.width(), (to + LAP).min(h) - top).to_image();
        let mut lines = read_at(&cut, languages, k)?;
        for w in lines.iter_mut().flatten() { w.area.y += top as i32 }
        lines.retain(|l| { let r = around(l); (from as i32..to as i32).contains(&(r.y + r.h / 2)) });
        Ok(lines)
    })).collect::<Vec<_>>().into_iter().map(|t| t.join().unwrap_or_else(|_| Err(Fail::new("TEXT_NOT_READ", "a reading thread failed")))).collect());
    Ok(parts.into_iter().collect::<R<Vec<_>>>()?.into_iter().flatten().collect())
}

fn read_at(pic: &image::RgbImage, languages: &str, k: u32) -> R<Vec<Vec<Word>>> {
    if !installed() {
        return Err(Fail::new("NO_TESSERACT", "reading text off the screen needs the program `tesseract`, which is not installed")
            .next("ask the user to install it: sudo apt install tesseract-ocr").next("or look at the picture yourself with `shot`"));
    }
    let fail = |why: String| Fail::new("TEXT_NOT_READ", "tesseract could not read the picture").found(why)
        .next("for another language the user installs tesseract-ocr-LANG, then pass --lang LANG; `tesseract --list-langs` shows what is there");
        // The usual threshold on a smoothly enlarged picture reads light text on a coloured selection, such as a chosen
    // file's name; Sauvola, which thresholds each part by itself, on a sharply enlarged one reads a light theme's small
    // and greyed-out buttons. A dark theme, turned light, needs only the first kind, sharp. Each is also read at its
    // own size: enlarging loses words in a frame, such as a button's or a check box's. All run at once and the surer
    // reading of each line stays. Measured on Thunar, the test app, a paragraph and the form in Tk and GTK3.
    let (_, was_dark) = light_grey(pic);
    let passes = passes(was_dark, k);
    let found: Vec<R<String>> = std::thread::scope(|s| passes.iter().map(|&(filter, threshold, k)| s.spawn(move || {
        let big = if k == 1 { None } else { Some(image::imageops::resize(pic, pic.width() * k, pic.height() * k, filter)) };
        let pic = big.as_ref().unwrap_or(pic);
        let mut data = format!("P5 {} {} 255\n", pic.width(), pic.height()).into_bytes();
        data.extend_from_slice(&light_grey(pic).0);
        tesseract(&data, threshold, languages)
    })).collect::<Vec<_>>().into_iter().map(|h| h.join().unwrap_or_else(|_| Err(fail("a reading thread failed".into())))).collect());
    let mut lines: Vec<Vec<Word>> = vec![];
    for (tsv, &(_, _, k)) in found.into_iter().zip(&passes) {
        let mut more = lines_of(&tsv?);
        for a in more.iter_mut().flatten().map(|w| &mut w.area) { let k = k as i32; *a = Rect { x: a.x / k, y: a.y / k, w: a.w / k, h: a.h / k }; }
        add_lines(&mut lines, more);
    }
    Ok(lines)
}

/// Dark words on white, already enlarged, one under the other.
pub fn read_sheet(sheet: &image::GrayImage) -> R<Vec<Vec<Word>>> {
    let mut data = format!("P5 {} {} 255\n", sheet.width(), sheet.height()).into_bytes();
    data.extend_from_slice(sheet.as_raw());
    tesseract(&data, "thresholding_method=0", "eng").map(|t| lines_of(&t))
}

/// How a picture is read: each pass is a way to enlarge, a threshold and how many times, all run at once and merged.
fn passes(dark: bool, k: u32) -> Vec<(image::imageops::FilterType, &'static str, u32)> {
    use image::imageops::FilterType::{CatmullRom, Triangle};
    let mut p = if dark { vec![(CatmullRom, "thresholding_method=0", k)] } else { vec![(Triangle, "thresholding_method=0", k), (CatmullRom, "thresholding_method=2", k)] };
    if k > 1 { p.push((CatmullRom, "thresholding_method=0", 1)); }
    p
}

/// Puts the lines of another reading in: where they overlap a line already there, the surer of the two stays.
fn add_lines(lines: &mut Vec<Vec<Word>>, more: Vec<Vec<Word>>) {
    let overlaps = |a: &Rect, b: &Rect| a.x < b.x + b.w && b.x < a.x + a.w && a.y < b.y + b.h && b.y < a.y + a.h;
    let sure = |l: &[Word]| l.iter().map(|w| w.sure * w.text.chars().count() as f32).sum::<f32>() / l.iter().map(|w| w.text.chars().count()).sum::<usize>().max(1) as f32;
    for l in more {
        let r = around(&l);
        let clash: Vec<usize> = (0..lines.len()).filter(|&i| overlaps(&around(&lines[i]), &r)).collect();
        if clash.iter().all(|&i| sure(&lines[i]) < sure(&l)) {
            for &i in clash.iter().rev() { lines.remove(i); }
            lines.push(l);
        }
    }
}

/// One run of tesseract over a greyscale picture: its table of words.
fn tesseract(data: &[u8], threshold: &str, languages: &str) -> R<String> {
    let fail = |why: String| Fail::new("TEXT_NOT_READ", "tesseract could not read the picture").found(why)
        .next("for another language the user installs tesseract-ocr-LANG, then pass --lang LANG; `tesseract --list-langs` shows what is there");
    let data = data.to_vec();
    // 11: text wherever it is found, as on a screen, and not the columns of a page
    // One thread: its helpers spin while they wait. Twelve at once took 30 s with them and 0.7 s without, one alone
    // 0.23 and 0.25 s, with the same words
    let mut child = Command::new("tesseract").env("OMP_THREAD_LIMIT", "1").args(["stdin", "stdout", "--psm", "11", "-c", threshold, "-l", languages, "tsv"])
        .stdin(Stdio::piped()).stdout(Stdio::piped()).stderr(Stdio::piped()).spawn().map_err(|e| fail(e.to_string()))?;
    let (mut to, mut from, mut errors) = (child.stdin.take().unwrap(), child.stdout.take().unwrap(), child.stderr.take().unwrap());
    let sent = std::thread::spawn(move || {
        // it stops reading when it finds something wrong, which must not end this program before it can say so
        unsafe { let mut pipe: libc::sigset_t = std::mem::zeroed(); libc::sigemptyset(&mut pipe); libc::sigaddset(&mut pipe, libc::SIGPIPE); libc::pthread_sigmask(libc::SIG_BLOCK, &pipe, std::ptr::null_mut()); }
        let _ = to.write_all(&data);
    });
    let tsv = std::thread::spawn(move || { let mut t = String::new(); let _ = from.read_to_string(&mut t); t });
    let said = std::thread::spawn(move || { let mut t = String::new(); let _ = errors.read_to_string(&mut t); t });
    let start = Instant::now();
    let status = loop {
        if let Some(s) = child.try_wait().map_err(|e| fail(e.to_string()))? { break s }
        if start.elapsed() > LIMIT {
            let _ = child.kill(); let _ = child.wait();
            return Err(fail(format!("it took longer than {} s", LIMIT.as_secs())).next("read a smaller part with --region"));
        }
        std::thread::sleep(Duration::from_millis(10));
    };
    let _ = sent.join();
    if !status.success() { return Err(fail(said.join().unwrap_or_default().trim().to_string())) }
    Ok(tsv.join().unwrap_or_default())
}

/// Every part of a picture three times as big, four at a time: a second look, slower, that finds small print such as
/// file names under icons (and misses some of what `read` finds).
pub fn read_closely(pic: &image::RgbImage, languages: &str) -> R<Vec<Vec<Word>>> {
    let (w, h, side, step) = (pic.width(), pic.height(), 900, 700); // parts overlap, so that no line is only seen cut
    let starts = |len: u32| (0..).map(|i| i * step).take_while(move |&p| p == 0 || p + side - step < len).collect::<Vec<u32>>();
    let parts: Vec<(u32, u32)> = starts(h).into_iter().flat_map(|y| starts(w).into_iter().map(move |x| (x, y))).collect();
    let mut out: Vec<Vec<Word>> = vec![];
    for four in parts.chunks(4) {
        let found: Vec<_> = std::thread::scope(|s| four.iter().map(|&(x, y)| s.spawn(move || {
            let cut = image::imageops::crop_imm(pic, x, y, side.min(w - x), side.min(h - y)).to_image();
            read_at(&cut, languages, 3).map(|mut l| { for a in l.iter_mut().flatten().map(|v| &mut v.area) { a.x += x as i32; a.y += y as i32; } l })
        })).collect::<Vec<_>>().into_iter().map(|t| t.join()).collect());
        for lines in found.into_iter().flatten() {
            for l in lines? {
                let r = around(&l);
                // seen in two parts: the longer reading stays
                match out.iter_mut().find(|o| { let q = around(o); (q.y - r.y).abs() < 6 && q.x < r.x + r.w && r.x < q.x + q.w }) { Some(o) => if joined(&l).len() > joined(o).len() { *o = l }, None => out.push(l) }
            }
        }
    }
    Ok(out)
}

#[cfg(test)]
mod tests {
    /// Two forms whose framed words were lost when they were only read enlarged: a small dark Tk one, a light GTK3 one.
    #[test]
    fn words_in_frames_are_read_and_placed() {
        if !installed() { return }
        for (png, order) in [(&include_bytes!("../../tests/dark_form.png")[..], ["Name", "Subscribe", "Save draft"]), (&include_bytes!("../../tests/light_form.png")[..], ["Save draft", "Name", "Subscribe"])] {
            let pic = image::load_from_memory(png).unwrap().to_rgb8();
            let Ok(lines) = read(&pic, "eng") else { panic!("the picture was not read") };
            let y = order.map(|w| lines.iter().find_map(|l| matching(l, w)).map(|m| around(m).y).unwrap_or_else(|| panic!("{w} was not read")));
            assert!(y[0] < y[1] && y[1] < y[2] && y[2] < pic.height() as i32, "{order:?} at {y:?}");
        }
    }

    #[test]
    fn the_surer_of_two_overlapping_readings_stays() {
        let w = |t: &str, x, sure| super::Word { text: t.into(), area: crate::x::Rect { x, y: 0, w: 40, h: 10 }, sure };
        let mut lines = vec![vec![w("yf", 0, 40.0)], vec![w("Load", 200, 90.0)]];
        super::add_lines(&mut lines, vec![vec![w("City", 10, 92.0)], vec![w("Lood", 205, 50.0)], vec![w("idle", 400, 80.0)]]);
        let texts: Vec<_> = lines.iter().map(|l| super::joined(l)).collect();
        assert_eq!(texts, ["Load", "City", "idle"]);
    }
    #[test]
    fn dark_pictures_are_turned_light() {
        let dark = image::RgbImage::from_fn(4, 1, |x, _| if x == 0 { image::Rgb([250, 250, 250]) } else { image::Rgb([20, 20, 20]) });
        assert_eq!(super::light_grey(&dark), (vec![5, 235, 235, 235], true));
        let light = image::RgbImage::from_pixel(2, 1, image::Rgb([220, 200, 180]));
        assert_eq!(super::light_grey(&light), (vec![204, 204], false));
    }
    use super::*;
    /// READS=FOLDER cargo test --release strips_scoreboard -- --nocapture: time and words, whole and in strips, of its pictures.
    #[test]
    fn strips_scoreboard() {
        let Ok(dir) = std::env::var("READS") else { return };
        let mut files: Vec<_> = std::fs::read_dir(dir).unwrap().filter_map(|f| f.ok().map(|f| f.path())).filter(|f| f.extension().is_some_and(|e| e == "png")).collect();
        files.sort();
        let mut sum = [[0f64; 3]; 4];
        for f in &files {
            let pic = image::open(f).unwrap().to_rgb8();
            let k = scale(&pic);
            let words = |l: &[Vec<Word>]| { let mut w: Vec<String> = l.iter().flatten().filter(|w| w.sure >= 60.0).map(|w| w.text.clone()).collect(); w.sort(); w };
            let mut whole = vec![];
            let mut line = format!("{:32} {}x{} k{k}", f.file_name().unwrap().to_string_lossy(), pic.width(), pic.height());
            for (i, n) in [1, 2, 3, 4].into_iter().enumerate() {
                let t = Instant::now();
                let w = words(&in_strips(&pic, "eng", k, n).ok().unwrap());
                let ms = t.elapsed().as_millis() as f64;
                if n == 1 { whole = w.clone(); }
                let mut left = whole.clone();
                let extra = w.iter().filter(|w| match left.iter().position(|l| l == *w) { Some(i) => { left.remove(i); false } None => true }).count();
                line += &format!("  {n}: {ms:.0} ms -{} +{extra}", left.len());
                sum[i][0] += ms; sum[i][1] += left.len() as f64; sum[i][2] += extra as f64;
            }
            println!("{line}  would take {}", strips(&pic));
        }
        println!("{files} pictures, whole / 2 / 3 / 4: {sum:?}", files = files.len());
    }
    const TSV: &str = "level\tpage_num\tblock_num\tpar_num\tline_num\tword_num\tleft\ttop\twidth\theight\tconf\ttext\n\
        4\t1\t1\t1\t1\t0\t10\t10\t90\t12\t-1\t\n5\t1\t1\t1\t1\t1\t10\t10\t40\t12\t96.5\tSave\n5\t1\t1\t1\t1\t2\t55\t9\t20\t14\t91\tas\n\
        5\t1\t1\t1\t1\t3\t80\t10\t5\t5\t3\t~~\n5\t1\t2\t1\t1\t1\t10\t40\t60\t12\t90\tCancel\n";
    #[test]
    fn words_become_lines_and_noise_is_dropped() {
        let lines = lines_of(TSV);
        assert_eq!(lines.iter().map(|l| joined(l)).collect::<Vec<_>>(), ["Save as", "Cancel"]);
        assert_eq!(around(&lines[0]), Rect { x: 10, y: 9, w: 65, h: 14 });
    }
    #[test]
    fn a_match_is_only_the_words_asked_for() {
        let line = &lines_of(TSV)[0];
        assert_eq!(matching(line, "AS").map(around), Some(Rect { x: 55, y: 9, w: 20, h: 14 }));
        assert_eq!(matching(line, "save as").map(|w| w.len()), Some(2));
        assert!(matching(line, "open").is_none());
    }
}
