//! What an action did where nobody can see it: what a copy put on the clipboard, which file a save wrote.
use crate::x::X;
use crate::*;
use std::time::Instant;

/// What there was before an action, if it is one with an effect out of sight.
pub struct Before { copy: Option<Option<u32>>, save: Option<Watch>, windows: Vec<u32>, named: Vec<String>, titles: Vec<(u32, String)>, pressed: bool, began: std::time::SystemTime }

impl Before { /// Whether what it did is told by `say`.
    pub fn tells(&self) -> bool { self.copy.is_some() || self.save.is_some() } }

/// Whether this leaves a dialog without saving anything.
fn leaves(keys: &[String], name: &str) -> bool {
    keys.last().is_some_and(|k| matches!(k.as_str(), "escape" | "esc" | "alt+f4")) || matches!(name.trim().trim_start_matches('_').to_lowercase().as_str(), "cancel" | "close" | "batal" | "abbrechen")
}

/// The files with their whole path in the fields of a dialog: these may lie outside the home folder.
fn named(s: &X, w: u32) -> Vec<String> {
    let Ok((ax, nodes)) = access(s, w) else { return vec![] };
    nodes.iter().filter(|n| matches!(n.role.as_str(), "text" | "entry")).filter_map(|n| ax.field_text(n.obj))
        .map(|t| t.trim().to_string()).filter(|t| t.starts_with('/') && !t.ends_with('/') && !t.contains('\n')).collect()
}

/// The file with its whole path that a title names, whatever mark stands before it: `*/tmp/letter.txt - Editor`.
pub fn in_title(t: &str) -> Option<String> {
    let t = &t[t.find('/').filter(|&i| !t[..i].contains(char::is_alphanumeric))?..];
    let ends = std::iter::once(t.len()).chain(t.char_indices().rev().filter(|c| c.1 == ' ').map(|c| c.0));
    ends.map(|e| &t[..e]).find(|p| std::path::Path::new(p).is_file()).map(str::to_string)
}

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
    // writing in a dialog saves nothing yet, only what ends it does
    let ends = match a.cmd.as_str() { "click" | "press" => true, "key" => k.last().is_some_and(|k| matches!(k.as_str(), "enter" | "return" | "kp_enter" | "space") || k.starts_with("alt+")), _ => false };
    let save = !leaves(&k, &name) && (saves(&k, &name) || dialog && ends && saves(&[], &s.title(w)));
    // a dialog tells little by its own title, but the window it belongs to does
    let pid = if w == 0 { 0 } else { s.pid(w) };
    let titles: Vec<(u32, String)> = if w == 0 { vec![] } else { s.windows().into_iter().filter(|&o| o == w || s.transient_for(w) == Some(o) || pid != 0 && s.pid(o) == pid).map(|o| (o, s.title(o))).collect() };
    let mut named = if save && dialog { named(s, w) } else { vec![] };
    if save { named.extend(titles.iter().filter_map(|t| in_title(&t.1))); }
    Before { titles, pressed: matches!(a.cmd.as_str(), "click" | "press"), copy: copy.then(|| s.clipboard_time()), windows: s.windows(), named, save: if save { Watch::new() } else { None }, began: std::time::SystemTime::now() }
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
    let Some(watch) = &b.save else { new_titles(s, b); return };
    let start = Instant::now();
    let mut files: Vec<String> = vec![];
    let asks = || s.windows().iter().any(|n| !b.windows.contains(n));
    // the app's windows name the file they show; other programs write files of their own all the time
    let pid = s.pid(w);
    let titles = || s.windows().into_iter().filter(|&o| o == w || pid != 0 && s.pid(o) == pid).map(|o| s.title(o)).collect::<Vec<_>>();
    let mut own: Vec<String> = vec![];
    while own.is_empty() && start.elapsed().as_millis() < 900 && !asks() {
        sleep(60);
        for f in watch.written() { if !files.contains(&f) { files.push(f) } }
        let titles = titles();
        own = files.iter().filter(|f| shows(&titles, f)).cloned().collect();
        // the clock of a disk ticks more slowly than ours
        let since = b.began - std::time::Duration::from_millis(20);
        let shown: Vec<String> = titles.iter().filter_map(|t| in_title(t)).collect();
        for f in b.named.iter().chain(&shown) { if !own.contains(f) && std::fs::metadata(f).and_then(|m| m.modified()).is_ok_and(|t| t >= since) { own.push(f.clone()) } }
    }
    own.iter().for_each(|f| crate::diary::wrote(f));
    for f in own.iter().take(3) { println!("WRITTEN {f} ({} bytes)", std::fs::metadata(f).map_or(0, |m| m.len())) }
    if own.len() > 3 { println!("WRITTEN and {} more", own.len() - 3) }
    // a question that opened says itself that nothing is saved yet
    // many programs mark a title while something is not saved, or put the new name there
    if new_titles(s, b) || !own.is_empty() || asks() { return }
    // "Save" on a page or in a menu often keeps no file at all; when it showed something, that is what it did
    if files.is_empty() && b.pressed && SHOWED.load(std::sync::atomic::Ordering::Relaxed) { return }
    let other = crate::brief::list(&files, 3, ", ");
    if !files.is_empty() { println!("NOTE written meanwhile, by which program is not known: {other}. Check that it is what you saved") }
    else { println!("NOTE no file was seen being written{} so far: it may ask for more first, nothing had changed, or it is saved elsewhere. Check it", if watch.whole { " in the home folder" } else { " in the part of the home folder that could be watched" }) }
}

