//! `hand task`: a saved script as a small app. Its first lines say what it asks for; from them come a window, an entry in the
//! menu, and the way through a whole table, a row at a time, that goes on where it stopped. A row that may have been done
//! already is never done again unless somebody says so.
use crate::error::{Fail, R};
use crate::json::{self, quote, J};
use crate::{run, sheets, timer};
use std::collections::HashMap;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering::SeqCst};

const WINDOW: &str = include_str!("task_window.py");
/// Ends a table: when this many rows fail one after the other, something is wrong that the next row will not cure.
const IN_A_ROW: usize = 3;
/// Seconds for one row, unless the script says `# limit:`.
const LIMIT: u64 = 600;

#[derive(Clone, Debug, PartialEq)]
enum Kind { Text, Number, Date, Month, File, Folder, YesNo, Choice(Vec<String>) }
#[derive(Clone, Debug)]
struct Ask { name: String, label: String, kind: Kind, optional: bool, default: String }
#[derive(Debug)]
/// SCREEN: "none" when it needs none, "mine" when it has to be the person's own, else nothing. AT_ONCE: rows that may run side by side.
pub struct Task { pub slug: String, pub title: String, about: String, icon: String, check: Option<String>, limit: u64, pub screen: String, at_once: usize, asks: Vec<Ask>, script: PathBuf }

pub fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into())) }
fn share() -> PathBuf { home().join(".local/share/glowhand") }
pub fn folder() -> PathBuf { share().join("tasks") }
fn entry(slug: &str) -> PathBuf { home().join(".local/share/applications").join(format!("glowhand-{slug}.desktop")) }
fn batches() -> PathBuf { home().join(".local/state/glowhand/batches") }
fn slug(title: &str) -> String {
    let s: String = title.to_lowercase().chars().map(|c| if c.is_alphanumeric() { c } else { '-' }).collect();
    let s = s.split('-').filter(|p| !p.is_empty()).collect::<Vec<_>>().join("-");
    if s.is_empty() { "task".into() } else { s.chars().take(60).collect() }
}
/// How two names for one thing are compared: "Invoice no." and "invoice_no" are the same.
fn bare(t: &str) -> String { t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }
pub fn unwritten(what: &Path) -> impl Fn(std::io::Error) -> Fail + '_ { move |e| Fail::new("NOT_SAVED", format!("could not write {}", what.display())).found(e.to_string()) }

/// Reads what a script says about itself in the comments before its first command.
fn parse(text: &str, script: &Path) -> R<Task> {
    let mut t = Task { slug: String::new(), title: String::new(), about: String::new(), icon: "applications-utilities".into(), check: None, limit: LIMIT, screen: String::new(), at_once: 0, asks: vec![], script: script.into() };
    let mut first = String::new();
    for (i, line) in text.lines().enumerate() {
        if line.starts_with("#!") || line.trim().is_empty() { continue }
        let Some(said) = line.strip_prefix('#') else { break };
        let said = said.trim();
        let bad = |why: &str| Fail::new("BAD_TASK", format!("line {} of the script cannot be used: {why}", i + 1)).found(line.trim().to_string())
            .next("a question reads: # ask NAME \"What to ask\" KIND [optional] [= DEFAULT], with KIND one of text, number, date, month, file, folder, yesno, choice A|B|C");
        if let Some(rest) = said.strip_prefix("ask ") {
            let (name, rest) = rest.trim().split_once(char::is_whitespace).ok_or_else(|| bad("it has no words to ask with"))?;
            if !name.starts_with(|c: char| c.is_ascii_lowercase()) || !name.chars().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '_') || name.ends_with("_proxy") { return Err(bad("a name has small letters, digits and _ only")) }
            let (label, rest) = rest.trim().strip_prefix('"').and_then(|r| r.split_once('"')).ok_or_else(|| bad("what to ask stands in quotes"))?;
            crate::fill::refuse_secret(name).and(crate::fill::refuse_secret(label)).map_err(|_| bad("passwords and card numbers are not asked for: the person types those themselves"))?;
            let (rest, default) = match format!(" {} ", rest.trim()).split_once(" = ") { Some((r, d)) => (r.trim().to_string(), d.trim().to_string()), None => (rest.trim().to_string(), String::new()) };
            let (rest, optional) = match rest.strip_suffix("optional") { Some(r) if r.is_empty() || r.ends_with(char::is_whitespace) => (r.trim().to_string(), true), _ => (rest, false) };
            let (word, more) = rest.split_once(char::is_whitespace).unwrap_or((&rest, ""));
            let kind = match word {
                "" | "text" => Kind::Text, "number" => Kind::Number, "date" => Kind::Date, "month" => Kind::Month, "file" => Kind::File, "folder" => Kind::Folder, "yesno" => Kind::YesNo,
                "choice" => Kind::Choice(more.split('|').map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).collect()),
                _ => return Err(bad("this kind is not known")),
            };
            if matches!(&kind, Kind::Choice(c) if c.len() < 2) { return Err(bad("a choice needs at least two, with | between them")) }
            if t.asks.iter().any(|a| bare(&a.name) == bare(name) || bare(&a.label) == bare(label)) { return Err(bad("two questions have the same name")) }
            let ask = Ask { name: name.into(), label: label.trim().into(), kind, optional, default };
            if let Some(why) = wrong(&ask, &tidy(&ask, &ask.default)).filter(|_| !ask.default.is_empty()) { return Err(bad(&format!("its own answer does not fit: {why}"))) }
            t.asks.push(ask);
        }
        else if let Some(v) = said.strip_prefix("task:") { t.title = v.trim().into() }
        else if let Some(v) = said.strip_prefix("about:") { t.about = v.trim().into() }
        else if let Some(v) = said.strip_prefix("icon:") { t.icon = v.trim().into() }
        else if let Some(v) = said.strip_prefix("check:") { t.check = Some(v.trim().into()).filter(|c: &String| !c.is_empty()) }
        else if let Some(v) = said.strip_prefix("limit:") { t.limit = v.trim().parse().ok().filter(|n| *n > 0).ok_or_else(|| bad("the limit is a number of seconds"))? }
        else if let Some(v) = said.strip_prefix("screen:") { t.screen = match v.trim() { "second" => String::new(), s @ ("none" | "mine") => s.into(), _ => return Err(bad("the screen is none, second or mine")) } }
        else if let Some(v) = said.strip_prefix("at once:") { t.at_once = v.trim().parse().ok().filter(|n| (1..=8).contains(n)).ok_or_else(|| bad("rows at once are a number from 1 to 8"))? }
        else if first.is_empty() { first = said.into() }
    }
    if t.at_once > 1 && t.screen != "none" { return Err(Fail::new("BAD_TASK", "rows can only run side by side when they need no screen, as there is one pointer and one keyboard").next("add the line `# screen: none` if the script uses none, or leave `# at once:` out")) }
    if t.at_once == 0 { t.at_once = if t.screen == "none" { 2 } else { 1 } }
    if t.title.is_empty() { t.title = first }
    if t.title.is_empty() { t.title = script.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default() }
    t.title = t.title.chars().map(|c| if c.is_control() { ' ' } else { c }).take(80).collect();
    t.slug = slug(&t.title);
    Ok(t)
}

