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

pub fn installed() -> bool { crate::on_path("tesseract") }

/// Every line of text in the picture, in the picture's own pixels.
pub fn read(pic: &image::RgbImage, languages: &str) -> R<Vec<Vec<Word>>> {
    // it was made for scanned pages: letters of an ordinary screen are too small for it
    let k = match pic.width().max(pic.height()) { 0..=500 => 3, 501..=2199 => 2, _ => 1 };
    read_at(pic, languages, k)
}

fn read_at(pic: &image::RgbImage, languages: &str, k: u32) -> R<Vec<Vec<Word>>> {
    if !installed() {
        return Err(Fail::new("NO_TESSERACT", "reading text off the screen needs the program `tesseract`, which is not installed")
            .next("ask the user to install it: sudo apt install tesseract-ocr").next("or look at the picture yourself with `shot`"));
    }
    let fail = |why: String| Fail::new("TEXT_NOT_READ", "tesseract could not read the picture").found(why)
        .next("for another language the user installs tesseract-ocr-LANG, then pass --lang LANG; `tesseract --list-langs` shows what is there");
    let big = if k == 1 { None } else { Some(image::imageops::resize(pic, pic.width() * k, pic.height() * k, image::imageops::FilterType::CatmullRom)) };
    let pic = big.as_ref().unwrap_or(pic);
    let mut data = format!("P6 {} {} 255\n", pic.width(), pic.height()).into_bytes();
    data.extend_from_slice(pic.as_raw());
    // 11: text wherever it is found, as on a screen, and not the columns of a page
    let mut child = Command::new("tesseract").args(["stdin", "stdout", "--psm", "11", "-l", languages, "tsv"])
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
    let mut lines = lines_of(&tsv.join().unwrap_or_default());
    for a in lines.iter_mut().flatten().map(|w| &mut w.area) { let k = k as i32; *a = Rect { x: a.x / k, y: a.y / k, w: a.w / k, h: a.h / k }; }
    Ok(lines)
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
    use super::*;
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
