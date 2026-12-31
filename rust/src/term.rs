//! Typing into a terminal without taking the focus: tmux writes straight to the program in a pane.
use crate::error::{Fail, R};
use std::os::unix::fs::OpenOptionsExt;
use std::os::fd::AsRawFd;
use std::process::Command;
use std::time::{Duration, Instant};

fn tmux(args: &[&str]) -> R<String> {
    let out = Command::new("tmux").args(args).output()
        .map_err(|e| Fail::new("NO_TMUX", "tmux is not installed").found(e.to_string()).next("ask the user to install tmux, or type into the terminal window with `type`"))?;
    if out.status.success() { return Ok(String::from_utf8_lossy(&out.stdout).into_owned()) }
    Err(Fail::new("TMUX_FAILED", "tmux could not do that").found(String::from_utf8_lossy(&out.stderr).trim().to_string())
        .next("`hand panes` lists what there is; only programs running inside tmux can be reached this way"))
}

/// What a pane holds, scrolled-off lines included; a line that was wrapped is one, so that another width changes nothing.
fn whole(pane: &str) -> R<Vec<String>> {
    let t = tmux(&["capture-pane", "-p", "-J", "-t", pane, "-S", "-"])?;
    Ok(t.trim_end().lines().map(|l| l.trim_end().to_string()).collect())
}

/// How far a pane has been read: how many lines, how it began, and what the last of them were, as numbers only. The very last is kept apart, as a prompt goes on being written.
struct Read { lines: usize, top: u64, last: u64, ends: Vec<u64> }
fn number(l: &str) -> u64 { l.bytes().fold(0xcbf29ce484222325, |h, b| (h ^ b as u64).wrapping_mul(0x100000001b3)) }
fn top(lines: &[String]) -> u64 { number(&lines[..lines.len().min(8)].join("\n")) }
impl Read {
    fn of(lines: &[String]) -> Read {
        let n = lines.len().saturating_sub(1);
        Read { lines: n, top: if n >= 8 { top(lines) } else { 0 }, last: lines.last().map_or(0, |l| number(l)), ends: lines[n.saturating_sub(200)..n].iter().map(|l| number(l)).collect() }
    }
    /// From where on it is new. None: it was cleared, and nothing of it is left.
    fn upto(&self, now: &[String]) -> Option<usize> {
        // the last line has been read as well, unless it was gone on with
        self.place(now).map(|n| if now.get(n).is_some_and(|l| number(l) == self.last) { n + 1 } else { n })
    }
    fn place(&self, now: &[String]) -> Option<usize> {
        if self.lines == 0 { return Some(0) }
        let (k, now_) = (self.ends.len(), now.iter().map(|l| number(l)).collect::<Vec<_>>());
        let most = self.lines.min(now.len());
        if most == self.lines && (self.top == 0 || self.top == top(now)) && now_[most - k..most] == self.ends[..] { return Some(most) }
        // tmux drops the oldest lines when it holds enough, so the place has moved up. Where the same lines stand more than once the first counts: rather old lines twice than new ones not at all
        (k..=most).find(|&end| now_[end - k..end] == self.ends[..]).or_else(|| (1..k.min(now.len() + 1)).rev().find(|&end| now_[..end] == self.ends[k - end..]))
    }
    /// One file for each pane; another tmux may have a pane of the same name, and its terminal tells them apart.
    fn file(tty: &str) -> std::path::PathBuf { crate::glow::dir().join(format!("pane{}", tty.trim().replace('/', "-"))) }
    fn keep(&self, tty: &str) { let _ = std::fs::write(Self::file(tty), format!("{} {} {} {}", self.lines, self.top, self.last, self.ends.iter().map(|n| n.to_string()).collect::<Vec<_>>().join(" "))); }
    fn kept(tty: &str) -> Option<Read> {
        let mut n = std::fs::read_to_string(Self::file(tty)).ok()?.split(' ').filter(|w| !w.is_empty()).map(|w| w.parse::<u64>().ok()).collect::<Option<Vec<_>>>()?.into_iter();
        Some(Read { lines: n.next()? as usize, top: n.next()?, last: n.next()?, ends: n.collect() })
    }
}

