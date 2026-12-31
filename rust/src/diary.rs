//! "What did you do on my computer yesterday?" One entry for each job, on this computer only: when, what for, the steps in the agent's own words, and the
//! files that were seen being written. No picture, nothing that was typed, and nothing that the person said or put into a field.
use crate::error::{Fail, R};
use crate::glow::dir;
use crate::sign::{self, Work};
use std::path::PathBuf;

/// So long an entry is kept, and so many at most.
const KEPT_DAYS: i64 = 60;
const MOST: usize = 500;
const DAY: i64 = 86_400;

fn home() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into())) }
fn file() -> PathBuf { home().join(".local/state/glowhand/diary") }
fn switch() -> PathBuf { home().join(".config/glowhand/diary") }
fn off() -> bool { std::fs::read_to_string(switch()).is_ok_and(|t| t.trim() == "off") }
fn now() -> i64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) }

#[derive(Default, Clone)]
struct Job { from: i64, till: i64, name: String, how: String, steps: Vec<(bool, String)>, files: Vec<String> }

/// A job begins.
pub fn begin() { let _ = std::fs::remove_file(dir().join("written")); let _ = std::fs::write(dir().join("since"), now().to_string()); }
/// It has come to its end: whatever is done after it, without a new job, does not belong to it.
pub fn ended() { let f = dir().join("since"); if let Ok(t) = std::fs::read_to_string(&f) { if !t.contains("ended") { let _ = std::fs::write(f, t.trim().to_string() + " ended"); } } }
/// A file was seen being written by the app the agent works in.
pub fn wrote(path: &str) {
    use std::io::Write;
    crate::stay::left("file", path);
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir().join("written")) { let _ = writeln!(f, "{path}"); }
}

fn read() -> Vec<Job> {
    let mut all: Vec<Job> = vec![];
    for (kind, text) in std::fs::read_to_string(file()).unwrap_or_default().lines().filter_map(|l| l.split_once('\t')) {
        if kind == "job" { all.push(Job { from: text.parse().unwrap_or(0), ..Job::default() }); continue }
        let Some(j) = all.last_mut() else { continue };
        match kind { "till" => j.till = text.parse().unwrap_or(j.from), "name" => j.name = text.into(), "how" => j.how = text.into(), "done" => j.steps.push((true, text.into())), "not" => j.steps.push((false, text.into())), "file" => j.files.push(text.into()), _ => {} }
    }
    all
}
fn write(all: &[Job]) -> std::io::Result<()> {
    let line = |t: &str| t.replace(['\n', '\t', '\r'], " ");
    let mut t = String::new();
    for j in all {
        t += &format!("job\t{}\ntill\t{}\nname\t{}\n", j.from, j.till, line(&j.name));
        if !j.how.is_empty() { t += &format!("how\t{}\n", line(&j.how)); }
        for (done, s) in &j.steps { t += &format!("{}\t{}\n", if *done { "done" } else { "not" }, line(s)); }
        for f in &j.files { t += &format!("file\t{}\n", line(f)); }
    }
    if let Some(d) = file().parent() { std::fs::create_dir_all(d)?; }
    crate::tasks::write_private(&file(), &t).map_err(|_| std::io::Error::other("not written"))
}

/// What the person said or put into a field is theirs: that they did is told, not what.
fn step(t: &str) -> String {
    if t.starts_with(sign::SAID) { return "You told the agent something".into() }
    if t.starts_with(sign::CHANGED) { return t.split(" to ").next().unwrap_or(t).into() }
    t.into()
}

/// How a job ended that did not come to its end.
pub const STOPPED: &str = "you stopped it";
/// Its step was called off. That may have been the person, or the agent's own program after a while.
pub const HALTED: &str = "it was stopped in the middle";
pub const LEFT: &str = "the agent left it without an end";
/// The job that has just ended. The same one again takes the place of its first entry, as its last step may be ticked a moment later.
pub fn keep(w: &Work, how: &str) {
    if off() || w.job.is_empty() { return }
    let since = std::fs::read_to_string(dir().join("since")).unwrap_or_default();
    let Some(from) = since.split(' ').next().and_then(|t| t.trim().parse::<i64>().ok()) else { return };
    if !how.is_empty() && since.contains("ended") { return }
    let mut files: Vec<String> = vec![];
    for f in std::fs::read_to_string(dir().join("written")).unwrap_or_default().lines() { if !files.iter().any(|o| o == f) { files.push(f.into()) } }
    let mut all = read();
    all.retain(|j| j.from != from && j.from > now() - KEPT_DAYS * DAY);
    all.push(Job { from, till: now(), name: w.job.clone(), how: how.into(), steps: w.done.iter().map(|(d, t)| (*d, step(t))).chain((!w.now.is_empty()).then(|| (false, step(&w.now)))).collect(), files });
    let first = all.len().saturating_sub(MOST);
    let _ = write(&all[first..]);
}