/// What is wrong with an answer; None when it fits.
fn wrong(a: &Ask, v: &str) -> Option<String> {
    let digits = |s: &str, n: usize| s.len() == n && s.bytes().all(|b| b.is_ascii_digit());
    let month = |v: &str| v.split_once('-').is_some_and(|(y, m)| digits(y, 4) && digits(m, 2) && (1..=12).contains(&m.parse().unwrap_or(0)));
    if v.is_empty() { return (!a.optional).then(|| "is missing".into()) }
    if v.contains('\0') { return Some("has a character that cannot be passed on".into()) }
    match &a.kind {
        Kind::Text => None,
        Kind::Number => v.parse::<f64>().map_or(true, |n| !n.is_finite()).then(|| format!("{v:?} is not a number such as 12 or 12.5")),
        Kind::Month => (!month(v)).then(|| format!("{v:?} is not a month such as 2026-12")),
        Kind::Date => {
            let good = v.rsplit_once('-').is_some_and(|(ym, d)| month(ym) && digits(d, 2) && {
                let (y, m, d): (u32, u32, u32) = (ym[..4].parse().unwrap_or(0), ym[5..].parse().unwrap_or(0), d.parse().unwrap_or(0));
                let long = match m { 2 => if y % 4 == 0 && (y % 100 != 0 || y % 400 == 0) { 29 } else { 28 }, 4 | 6 | 9 | 11 => 30, _ => 31 };
                (1..=long).contains(&d)
            });
            (!good).then(|| format!("{v:?} is not a day such as 2026-12-31"))
        }
        Kind::File => (!Path::new(v).is_file()).then(|| format!("there is no file {v:?}")),
        Kind::Folder => (!Path::new(v).is_dir()).then(|| format!("there is no folder {v:?}")),
        Kind::YesNo => (!matches!(v, "yes" | "no")).then(|| format!("{v:?} is neither yes nor no")),
        Kind::Choice(c) => (!c.iter().any(|c| c == v)).then(|| format!("{v:?} is none of: {}", c.join(", "))),
    }
}

/// An answer as the script gets it: "Yes" and "on" are yes, and a choice is written as the script has it.
fn tidy(a: &Ask, v: &str) -> String {
    let v = v.trim();
    match &a.kind {
        Kind::YesNo => match v.to_lowercase().as_str() { "yes" | "on" | "true" | "1" | "x" => "yes".into(), "no" | "off" | "false" | "0" => "no".into(), _ => v.into() },
        Kind::Choice(c) => c.iter().find(|c| c.eq_ignore_ascii_case(v)).cloned().unwrap_or_else(|| v.into()),
        // for what runs by itself: the day it runs
        Kind::Date => match v.to_lowercase().as_str() { "today" => day(0), "yesterday" => day(-1), "tomorrow" => day(1), _ => v.into() },
        Kind::Month => match v.to_lowercase().as_str() { "this month" => day(0)[..7].into(), "last month" => { let d = day(0); let (y, m): (i32, i32) = (d[..4].parse().unwrap_or(0), d[5..7].parse().unwrap_or(1)); if m == 1 { format!("{:04}-12", y - 1) } else { format!("{y:04}-{:02}", m - 1) } } _ => v.into() },
        Kind::File | Kind::Folder => match v.strip_prefix("~/") { Some(rest) => home().join(rest).display().to_string(), None => v.into() },
        _ => v.into(),
    }
}

/// The date and time here, so many days from now.
fn local(days: i64) -> libc::tm { unsafe { let mut now = libc::time(std::ptr::null_mut()); let mut t: libc::tm = std::mem::zeroed(); libc::localtime_r(&now, &mut t); if days != 0 { t.tm_mday += days as i32; t.tm_hour = 12; t.tm_isdst = -1; now = libc::mktime(&mut t); libc::localtime_r(&now, &mut t); } t } }
fn day(days: i64) -> String { let t = local(days); format!("{:04}-{:02}-{:02}", t.tm_year + 1900, t.tm_mon + 1, t.tm_mday) }
pub fn day_and_time() -> String { let t = local(0); format!("{} {:02}:{:02}", day(0), t.tm_hour, t.tm_min) }

/// The text of a table as other programs save it: UTF-8, what Excel calls Unicode text, or the old Western European letters.
fn decode(b: &[u8]) -> String {
    if let [0xff, 0xfe, rest @ ..] = b { return String::from_utf16_lossy(&rest.chunks_exact(2).map(|p| u16::from_le_bytes([p[0], p[1]])).collect::<Vec<_>>()) }
    match std::str::from_utf8(b) { Ok(s) => s.trim_start_matches('\u{feff}').into(), Err(_) => b.iter().map(|&b| b as char).collect() }
}

/// The rows of a table with commas, semicolons or tabs between the cells. Quoted cells may hold these, and new lines.
fn cells(text: &str) -> Vec<Vec<String>> {
    let head = { let mut quoted = false; text.chars().take_while(|c| { if *c == '"' { quoted = !quoted } *c != '\n' || quoted }).collect::<String>() };
    let by = [',', ';', '\t'].into_iter().max_by_key(|d| { let mut quoted = false; head.chars().filter(|c| { if *c == '"' { quoted = !quoted } c == d && !quoted }).count() }).unwrap_or(',');
    let (mut rows, mut row, mut cell, mut quoted) = (vec![], vec![], String::new(), false);
    let mut c = text.chars().peekable();
    while let Some(ch) = c.next() {
        match ch {
            '"' if quoted => if c.peek() == Some(&'"') { cell.push('"'); c.next(); } else { quoted = false },
            '"' if cell.is_empty() => quoted = true,
            '\r' if !quoted && c.peek() == Some(&'\n') => {}
            '\n' if !quoted => { row.push(std::mem::take(&mut cell)); rows.push(std::mem::take(&mut row)) }
            d if d == by && !quoted => row.push(std::mem::take(&mut cell)),
            _ => cell.push(ch),
        }
    }
    if !cell.is_empty() || !row.is_empty() { row.push(cell); rows.push(row) }
    rows.retain(|r| r.iter().any(|c| !c.trim().is_empty()));
    rows
}

/// A cell of a table that opens rightly everywhere. A spreadsheet would run a text that begins like a formula; a number is left alone.
fn cell(v: &str) -> String {
    let v = if v.starts_with(['=', '+', '-', '@', '\t', '\r']) && v.parse::<f64>().is_err() { format!("'{v}") } else { v.to_string() };
    if v.contains([',', '"', '\n', '\r', ';', '\t']) { format!("\"{}\"", v.replace('"', "\"\"")) } else { v }
}

/// FNV-1a: the same words give the same number tomorrow. Two rows that differ are told apart, nothing is kept secret by it.
pub fn mark(parts: &[&str]) -> String {
    let mut h = 0xcbf2_9ce4_8422_2325_u64;
    for b in parts.join("\u{1f}").bytes() { h = (h ^ u64::from(b)).wrapping_mul(0x100_0000_01b3); }
    format!("{h:016x}")
}