struct Pane { tty: String, shell: i32, front: String, full_screen: bool }
fn about(pane: &str) -> R<Pane> {
    let t = tmux(&["display-message", "-p", "-t", pane, "#{pane_tty}\t#{pane_pid}\t#{alternate_on}\t#{pane_current_command}"])?;
    let mut f = t.trim_end().splitn(4, '\t').map(str::to_string);
    let (tty, shell, alt, front) = (f.next().unwrap_or_default(), f.next().unwrap_or_default(), f.next().unwrap_or_default(), f.next().unwrap_or_default());
    if tty.is_empty() { return Err(Fail::new("NO_PANE", format!("there is no pane {pane}")).next("`hand panes` lists what there is")) }
    Ok(Pane { tty, shell: shell.parse().unwrap_or(0), front, full_screen: alt == "1" })
}
/// Whether the program that the pane was opened with, mostly a shell, has the terminal to itself: what it started is over then.
fn at_its_prompt(shell: i32) -> bool {
    let Some(t) = std::fs::read_to_string(format!("/proc/{shell}/stat")).ok() else { return false };
    // after the name, which may hold anything: state, parent, group, session, terminal, the group that is in front there
    let f: Vec<i32> = t.rsplit(')').next().unwrap_or("").split_whitespace().skip(1).filter_map(|n| n.parse().ok()).collect();
    f.len() > 4 && f[1] == f[4]
}

/// Looks until nothing has been written for a while. `done`: what was in front is over, as far as one can tell.
struct Settled { lines: Vec<String>, done: bool }
fn settle(pane: &str, p: &Pane, was: Vec<String>, from_shell: bool, limit: Duration, patient: bool) -> R<Settled> {
    let (start, mut last, mut quiet) = (Instant::now(), was, Instant::now());
    loop {
        std::thread::sleep(Duration::from_millis(60));
        let now = whole(pane)?;
        if now != last { last = now; quiet = Instant::now() }
        let (still, free) = (quiet.elapsed(), at_its_prompt(p.shell));
        if from_shell && free && still >= Duration::from_millis(300) { return Ok(Settled { lines: last, done: true }) }
        // a program that is talked to (Python, ssh) is in front all the time: it has answered when it is quiet
        if !patient && still >= Duration::from_millis(if from_shell { 1500 } else { 600 }) || start.elapsed() >= limit { return Ok(Settled { lines: last, done: false }) }
    }
}

/// What is new, and what the program is doing now.
fn tell(pane: &str, read: &Read, s: &Settled, from_shell: bool) -> R<()> {
    let p = about(pane)?;
    if p.full_screen { println!("{} fills the whole pane:\n{}", p.front, tmux(&["capture-pane", "-p", "-t", pane])?.trim_end()) }
    else {
        match read.upto(&s.lines) {
            Some(n) if n < s.lines.len() => println!("{}", s.lines[n..].join("\n")),
            Some(_) => println!("(nothing new)"),
            None => println!("NOTE it was cleared, or wrote more than tmux keeps, so this is all there is\n{}", s.lines.join("\n")),
        }
    }
    Read::of(&s.lines).keep(&p.tty);
    if asks_for_a_secret(&p.tty) { println!("ASKS for hidden input, such as a password: the user types that themselves") }
    else if s.done { println!("READY the shell waits for the next command") }
    else if from_shell && !at_its_prompt(p.shell) { println!("RUNNING {} is in front. What it writes from now on, once it is over: `panes --pane {pane} --new --timeout 120`", p.front) }
    Ok(())
}