/// The titles that are other ones now. True when there are any.
fn new_titles(s: &X, b: &Before) -> bool {
    let now = s.windows();
    let mut any = false;
    for (o, was) in b.titles.iter().filter(|t| now.contains(&t.0)) {
        let is = s.title(*o);
        // that a mark for unsaved work appears is no news, only that it goes
        let same = b.save.is_none() && is.chars().filter(|c| c.is_alphanumeric()).eq(was.chars().filter(|c| c.is_alphanumeric()));
        if is != *was && !same && !is.is_empty() && !was.is_empty() { println!("TITLE {:?}, it was {:?}", crate::brief::name(&is, 80), crate::brief::name(was, 80)); any = true }
    }
    any
}

/// Whether a window's title names this file.
pub fn shows(titles: &[String], file: &str) -> bool {
    let name = file.rsplit('/').next().unwrap_or(file).to_lowercase();
    let stem = name.rsplit_once('.').map_or(name.as_str(), |p| p.0);
    // whole words only: "a.txt" is not in "data.txt"
    let names = |t: &str, n: &str| t.match_indices(n).any(|(i, _)| { let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric() && !matches!(c, '_' | '-' | '.')); edge(t[..i].chars().next_back()) && edge(t[i + n.len()..].chars().next()) });
    titles.iter().map(|t| t.to_lowercase()).any(|t| names(&t, &name) || stem.chars().count() > 2 && names(&t, stem))
}

fn brief(t: &str) -> String {
    let n = t.chars().count();
    let lines = t.lines().count();
    let start: String = t.chars().take(60).collect();
    format!("{n} characters{}: {:?}{}", if lines > 1 { format!(" in {lines} lines") } else { String::new() }, start, if n > 60 { "…" } else { "" })
}

