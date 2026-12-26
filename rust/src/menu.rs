//! What the application menu adds when it starts a program: variables and scale flags from its `.desktop` entry.
//! Without them an app set up for a high-resolution screen opens with a tiny interface.
use std::path::{Path, PathBuf};

/// Programs that run something else: their entries say nothing about the program itself.
const RUNNERS: &[&str] = &["env", "sh", "bash", "python", "python3", "flatpak", "snap", "wine", "java", "gtk-launch", "xdg-open"];
const SCALE_FLAGS: &[&str] = &["--force-device-scale-factor", "--high-dpi-support", "--scale-factor"];

#[derive(Default, PartialEq, Clone, Debug)]
pub struct Extra {
    pub env: Vec<(String, String)>,
    pub flags: Vec<String>,
}

fn name(p: &str) -> &str { p.rsplit('/').next().unwrap_or(p) }

/// What one `Exec=` line adds, if it starts `program`.
fn parse(exec: &str, program: &str) -> Option<Extra> {
    let mut words = exec.split_whitespace().map(|w| w.trim_matches('"')).peekable();
    let mut extra = Extra::default();
    let mut first = words.next()?;
    if name(first) == "env" {
        first = loop {
            let w = words.next()?;
            match w.split_once('=') { Some((k, v)) if !k.starts_with('-') => extra.env.push((k.into(), v.trim_matches('"').into())), _ => break w }
        };
    }
    let other_install = first.contains('/') && program.contains('/') && first != program;
    if name(first) != name(program) || other_install { return None }
    extra.flags = words.filter(|w| SCALE_FLAGS.iter().any(|f| w.split('=').next() == Some(f))).map(String::from).collect();
    Some(extra)
}

/// `dirs` in order of priority: an entry hides one of the same file name further down, and the first folder with
/// something to add wins. Entries there that disagree add nothing, as there is no telling which one was meant.
fn find(dirs: &[PathBuf], program: &str) -> Extra {
    if RUNNERS.contains(&name(program)) { return Extra::default() }
    let mut seen = std::collections::HashSet::new();
    for dir in dirs {
        let mut found: Vec<Extra> = vec![];
        for path in std::fs::read_dir(dir).into_iter().flatten().flatten().map(|e| e.path()) {
            if path.extension().is_none_or(|x| x != "desktop") || !seen.insert(path.file_name().map(|n| n.to_owned())) { continue }
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let entry: Vec<&str> = text.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1).take_while(|l| !l.starts_with('[')).collect();
            if entry.contains(&"Hidden=true") { continue }
            let Some(extra) = entry.iter().find_map(|l| l.strip_prefix("Exec=")).and_then(|x| parse(x, program)) else { continue };
            if extra != Extra::default() && !found.contains(&extra) { found.push(extra) }
        }
        match found.len() { 0 => {} 1 => return found.remove(0), _ => break }
    }
    Extra::default()
}

/// An `Exec=` line as words, without the places for files (%U and the like). Quotes as the format has them.
fn words(exec: &str) -> Vec<String> {
    let (mut out, mut word, mut quoted, mut some) = (vec![], String::new(), false, false);
    let mut chars = exec.chars();
    while let Some(c) = chars.next() {
        match c {
            '"' => { quoted = !quoted; some = true }
            '\\' if quoted => word.extend(chars.next()),
            c if c.is_whitespace() && !quoted => if some { out.push(std::mem::take(&mut word)); some = false },
            '%' if !quoted => if chars.next() == Some('%') { word.push('%'); some = true },
            c => { word.push(c); some = true }
        }
    }
    if some { out.push(word) }
    out.retain(|w| !w.is_empty() && w != "@@" && w != "@@u"); // Flatpak's marks around files
    out
}

#[derive(Clone, Debug, PartialEq)]
pub struct App { pub id: String, pub name: String, pub command: Vec<String> }

/// What the application menu holds, an entry of the person's own hiding the system's of the same file name.
fn scan(dirs: &[PathBuf]) -> Vec<App> {
    let mut seen = std::collections::HashSet::new();
    let mut out = vec![];
    for path in dirs.iter().flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten().map(|e| e.path())) {
        if path.extension().is_none_or(|x| x != "desktop") || !seen.insert(path.file_name().map(|n| n.to_owned())) { continue }
        let Ok(text) = std::fs::read_to_string(&path) else { continue };
        let entry: Vec<&str> = text.lines().skip_while(|l| l.trim() != "[Desktop Entry]").skip(1).take_while(|l| !l.starts_with('[')).collect();
        let get = |k: &str| entry.iter().find_map(|l| l.strip_prefix(k)?.trim_start().strip_prefix('=')).map(str::trim);
        if ["Hidden", "NoDisplay", "Terminal"].iter().any(|k| get(k) == Some("true")) { continue }
        let (Some(name), Some(exec)) = (get("Name"), get("Exec")) else { continue };
        let command = words(exec);
        if command.is_empty() { continue }
        out.push(App { id: path.file_stem().unwrap_or_default().to_string_lossy().into_owned(), name: name.into(), command });
    }
    out.sort_by_key(|a| a.name.to_lowercase());
    out
}