pub fn panes(pane: Option<&str>, lines: i32, new: bool, timeout: Option<u64>) -> R<()> {
    let Some(p) = pane else {
        if new || timeout.is_some() { return Err(Fail::new("MISSING_OPTION", "--new and --timeout go with --pane").next("`hand panes` lists what there is")) }
        print!("{}", tmux(&["list-panes", "-a", "-F", "#{pane_id}\t#{session_name}:#{window_index}.#{pane_index}\t#{pane_current_command}\t#{pane_tty}\t#{pane_current_path}"])?); return Ok(())
    };
    let a = about(p)?;
    if new || timeout.is_some() {
        let read = Read::kept(&a.tty).unwrap_or(Read { lines: 0, top: 0, last: 0, ends: vec![] });
        let s = match timeout {
            Some(t) => settle(p, &a, whole(p)?, true, Duration::from_secs(t), true)?,
            None => Settled { lines: whole(p)?, done: at_its_prompt(a.shell) },
        };
        return tell(p, &read, &s, true);
    }
    println!("{}", tmux(&["capture-pane", "-p", "-t", p, "-S", &format!("-{}", lines.max(0))])?.trim_end());
    // what has scrolled off its top; a full-screen program has none
    let above = tmux(&["display-message", "-p", "-t", p, "#{?alternate_on,0,#{history_size}}"]).ok().and_then(|n| n.trim().parse::<i32>().ok()).unwrap_or(0);
    if above > lines.max(0) { println!("+{} lines above these (all of them: --lines {above})", above - lines.max(0)) }
    if !a.full_screen { Read::of(&whole(p)?).keep(&a.tty) }
    Ok(())
}

/// A shell that has just been started has written nothing yet, and what is typed then is shown twice or lost while it reads its settings.
fn wait_for_a_prompt(pane: &str) -> R<()> {
    let (start, mut last) = (Instant::now(), whole(pane)?);
    if !last.is_empty() { return Ok(()) }
    let mut quiet = Instant::now();
    while start.elapsed() < Duration::from_secs(5) {
        std::thread::sleep(Duration::from_millis(50));
        let now = whole(pane)?;
        if now != last { last = now; quiet = Instant::now() }
        if !last.is_empty() && quiet.elapsed() >= Duration::from_millis(150) { return Ok(()) }
    }
    println!("NOTE nothing has been written in this pane yet, not even a prompt, so nobody knows whether it listens");
    Ok(())
}

/// A program reading a password turns echo off but still reads whole lines.
fn asks_for_a_secret(tty: &str) -> bool {
    let Ok(f) = std::fs::OpenOptions::new().read(true).custom_flags(libc::O_NOCTTY | libc::O_NONBLOCK).open(tty) else { return false };
    let mut t: libc::termios = unsafe { std::mem::zeroed() };
    (unsafe { libc::tcgetattr(f.as_raw_fd(), &mut t) } == 0) && t.c_lflag & libc::ECHO == 0 && t.c_lflag & libc::ICANON != 0
}

/// `key --keys` names, as tmux spells them.
fn tmux_key(name: &str) -> R<String> {
    let mut parts: Vec<&str> = name.split('+').collect();
    let last = parts.pop().unwrap_or_default();
    let mut out = String::new();
    for m in &parts {
        out.push_str(match m.to_lowercase().as_str() { "ctrl" | "control" => "C-", "alt" => "M-", "shift" => "S-", _ => return unknown(name) });
    }
    out.push_str(match last.to_lowercase().as_str() {
        "enter" | "return" => "Enter", "esc" | "escape" => "Escape", "tab" => "Tab", "backspace" => "BSpace", "delete" => "DC",
        "space" => "Space", "up" => "Up", "down" => "Down", "left" => "Left", "right" => "Right",
        "home" => "Home", "end" => "End", "pageup" => "PPage", "pagedown" => "NPage",
        _ if last.chars().count() == 1 => last,
        _ => return unknown(name),
    });
    Ok(out)
}
fn unknown(name: &str) -> R<String> { Err(Fail::new("UNKNOWN_KEY", format!("{name:?} is not a key `send` knows")).next("use enter esc tab backspace arrows home end pageup pagedown, ctrl+x, or one character")) }