/// The kernel tells which files in the person's folders are written to their end, however many others there are.
pub struct Watch { fd: i32, dirs: std::collections::HashMap<i32, std::path::PathBuf>, whole: bool }
impl Drop for Watch { fn drop(&mut self) { unsafe { libc::close(self.fd); } } }
impl Watch {
    fn new() -> Option<Watch> { Watch::on(std::path::PathBuf::from(std::env::var("HOME").ok()?)) }
    fn on(home: std::path::PathBuf) -> Option<Watch> {
        use std::os::unix::ffi::OsStrExt;
        let fd = unsafe { libc::inotify_init1(libc::IN_NONBLOCK | libc::IN_CLOEXEC) };
        if fd < 0 { return None }
        let mut w = Watch { fd, dirs: Default::default(), whole: true };
        let began = Instant::now();
        // the folders nearest to the home folder first
        let mut next = std::collections::VecDeque::from([(home, 0)]);
        while let Some((d, depth)) = next.pop_front() {
            if began.elapsed().as_millis() > 700 { w.whole = false; break }
            let Ok(path) = std::ffi::CString::new(d.as_os_str().as_bytes()) else { continue };
            let id = unsafe { libc::inotify_add_watch(fd, path.as_ptr(), libc::IN_CLOSE_WRITE | libc::IN_MOVED_TO | libc::IN_ONLYDIR) };
            if id < 0 { w.whole = false; continue }
            for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
                let name = e.file_name();
                let name = name.to_string_lossy();
                if name.starts_with('.') || !e.file_type().is_ok_and(|t| t.is_dir()) || matches!(&*name, "node_modules" | "target" | "snap") { continue }
                if depth < 6 { next.push_back((e.path(), depth + 1)) } else { w.whole = false }
            }
            w.dirs.insert(id, d);
        }
        Some(w)
    }
    /// The files written since the last time this was asked.
    fn written(&self) -> Vec<String> {
        let (mut out, mut buf) = (vec![], vec![0u8; 65536]);
        loop {
            let n = unsafe { libc::read(self.fd, buf.as_mut_ptr().cast(), buf.len()) };
            if n <= 0 { return out }
            let mut at = 0;
            while at + 16 <= n as usize {
                let word = |o: usize| u32::from_ne_bytes([buf[at + o], buf[at + o + 1], buf[at + o + 2], buf[at + o + 3]]);
                let (id, mask, len) = (word(0) as i32, word(4), word(12) as usize);
                let name = String::from_utf8_lossy(&buf[at + 16..at + 16 + len]).trim_end_matches('\0').to_string();
                at += 16 + len;
                if name.is_empty() || name.starts_with('.') || mask & libc::IN_ISDIR != 0 { continue }
                if let Some(d) = self.dirs.get(&id) { let f = d.join(name).display().to_string(); if !out.contains(&f) { out.push(f) } }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_title_tells_the_file_whatever_stands_round_it() {
        let f = std::env::temp_dir().join(format!("glowhand title {}.txt", std::process::id()));
        std::fs::write(&f, "").unwrap();
        let p = f.display().to_string();
        assert_eq!(in_title(&format!("*{p} - Editor")), Some(p.clone()));
        assert_eq!(in_title(&format!("{p}")), Some(p));
        assert_eq!(in_title("a/b - Editor"), None);
        std::fs::remove_file(&f).unwrap();
    }
    #[test]
    fn copies_and_saves_are_known_by_their_keys_or_names() {
        let k = |t: &str| t.split(' ').map(String::from).collect::<Vec<_>>();
        assert!(copies(&k("ctrl+a ctrl+c")) && !copies(&k("ctrl+c ctrl+v")) && !copies(&k("c")));
        assert!(saves(&k("ctrl+s"), "") && saves(&[], "Save As...") && saves(&[], "Export") && !saves(&k("enter"), "Saver"));
    }
    #[test]
    fn a_saved_file_is_the_one_the_window_names() {
        let t = |t: &str| vec![t.to_string()];
        assert!(shows(&t("*note.txt - Mousepad"), "/h/note.txt") && shows(&t("~/work/note.txt - Mousepad"), "/h/work/note.txt") && shows(&t("report - Writer"), "/h/report.docx"));
        assert!(!shows(&t("note.txt - Mousepad"), "/h/background.log") && !shows(&t("mynote.txt"), "/h/note.txt") && !shows(&t("a b"), "/h/a.txt"));
    }
    #[test]
    fn a_file_among_very_many_is_seen() {
        let d = std::env::temp_dir().join(format!("glowhand-watch-{}", std::process::id()));
        for i in 0..20 { std::fs::create_dir_all(d.join(format!("Archive/{i}"))).unwrap(); for k in 0..200 { std::fs::write(d.join(format!("Archive/{i}/{k}")), "").unwrap(); } }
        std::fs::create_dir_all(d.join("Projects/x/y/z")).unwrap();
        let w = Watch::on(d.clone()).unwrap();
        std::fs::write(d.join("Projects/x/y/z/c.txt"), "hello").unwrap();
        std::fs::write(d.join(".hidden"), "hello").unwrap();
        std::fs::write(d.join("part"), "x").unwrap(); std::fs::rename(d.join("part"), d.join("whole.txt")).unwrap();
        let f = w.written();
        std::fs::remove_dir_all(&d).unwrap();
        assert!(w.whole && f.iter().any(|f| f.ends_with("/z/c.txt")) && f.iter().any(|f| f.ends_with("/whole.txt")) && !f.iter().any(|f| f.contains("hidden")), "{f:?}");
    }
    #[test]
    fn what_was_copied_is_told_in_one_line() {
        assert_eq!(brief("alpha beta"), "10 characters: \"alpha beta\"");
        assert!(brief(&"x\n".repeat(50)).starts_with("100 characters in 50 lines: ") && brief(&"x\n".repeat(50)).ends_with('…'));
    }
}