pub fn apps() -> Vec<App> { scan(&folders()) }

/// The apps an agent may mean by `asked`: exactly that id or name, else whatever contains it.
pub fn meant(apps: &[App], asked: &str) -> Vec<App> {
    let asked = asked.to_lowercase();
    let pick = |f: &dyn Fn(&App) -> bool| apps.iter().filter(|a| f(a)).cloned().collect::<Vec<_>>();
    for found in [pick(&|a| a.id.to_lowercase() == asked), pick(&|a| a.name.to_lowercase() == asked)] { if !found.is_empty() { return found } }
    pick(&|a| a.name.to_lowercase().contains(&asked) || a.id.to_lowercase().contains(&asked))
}

/// The option with which the menu entry's own "New Window" starts this program.
pub fn new_window(program: &str) -> Option<String> {
    let name = |p: &str| Path::new(p.trim_matches('"')).file_name().map(|n| n.to_string_lossy().into_owned());
    let want = name(program)?;
    folders().iter().flat_map(|d| std::fs::read_dir(d).into_iter().flatten().flatten()).map(|e| e.path()).filter(|p| p.extension().is_some_and(|x| x == "desktop")).find_map(|p| {
        let text = std::fs::read_to_string(p).ok()?;
        let head = text.lines().position(|l| l.to_lowercase().replace(['-', '_'], "").starts_with("[desktop action newwindow"))?;
        let exec = text.lines().skip(head + 1).take_while(|l| !l.starts_with('[')).find_map(|l| l.strip_prefix("Exec="))?;
        let mut words = exec.split_whitespace().filter(|w| *w != "env" && !w.contains('=') || w.starts_with("--"));
        if name(words.next()?)? != want { return None }
        words.find(|w| w.starts_with("--")).map(str::to_string)
    })
}
pub fn extra(program: &str) -> Extra { find(&folders(), program) }

fn folders() -> Vec<PathBuf> {
    let home = std::env::var("HOME").unwrap_or_default();
    let own = std::env::var("XDG_DATA_HOME").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| format!("{home}/.local/share"));
    let shared = std::env::var("XDG_DATA_DIRS").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    std::iter::once(own.as_str()).chain(shared.split(':'))
        .chain(["/var/lib/snapd/desktop", "/var/lib/flatpak/exports/share"])
        .map(|d| Path::new(d).join("applications")).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reads_an_exec_line() {
        let got = parse("env A=1 B=\"two\" /usr/bin/app --started --force-device-scale-factor=2 %U", "app").unwrap();
        assert_eq!(got.env, [("A".into(), "1".into()), ("B".into(), "two".into())]);
        assert_eq!(got.flags, ["--force-device-scale-factor=2"]);
        assert_eq!(parse("app %F", "/usr/bin/app"), Some(Extra::default()));
        assert!(parse("env A=1 other", "app").is_none() && parse("/opt/app", "/usr/bin/app").is_none());
    }
    #[test]
    fn a_menu_entry_becomes_a_command() {
        assert_eq!(words(r#"env A=1 "/opt/my app/run" --x="a b" %U"#), ["env", "A=1", "/opt/my app/run", "--x=a b"]);
        assert_eq!(words("app @@u %u @@ 100%%"), ["app", "100%"]);
        let app = |id: &str, name: &str| App { id: id.into(), name: name.into(), command: vec!["x".into()] };
        let all = [app("org.gnome.Calculator", "Calculator"), app("a", "Files"), app("b", "Files backup")];
        assert_eq!(meant(&all, "calculator").len(), 1);
        assert_eq!(meant(&all, "files")[0].id, "a");
        assert_eq!(meant(&all, "file").len(), 2);
        assert!(meant(&all, "nope").is_empty());
    }
    #[test]
    fn the_users_entry_wins_and_a_disagreement_adds_nothing() {
        let root = std::env::temp_dir().join(format!("glowhand-menu-{}", std::process::id()));
        let (user, system) = (root.join("user"), root.join("system"));
        for (dir, file, exec) in [(&user, "a.desktop", "env S=2 app"), (&system, "a.desktop", "env S=9 app"),
                                  (&system, "b.desktop", "env S=1 app"), (&system, "c.desktop", "env S=3 two"), (&system, "d.desktop", "env S=4 two")] {
            std::fs::create_dir_all(dir).unwrap();
            std::fs::write(dir.join(file), format!("[Desktop Entry]\nExec={exec}\n[Desktop Action x]\nExec=env S=7 app\n")).unwrap();
        }
        let dirs = [user, system];
        assert_eq!(find(&dirs, "app").env, [("S".into(), "2".into())]);
        assert_eq!(find(&dirs, "two"), Extra::default());
        std::fs::remove_dir_all(root).unwrap();
    }
}