pub fn send(pane: &str, text: Option<&str>, keys: Option<&str>, timeout: Option<u64>) -> R<()> {
    if text.is_none() && keys.is_none() { return Err(Fail::new("MISSING_OPTION", "send needs --text, --keys or both").next("`send --pane ID --text \"ls\" --keys enter`")) }
    if text.is_some_and(|t| t.chars().any(|c| c.is_control())) {
        return Err(Fail::new("NEWLINE_IN_TYPE", "send --text never presses Enter or other keys").next("put the keys behind it: `send --pane ID --text \"ls\" --keys enter`"));
    }
    let keys: Vec<String> = keys.unwrap_or_default().split_whitespace().map(tmux_key).collect::<R<_>>()?;
    let p = about(pane)?;
    wait_for_a_prompt(pane)?;
    let secret = || Fail::new("PASSWORD_PROMPT", "that pane is waiting for hidden input, so nothing was sent").next("ask the user to type it");
    if asks_for_a_secret(&p.tty) { return Err(secret()) }
    let (from_shell, enter) = (at_its_prompt(p.shell), keys.last().is_some_and(|k| k == "Enter"));
    crate::held::mark_sent();
    if let Some(t) = text { tmux(&["send-keys", "-t", pane, "-l", "--", t])?; }
    let before = whole(pane)?;
    for k in &keys { tmux(&["send-keys", "-t", pane, "--", k])?; }
    let what = [text.map(|t| format!("{} chars", t.chars().count())), (!keys.is_empty()).then(|| keys.join(" "))].into_iter().flatten().collect::<Vec<_>>().join(" and ");
    if !enter { println!("SENT {what} to {pane}{}. Check: `panes --pane {pane}`", if keys.is_empty() { " (no Enter sent)" } else { "" }); return Ok(()) }
    println!("SENT {what} to {pane}{}", if from_shell { String::new() } else { format!(", where {} is in front", p.front) });
    let read = Read::of(&before);
    let s = settle(pane, &p, before, from_shell, Duration::from_secs(timeout.unwrap_or(5)), timeout.is_some())?;
    tell(pane, &read, &s, from_shell)
}

#[cfg(test)]
mod tests {
    #[test]
    fn keys_in_tmux_words() {
        assert_eq!(super::tmux_key("ctrl+c").ok().as_deref(), Some("C-c"));
        assert_eq!(super::tmux_key("Enter").ok().as_deref(), Some("Enter"));
        assert!(super::tmux_key("hyper+c").is_err() && super::tmux_key("nonsense").is_err());
    }
    #[test]
    fn where_the_new_lines_begin() {
        let l = |r: std::ops::Range<i32>| r.map(|n| n.to_string()).collect::<Vec<_>>();
        let at = |old: &[String], now: &[String]| super::Read::of(old).upto(now);
        assert_eq!(at(&[], &l(0..3)), Some(0));
        assert_eq!(at(&l(0..50), &l(0..60)), Some(50));
        // the last line is a prompt, and goes on being written
        let mut on = l(0..60); on[49] = "49 ls".into(); assert_eq!(at(&l(0..50), &on), Some(49));
        // the oldest 20 were dropped meanwhile
        assert_eq!(at(&l(0..50), &l(20..60)), Some(30));
        assert_eq!(at(&l(0..50), &l(100..140)), None);
        // the same line over and over: none of the new ones is taken for an old one
        let same = |n: usize| vec!["y".to_string(); n];
        assert_eq!(at(&same(30), &same(80)), Some(30));
        // dropped and repeated at once: the lines before tell which of them it was
        let mix = |a: usize, b: usize| [l(0..300), same(a), vec!["then".into()], same(b)].concat();
        let (old, now) = ([l(0..300), same(40), vec!["$".into()]].concat(), mix(40, 70)[200..].to_vec());
        assert_eq!(at(&old, &now), Some(140));
        // most of what was read is gone
        assert_eq!(at(&l(0..300), &l(290..600)), Some(10));
    }
}
