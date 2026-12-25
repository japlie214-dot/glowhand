//! Reads the sheets of a spreadsheet file (.xlsx, .xlsm, .ods) as rows of text, for `hand task`: values as they are stored, days as
//! 2026-12-31. Nothing in the file is run, and what it does not hold is said to be missing, not taken for empty.
use crate::error::{Fail, R};
use std::collections::HashMap;
use std::io::Read;

/// Begins what is no value: alone it is a formula whose result is not in the file, and before "#REF!" and its like a formula that
/// went wrong. No text in a file begins with it, as XML has no such letter.
pub const NO_VALUE: &str = "\0";
/// Of one part of the file once it is unpacked, and rows and columns of a sheet: more than any table worked through a row at a time.
const MOST: u64 = 200_000_000;
const ROWS: usize = 200_000;
const COLUMNS: usize = 16_384;

/// What all sheets together may take, in cells and in bytes of text. A small file can say that a cell stands there a billion times, so
/// everything is counted before it is written out, and nothing more is read once it is used up.
struct Room { cells: usize, bytes: usize, full: bool }
impl Room {
    fn new() -> Room { Room { cells: 3_000_000, bytes: 150_000_000, full: false } }
    fn take(&mut self, cells: usize, bytes: usize) -> bool {
        match (self.cells.checked_sub(cells), self.bytes.checked_sub(bytes)) { (Some(c), Some(b)) if !self.full => { (self.cells, self.bytes) = (c, b); true } _ => { self.full = true; false } }
    }
}

pub struct Sheet { pub name: String, pub rows: Vec<Row> }
#[derive(Default, Clone, PartialEq, Debug)]
pub struct Row { pub cells: Vec<String>, pub hidden: bool }

fn bad(what: impl Into<String>) -> Fail { Fail::new("BAD_TABLE", what).next("save it as CSV in the spreadsheet program, and use that") }

pub fn is_one(raw: &[u8]) -> bool { raw.starts_with(b"PK\x03\x04") || raw.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) }

/// The sheets that are not hidden, in their order.
pub fn read(raw: &[u8]) -> R<Vec<Sheet>> {
    // the old container: .xls, or any newer file with a password
    if raw.starts_with(&[0xd0, 0xcf, 0x11, 0xe0]) { return Err(bad("this spreadsheet has the old .xls form or a password, and cannot be read")) }
    let z = Zip::open(raw).ok_or_else(|| bad("this spreadsheet file is damaged or cut off"))?;
    if z.text("META-INF/manifest.xml").is_some_and(|m| m.contains("encryption-data")) { return Err(bad("this spreadsheet has a password, and cannot be read")) }
    let mut room = Room::new();
    let sheets = if let Some(c) = z.text("content.xml") { ods(&c, &mut room) } else { xlsx(&z, &mut room) }.ok_or_else(|| bad("this is not a spreadsheet that can be read: .xlsx, .ods and CSV can"))?;
    if room.full || sheets.iter().any(|s| s.rows.len() >= ROWS) { return Err(Fail::new("BAD_TABLE", format!("the sheets hold more than can be worked through: {ROWS} rows, or 3 million cells")).next("make a table of its own with the rows and columns that are needed")) }
    Ok(sheets)
}

// ---- the container