pub fn load(name: &str) -> R<Task> {
    let path = folder().join(format!("{}.sh", slug(name)));
    let text = std::fs::read_to_string(&path).map_err(|_| {
        let there: Vec<String> = all().iter().map(|t| t.title.clone()).collect();
        Fail::new("NO_SUCH_TASK", format!("no saved task is called {name:?}")).found(if there.is_empty() { "none is saved yet".into() } else { format!("saved: {}", there.join(", ")) }).next("save a script as one with `hand task add`, followed by its file")
    })?;
    let mut t = parse(&text, &path)?;
    t.slug = slug(name);
    Ok(t)
}
fn all() -> Vec<Task> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(folder()).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "sh")).collect();
    files.sort();
    files.iter().filter_map(|p| parse(&std::fs::read_to_string(p).ok()?, p).ok()).collect()
}

/// The menu starts a copy of this program that stays where it is when the plugin is updated; the newest one replaces it.
pub fn refresh() -> R<PathBuf> {
    let to = share().join("hand");
    let me = std::env::current_exe().map_err(unwritten(&to))?;
    // a session that began before an update still has the older program
    let made = share().join("hand.version");
    if to.exists() && std::fs::read_to_string(&made).is_ok_and(|v| number(&v) > number(env!("CARGO_PKG_VERSION"))) { return Ok(to) }
    if me != to && std::fs::read(&me).ok() != std::fs::read(&to).ok() {
        std::fs::create_dir_all(share()).map_err(unwritten(&to))?;
        let new = share().join(format!("hand.{}", std::process::id()));
        std::fs::copy(&me, &new).and_then(|_| std::fs::rename(&new, &to)).map_err(unwritten(&to))?;
    }
    if me != to { let _ = std::fs::write(&made, env!("CARGO_PKG_VERSION")); }
    Ok(to)
}
fn number(v: &str) -> Vec<u32> { v.trim().split('.').map(|n| n.parse().unwrap_or(0)).collect() }
/// Called when a session starts: saved tasks, and Right Hand, run with the program of now. Without any, nothing outside the job is written: this may be a program
/// that is only being tried.
pub fn refresh_if_used() { if !all().is_empty() || crate::righthand::used() { let _ = refresh(); } }

fn trash(p: &Path) { if p.exists() { let _ = Command::new("gio").arg("trash").arg(p).stdout(Stdio::null()).stderr(Stdio::null()).status(); } }

fn add(file: &str) -> R<()> {
    use std::os::unix::fs::PermissionsExt;
    let from = Path::new(file);
    let text = std::fs::read_to_string(from).map_err(|e| Fail::new("NO_SUCH_FILE", format!("cannot read {file}")).found(e.to_string()))?;
    if !text.starts_with("#!") { return Err(Fail::new("BAD_TASK", "the script does not say what runs it").next("begin it with a line such as #!/bin/bash")) }
    let t = parse(&text, from)?;
    let to = folder().join(format!("{}.sh", t.slug));
    let before = std::fs::read_to_string(&to).ok();
    std::fs::create_dir_all(folder()).map_err(unwritten(&to))?;
    if before.as_ref().is_some_and(|b| *b != text) { trash(&to) }
    std::fs::write(&to, &text).and_then(|_| std::fs::set_permissions(&to, std::fs::Permissions::from_mode(0o700))).map_err(unwritten(&to))?;
    let me = refresh()?;
    let menu = entry(&t.slug);
    let line = |s: &str| s.replace('\\', "\\\\").replace(['\n', '\r'], " ");
    let path = me.display().to_string().replace('\\', "\\\\\\\\").replace('"', "\\\\\"").replace('`', "\\\\`").replace('$', "\\\\$").replace('%', "%%");
    std::fs::create_dir_all(menu.parent().unwrap_or(Path::new("/"))).map_err(unwritten(&menu))?;
    std::fs::write(&menu, format!("[Desktop Entry]\nType=Application\nName={}\nComment={}\nExec=\"{path}\" task open {}\nIcon={}\nCategories=Utility;\nStartupWMClass=glowhand-task\nX-Glowhand-Task={}\n",
        line(&t.title), line(&t.about), t.slug, line(&t.icon), t.slug)).map_err(unwritten(&menu))?;
    println!("{} {:?}: it is in the menu now, and opens with `hand task open {}`", if before.is_some() { "UPDATED" } else { "ADDED" }, t.title, t.slug);
    for a in &t.asks { println!("asks {} {:?}{}", a.name, a.label, if a.optional { " (may stay empty)" } else { "" }) }
    let [when, ..] = timer::state(&t.slug);
    if !when.is_empty() { println!("NOTE it still runs by itself {when}, with the answers given then. If its questions are others now, set that again: hand task at {} WHEN QUESTION=ANSWER ...", t.slug) }
    if t.check.is_none() { println!("NOTE nothing proves that it worked: add a line `# check: COMMAND` that succeeds only then") }
    Ok(())
}

fn remove(name: &str) -> R<()> {
    let t = load(name)?;
    if timer::off(&t.slug) { println!("TIMER_OFF it does not run by itself any more") }
    trash(&t.script);
    // only entries that were written here
    if std::fs::read_to_string(entry(&t.slug)).is_ok_and(|e| e.contains("X-Glowhand-Task=")) { let _ = std::fs::remove_file(entry(&t.slug)); }
    let _ = std::fs::remove_file(folder().join(format!("{}.answers", t.slug)));
    println!("REMOVED {:?} from the menu; its script is in the trash", t.title);
    Ok(())
}

