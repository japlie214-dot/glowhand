//! A window of the agent's own. Many programs that are open already put a new document into the window that is there, as one more tab; that window is the
//! person's, and two would write in one place without either wanting to. The program itself is asked how it opens a new one.
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// What `program --help` says, asked without a screen, so that nothing can open. A program that does not answer at once is let go.
fn help(program: &str) -> Option<String> {
    use std::io::Read;
    use std::os::unix::process::CommandExt;
    let mut c = Command::new(program);
    c.arg("--help").env_remove("DISPLAY").env_remove("WAYLAND_DISPLAY").stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null()).process_group(0);
    let mut child = c.spawn().ok()?;
    let mut out = child.stdout.take()?;
    let (tell, told) = std::sync::mpsc::channel();
    std::thread::spawn(move || { let mut t = vec![]; let _ = out.by_ref().take(200_000).read_to_end(&mut t); let _ = tell.send(String::from_utf8_lossy(&t).into_owned()); });
    let said = told.recv_timeout(Duration::from_millis(1500)).ok();
    let end = Instant::now() + Duration::from_millis(200);
    while child.try_wait().ok()?.is_none() {
        if Instant::now() > end { unsafe { libc::kill(-(child.id() as i32), libc::SIGKILL); } let _ = child.wait(); break }
        crate::sleep(10);
    }
    said
}

/// The option with which it opens a new window, read from its own help.
fn option(help: &str) -> Option<String> {
    let words = |l: &str| l.split([' ', ',', '\t', '[', ']']).filter(|w| w.starts_with("--")).map(|w| w.trim_end_matches(['.', ':']).to_string()).collect::<Vec<_>>();
    for l in help.lines() { if let Some(o) = words(l).into_iter().find(|o| o == "--new-window") { return Some(o) } }
    // `-w, --window   Force open in a new window`
    if let Some(o) = help.lines().filter(|l| l.to_lowercase().contains("in a new window")).find_map(|l| words(l).into_iter().find(|o| !o.contains('='))) { return Some(o) }
    // `--opening-mode=MODE  File opening mode: "tab", "window" or "mixed"`
    help.lines().find(|l| ["\"window\"", "'window'", "|window", "window|"].iter().any(|w| l.contains(w)))
        .and_then(|l| words(l).into_iter().find_map(|o| o.split_once('=').map(|(o, _)| format!("{o}=window"))))
}

/// What to add when this program is started, so that it does not come into a window that is there.
pub fn way(program: &str, args: &[String]) -> Option<String> {
    let o = help(program).and_then(|h| option(&h)).or_else(|| crate::menu::new_window(program))?;
    let name = o.split('=').next().unwrap_or_default();
    (!args.iter().any(|a| a == "--" || a.split('=').next() == Some(name))).then_some(o)
}

/// Whether this window is one of that program's.
pub fn is_of(s: &crate::x::X, w: u32, program: &str) -> bool {
    let name = std::path::Path::new(program).file_name().map(|n| n.to_string_lossy().to_lowercase()).unwrap_or_default();
    let of = std::fs::read_link(format!("/proc/{}/exe", s.pid(w))).ok().and_then(|p| p.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    !name.is_empty() && (of.as_deref() == Some(&name) || s.class(w).to_lowercase().split(['.', '-', ' ']).any(|c| c == name) || s.class(w).to_lowercase() == name)
}

#[cfg(test)]
mod tests {
    #[test]
    fn the_programs_own_words_tell_the_way() {
        let o = |t: &str| super::option(t);
        assert_eq!(o("  -o, --opening-mode=MODE     File opening mode: \"tab\", \"window\" or \"mixed\" (open tabs in a new window)").as_deref(), Some("--opening-mode=window"));
        assert_eq!(o("  --new-tab\n  --new-window, -w   Create a new top-level window").as_deref(), Some("--new-window"));
        assert_eq!(o("  -w, --window              Force open in a new window").as_deref(), Some("--window"));
        assert_eq!(o("  --fullscreen  Start with a full window\n  --window-size=W,H"), None);
        assert_eq!(o(""), None);
    }
}
