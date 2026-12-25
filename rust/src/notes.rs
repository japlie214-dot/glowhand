//! What the agent has found out about an app, kept for its later sessions: `launch` shows it when the app opens.
use crate::error::{Fail, R};
use std::path::PathBuf;

const MOST: usize = 12;
const LONGEST: usize = 300;

pub fn data(kind: &str, app: &str) -> PathBuf {
    let home = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(std::env::var_os("HOME").unwrap_or_default()).join(".local/share"));
    let safe: String = app.to_lowercase().chars().map(|c| if c.is_ascii_alphanumeric() || c == '-' { c } else { '_' }).collect();
    home.join("glowhand").join(kind).join(safe)
}
fn all(app: &str) -> Vec<String> { std::fs::read_to_string(data("notes", app)).unwrap_or_default().lines().map(String::from).collect() }

/// The notes on an app, for when it is opened.
pub fn show(app: &str) {
    for (i, n) in all(app).iter().enumerate() { println!("NOTE {} on {app}: {n}", i + 1) }
}

pub fn run(app: &str, add: Option<&str>, forget: Option<usize>) -> R<()> {
    let mut notes = all(app);
    if let Some(n) = forget {
        if n == 0 || n > notes.len() { return Err(Fail::new("NO_SUCH_NOTE", format!("{app} has {} notes", notes.len()))) }
        notes.remove(n - 1);
    }
    if let Some(t) = add {
        let t: String = t.split_whitespace().collect::<Vec<_>>().join(" ");
        let long = t.chars().count();
        if long > LONGEST { return Err(Fail::new("NOTE_TOO_LONG", format!("a note may have {LONGEST} characters and this has {long}; it was not kept")).next("say it in fewer words, or in two notes")) }
        if t.is_empty() { return Err(Fail::new("MISSING_VALUE", "--add needs what is to be noted")) }
        if notes.len() >= MOST { return Err(Fail::new("TOO_MANY_NOTES", format!("{app} has {MOST} notes already, and all are shown each time")).next("drop one with --forget N, or say two in one")) }
        if !notes.contains(&t) { notes.push(t) }
    }
    if add.is_some() || forget.is_some() {
        let path = data("notes", app);
        let kept = |e: std::io::Error| Fail::new("NOTE_NOT_KEPT", e.to_string());
        std::fs::create_dir_all(path.parent().unwrap_or(&path)).map_err(kept)?;
        std::fs::write(&path, notes.iter().map(|n| format!("{n}\n")).collect::<String>()).map_err(kept)?;
    }
    if notes.is_empty() { println!("NO_NOTES on {app}") }
    show(app);
    Ok(())
}
