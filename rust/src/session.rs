//! Finding the desktop when started without its environment, as some MCP clients, cron and SSH do. The idea is from
//! ClaudeLinus: ask a process that certainly belongs to the session.
use std::collections::HashMap;

const TAKEN: &[&str] = &["DISPLAY", "XAUTHORITY", "XDG_RUNTIME_DIR", "DBUS_SESSION_BUS_ADDRESS", "XDG_SESSION_TYPE", "XDG_CURRENT_DESKTOP", "XDG_DATA_DIRS", "XDG_CONFIG_DIRS"];

/// The one session there is, or the one that has our runtime folder. None where that would be a guess.
fn choose(found: Vec<HashMap<String, String>>, runtime: Option<&str>) -> Option<HashMap<String, String>> {
    let mut fit: Vec<_> = match runtime { Some(r) => found.into_iter().filter(|e| e.get("XDG_RUNTIME_DIR").map(String::as_str) == Some(r)).collect(), None => found };
    fit.dedup_by(|a, b| a.get("DISPLAY") == b.get("DISPLAY"));
    (fit.len() == 1).then(|| fit.remove(0))
}

/// Only when DISPLAY is missing. Call it before any thread is started.
pub fn recover() {
    let set = |k: &str| std::env::var(k).ok().filter(|v| !v.is_empty());
    if set("DISPLAY").is_some() { return }
    let found = std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|p| {
        // the private screens run a window manager too, but no session manager. Other users' cannot be read
        if std::fs::read_to_string(p.path().join("comm")).ok()?.trim() != "xfce4-session" { return None }
        let env = std::fs::read(p.path().join("environ")).ok()?;
        let vars: HashMap<String, String> = env.split(|&b| b == 0).filter_map(|v| String::from_utf8_lossy(v).split_once('=').map(|(k, v)| (k.to_string(), v.to_string()))).collect();
        vars.contains_key("DISPLAY").then_some(vars)
    }).collect();
    let Some(session) = choose(found, set("XDG_RUNTIME_DIR").as_deref()) else { return };
    for k in TAKEN { if let (None, Some(v)) = (set(k), session.get(*k)) { std::env::set_var(k, v); } }
    std::env::set_var("HAND_SESSION_FOUND", "1");
}

#[cfg(test)]
mod tests {
    use super::choose;
    #[test]
    fn a_session_is_never_guessed() {
        let s = |d: &str, r: &str| [("DISPLAY".to_string(), d.to_string()), ("XDG_RUNTIME_DIR".to_string(), r.to_string())].into_iter().collect();
        let shown = |c: Option<std::collections::HashMap<String, String>>| c.map(|e| e["DISPLAY"].clone());
        assert_eq!(shown(choose(vec![s(":0", "/a")], None)).as_deref(), Some(":0"));
        assert_eq!(shown(choose(vec![s(":0", "/a"), s(":1", "/b")], None)), None);
        assert_eq!(shown(choose(vec![s(":0", "/a"), s(":1", "/b")], Some("/b"))).as_deref(), Some(":1"));
        assert_eq!(shown(choose(vec![s(":0", "/a")], Some("/b"))), None);
    }
}
