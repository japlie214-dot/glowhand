//! What an action did where nobody can see it: what a copy put on the clipboard, which file a save wrote.
use crate::x::X;
use crate::*;
use std::time::{Duration, Instant, SystemTime};

/// What there was before an action, if it is one with an effect out of sight.
pub struct Before { copy: Option<Option<u32>>, save: bool, dialog: bool, from: SystemTime }

fn keys(a: &Args) -> Vec<String> {
    if a.cmd != "key" { return vec![] }
    a.get("keys").unwrap_or_default().to_lowercase().split_whitespace().map(|k| k.replace("control", "ctrl")).collect()
}
fn copies(keys: &[String]) -> bool { keys.last().is_some_and(|k| matches!(k.as_str(), "ctrl+c" | "ctrl+x" | "ctrl+insert" | "ctrl+shift+c")) }
fn saves(keys: &[String], name: &str) -> bool {
    keys.iter().any(|k| matches!(k.as_str(), "ctrl+s" | "ctrl+shift+s")) || name.to_lowercase().split(|c: char| !c.is_alphanumeric()).any(|w| matches!(w, "save" | "export" | "download" | "overwrite" | "replace" | "simpan" | "ekspor" | "speichern"))
}

pub fn before(s: &X, w: u32, a: &Args) -> Before {
    let (k, name) = (keys(a), a.get("match").unwrap_or_default());
    // in a terminal ctrl+c stops a program
    let copy = copies(&k) && !(k.last().is_some_and(|k| k == "ctrl+c") && paste_keys(s, w) != "ctrl+v");
    let dialog = w != 0 && s.is_dialog(w);
    Before { copy: copy.then(|| s.clipboard_time()), save: saves(&k, &name) || dialog && saves(&[], &s.title(w)), dialog, from: SystemTime::now() }
}

/// Says it, once the action has been done.
pub fn say(s: &X, w: u32, b: &Before) {
    if let Some(old) = b.copy {
        let now = s.clipboard_time();
        if old.is_some() && old == now { println!("COPIED nothing: the clipboard is as it was. Is something selected?"); }
        else {
            match s.clipboard_peek() {
                Some(clip::Held::Text(t)) => println!("COPIED {}", brief(&t)),
                Some(clip::Held::Secret) => println!("COPIED something its owner marks as secret"),
                Some(clip::Held::Other(kind)) => println!("COPIED {kind}"),
                None => {}
            }
        }
    }
    // a dialog that closed may have been the one that asks for the file's name
    if b.save || b.dialog && !s.windows().contains(&w) {
        let start = Instant::now();
        let mut files = written(b.from);
        while b.save && files.is_empty() && start.elapsed() < Duration::from_millis(600) { sleep(100); files = written(b.from); }
        for (f, size) in files.iter().take(3) { println!("WRITTEN {f} ({size} bytes)") }
        if files.len() > 3 { println!("WRITTEN {} more files", files.len() - 3) }
    }
}

fn brief(t: &str) -> String {
    let n = t.chars().count();
    let lines = t.lines().count();
    let start: String = t.chars().take(60).collect();
    format!("{n} characters{}: {:?}{}", if lines > 1 { format!(" in {lines} lines") } else { String::new() }, start, if n > 60 { "…" } else { "" })
}

/// Files in the person's folders written since. By which program is not known, so /tmp, where many write, is left out.
fn written(from: SystemTime) -> Vec<(String, u64)> {
    let home = std::env::var("HOME").unwrap_or_default();
    let began = Instant::now();
    let mut out = vec![];
    // a file's time is kept a little coarser than the clock
    let from = from - Duration::from_millis(10);
    let mut stack = vec![(std::path::PathBuf::from(&home), 0)];
    while let Some((d, depth)) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            if began.elapsed().as_millis() > 300 { return out }
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') { continue }
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() { if depth < 4 && !matches!(name.as_str(), "node_modules" | "target" | "snap") { stack.push((e.path(), depth + 1)) } }
            else if m.is_file() && m.modified().is_ok_and(|t| t >= from) { out.push((e.path().display().to_string(), m.len())) }
        }
    }
    out.sort(); out.dedup();
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn copies_and_saves_are_known_by_their_keys_or_names() {
        let k = |t: &str| t.split(' ').map(String::from).collect::<Vec<_>>();
        assert!(copies(&k("ctrl+a ctrl+c")) && !copies(&k("ctrl+c ctrl+v")) && !copies(&k("c")));
        assert!(saves(&k("ctrl+s"), "") && saves(&[], "Save As...") && saves(&[], "Export") && !saves(&k("enter"), "Saver"));
    }
    #[test]
    fn what_was_copied_is_told_in_one_line() {
        assert_eq!(brief("alpha beta"), "10 characters: \"alpha beta\"");
        assert!(brief(&"x\n".repeat(50)).starts_with("100 characters in 50 lines: ") && brief(&"x\n".repeat(50)).ends_with('…'));
    }
}