struct Zip<'a> { raw: &'a [u8], parts: HashMap<String, (u16, usize, usize)> }
fn le(b: &[u8], at: usize, n: usize) -> Option<usize> { Some(b.get(at..at.checked_add(n)?)?.iter().rev().fold(0, |v, b| v << 8 | *b as usize)) }
impl<'a> Zip<'a> {
    fn open(raw: &'a [u8]) -> Option<Zip<'a>> {
        // the list of parts is at the end, before a comment of at most 64 kB
        let end = (raw.len().saturating_sub(66_000)..raw.len().saturating_sub(21)).rev().find(|&i| raw[i..].starts_with(b"PK\x05\x06"))?;
        let (count, mut at) = (le(raw, end + 10, 2)?, le(raw, end + 16, 4)?);
        let mut parts = HashMap::new();
        for _ in 0..count {
            if !raw.get(at..)?.starts_with(b"PK\x01\x02") { return None }
            let (names, extra, comment) = (le(raw, at + 28, 2)?, le(raw, at + 30, 2)?, le(raw, at + 32, 2)?);
            let name = String::from_utf8_lossy(raw.get(at + 46..at + 46 + names)?).replace('\\', "/");
            parts.insert(name, (le(raw, at + 10, 2)? as u16, le(raw, at + 20, 4)?, le(raw, at + 42, 4)?));
            at += 46 + names + extra + comment;
        }
        Some(Zip { raw, parts })
    }
    fn text(&self, name: &str) -> Option<String> {
        let &(how, size, at) = self.parts.get(name).or_else(|| self.parts.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|p| p.1))?;
        let start = at + 30 + le(self.raw, at + 26, 2)? + le(self.raw, at + 28, 2)?;
        let packed = self.raw.get(start..start.checked_add(size)?)?;
        let mut out = vec![];
        match how {
            0 => out.extend_from_slice(packed),
            8 => { flate2::read::DeflateDecoder::new(packed).take(MOST + 1).read_to_end(&mut out).ok()?; }
            _ => return None,
        }
        if out.len() as u64 > MOST { return None }
        if let [0xff, 0xfe, rest @ ..] = &out[..] { return Some(String::from_utf16_lossy(&rest.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect::<Vec<_>>())) }
        Some(String::from_utf8(out).unwrap_or_else(|e| String::from_utf8_lossy(e.as_bytes()).into_owned()))
    }
}

// ---- its XML

enum Bit<'a> { Open(&'a str, &'a str, bool), Close(&'a str), Text(String) }
/// The name without what stands before a colon: programs choose that freely.
fn local(n: &str) -> &str { n.rsplit(':').next().unwrap_or(n) }
fn bits(x: &str) -> impl Iterator<Item = Bit<'_>> {
    let mut rest = x;
    std::iter::from_fn(move || loop {
        if rest.is_empty() { return None }
        if !rest.starts_with('<') { let n = rest.find('<').unwrap_or(rest.len()); let t = plain(&rest[..n]); rest = &rest[n..]; return Some(Bit::Text(t)) }
        if let Some(r) = rest.strip_prefix("<![CDATA[") { let n = r.find("]]>")?; rest = &r[n + 3..]; return Some(Bit::Text(r[..n].into())) }
        if let Some(r) = rest.strip_prefix("<!--") { rest = &r[r.find("-->")? + 3..]; continue }
        // a > may stand in an attribute
        let mut quote = None;
        let n = rest.bytes().position(|b| match (quote, b) { (None, b'"' | b'\'') => { quote = Some(b); false } (Some(q), b) if q == b => { quote = None; false } (None, b'>') => true, _ => false })?;
        let tag = &rest[1..n];
        rest = &rest[n + 1..];
        if tag.starts_with(['?', '!']) { continue }
        if let Some(t) = tag.strip_prefix('/') { return Some(Bit::Close(local(t.trim()))) }
        let (tag, alone) = match tag.strip_suffix('/') { Some(t) => (t, true), None => (tag, false) };
        let (name, more) = tag.split_once(|c: char| c.is_whitespace()).unwrap_or((tag, ""));
        return Some(Bit::Open(local(name), more, alone));
    })
}
fn plain(s: &str) -> String {
    if !s.contains('&') { return s.into() }
    let (mut out, mut rest) = (String::new(), s);
    while let Some(i) = rest.find('&') {
        out += &rest[..i];
        rest = &rest[i..];
        let Some(n) = rest.find(';').filter(|n| *n < 12) else { out.push('&'); rest = &rest[1..]; continue };
        let one = match &rest[1..n] {
            "amp" => Some('&'), "lt" => Some('<'), "gt" => Some('>'), "quot" => Some('"'), "apos" => Some('\''),
            e => e.strip_prefix("#x").map(|h| u32::from_str_radix(h, 16)).or_else(|| e.strip_prefix('#').map(str::parse)).and_then(Result::ok).and_then(char::from_u32).filter(|c| *c != '\0'),
        };
        match one { Some(c) => out.push(c), None => out += &rest[..=n] }
        rest = &rest[n + 1..];
    }
    out + rest
}
/// An attribute by its name; with a colon in WANT the whole name has to fit.
fn attr(attrs: &str, want: &str) -> Option<String> {
    let mut rest = attrs;
    loop {
        let (name, after) = rest.split_once('=')?;
        let after = after.trim_start();
        let q = after.chars().next().filter(|c| matches!(c, '"' | '\''))?;
        let (value, next) = after[1..].split_once(q)?;
        let name = name.trim();
        if name == want || !want.contains(':') && local(name) == want { return Some(plain(value)) }
        rest = next;
    }
}
fn count(attrs: &str, want: &str) -> usize { attr(attrs, want).and_then(|n| n.parse().ok()).unwrap_or(1).max(1) }

