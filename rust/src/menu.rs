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

pub fn extra(program: &str) -> Extra {
    let home = std::env::var("HOME").unwrap_or_default();
    let own = std::env::var("XDG_DATA_HOME").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| format!("{home}/.local/share"));
    let shared = std::env::var("XDG_DATA_DIRS").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let dirs: Vec<PathBuf> = std::iter::once(own.as_str()).chain(shared.split(':'))
        .chain(["/var/lib/snapd/desktop", "/var/lib/flatpak/exports/share"])
        .map(|d| Path::new(d).join("applications")).collect();
    find(&dirs, program)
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
