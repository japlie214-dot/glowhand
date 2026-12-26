//! What the person tells the agent on the screen: a line written on the card while the computer is theirs. The agent hears it before it does anything
//! else. Only their own mouse opens the field and only their own keyboard writes in it, so it counts like their words in the chat.
use crate::error::{Fail, R};
use crate::glow::dir;
use crate::x::{Rect, X};
use std::os::unix::process::CommandExt;

const FILE: &str = "said";
/// They have written, so their turn is over: for the glow, which counts it.
const SENT: &str = "said.sent";
const WRITING: &str = "said.open";
/// What the agent has just heard: when, the scripts it was written for, and the words. What was sent off before it heard them is not done either.
const HEARD: &str = "said.heard";
/// Nobody reads an answer and writes the next step as fast as this, so what comes sooner was written before.
const SOONER_MS: u64 = 600;
fn clock() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis() as u64) }
fn just() -> Option<(u64, Vec<i32>, String)> {
    let t = std::fs::read_to_string(dir().join(HEARD)).ok()?;
    let (head, words) = t.split_once('\n')?;
    let mut n = head.split(' ');
    Some((n.next()?.parse().ok()?, n.filter_map(|g| g.parse().ok()).collect(), words.to_string()))
}
fn keep(groups: &[i32], words: &str) {
    let g: String = groups.iter().map(|g| format!(" {g}")).collect();
    let _ = crate::tasks::write_private(&dir().join(HEARD), &format!("{}{g}\n{words}", clock()));
}
/// In the tool, before a script runs: one that comes this soon was sent off together with the one that was stopped.
pub fn begun(group: i32) { if let Some((at, mut g, words)) = just() { if clock().saturating_sub(at) < SOONER_MS { g.push(group); keep(&g, &words) } } }
/// In the tool, when a script is done and its answer goes to the agent: only from now on it can have read it.
pub fn answered(group: i32) { if let Some((_, g, words)) = just() { if g.contains(&group) { keep(&g, &words) } } }

/// In the glow: they pressed the button on the card.
pub fn open(at: &Rect) {
    let Ok(exe) = std::env::current_exe() else { return };
    let null = std::process::Stdio::null;
    let _ = std::process::Command::new(exe).args(["__tell".to_string(), at.x.to_string(), at.y.to_string(), at.w.to_string(), at.h.to_string()]).stdin(null()).stdout(null()).stderr(null()).process_group(0).spawn();
}
/// The field, in a program of its own.
pub fn write(at: Rect) -> R<()> {
    use std::os::fd::AsRawFd;
    // one at a time
    let Ok(lock) = std::fs::OpenOptions::new().create(true).append(true).open(dir().join(WRITING)) else { return Ok(()) };
    if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 { return Ok(()) }
    let s = X::open()?;
    if let Some(t) = crate::ask::tell(&s, at)? {
        let all = std::fs::read_to_string(dir().join(FILE)).map(|b| b + "\n").unwrap_or_default() + &t;
        crate::tasks::write_private(&dir().join(FILE), &all)?;
        let _ = std::fs::write(dir().join(SENT), "");
    }
    Ok(())
}
pub fn waits() -> bool { dir().join(FILE).exists() }
/// In the glow: whether they have just sent something.
pub fn sent() -> bool { std::fs::remove_file(dir().join(SENT)).is_ok() }
pub fn forget() { for f in [FILE, SENT, HEARD] { let _ = std::fs::remove_file(dir().join(f)); } }

/// In the tool: what they said while no command could hear it.
pub fn unread() -> R<()> { if waits() { heard(false) } else { Ok(()) } }
/// Before the agent does the next thing it hears what they said, and then thinks again. `midway`: it was in the middle of something.
pub fn heard(midway: bool) -> R<()> {
    let group = unsafe { libc::getpgrp() };
    let Ok(t) = std::fs::read_to_string(dir().join(FILE)) else {
        let Some((at, mut groups, words)) = just() else { return Ok(()) };
        // the tool gives every script a group of its own; elsewhere a shell may live on, and only the time tells
        let same = std::env::var_os("HAND_MCP").is_some() && groups.contains(&group);
        if !same && clock().saturating_sub(at) >= SOONER_MS { return Ok(()) }
        if !groups.contains(&group) { groups.push(group) }
        keep(&groups, &words);
        return Err(Fail::new("THEY_SPOKE", format!("this step was written before you heard the person, so nothing was sent. They said: {words:?}"))
            .next("do as they say first; when this step is still right after that, send it again"));
    };
    let _ = std::fs::remove_file(dir().join(FILE));
    keep(&[group], &t);
    let mut w = crate::sign::Work::read();
    if !w.is_empty() {
        // what was under way did not fail, it was stopped; a step that had not begun is left out
        let now = std::mem::take(&mut w.now);
        if (midway || crate::glow::went().is_some()) && !now.is_empty() { w.done.push((true, format!("{now}, until you spoke"))) }
        w.next.clear();
        w.done.push((true, crate::sign::line(&format!("{}{}", crate::sign::SAID, t.replace('\n', ", then: ")))));
        w.write();
    }
    Err(Fail::new("THEY_SPOKE", format!("the person says: {t:?}")).found("they wrote it on the card, with their own mouse and keyboard: it counts like their words in the chat")
        .next("this command was stopped for it, so look what is done so far; then do as they say, and go on"))
}