// ---- .xlsx

#[derive(Clone, Copy, PartialEq)]
enum Look { Plain, Day, DayTime, Time, Zeros(usize) }

/// What a number stands for, by the way it is shown.
fn look_of(id: usize, own: Option<&String>) -> Look {
    let Some(code) = own else { return match id { 14..=17 | 27..=31 | 34..=36 | 50..=54 | 57 | 58 => Look::Day, 22 => Look::DayTime, 18..=21 | 32 | 33 | 45..=47 | 55 | 56 => Look::Time, _ => Look::Plain } };
    if !code.is_empty() && code.bytes().all(|b| b == b'0') { return if code.len() > 1 { Look::Zeros(code.len()) } else { Look::Plain } }
    // what is in quotes, in brackets or after a backslash is no part of the pattern
    let (mut quoted, mut inside, mut skip, mut bare) = (false, false, false, String::new());
    for c in code.split(';').next().unwrap_or("").to_lowercase().chars() {
        if std::mem::take(&mut skip) { continue }
        match c { '"' => quoted = !quoted, _ if quoted => {}, '[' => inside = true, ']' => inside = false, 'h' | 's' if inside => bare.push(c), _ if inside => {}, '\\' | '_' | '*' => skip = true, _ => bare.push(c) }
    }
    // a # is only for numbers, and so is a 0 but for parts of a second
    if bare.contains("general") || bare.contains('#') || bare.contains('0') && !bare.contains('s') { return Look::Plain }
    let (time, day) = (bare.contains(['h', 's']), bare.contains(['y', 'd']) || bare.contains('m') && !bare.contains(['h', 's']));
    match (day, time) { (true, true) => Look::DayTime, (true, false) => Look::Day, (false, true) => Look::Time, _ => Look::Plain }
}