fn local(t: i64, how: &str) -> String {
    unsafe {
        let mut tm: libc::tm = std::mem::zeroed();
        libc::localtime_r(&t, &mut tm);
        let mut b = [0u8; 80];
        let f = std::ffi::CString::new(how).unwrap_or_default();
        let n = libc::strftime(b.as_mut_ptr().cast(), b.len(), f.as_ptr(), &tm);
        String::from_utf8_lossy(&b[..n]).into_owned()
    }
}
/// The day of a moment: "Yesterday, Saturday 26 December 2026".
fn day(t: i64) -> String {
    let whole = local(t, "%A %-d %B %Y");
    let is = |days: i64| local(now() - days * DAY, "%F") == local(t, "%F");
    if is(0) { format!("Today, {whole}") } else if is(1) { format!("Yesterday, {whole}") } else { whole }
}
fn lasted(s: i64) -> String { match s { ..=59 => format!("{} s", s.max(1)), _ => format!("{} min", (s + 30) / 60) } }
/// What became of a file since.
fn state(path: &str, till: i64) -> &'static str {
    match std::fs::metadata(path).and_then(|m| m.modified()) {
        Err(_) => "not there any more",
        Ok(t) if t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs() as i64) > till + 5 => "changed since",
        Ok(_) => "as it was left",
    }
}

pub fn command(args: &[String]) -> R<()> {
    let usage = || Fail::new("DIARY_USAGE", "usage: hand diary [--days N] [--match WORD] | off | on | forget").next("without anything it tells the jobs of the last 7 days");
    let (mut days, mut word) = (7i64, String::new());
    match args.first().map(String::as_str) {
        Some(to @ ("on" | "off")) if args.len() == 1 => {
            let f = switch();
            f.parent().map_or(Ok(()), std::fs::create_dir_all).and_then(|_| std::fs::write(&f, to)).map_err(|e| Fail::new("NOT_SAVED", format!("could not write {}", f.display())).found(e.to_string()))?;
            println!("DIARY {to}{}", if to == "off" && file().exists() { ": no job is added. What is in it stays, `hand diary forget` empties it" } else { "" });
            return Ok(())
        }
        Some("forget") if args.len() == 1 => {
            let n = read().len();
            if file().exists() { std::fs::remove_file(file()).map_err(|e| Fail::new("NOT_SAVED", format!("could not remove {}", file().display())).found(e.to_string()))?; }
            println!("FORGOTTEN {n} job{}", if n == 1 { "" } else { "s" });
            return Ok(())
        }
        _ => {}
    }
    let mut a = args.iter();
    while let Some(k) = a.next() {
        match (k.as_str(), a.next()) {
            ("--days", Some(v)) => days = v.parse().ok().filter(|d| (1..=KEPT_DAYS).contains(d)).ok_or_else(usage)?,
            ("--match", Some(v)) => { word = v.to_lowercase(); if !args.iter().any(|a| a == "--days") { days = KEPT_DAYS } }
            _ => return Err(usage()),
        }
    }
    // whole days, as a person counts them
    let first = local(now() - (days - 1) * DAY, "%F");
    let all = read();
    let has = |j: &Job| word.is_empty() || std::iter::once(&j.name).chain(j.steps.iter().map(|s| &s.1)).chain(&j.files).any(|t| t.to_lowercase().contains(&word));
    let of: Vec<&Job> = all.iter().filter(|j| local(j.from, "%F") >= first && has(j)).collect();
    if of.is_empty() {
        println!("NO_JOBS {} in the last {days} day{}{}", if word.is_empty() { "are written down".to_string() } else { format!("with {word:?} are written down") }, if days == 1 { "" } else { "s" },
            if off() { ". The diary is off".to_string() } else { all.last().map_or(String::new(), |j| format!(". The last one was on {}: {}", day(j.from), j.name)) });
        return Ok(())
    }
    println!("DIARY {} job{} on this computer", of.len(), if of.len() == 1 { "" } else { "s" });
    let mut last = String::new();
    for j in of {
        let d = day(j.from);
        if d != last { println!("\n{d}"); last = d; }
        println!("{}  {} ({}{}{})", local(j.from, "%H:%M"), j.name, lasted(j.till - j.from), if j.how.is_empty() { "" } else { "; " }, j.how);
        for (done, s) in &j.steps { println!("       {} {s}", if *done { "-" } else { "- not done:" }); }
        for f in &j.files { println!("       file {f} ({})", state(f, j.till)); }
    }
    println!("\nNOTE the steps are in the words of the agent that did them; \"file\" is what was seen being written. \"You\" is the person");
    Ok(())
}