fn show(name: &str) -> R<()> {
    let t = load(name)?;
    let [when, next, last] = timer::state(&t.slug);
    let asks: Vec<String> = t.asks.iter().map(|a| {
        let (kind, choices) = match &a.kind { Kind::Text => ("text", vec![]), Kind::Number => ("number", vec![]), Kind::Date => ("date", vec![]), Kind::Month => ("month", vec![]), Kind::File => ("file", vec![]), Kind::Folder => ("folder", vec![]), Kind::YesNo => ("yesno", vec![]), Kind::Choice(c) => ("choice", c.clone()) };
        format!(r#"{{"name":{},"label":{},"kind":"{kind}","choices":[{}],"optional":{},"default":{}}}"#, quote(&a.name), quote(&a.label), choices.iter().map(|c| quote(c)).collect::<Vec<_>>().join(","), a.optional, quote(&a.default))
    }).collect();
    println!(r#"{{"slug":{},"title":{},"about":{},"icon":{},"checked":{},"answers":{},"screen":{},"when":{},"next":{},"last":{},"asks":[{}]}}"#, quote(&t.slug), quote(&t.title), quote(&t.about), quote(&t.icon), t.check.is_some(), quote(&folder().join(format!("{}.answers", t.slug)).display().to_string()), quote(&t.screen), quote(&when), quote(&next), quote(&last), asks.join(","));
    Ok(())
}

/// The window, drawn with GTK from Python, which Xfce desktops have. It only shows: all work is done by `task run`.
fn open(name: &str) -> R<()> {
    use std::os::unix::process::CommandExt;
    let t = load(name)?;
    let me = std::env::current_exe().map_err(|e| Fail::new("NO_WINDOW", "cannot find this program").found(e.to_string()))?;
    let e = Command::new("/usr/bin/python3").args(["-I", "-c", WINDOW]).arg(me).arg(&t.slug).exec();
    Err(Fail::new("NO_WINDOW", "the window needs /usr/bin/python3").found(e.to_string()).next(format!("without a window: `hand task run {}`", t.slug)))
}

static STOPS: AtomicUsize = AtomicUsize::new(0);
extern "C" fn on_stop(_: libc::c_int) { STOPS.fetch_add(1, SeqCst); }

/// What became of a row.
#[derive(Clone, Default)]
struct Past { status: String, said: String, found: Vec<(String, String)>, picture: String, ms: u64 }

/// What is written down about rows: the mark of each, when it began and what came of it. One that began and has no end was cut off.
fn past(log: &Path) -> HashMap<String, Past> {
    let mut all = HashMap::new();
    for v in std::fs::read_to_string(log).unwrap_or_default().lines().filter_map(json::parse) {
        let text = |k: &str| v.get(k).and_then(J::str).unwrap_or_default().to_string();
        let found = match v.get("found") { Some(J::Obj(o)) => o.iter().filter_map(|(k, v)| Some((k.clone(), v.str()?.to_string()))).collect(), _ => vec![] };
        let status = if v.get("status").is_some() { text("status") } else { "cut off".into() };
        all.insert(text("row"), Past { status, said: text("said"), found, picture: text("picture"), ms: match v.get("ms") { Some(J::Num(n)) => *n as u64, _ => 0 } });
    }
    all
}
/// Written for the person alone: answers may be private.
pub fn write_private(to: &Path, what: &str) -> R<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let new = to.with_extension(format!("{}.part", std::process::id()));
    std::fs::OpenOptions::new().create(true).truncate(true).write(true).mode(0o600).open(&new).and_then(|mut f| f.write_all(what.as_bytes())).and_then(|_| std::fs::rename(&new, to)).map_err(unwritten(to))
}
fn write_down(log: &Path, line: &str) -> R<()> {
    use std::os::unix::fs::OpenOptionsExt;
    let mut f = std::fs::OpenOptions::new().create(true).append(true).mode(0o600).open(log).map_err(unwritten(log))?;
    // before the row begins this has to be on the disk: after a power cut it must not look as if nothing had happened
    writeln!(f, "{line}").and_then(|_| f.sync_data()).map_err(unwritten(log))
}

/// Runs the script once and says what came of it.
fn once(t: &Task, answers: &[String], runs: Option<&Path>, loud: bool) -> R<Past> {
    use std::os::unix::process::CommandExt;
    let me = std::env::current_exe().map_err(|e| Fail::new("PROGRAM_NOT_STARTED", "cannot find this program").found(e.to_string()))?;
    let mut c = Command::new(me);
    c.args(["run", "--quiet", "--name", &t.title, "--limit", &t.limit.to_string()]);
    if let Some(check) = &t.check { c.args(["--check", check]); }
    c.arg("--").arg(&t.script).args(answers).envs(t.asks.iter().map(|a| a.name.as_str()).zip(answers));
    if let Some(d) = runs { c.env("HAND_RUNS_DIR", d); }
    // kept to: it runs beside others, and beside the person
    if t.screen == "none" { c.env("HAND_NO_SCREEN", "1"); }
    // a group of its own: a stop is passed on by us, when it is time. When we are killed outright, it stops as well
    c.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped()).process_group(0);
    unsafe { c.pre_exec(|| { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM); Ok(()) }) };
    let start = std::time::Instant::now();
    let mut child = c.spawn().map_err(|e| Fail::new("PROGRAM_NOT_STARTED", "the task could not be started").found(e.to_string()))?;
    let lines = |from: Box<dyn std::io::Read + Send>| std::thread::spawn(move || {
        let mut kept: std::collections::VecDeque<String> = Default::default();
        for l in BufReader::new(from).split(b'\n').map_while(Result::ok) {
            let l = String::from_utf8_lossy(&l).trim_end().to_string();
            if loud { eprintln!("{l}") }
            if !l.trim().is_empty() { kept.push_back(l); if kept.len() > 400 { kept.pop_front(); } }
        }
        Vec::from(kept)
    });
    let (out, err) = (lines(Box::new(child.stdout.take().unwrap())), lines(Box::new(child.stderr.take().unwrap())));
    let mut told = false;
    let code = loop {
        if let Ok(Some(s)) = child.try_wait() { break s.code().unwrap_or(1) }
        if STOPS.load(SeqCst) > 1 && !told { told = true; unsafe { libc::kill(child.id() as i32, libc::SIGTERM); } }
        std::thread::sleep(std::time::Duration::from_millis(20));
    };
    let (mut out, err) = (out.join().unwrap_or_default(), err.join().unwrap_or_default());
    let result = out.iter().rposition(|l| l.starts_with(r#"{"run":"#)).map(|i| out.remove(i)).and_then(|l| json::parse(&l));
    let text = |k: &str| result.as_ref().and_then(|r| r.get(k)).and_then(J::str).unwrap_or_default().to_string();
    let found = out.iter().filter_map(|l| l.strip_prefix("RESULT ")?.split_once('=')).map(|(k, v)| (k.trim().to_string(), v.trim().to_string())).collect();
    let status = if told { "stopped" } else if code == 0 && text("status") == "done" { "done" } else if code == 0 { "done, not checked" } else { "failed" };
    // what glowhand says to an agent at the end is not what the script said
    let last = |l: &[String]| l.iter().rev().find(|l| !l.starts_with("RESULT ") && !l.starts_with("RELEASED (glow") && !l.starts_with(crate::farewell::KEEP)).cloned().unwrap_or_default();
    let said = match status {
        "failed" if text("why") == "limit" => format!("took longer than {} s", t.limit),
        "failed" if text("why") == "check" => { let e = last(&err); format!("the check at its end did not succeed{}", if e.is_empty() { e } else { format!(": {e}") }) }
        "failed" => err.iter().find_map(|l| l.strip_prefix("ERROR ")).map(String::from).or_else(|| err.iter().rev().find(|l| !l.starts_with("stopped at line")).cloned()).unwrap_or_else(|| if text("status") == "failed" && t.check.is_some() { "the check at its end did not succeed".into() } else { last(&out) }),
        "stopped" => "stopped by the user while it ran".into(),
        _ => last(&out),
    };
    let dir = runs.map(Path::to_path_buf).unwrap_or_else(run::dir);
    let picture = dir.join(format!("{}.png", text("run")));
    // of rows that went well nothing is kept but the result
    if runs.is_some() && status.starts_with("done") { for end in ["jsonl", "png"] { let _ = std::fs::remove_file(dir.join(format!("{}.{end}", text("run")))); } }
    Ok(Past { status: status.into(), said: crate::brief::text(&said, 300, None), found, picture: if status == "failed" && picture.is_file() { picture.display().to_string() } else { String::new() }, ms: start.elapsed().as_millis() as u64 })
}

/// SHEET is told when there was a choice, HIDDEN is how many of the rows the person does not see in their table.
struct Plan { sheet: Option<String>, hidden: usize, rows: Vec<Vec<String>>, answers: Vec<Vec<String>>, head: Vec<String>, from: Vec<String>, asked: Vec<String> }

/// Which question each column answers, and all answers of all rows, checked before the first one starts.
fn plan(t: &Task, given: &[(String, String)], table: Option<&Path>) -> R<Plan> {
    let is = |a: &Ask, n: &str| bare(&a.name) == bare(n) || bare(&a.label) == bare(n);
    if let Some((n, _)) = given.iter().find(|(n, _)| !t.asks.iter().any(|a| is(a, n))) {
        return Err(Fail::new("NO_SUCH_QUESTION", format!("the task does not ask for {n:?}")).found(format!("it asks for: {}", t.asks.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "))))
    }
    let fixed: Vec<String> = t.asks.iter().map(|a| tidy(a, given.iter().rev().find(|(n, _)| is(a, n)).map(|g| g.1.as_str()).unwrap_or(&a.default))).collect();
    // only in a spreadsheet can a formula stand; in a CSV file "#N/A" is a word like any other
    let (head, mut rows, sheet, hidden, book) = match table {
        None => (vec![], vec![vec![]], None, 0, false),
        Some(p) => {
            let raw = std::fs::read(p).map_err(|e| Fail::new("NO_SUCH_FILE", format!("cannot read {}", p.display())).found(e.to_string()))?;
            let book = sheets::is_one(&raw);
            let mut all = if book { sheets::read(&raw)? } else {
                vec![sheets::Sheet { name: String::new(), rows: cells(&decode(&raw)).into_iter().map(|cells| sheets::Row { cells, hidden: false }).collect() }]
            };
            // the line with the names may stand under a title, and the sheet behind others: where most columns are named like questions
            let fits = |r: &sheets::Row| t.asks.iter().filter(|a| r.cells.iter().any(|c| is(a, c))).count();
            let (mut best, mut at, mut line) = (0, 0, 0);
            for (i, s) in all.iter().enumerate() { for (j, r) in s.rows.iter().take(10).enumerate() { if fits(r) > best { (best, at, line) = (fits(r), i, j) } } }
            if best == 0 { at = all.iter().position(|s| !s.rows.is_empty()).unwrap_or(0) }
            let several = all.len() > 1;
            if all.is_empty() { return Err(Fail::new("BAD_TABLE", "this file has no sheet that shows")) }
            let mut one = all.swap_remove(at);
            one.rows.drain(..line);
            if one.rows.len() < 2 { return Err(Fail::new("BAD_TABLE", "the table needs a first line with names, and rows under it")) }
            let head = one.rows.remove(0).cells.iter().map(|h| h.trim().to_string()).collect();
            let hidden = one.rows.iter().filter(|r| r.hidden).count();
            (head, one.rows.into_iter().map(|r| r.cells).collect::<Vec<_>>(), several.then_some(one.name), hidden, book)
        }
    };
    let column: Vec<Option<usize>> = t.asks.iter().map(|a| head.iter().position(|h| is(a, h))).collect();
    if table.is_some() && column.iter().all(Option::is_none) {
        return Err(Fail::new("BAD_TABLE", "no column has the name of a question").found(format!("columns: {}", head.join(", "))).found(format!("questions: {}", t.asks.iter().map(|a| a.label.as_str()).collect::<Vec<_>>().join(", "))).next("name the columns like the questions"))
    }
    let answers: Vec<Vec<String>> = rows.iter().map(|r: &Vec<String>| t.asks.iter().enumerate().map(|(i, a)| match column[i].and_then(|c| r.get(c)).map(|v| tidy(a, v)) { Some(v) if !v.is_empty() => v, _ => fixed[i].clone() }).collect()).collect();
    let mut problems: Vec<String> = vec![];
    for (n, row) in answers.iter().enumerate() {
        for (i, a) in t.asks.iter().enumerate() {
            let why = match row[i].strip_prefix(sheets::NO_VALUE).filter(|_| book) {
                Some("") => Some("is a formula, and its result is not in the file: open it in the spreadsheet program and save it there".into()),
                Some(shows) => Some(format!("is {shows}: its formula went wrong")),
                None => wrong(a, &row[i]),
            };
            let Some(why) = why else { continue };
            // the same for every row: said once
            let line = if table.is_some() && column[i].is_some() { format!("row {}: {} {why}", n + 1, a.label) } else { format!("{} {why}", a.label) };
            if !problems.contains(&line) { problems.push(line) }
        }
    }
    if !problems.is_empty() {
        let more = problems.len().saturating_sub(20);
        let mut f = Fail::new("BAD_ANSWERS", format!("{} answer{} not fit, so nothing was started", problems.len(), if problems.len() == 1 { " does" } else { "s do" }));
        for p in problems.into_iter().take(20) { f = f.found(p) }
        return Err(if more > 0 { f.found(format!("and {more} more")) } else { f });
    }
    // in the results such a cell shows what it shows in the table
    if book { for c in rows.iter_mut().flatten() { if let Some(shows) = c.strip_prefix(sheets::NO_VALUE) { *c = shows.into() } } }
    let split = |with: bool| t.asks.iter().zip(&column).filter(|(_, c)| c.is_some() == with).map(|(a, _)| a.name.clone()).collect();
    Ok(Plan { sheet, hidden, rows, answers, from: split(true), asked: split(false), head })
}

/// A file for the results beside the table, or in the home folder where that cannot be written. Never one that is there already.
/// The answers for a task that is to run by itself, and its table: given ones, else those that are remembered from its window. They have
/// to fit now; "today" is kept as it is.
pub fn answers(t: &Task, opts: &[&String]) -> R<(Vec<(String, String)>, Option<PathBuf>)> {
    let usage = || Fail::new("TASK_USAGE", "usage: hand task at NAME WHEN [QUESTION=ANSWER ...] [--table FILE] | hand task at NAME off");
    let (mut given, mut table, mut it) = (vec![], None, opts.iter());
    while let Some(o) = it.next() {
        if *o == "--table" { let p = PathBuf::from(it.next().ok_or_else(usage)?); table = Some(std::fs::canonicalize(&p).unwrap_or(p)) }
        else { let (n, v) = o.split_once('=').filter(|_| !o.starts_with("--")).ok_or_else(usage)?; given.push((n.to_string(), v.to_string())) }
    }
    if let Some(J::Obj(kept)) = std::fs::read_to_string(folder().join(format!("{}.answers", t.slug))).ok().as_deref().and_then(json::parse) {
        for (k, v) in kept { if let Some(v) = v.str() { if t.asks.iter().any(|a| a.name == k) && !given.iter().any(|(n, _)| bare(n) == bare(&k) || t.asks.iter().any(|a| a.name == k && bare(n) == bare(&a.label))) { given.push((k, v.to_string())) } } }
    }
    plan(t, &given, table.as_deref())?;
    // a file or folder is looked for from here, not from where the timer runs
    for (n, v) in &mut given {
        let path = t.asks.iter().any(|a| (bare(&a.name) == bare(n) || bare(&a.label) == bare(n)) && matches!(a.kind, Kind::File | Kind::Folder));
        if path && !v.is_empty() && !v.starts_with(['/', '~']) { if let Ok(p) = std::fs::canonicalize(&v) { *v = p.display().to_string() } }
    }
    Ok((given, table))
}

fn result_file(table: &Path) -> PathBuf {
    let stem = table.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
    let beside = table.parent().filter(|d| !d.as_os_str().is_empty()).map(Path::to_path_buf).unwrap_or_else(|| ".".into());
    let writable = std::ffi::CString::new(beside.as_os_str().as_encoded_bytes()).is_ok_and(|c| unsafe { libc::access(c.as_ptr(), libc::W_OK) } == 0);
    let dir = if writable { beside } else { home() };
    (1..).map(|n| dir.join(if n == 1 { format!("{stem} - results.csv") } else { format!("{stem} - results {n}.csv") })).find(|p| !p.exists()).unwrap()
}

fn write_results(to: &Path, p: &Plan, marks: &[String], known: &HashMap<String, Past>) -> R<()> {
    let mut more: Vec<&str> = vec![];
    for m in marks { for (k, _) in known.get(m).map(|r| &r.found[..]).unwrap_or(&[]) { if !more.contains(&k.as_str()) { more.push(k) } } }
    let line = |c: Vec<&str>| c.iter().map(|c| cell(c)).collect::<Vec<_>>().join(",") + "\r\n";
    let none = Past { status: "not done yet".into(), ..Default::default() };
    // the mark at its start tells spreadsheets that the letters are UTF-8
    let mut out = String::from("\u{feff}") + &line(p.head.iter().map(String::as_str).chain(more.iter().copied()).chain(["Result", "What it said", "Picture"]).collect());
    for (row, m) in p.rows.iter().zip(marks) {
        let r = known.get(m).unwrap_or(&none);
        out += &line((0..p.head.len()).map(|i| row.get(i).map(String::as_str).unwrap_or("")).chain(more.iter().map(|k| r.found.iter().rev().find(|f| f.0 == *k).map(|f| f.1.as_str()).unwrap_or(""))).chain([r.status.as_str(), &r.said, &r.picture]).collect());
    }
    let new = to.with_extension(format!("{}.part", std::process::id()));
    std::fs::write(&new, out).and_then(|_| std::fs::rename(&new, to)).map_err(unwritten(to))
}

fn work(name: &str, opts: &[String]) -> R<i32> {
    let usage = || Fail::new("TASK_USAGE", "usage: hand task run NAME [QUESTION=ANSWER ...] [--table FILE] [--again failed|all] [--plan] [--json]");
    let (mut given, mut table, mut again, mut only_plan, mut js) = (vec![], None, None, false, false);
    let mut it = opts.iter();
    while let Some(o) = it.next() {
        match o.as_str() {
            "--table" => table = Some(PathBuf::from(it.next().ok_or_else(usage)?)),
            "--again" => again = Some(it.next().filter(|a| matches!(a.as_str(), "failed" | "all")).ok_or_else(usage)?.as_str()),
            "--plan" => only_plan = true, "--json" => js = true,
            o => { let (n, v) = o.split_once('=').filter(|_| !o.starts_with("--")).ok_or_else(usage)?; given.push((n.to_string(), v.to_string())) }
        }
    }
    let t = load(name)?;
    let table = table.map(|p| std::fs::canonicalize(&p).unwrap_or(p));
    let p = plan(&t, &given, table.as_deref())?;
    let say = |event: String, words: String| { if js { println!("{event}") } else if !words.is_empty() { println!("{words}") } let _ = std::io::stdout().flush(); };
    for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] { unsafe { libc::signal(s, on_stop as extern "C" fn(libc::c_int) as libc::sighandler_t) }; }
    let Some(table) = table else {
        if only_plan { say(r#"{"event":"plan","rows":1,"open":1,"done":0,"failed":0,"unsure":0}"#.into(), "READY every answer fits".into()); return Ok(0) }
        say(r#"{"event":"row","n":1,"of":1}"#.into(), String::new());
        let r = once(&t, &p.answers[0], None, !js)?;
        let good = r.status.starts_with("done");
        say(format!(r#"{{"event":"end","n":1,"status":{},"said":{},"picture":{},"ms":{}}}"#, quote(&r.status), quote(&r.said), quote(&r.picture), r.ms), format!("{} {:?} in {}{}", r.status.to_uppercase(), t.title, run::secs(r.ms), if r.said.is_empty() { String::new() } else { format!(": {}", r.said) }));
        notify(&t, if good { "done" } else { &r.status }, &r.said, good);
        return Ok(if good { 0 } else if r.status == "stopped" { 130 } else { 1 });
    };
    // the same table with the same other answers is the same piece of work, also tomorrow, and also when some of its rows were put right
    let fixed: Vec<&str> = t.asks.iter().zip(&p.answers[0]).filter(|(a, _)| p.asked.contains(&a.name)).map(|(_, v)| v.as_str()).collect();
    let shown = table.display().to_string();
    let alone = batches().join(format!("{}-{}", t.slug, mark(&[&[t.slug.as_str(), &shown], &fixed[..]].concat())));
    let mut seen: HashMap<String, usize> = HashMap::new();
    // two rows with the same words are two rows
    let marks: Vec<String> = p.answers.iter().map(|a| { let m = mark(&a.iter().map(String::as_str).collect::<Vec<_>>()); let n = seen.entry(m.clone()).or_default(); *n += 1; format!("{m}-{n}") }).collect();
    let work = { let mut sorted = marks.clone(); sorted.sort(); format!("{}\n{}", mark(&[&[t.slug.as_str()], &fixed[..]].concat()), sorted.join("\n")) };
    let batch = same_work(&alone, &work);
    let log = batch.join("rows.jsonl");
    let mut known = past(&log);
    let count = |known: &HashMap<String, Past>, f: &dyn Fn(&str) -> bool| marks.iter().filter(|m| known.get(*m).is_some_and(|r| f(&r.status))).count();
    let (done, failed) = (count(&known, &|s| s.starts_with("done")), count(&known, &|s| s == "failed"));
    let unsure = count(&known, &|s| matches!(s, "stopped" | "cut off"));
    let open = marks.len() - done - failed - unsure;
    let about = format!("{}{}", p.sheet.as_ref().map(|s| format!(" of the sheet {s:?}")).unwrap_or_default(), if p.hidden > 0 { format!(", {} of them hidden in the table", p.hidden) } else { String::new() });
    if only_plan {
        say(format!(r#"{{"event":"plan","sheet":{},"hidden":{},"rows":{},"open":{open},"done":{done},"failed":{failed},"unsure":{unsure},"from":[{}],"asked":[{}]}}"#, quote(p.sheet.as_deref().unwrap_or_default()), p.hidden, marks.len(), p.from.iter().map(|n| quote(n)).collect::<Vec<_>>().join(","), p.asked.iter().map(|n| quote(n)).collect::<Vec<_>>().join(",")),
            format!("READY {} rows{about}: {open} to do, {done} done, {failed} failed, {unsure} cut off in the middle", marks.len()));
        return Ok(0)
    }
    std::fs::create_dir_all(batch.join("runs")).map_err(unwritten(&batch))?;
    { use std::os::unix::fs::PermissionsExt; let _ = std::fs::set_permissions(&batch, std::fs::Permissions::from_mode(0o700)); }
    let lock = std::fs::File::create(batch.join("lock")).map_err(unwritten(&batch))?;
    if unsafe { libc::flock(std::os::fd::AsRawFd::as_raw_fd(&lock), libc::LOCK_EX | libc::LOCK_NB) } != 0 { return Err(Fail::new("TASK_RUNS_ALREADY", "this table is being worked through just now").next("wait for it, or stop it in its window")) }
    if again == Some("all") { let _ = std::fs::remove_file(&log); for f in std::fs::read_dir(&batch).into_iter().flatten().flatten().filter(|f| f.file_name().to_string_lossy().starts_with("result-")) { let _ = std::fs::remove_file(f.path()); } known.clear() }
    let todo: Vec<usize> = (0..marks.len()).filter(|&i| match known.get(&marks[i]) { None => true, Some(r) => again == Some("failed") && !r.status.starts_with("done") }).collect();
    if todo.is_empty() {
        let rerun = |what: &str| format!("`hand task run {} --table '{}' --again {what}`{}", t.slug, shown.replace('\'', "'\\''"), if given.is_empty() { "" } else { ", with the same answers" });
        let mut f = Fail::new("NOTHING_LEFT", format!("all {} rows have run already: {done} done, {failed} failed, {unsure} cut off in the middle", marks.len()));
        if failed + unsure > 0 { f = f.next(format!("look at those first, as a part of them may have happened; then {}", rerun("failed"))) }
        return Err(f.next(format!("to do every row once more: {}", rerun("all"))));
    }
    // the copy stays with the work it shares, also when its rows are put right later
    std::fs::write(batch.join("work"), &work).map_err(unwritten(&batch))?;
    if batch != alone { std::fs::create_dir_all(&alone).and_then(|_| std::fs::write(alone.join("same"), batch.file_name().unwrap_or_default().as_encoded_bytes())).map_err(unwritten(&alone))? }
    // each copy has its results beside it
    let kept = batch.join(format!("result-{}", mark(&[&shown])));
    let result = std::fs::read_to_string(&kept).ok().map(PathBuf::from).filter(|p| p.is_file()).unwrap_or_else(|| result_file(&table));
    write_results(&result, &p, &marks, &known)?;
    std::fs::write(&kept, result.display().to_string()).map_err(unwritten(&kept))?;
    if !about.is_empty() && !js { println!("NOTE {} rows{about}", marks.len()) }
    let (mut bad, mut why) = (0, "finished");
    let (runs, many, stopping) = (batch.join("runs"), t.at_once, || STOPS.load(SeqCst) > 0);
    std::thread::scope(|all| -> R<()> {
        let (tell, hear) = std::sync::mpsc::channel();
        let (mut next, mut busy) = (todo.iter(), 0);
        loop {
            while busy < many && why == "finished" && !stopping() {
                let Some(&i) = next.next() else { break };
                say(format!(r#"{{"event":"row","n":{},"of":{}}}"#, i + 1, marks.len()), String::new());
                write_down(&log, &format!(r#"{{"row":{}}}"#, quote(&marks[i])))?;
                let (tell, t, answers, runs) = (tell.clone(), &t, &p.answers[i], &runs);
                all.spawn(move || { let _ = tell.send((i, once(t, answers, Some(runs), false))); });
                busy += 1;
            }
            if busy == 0 { break }
            let Ok((i, r)) = hear.recv() else { break };
            busy -= 1;
            let r = r?;
            write_down(&log, &format!(r#"{{"row":{},"status":{},"said":{},"picture":{},"ms":{},"found":{{{}}}}}"#, quote(&marks[i]), quote(&r.status), quote(&r.said), quote(&r.picture), r.ms, r.found.iter().map(|(k, v)| format!("{}:{}", quote(k), quote(v))).collect::<Vec<_>>().join(",")))?;
            say(format!(r#"{{"event":"end","n":{},"status":{},"said":{},"picture":{},"ms":{}}}"#, i + 1, quote(&r.status), quote(&r.said), quote(&r.picture), r.ms),
                format!("ROW {} of {} {} in {}{}", i + 1, marks.len(), r.status, run::secs(r.ms), if r.said.is_empty() { String::new() } else { format!(": {}", r.said) }));
            bad = if r.status == "failed" { bad + 1 } else { 0 };
            if r.status == "stopped" { why = "stopped" } else if bad >= IN_A_ROW && why == "finished" { why = "failing" }
            known.insert(marks[i].clone(), r);
            write_results(&result, &p, &marks, &known)?;
        }
        Ok(())
    })?;
    if stopping() { why = "stopped" }
    let (done, failed) = (count(&known, &|s| s.starts_with("done")), count(&known, &|s| s == "failed"));
    let left = marks.iter().filter(|m| !known.contains_key(*m)).count();
    if left == 0 && why != "finished" { why = "finished" }
    let after = match why { "stopped" => ". Stopped; the same command goes on where it was", "failing" => ". Stopped, as three rows failed one after the other; the same command goes on with the next", _ => "" };
    say(format!(r#"{{"event":"over","why":"{why}","rows":{},"done":{done},"failed":{failed},"left":{left},"result":{}}}"#, marks.len(), quote(&result.display().to_string())),
        format!("{} {done} of {} rows done, {failed} failed, {left} not begun{after}\nRESULTS {}", if why == "finished" { "FINISHED" } else { "STOPPED" }, marks.len(), result.display()));
    notify(&t, &format!("{done} of {} rows done", marks.len()), &if failed + left > 0 { format!("{failed} failed, {left} not begun") } else { String::new() }, failed == 0 && left == 0);
    prune();
    Ok(if why == "stopped" { 130 } else if done == marks.len() { 0 } else { 1 })
}

pub fn notify(t: &Task, how: &str, more: &str, good: bool) {
    // on the second screen nobody would see it; and what the clock started is told by the one that waits for its end
    if crate::screen::private() || std::env::var_os("HAND_DUE").is_some() { return }
    let escaped = more.replace('&', "&amp;").replace('<', "&lt;");
    let _ = Command::new("notify-send").args(["-a", "glowhand", "-i", if good { "emblem-default" } else { "dialog-warning" }, &format!("{}: {how}", t.title), &escaped]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
}

/// Where the progress of a table is kept. A table that was moved or copied is the same work: what was done is not done again.
/// Known by its path first, as its rows may have been put right since; else by having the same rows and the same other answers.
fn same_work(alone: &Path, work: &str) -> PathBuf {
    if let Ok(name) = std::fs::read_to_string(alone.join("same")) { let to = batches().join(name.trim()); if to.join("rows.jsonl").is_file() { return to } }
    if alone.join("rows.jsonl").is_file() { return alone.into() }
    let mut same: Vec<_> = std::fs::read_dir(batches()).into_iter().flatten().flatten().map(|d| d.path())
        .filter(|d| std::fs::read_to_string(d.join("work")).is_ok_and(|w| w == work))
        .filter_map(|d| Some((std::fs::metadata(d.join("rows.jsonl")).ok()?.modified().ok()?, d))).collect();
    same.sort();
    same.pop().map_or_else(|| alone.into(), |s| s.1)
}

/// The newest 50 tables are remembered; the tables with the results are the user's and stay.
fn prune() {
    let mut all: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(batches()).into_iter().flatten().flatten().filter_map(|d| Some((std::fs::metadata(d.path().join("rows.jsonl")).ok()?.modified().ok()?, d.path()))).collect();
    all.sort();
    let old = all.len().saturating_sub(50);
    for (_, d) in all.into_iter().take(old) { let _ = std::fs::remove_dir_all(d); }
    for d in std::fs::read_dir(batches()).into_iter().flatten().flatten().map(|d| d.path()) {
        if std::fs::read_to_string(d.join("same")).is_ok_and(|to| !batches().join(to.trim()).join("rows.jsonl").is_file()) { let _ = std::fs::remove_file(d.join("same")); let _ = std::fs::remove_dir(d); }
    }
}

pub fn command(args: &[String]) -> R<i32> {
    let usage = || Fail::new("TASK_USAGE", "usage: hand task add FILE.sh | list | open NAME | run NAME [QUESTION=ANSWER ...] [--table FILE] | at NAME WHEN|off [QUESTION=ANSWER ...] [--table FILE] | remove NAME");
    let one = || args.get(1).map(String::as_str).ok_or_else(usage);
    match args.first().map(String::as_str) {
        Some("add") => add(one()?)?, Some("remove") => remove(one()?)?, Some("show") => show(one()?)?, Some("open") => open(one()?)?,
        Some("due") => return timer::due(one()?),
        Some(way @ ("run" | "at")) => {
            let r = if way == "at" { timer::at(one()?, &args[2..]).map(|_| 0) } else { work(one()?, &args[2..]) };
            // the window reads one kind of line only
            if let (Err(e), true) = (&r, args.iter().any(|a| a == "--json")) {
                println!(r#"{{"event":"error","code":{},"what":{},"found":[{}]}}"#, quote(e.code), quote(&e.what), e.found.iter().map(|f| quote(f)).collect::<Vec<_>>().join(","));
                return Ok(1);
            }
            return r
        }
        Some("list") => { let all = all(); if all.is_empty() { println!("NONE saved yet") } for t in all { let [when, ..] = timer::state(&t.slug); println!("{}\t{}\t{}{}", t.slug, t.title, t.asks.iter().map(|a| a.name.as_str()).collect::<Vec<_>>().join(", "), if when.is_empty() { String::new() } else { format!("\truns {when}") }) } }
        _ => return Err(usage()),
    }
    Ok(0)
}

#[cfg(test)]
mod tests {
    use super::*;
    fn task(head: &str) -> R<Task> { parse(&format!("#!/bin/bash\n{head}\necho hi\n# ask late \"Not a question\" text\n"), Path::new("/x/my task.sh")) }
    #[test]
    fn a_script_says_what_it_asks() {
        let t = task("# Monthly invoices\n# ask month \"Month\" month\n# ask to \"Save into\" folder = /tmp\n# ask how \"Format\" choice csv | xlsx = csv\n# ask note \"A note\" optional\n# check: test -s \"$to/a\"").unwrap();
        assert_eq!((t.title.as_str(), t.slug.as_str(), t.asks.len()), ("Monthly invoices", "monthly-invoices", 4));
        assert_eq!(t.asks[2].kind, Kind::Choice(vec!["csv".into(), "xlsx".into()]));
        assert_eq!((t.asks[1].default.as_str(), t.asks[3].optional, t.check.as_deref()), ("/tmp", true, Some("test -s \"$to/a\"")));
        assert_eq!(task("").unwrap().title, "my task");
        for bad in ["# ask Month \"M\" text", "# ask m M text", "# ask m \"M\" colour", "# ask m \"M\" choice a", "# ask m \"Your password\" text", "# ask pin \"Code\" text", "# ask m \"M\" number = x", "# ask a \"M\" text\n# ask b \"m\" text", "# limit: soon"] {
            assert_eq!(task(bad).unwrap_err().code, "BAD_TASK", "{bad}");
        }
    }
    #[test]
    fn answers_are_checked() {
        let a = |kind: Kind| Ask { name: "a".into(), label: "A".into(), kind, optional: false, default: String::new() };
        for (k, good, bad) in [(Kind::Date, vec!["2024-02-29", "2026-12-31"], vec!["2026-02-29", "2026-13-01", "26-1-1", "2026-04-31", "31.12.2026", "é026-12-31", "2026-12-é"]),
            (Kind::Month, vec!["2026-12"], vec!["2026-00", "2026-1", "12-2026"]), (Kind::Number, vec!["-1.5", "12"], vec!["1,5", "inf", "x"]), (Kind::Folder, vec!["/tmp"], vec!["/no/such"])] {
            for v in good { assert_eq!(wrong(&a(k.clone()), v), None, "{v}") }
            for v in bad { assert!(wrong(&a(k.clone()), v).is_some(), "{v}") }
        }
        assert!(wrong(&a(Kind::Text), "").is_some());
        assert_eq!(tidy(&a(Kind::YesNo), " On "), "yes");
        assert_eq!(tidy(&a(Kind::Choice(vec!["Pro".into()])), "pro"), "Pro");
    }
    #[test]
    fn tables_of_every_program_are_read() {
        let want = vec![vec!["Name", "Note"], vec!["Zoë, A", "two\nlines"], vec!["a \"b\"", ""]];
        for t in ["Name,Note\r\n\"Zoë, A\",\"two\nlines\"\r\n\"a \"\"b\"\"\",\r\n\r\n", "\u{feff}Name;Note\n\"Zoë, A\";\"two\nlines\"\n\"a \"\"b\"\"\";", "Name\tNote\nZoë, A\t\"two\nlines\"\n\"a \"\"b\"\"\"\t\n , \n".replace("\n , \n", "\n").as_str()] {
            assert_eq!(cells(&decode(t.as_bytes())), want, "{t:?}");
        }
        assert_eq!(decode(b"Zo\xeb"), "Zoë");
        assert_eq!(decode(&[0xff, 0xfe, b'a', 0, 0xeb, 0]), "aë");
    }
    #[test]
    fn a_result_is_no_formula_and_reads_back() {
        for (v, w) in [("=1+1", "'=1+1"), ("-5.2", "-5.2"), ("-x", "'-x"), ("@a", "'@a"), ("a,b", "\"a,b\""), ("a \"b\"", "\"a \"\"b\"\"\"")] { assert_eq!(cell(v), w) }
        assert_eq!(cells(&format!("{},{}\n", cell("a \"b\", c\nd"), cell("x"))), vec![vec!["a \"b\", c\nd", "x"]]);
    }
}