fn clock(day: f64) -> String {
    let s = (day.fract() * 86_400.0).round() as u64;
    if s % 60 == 0 { format!("{:02}:{:02}", s / 3600, s / 60 % 60) } else { format!("{:02}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60) }
}
/// The day with this number, counted as spreadsheets do. They hold 1900 for a leap year, so the first 59 are one off.
fn day(n: f64, from_1904: bool) -> Option<String> {
    let n = n.floor() as i64;
    if !(1..=2_958_465).contains(&n) && !(from_1904 && n == 0) || !from_1904 && n == 60 { return None }
    let z = if from_1904 { n + 1462 } else if n < 60 { n + 1 } else { n } - 25_569 + 719_468;
    let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let m = if mp < 10 { mp + 3 } else { mp - 9 };
    Some(format!("{:04}-{m:02}-{:02}", yoe + era * 400 + i64::from(m <= 2), doy - (153 * mp + 2) / 5 + 1))
}
/// A number with the 15 digits a spreadsheet shows at most: 0.1 + 0.2 is stored as 0.30000000000000004.
fn number(v: &str) -> String { v.trim().parse::<f64>().ok().filter(|n| n.is_finite()).and_then(|n| format!("{n:.14e}").parse::<f64>().ok()).map_or_else(|| v.trim().into(), |n| format!("{n}")) }
fn shown(v: &str, look: Look, from_1904: bool) -> String {
    let Ok(n) = v.trim().parse::<f64>() else { return v.trim().into() };
    // half a second is lost in the last digits of a time
    let n5 = (n * 86_400.0).round() / 86_400.0;
    match look {
        Look::Day => day(n, from_1904),
        Look::DayTime => day(n5, from_1904).map(|d| format!("{d} {}", clock(n5))),
        Look::Time if (0.0..1.0).contains(&n5) => Some(clock(n5)),
        Look::Zeros(w) if n >= 0.0 && n.fract() == 0.0 => Some(format!("{n:0w$}")),
        _ => None,
    }.unwrap_or_else(|| number(v))
}

fn beside(base: &str, to: &str) -> String {
    let whole = match to.strip_prefix('/') { Some(t) => t.to_string(), None => format!("{}/{to}", base.rsplit_once('/').map_or("", |b| b.0)) };
    let mut parts: Vec<&str> = vec![];
    for p in whole.split('/') { match p { "" | "." => {} ".." => { parts.pop(); } p => parts.push(p) } }
    parts.join("/")
}
/// What a part points to: by the name it uses, the kind of thing and the part.
fn links(z: &Zip, of: &str) -> Vec<(String, String, String)> {
    let (dir, file) = of.rsplit_once('/').unwrap_or(("", of));
    let list = z.text(&format!("{dir}{}_rels/{file}.rels", if dir.is_empty() { "" } else { "/" })).unwrap_or_default();
    bits(&list).filter_map(|b| match b { Bit::Open("Relationship", a, _) => Some((attr(a, "Id")?, local(attr(a, "Type")?.rsplit('/').next()?).to_string(), beside(of, &attr(a, "Target")?))), _ => None }).collect()
}

fn xlsx(z: &Zip, room: &mut Room) -> Option<Vec<Sheet>> {
    let book = links(z, "").into_iter().find(|l| l.1 == "officeDocument").map_or_else(|| "xl/workbook.xml".into(), |l| l.2);
    let (index, to) = (z.text(&book)?, links(z, &book));
    let part = |kind: &str| to.iter().find(|l| l.1 == kind).and_then(|l| z.text(&l.2)).unwrap_or_default();
    let words = shared(&part("sharedStrings"));
    let looks = {
        let (mut own, mut looks, mut on, x) = (HashMap::new(), vec![], false, part("styles"));
        for b in bits(&x) { match b {
            Bit::Open("numFmt", a, _) => { own.insert(attr(a, "numFmtId").and_then(|n| n.parse::<usize>().ok()).unwrap_or(0), attr(a, "formatCode").unwrap_or_default()); }
            Bit::Open("cellXfs", _, alone) => on = !alone,
            Bit::Close("cellXfs") => on = false,
            Bit::Open("xf", a, _) if on => { let id = attr(a, "numFmtId").and_then(|n| n.parse().ok()).unwrap_or(0); looks.push(look_of(id, own.get(&id))) }
            _ => {}
        } }
        looks
    };
    let (mut sheets, mut from_1904) = (vec![], false);
    for b in bits(&index) { match b {
        Bit::Open("workbookPr", a, _) => from_1904 = attr(a, "date1904").is_some_and(|v| matches!(v.as_str(), "1" | "true")),
        Bit::Open("sheet", a, _) if attr(a, "state").is_none_or(|s| s == "visible") => {
            let id = attr(a, "r:id").or_else(|| a.split_whitespace().find_map(|w| w.split_once('=').filter(|w| w.0.ends_with(":id"))).and_then(|w| attr(a, w.0)))?;
            // a sheet that is only a chart has no cells
            let Some(l) = to.iter().find(|l| l.0 == id && l.1 == "worksheet") else { continue };
            sheets.push(Sheet { name: attr(a, "name").unwrap_or_default(), rows: cells(&z.text(&l.2)?, &words, &looks, from_1904, room) });
        }
        _ => {}
    } }
    Some(sheets)
}
/// Texts that several cells may share. How a word is read (Japanese) stands beside it and is not a part of it.
fn shared(x: &str) -> Vec<String> {
    let (mut all, mut text, mut reading, mut on) = (vec![], String::new(), false, false);
    for b in bits(x) { match b {
        Bit::Open("si", _, true) => all.push(String::new()),
        Bit::Open("rPh", _, false) => reading = true, Bit::Close("rPh") => reading = false,
        Bit::Open("t", _, alone) => on = !alone, Bit::Close("t") => on = false,
        Bit::Text(t) if on && !reading => text += &t,
        Bit::Close("si") => all.push(std::mem::take(&mut text)),
        _ => {}
    } }
    all
}
/// B7 is column 1.
fn column(at: &str) -> Option<usize> { at.bytes().take_while(u8::is_ascii_alphabetic).try_fold(0usize, |n, b| n.checked_mul(26)?.checked_add((b.to_ascii_uppercase() - b'A') as usize + 1))?.checked_sub(1).filter(|c| *c < COLUMNS) }

fn cells(x: &str, words: &[String], looks: &[Look], from_1904: bool, room: &mut Room) -> Vec<Row> {
    let (mut rows, mut row, mut at, mut kind, mut look) = (vec![], Row::default(), 0, String::new(), Look::Plain);
    // the text so far, whether the reader is in it, in a reading aid; whether there is a formula, a value
    let (mut text, mut on, mut reading, mut formula, mut value, mut data) = (String::new(), false, false, false, false, false);
    for b in bits(x) { match b {
        Bit::Open("sheetData", _, alone) => data = !alone,
        Bit::Close("sheetData") => break,
        _ if room.full => break,
        _ if !data => {}
        Bit::Open("row", a, alone) => { row = Row { cells: vec![], hidden: attr(a, "hidden").is_some_and(|h| matches!(h.as_str(), "1" | "true")) }; at = 0; if alone { row = Row::default() } }
        Bit::Close("row") => { if rows.len() >= ROWS { break } if !row.cells.is_empty() { rows.push(std::mem::take(&mut row)) } }
        Bit::Open("c", a, alone) => {
            at = attr(a, "r").and_then(|r| column(&r)).unwrap_or(at);
            kind = attr(a, "t").unwrap_or_default();
            look = attr(a, "s").and_then(|s| looks.get(s.parse::<usize>().ok()?).copied()).unwrap_or(Look::Plain);
            (text, formula, value) = (String::new(), false, false);
            if alone { at += 1 }
        }
        Bit::Open("f", ..) => formula = true,
        Bit::Open("rPh", _, false) => reading = true, Bit::Close("rPh") => reading = false,
        Bit::Open("v" | "t", _, alone) => { on = !alone; value = true }
        Bit::Close("v" | "t") => on = false,
        Bit::Text(t) if on && !reading => text += &t,
        Bit::Close("c") => {
            let word = text.trim().parse::<usize>().ok().and_then(|i| words.get(i)).filter(|_| kind == "s");
            let v = match kind.as_str() {
                "s" => word.filter(|w| room.take(0, w.len())).cloned().unwrap_or_default(),
                "b" => if text.trim() == "1" { "TRUE" } else { "FALSE" }.into(),
                "d" => iso(&text),
                "str" | "inlineStr" => std::mem::take(&mut text),
                "e" => format!("{NO_VALUE}{text}"),
                _ if formula && (!value || text.trim().is_empty()) => NO_VALUE.into(),
                _ if text.trim().is_empty() => String::new(),
                _ => shown(&text, look, from_1904),
            };
            // carriage returns are written out as this
            put(&mut row.cells, at, v.replace("_x000D_", ""), room);
            at += 1;
        }
        _ => {}
    } }
    rows
}
fn put(row: &mut Vec<String>, at: usize, v: String, room: &mut Room) { if !v.is_empty() && at < COLUMNS && room.take((at + 1).saturating_sub(row.len()), 0) { if row.len() < at { row.resize(at, String::new()) } if row.len() == at { row.push(v) } else { row[at] = v } } }
/// 2026-12-31T14:30:00 as a person writes it; midnight is just the day.
fn iso(v: &str) -> String {
    let v = v.trim().trim_end_matches('Z');
    match v.split_once('T') { None => v.into(), Some((d, t)) => { let t = t.split('.').next().unwrap_or(t); let t = t.strip_suffix(":00").filter(|t| t.contains(':')).unwrap_or(t); if t == "00:00" { d.into() } else { format!("{d} {t}") } } }
}

// ---- .ods

fn ods(x: &str, room: &mut Room) -> Option<Vec<Sheet>> {
    if !x.contains("spreadsheet") { return None }
    // tables are hidden by their style
    let (mut unseen, mut style) = (vec![], String::new());
    let (mut sheets, mut skip): (Vec<Sheet>, bool) = (vec![], false);
    let (mut row, mut times, mut at) = (Row::default(), 1, 0);
    let (mut cell, mut wide, mut text, mut para, mut paras, mut note, mut formula) = (None::<Option<String>>, 1, String::new(), false, 0, false, false);
    // the same in WIDE cells
    let fill = |row: &mut Vec<String>, at: usize, wide: usize, v: &str, room: &mut Room| { let wide = wide.min(COLUMNS); if !v.is_empty() && room.take(0, v.len().saturating_mul(wide)) { for i in 0..wide { put(row, at + i, v.into(), room) } } };
    for b in bits(x) { match b {
        _ if room.full => break,
        // what somebody noted on a cell is not in it
        Bit::Open("annotation", _, alone) => note = !alone, Bit::Close("annotation") => note = false,
        _ if note => {}
        Bit::Open("style", a, _) => style = attr(a, "name").unwrap_or_default(),
        Bit::Open("table-properties", a, _) if attr(a, "display").as_deref() == Some("false") => unseen.push(style.clone()),
        Bit::Open("table", a, _) => { skip = attr(a, "style-name").is_some_and(|s| unseen.contains(&s)); if !skip { sheets.push(Sheet { name: attr(a, "name").unwrap_or_default(), rows: vec![] }) } }
        Bit::Open("table-row", a, alone) => { row = Row { cells: vec![], hidden: attr(a, "visibility").is_some_and(|v| v != "visible") }; times = count(a, "number-rows-repeated"); at = 0; if alone { row = Row::default() } }
        Bit::Close("table-row") => {
            let done = std::mem::take(&mut row);
            if let Some(s) = sheets.last_mut().filter(|_| !skip && !done.cells.is_empty()) {
                let more = times.min(ROWS.saturating_sub(s.rows.len())).saturating_sub(1);
                if room.take(more.saturating_mul(done.cells.len()), more.saturating_mul(done.cells.iter().map(String::len).sum())) { for _ in 0..more { s.rows.push(done.clone()) } s.rows.push(done) }
            }
        }
        Bit::Open("table-cell" | "covered-table-cell", a, alone) => {
            wide = count(a, "number-columns-repeated");
            (text, para, paras) = (String::new(), false, 0);
            let kind = attr(a, "calcext:value-type").filter(|t| t == "error").or_else(|| attr(a, "office:value-type")).unwrap_or_default();
            // some programs give an error the kind and value of a number, and only its text tells
            formula = kind == "error" || attr(a, "formula").is_some();
            let known = match kind.as_str() {
                "date" => attr(a, "date-value").map(|v| iso(&v)),
                "time" => attr(a, "time-value").map(|v| hours(&v)),
                "boolean" => attr(a, "boolean-value").map(|v| v.to_uppercase()),
                "float" | "percentage" | "currency" => attr(a, "office:value").map(|v| number(&v)),
                "" if attr(a, "formula").is_some() => Some(NO_VALUE.into()),
                "string" => attr(a, "string-value"),
                _ => None,
            };
            if alone { fill(&mut row.cells, at, wide, &known.unwrap_or_default(), room); at += wide; cell = None } else { cell = Some(known) }
        }
        Bit::Close("table-cell" | "covered-table-cell") => {
            let known = cell.take().flatten();
            // a number shown with zeros before it, such as a post code, is told by them
            let v = match known { _ if formula && went_wrong(&text) => format!("{NO_VALUE}{text}"), Some(k) if !(text.len() > 1 && text.starts_with('0') && text.bytes().all(|b| b.is_ascii_digit()) && text.trim_start_matches('0') == k.trim_start_matches('0')) => k, _ => std::mem::take(&mut text) };
            fill(&mut row.cells, at, wide, &v, room);
            at += wide;
        }
        Bit::Open("p", _, alone) if cell.is_some() => { if paras > 0 { text.push('\n') } paras += 1; para = !alone }
        Bit::Close("p") => para = false,
        Bit::Open("s", a, _) if para => { let n = count(a, "c").min(1000); if room.take(0, n) { text += &" ".repeat(n) } }
        Bit::Open("tab", ..) if para => text.push('\t'),
        Bit::Open("line-break", ..) if para => text.push('\n'),
        Bit::Text(t) if para => text += &t,
        _ => {}
    } }
    Some(sheets)
}
/// What a cell shows when its formula went wrong.
fn went_wrong(v: &str) -> bool { matches!(v, "#N/A" | "#REF!" | "#VALUE!" | "#DIV/0!" | "#NAME?" | "#NUM!" | "#NULL!" | "#SPILL!" | "#CALC!") || v.strip_prefix("Err:").is_some_and(|n| n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit())) }
/// PT14H30M00S is 14:30.
fn hours(v: &str) -> String {
    let (mut n, mut all) = (String::new(), [0u64; 3]);
    for c in v.trim_start_matches("PT").chars() { match c { 'H' | 'M' | 'S' => { all["HMS".find(c).unwrap_or(0)] = std::mem::take(&mut n).parse::<f64>().unwrap_or(0.0) as u64 } c => n.push(c) } }
    if all[2] == 0 { format!("{:02}:{:02}", all[0], all[1]) } else { format!("{:02}:{:02}:{:02}", all[0], all[1], all[2]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn numbers_are_shown_as_a_person_reads_them() {
        assert_eq!(shown("46387", Look::Day, false), "2026-12-31");
        assert_eq!(shown("44925", Look::Day, true), "2026-12-31");
        assert_eq!(shown("1", Look::Day, false), "1900-01-01");
        assert_eq!(shown("61", Look::Day, false), "1900-03-01");
        assert_eq!(shown("46387.604166666664", Look::DayTime, false), "2026-12-31 14:30");
        assert_eq!(shown("0.25", Look::Time, false), "06:00");
        assert_eq!(shown("1.5", Look::Time, false), "1.5", "more than a day is a length, not a time of day");
        assert_eq!(shown("0.30000000000000004", Look::Plain, false), "0.3");
        assert_eq!(shown("628123456789", Look::Plain, false), "628123456789");
        assert_eq!(shown("1.5E-3", Look::Plain, false), "0.0015");
        assert_eq!(shown("7", Look::Zeros(5), false), "00007");
    }
    #[test]
    fn what_a_number_stands_for_is_read_from_its_pattern() {
        let own = |c: &str| look_of(164, Some(&c.to_string()));
        assert!(own("dd/mm/yyyy") == Look::Day && own("[$-409]mmm\\ yy;@") == Look::Day && own("yyyy\"年\"m\"月\"d\"日\"") == Look::Day);
        assert!(own("d.m.yy h:mm") == Look::DayTime && own("[h]:mm:ss") == Look::Time && own("mm:ss") == Look::Time);
        assert!(own("[Red]#,##0.00\\ \"days\"") == Look::Plain && own("General") == Look::Plain && own("0.00E+00") == Look::Plain && own("\"Rp\"#,##0") == Look::Plain && own("CHF 0.00") == Look::Plain);
        assert!(own("mm:ss.0") == Look::Time);
        assert!(own("00000") == Look::Zeros(5) && own("0") == Look::Plain);
    }
    #[test]
    fn cells_keep_their_places() {
        let x = r#"<x:sheetData><x:row r="1"><x:c r="B1" t="inlineStr"><x:is><x:t>a &gt; &#66;</x:t></x:is></x:c><x:c t="b"><x:v>1</x:v></x:c></x:row><x:row r="3" hidden="1"><x:c r="A3"><x:f>1+1</x:f></x:c></x:row><x:row r="4"/></x:sheetData>"#;
        let rows = cells(x, &[], &[], false, &mut Room::new());
        assert_eq!(rows, vec![Row { cells: vec!["".into(), "a > B".into(), "TRUE".into()], hidden: false }, Row { cells: vec![NO_VALUE.into()], hidden: true }]);
        assert_eq!(column("AB12"), Some(27));
    }
    #[test]
    fn texts_leave_out_how_they_are_read() {
        assert_eq!(shared("<sst><si><r><t>東</t></r><r><t xml:space=\"preserve\">京 </t></r><rPh sb=\"0\"><t>トウキョウ</t></rPh></si><si/><si><t/></si></sst>"), ["東京 ", "", ""]);
    }
    #[test]
    fn an_error_in_an_ods_file_is_told_from_a_word() {
        let c = |attrs: &str, text: &str| format!("<table:table-cell {attrs}><text:p>{text}</text:p></table:table-cell>");
        let x = format!("spreadsheet<table:table><table:table-row>{}{}{}{}</table:table-row></table:table>", c("office:value-type=\"string\"", "#N/A"), c("table:formula=\"of:=1/0\" office:value-type=\"float\" office:value=\"0\"", "#DIV/0!"),
            c("office:value-type=\"string\" calcext:value-type=\"error\"", "Err:502"), c("table:formula=\"of:=A1\" office:value-type=\"string\"", "#BETA"));
        assert_eq!(ods(&x, &mut Room::new()).unwrap()[0].rows[0].cells, ["#N/A", "\0#DIV/0!", "\0Err:502", "#BETA"]);
    }
    #[test]
    fn what_unfolds_is_counted_first() {
        let mut room = Room { cells: 10, bytes: 10, full: false };
        assert!(room.take(4, 4) && !room.take(7, 0) && room.full && !room.take(1, 1));
    }
    #[test]
    fn damaged_files_are_refused() {
        for raw in [&b"PK\x03\x04"[..], b"PK\x05\x06", b"", &[0xd0, 0xcf, 0x11, 0xe0]] { assert!(read(raw).is_err()) }
        let mut z = b"PK\x05\x06".to_vec(); z.extend([0xff; 18]); assert!(read(&z).is_err());
    }
}
