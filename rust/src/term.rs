//! Typing into a terminal without taking the focus: tmux writes straight to the program in a pane.
use crate::error::{Fail, R};
use std::os::unix::fs::OpenOptionsExt;
use std::os::fd::AsRawFd;
use std::process::Command;

fn tmux(args: &[&str]) -> R<String> {
    let out = Command::new("tmux").args(args).output()
        .map_err(|e| Fail::new("NO_TMUX", "tmux is not installed").found(e.to_string()).next("ask the user to install tmux, or type into the terminal window with `type`"))?;
    if out.status.success() { return Ok(String::from_utf8_lossy(&out.stdout).into_owned()) }
    Err(Fail::new("TMUX_FAILED", "tmux could not do that").found(String::from_utf8_lossy(&out.stderr).trim().to_string())
        .next("`hand panes` lists what there is; only programs running inside tmux can be reached this way"))
}

pub fn panes(pane: Option<&str>, lines: i32) -> R<()> {
    match pane {
        None => print!("{}", tmux(&["list-panes", "-a", "-F", "#{pane_id}\t#{session_name}:#{window_index}.#{pane_index}\t#{pane_current_command}\t#{pane_tty}\t#{pane_current_path}"])?),
        Some(p) => {
            println!("{}", tmux(&["capture-pane", "-p", "-t", p, "-S", &format!("-{}", lines.max(0))])?.trim_end());
            // what has scrolled off its top; a full-screen program has none
            let above = tmux(&["display-message", "-p", "-t", p, "#{?alternate_on,0,#{history_size}}"]).ok().and_then(|n| n.trim().parse::<i32>().ok()).unwrap_or(0);
            if above > lines.max(0) { println!("+{} lines above these (all of them: --lines {above})", above - lines.max(0)) }
        }
    }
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

pub fn send(pane: &str, text: Option<&str>, keys: Option<&str>) -> R<()> {
    if text.is_some() == keys.is_some() { return Err(Fail::new("MISSING_OPTION", "send needs --text or --keys, one of the two")) }
    if text.is_some_and(|t| t.chars().any(|c| c.is_control())) {
        return Err(Fail::new("NEWLINE_IN_TYPE", "send --text never presses Enter or other keys").next("send the text, then `send --pane ID --keys enter`"));
    }
    let keys: Vec<String> = keys.unwrap_or_default().split_whitespace().map(tmux_key).collect::<R<_>>()?;
    let tty = tmux(&["display-message", "-p", "-t", pane, "#{pane_tty}"])?;
    if asks_for_a_secret(tty.trim()) {
        return Err(Fail::new("PASSWORD_PROMPT", "that pane is waiting for hidden input, so nothing was sent").next("ask the user to type it"));
    }
    crate::held::mark_sent();
    match text {
        Some(t) => { tmux(&["send-keys", "-t", pane, "-l", "--", t])?; println!("SENT {} chars to {pane} (no Enter sent). Check: `panes --pane {pane}`", t.chars().count()) }
        None => { for k in &keys { tmux(&["send-keys", "-t", pane, "--", k])?; } println!("SENT {} to {pane}", keys.join(" ")) }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    #[test]
    fn keys_in_tmux_words() {
        assert_eq!(super::tmux_key("ctrl+c").ok().as_deref(), Some("C-c"));
        assert_eq!(super::tmux_key("Enter").ok().as_deref(), Some("Enter"));
        assert!(super::tmux_key("hyper+c").is_err() && super::tmux_key("nonsense").is_err());
    }
}
