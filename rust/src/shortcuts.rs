//! `hand shortcuts`: the keyboard shortcuts of the desktop, or of one app, written the way `hand key` takes them.
use crate::error::R;
use std::collections::BTreeMap;

/// "<Primary><Shift>Page_Down" -> "ctrl+shift+pagedown". None for an empty accelerator.
pub fn accel(a: &str) -> Option<String> {
    let mut out = vec![];
    let mut rest = a.trim();
    while let Some(r) = rest.strip_prefix('<') {
        let (m, after) = r.split_once('>')?;
        out.push(match m.to_lowercase().as_str() { "primary" | "control" | "ctrl" | "ctl" => "ctrl", "shift" => "shift", "alt" | "mod1" | "meta" => "alt", "super" | "mod4" => "super", _ => return None }.to_string());
        rest = after;
    }
    if rest.is_empty() { return None }
    let key = match rest {
        "Return" => "enter", "Escape" => "esc", "Page_Up" | "Prior" => "pageup", "Page_Down" | "Next" => "pagedown",
        "plus" => "+", "minus" => "-", "equal" => "=", "comma" => ",", "period" => ".", "slash" => "/", "backslash" => "\\",
        "semicolon" => ";", "apostrophe" => "'", "grave" => "`", "bracketleft" => "[", "bracketright" => "]", "question" => "?",
        k => return Some({ out.push(k.to_lowercase()); out.join("+") }),
    };
    out.push(key.to_string());
    Some(out.join("+"))
}

/// What an accessibility key binding ("mnemonic;menu path;accelerator") says to press.
pub fn binding(b: &str) -> Option<String> {
    let mut f = b.split(';');
    let (_, path, direct) = (f.next(), f.next().unwrap_or(""), f.next().unwrap_or(""));
    if let Some(k) = accel(direct) { return Some(k) }
    // no accelerator: the menu path, pressed one after another
    let steps: Vec<String> = path.split(':').filter_map(accel).collect();
    if steps.is_empty() { None } else { Some(steps.join(" ")) }
}

/// A shortcut written into a control's own label or tooltip, e.g. "New session Ctrl+N".
pub fn in_label(label: &str) -> Option<(String, String)> {
    let words: Vec<&str> = label.split_whitespace().collect();
    let at = words.iter().position(|w| { let l = w.trim_start_matches('(').to_lowercase(); ["ctrl+", "alt+", "super+", "shift+"].iter().any(|m| l.starts_with(m)) && l.len() > 4 })?;
    let keys = words[at].trim_matches(|c| c == '(' || c == ')').to_lowercase();
    let name = words.iter().enumerate().filter(|(i, _)| *i != at).map(|(_, w)| *w).collect::<Vec<_>>().join(" ");
    Some((keys, name))
}

/// The desktop's own shortcuts: window manager and launch commands.
fn desktop() -> Vec<(String, String)> {
    let Ok(out) = std::process::Command::new("xfconf-query").args(["-c", "xfce4-keyboard-shortcuts", "-lv"]).output() else { return vec![] };
    let mut found = BTreeMap::new();
    let text = String::from_utf8_lossy(&out.stdout).into_owned();
    // custom entries win over defaults for the same key
    for layer in ["default", "custom"] {
        for line in text.lines() {
            let Some((path, value)) = line.split_once(char::is_whitespace) else { continue };
            let mut parts = path.splitn(4, '/').skip(1);
            let (Some(kind), Some(l), Some(key)) = (parts.next(), parts.next(), parts.next()) else { continue };
            if l != layer || key.contains('/') { continue }
            let value = value.trim();
            if matches!(value, "true" | "false") { continue }
            let what = if kind == "xfwm4" { value.trim_end_matches("_key").replace('_', " ") } else { format!("run {value}") };
            if let Some(k) = accel(key) { found.insert(k, what); }
        }
    }
    found.into_iter().collect()
}

/// Accelerator files GTK apps keep; a commented line is the built-in default.
fn accel_files(app: &str) -> Vec<(String, String)> {
    let home = std::env::var("HOME").unwrap_or_default();
    let short = app.to_lowercase().replace("xfce4-", "");
    let mut out = vec![];
    for path in [format!("{home}/.config/{app}/accels.scm"), format!("{home}/.config/xfce4/{short}/accels.scm")] {
        for line in std::fs::read_to_string(path).unwrap_or_default().lines() {
            let Some(body) = line.trim_start_matches([';', ' ']).strip_prefix("(gtk_accel_map_path ") else { continue };
            let q: Vec<&str> = body.split('"').collect();
            if q.len() < 4 { continue }
            if let Some(k) = accel(q[3]) { out.push((k, q[1].rsplit('/').next().unwrap_or(q[1]).replace('-', " "))); }
        }
    }
    out
}

pub fn run(window: Option<u32>, s: &crate::x::X, want: Option<String>, max: usize) -> R<()> {
    let mut groups: Vec<(&str, Vec<(String, String)>)> = vec![];
    match window {
        None => groups.push(("desktop", desktop())),
        Some(w) => {
            let pid = s.pid(w);
            let app = std::fs::read_to_string(format!("/proc/{pid}/comm")).map(|c| c.trim().to_string()).unwrap_or_default();
            let mut shown = vec![];
            if let Ok((ax, root)) = crate::quietly(|| crate::root_of(s, w)) {
                for (name, keys, extra) in crate::quietly(|| ax.bindings(root)) {
                    let name = name.replace('\u{fffc}', "").trim().replace('\n', " ");
                    let found = if keys.contains(';') && keys.len() > 1 { binding(&keys) } else { accel(&keys) };
                    if let Some(k) = found { shown.push((k, name.clone())); }
                    if !extra.is_empty() { shown.push((extra.to_lowercase(), name.clone())); }
                    if let Some(found) = in_label(&name) { shown.push(found); }
                }
            }
            groups.push(("shown by the app", shown));
            groups.push(("app's accelerator file", accel_files(&app)));
        }
    }
    let mut seen = std::collections::HashSet::new();
    let (mut total, mut more) = (0, 0);
    for (from, list) in groups {
        let mut head = false;
        for (keys, what) in list {
            if what.is_empty() || !seen.insert((keys.clone(), what.to_lowercase())) { continue }
            if want.as_ref().map(|m| !what.to_lowercase().contains(m) && !keys.contains(m)).unwrap_or(false) { continue }
            if total == max { more += 1; continue }
            if !head { println!("# {from}"); head = true }
            println!("{keys:<22} {what}");
            total += 1;
        }
    }
    if more > 0 { println!("+{more} more (narrow with --match or raise --max)") }
    if total == 0 { println!("NO_SHORTCUTS_FOUND. The app may not publish them: hover its buttons, open its menus, or look for its own shortcut list (often ctrl+? or F1).") }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accelerators_become_key_command_words() {
        assert_eq!(accel("<Primary><Shift>Page_Down").unwrap(), "ctrl+shift+pagedown");
        assert_eq!(accel("<Super>e").unwrap(), "super+e");
        assert_eq!(accel("F11").unwrap(), "f11");
        assert_eq!(accel(""), None);
        assert_eq!(binding(";;"), None);
        assert_eq!(binding("p;<Alt>f:p;<Control>p").unwrap(), "ctrl+p");
        assert_eq!(binding("o;<Alt>f:o;").unwrap(), "alt+f o");
        assert_eq!(in_label("New session Ctrl+N").unwrap(), ("ctrl+n".into(), "New session".into()));
        assert_eq!(in_label("Save (Ctrl+S)").unwrap().0, "ctrl+s");
    }
}
