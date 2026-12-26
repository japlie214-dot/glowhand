//! A second screen for the agent, to work in parallel with the person: the same programs, files and settings, on
//! an invisible X server with its own pointer, keyboard, focus and clipboard. And one Chromium browser profile
//! shared by the person and the agent.
use crate::error::{Fail, R};
use std::collections::HashMap;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Variables of the person's session that must not reach the private screen, or the other way round.
const KEPT: &[&str] = &["PATH", "LANG", "LC_ALL", "TERM", "HAND_MCP", "HAND_SHOTS_FILE", "HAND_CWD_FILE", "HAND_RUN", "HAND_PACE", "GLOWHAND_BROWSER", "XDG_DATA_DIRS"];
/// What makes programs look on the second screen as they do on the first.
const LOOKS: &[&str] = &["PATH", "LANG", "LC_ALL", "XDG_DATA_DIRS", "GDK_SCALE", "GDK_DPI_SCALE", "QT_SCALE_FACTOR", "QT_QPA_PLATFORMTHEME", "GTK_THEME", "XCURSOR_SIZE", "XCURSOR_THEME"];

const SESSION: &str = r#"
exec 3>"$XDG_RUNTIME_DIR/display"
Xvfb -displayfd 3 -screen 0 "$1x24" -nolisten tcp >/dev/null 2>&1 &
x=$!
for _ in $(seq 100); do [ -s "$XDG_RUNTIME_DIR/display" ] && break; sleep 0.1; done
[ -s "$XDG_RUNTIME_DIR/display" ] || exit 1
export DISPLAY=":$(cat "$XDG_RUNTIME_DIR/display")"
exec dbus-run-session -- bash -c '
  command -v xfsettingsd >/dev/null && xfsettingsd >/dev/null 2>&1 &
  xfwm4 --compositor=on >/dev/null 2>&1 &
  xfdesktop >/dev/null 2>&1 &
  xfce4-panel >/dev/null 2>&1 &
  gsettings set org.gnome.desktop.interface toolkit-accessibility true 2>/dev/null
  for _ in $(seq 50); do xprop -root _NET_SUPPORTING_WM_CHECK 2>/dev/null | grep -q window && break; sleep 0.1; done
  sleep 1
  sleep 1
  env > "$XDG_RUNTIME_DIR/env.new" && mv "$XDG_RUNTIME_DIR/env.new" "$XDG_RUNTIME_DIR/env"
  while kill -0 '"$x"' 2>/dev/null; do sleep 1; done'
"#;

pub fn private() -> bool { std::env::var_os("GLOWHAND_PRIVATE").is_some() }
/// The person's own home, also from inside the private screen.
pub fn real_home() -> String { std::env::var("GLOWHAND_HOME").or_else(|_| std::env::var("HOME")).unwrap_or_else(|_| "/".into()) }
fn config_home() -> PathBuf { std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(real_home()).join(".config")) }
fn data() -> PathBuf { PathBuf::from(real_home()).join(".local/share/glowhand") }
fn runtime() -> PathBuf {
    PathBuf::from(std::env::var("XDG_RUNTIME_DIR").unwrap_or_else(|_| format!("/tmp/glowhand-{}", unsafe { libc::getuid() }))).join("glowhand-screen")
}

fn environ(pid: u32) -> Vec<String> {
    std::fs::read(format!("/proc/{pid}/environ")).unwrap_or_default().split(|&b| b == 0).map(|v| String::from_utf8_lossy(v).into_owned()).collect()
}
/// Everything running on the private screen: whatever has its runtime folder.
fn processes() -> Vec<u32> {
    let mark = format!("XDG_RUNTIME_DIR={}", runtime().display());
    std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|e| e.file_name().to_str()?.parse::<u32>().ok())
        .filter(|&p| p != std::process::id() && environ(p).iter().any(|v| *v == mark)).collect()
}

/// The private screen's environment, if it is up.
fn running() -> Option<HashMap<String, String>> {
    let text = std::fs::read_to_string(runtime().join("env")).ok()?;
    let vars: HashMap<String, String> = text.lines().filter_map(|l| l.split_once('=')).map(|(k, v)| (k.into(), v.into())).collect();
    let number = vars.get("DISPLAY")?.strip_prefix(':')?.split('.').next()?.to_string();
    let up = !processes().is_empty() && PathBuf::from(format!("/tmp/.X11-unix/X{number}")).exists();
    up.then_some(vars)
}

fn start(size: &str) -> R<HashMap<String, String>> {
    let fail = |why: String| Fail::new("SCREEN_NOT_STARTED", "the private screen could not be started").found(why);
    if let Some(v) = running() { return Ok(v) }
    for p in ["Xvfb", "dbus-run-session", "xfwm4", "xprop"] {
        if !std::env::var("PATH").unwrap_or_default().split(':').any(|d| PathBuf::from(d).join(p).is_file()) {
            return Err(fail(format!("{p} is not installed")).next("ask the user to install: xvfb dbus-x11 xfwm4 xfce4-panel at-spi2-core x11-utils"));
        }
    }
    let (run, home) = (runtime(), real_home());
    stop();
    use std::os::unix::fs::DirBuilderExt;
    let config = run.join("config");
    let _ = std::fs::remove_dir_all(&config);
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&config).map_err(|e| fail(format!("{}: {e}", config.display())))?;
    // the panel and window manager here work on a copy of the desktop's settings, so that two of them never
    // write the person's at once
    for d in ["xfce4", "dconf", "gtk-3.0", "gtk-4.0"] {
        let _ = Command::new("cp").arg("-a").arg(config_home().join(d)).arg(&config).stderr(Stdio::null()).status();
    }
    let mut c = Command::new("bash");
    c.args(["-c", SESSION, "glowhand-screen", size]).env_clear()
        .envs(std::env::vars().filter(|(k, _)| LOOKS.contains(&k.as_str())))
        .env("HOME", &home).env("XDG_CONFIG_HOME", &config).env("XDG_RUNTIME_DIR", &run).env("GLOWHAND_HOME", real_home()).env("GLOWHAND_PRIVATE", "1")
        .env("XDG_SESSION_TYPE", "x11").env("XDG_CURRENT_DESKTOP", "XFCE").env("GTK_MODULES", "gail:atk-bridge")
        .env("GVFS_DISABLE_FUSE", "1").env("LIBGL_ALWAYS_SOFTWARE", "1").env("GSK_RENDERER", "cairo")
        .current_dir(&home).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    unsafe { c.pre_exec(|| { libc::setsid(); Ok(()) }); }
    c.spawn().map_err(|e| fail(e.to_string()))?;
    let t = Instant::now();
    while t.elapsed() < Duration::from_secs(20) {
        if let Some(v) = running() { return Ok(v) }
        std::thread::sleep(Duration::from_millis(100));
    }
    stop();
    Err(fail("it was not ready within 20 s".into()))
}

/// Ask everything on it to close, so that a browser saves its cookies, then insist.
fn stop() -> usize {
    let n = processes().len();
    // the screen itself goes last: apps need it in order to close properly
    let server = |p: &u32| std::fs::read_to_string(format!("/proc/{p}/comm")).is_ok_and(|c| c.trim() == "Xvfb");
    let signal = |s, last: bool| for p in processes().iter().filter(|p| server(p) == last) { unsafe { libc::kill(*p as i32, s) }; };
    for last in [false, true] {
        signal(libc::SIGTERM, last);
        for _ in 0..80 { if processes().iter().all(|p| server(p) != last) { break } std::thread::sleep(Duration::from_millis(100)); }
        signal(libc::SIGKILL, last);
    }
    let _ = std::fs::remove_file(runtime().join("env"));
    let _ = std::fs::remove_file(runtime().join("glowhand/doing"));
    n
}

/// Is this process on the screen this command works on? Chromium browsers overwrite their environment, so when
/// DISPLAY cannot be read the screen itself is asked whether the process has a window there.
pub fn on_this_screen(pid: u32) -> bool {
    // ":1.0" and ":1" are the same screen
    let base = |d: &str| d.split('.').next().unwrap_or("").to_string();
    let here = base(&std::env::var("DISPLAY").unwrap_or_default());
    if let Some(there) = environ(pid).iter().find_map(|v| v.strip_prefix("DISPLAY=")) { return base(there) == here }
    if crate::x::X::open().is_ok_and(|x| x.windows().into_iter().any(|w| x.pid(w) == pid)) { return true }
    // a browser without windows belongs to no screen
    std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|c| String::from_utf8_lossy(&c).contains("--headless"))
}

fn real_size() -> String {
    crate::x::X::open().map(|s| { let (w, h) = s.screen_size(); format!("{w}x{h}") }).unwrap_or_else(|_| "1920x1200".into())
}

/// `screen start [WIDTHxHEIGHT] | view | stop | status | -- COMMAND...`
pub fn run(args: &[String]) -> R<i32> {
    if private() { return Err(Fail::new("ALREADY_PRIVATE", "this command is already on the private screen").next("run it without `screen`")) }
    if crate::run::no_screen() { return Err(crate::run::needs_screen()) }
    match args.first().map(String::as_str) {
        Some("start") => {
            let size = &args.get(1).cloned().unwrap_or_else(real_size);
            if !size.split_once('x').is_some_and(|(w, h)| [w, h].iter().all(|n| n.parse::<u32>().is_ok_and(|n| (200..=8000).contains(&n)))) {
                return Err(Fail::new("BAD_SIZE", format!("{size:?} is not a size like 1920x1200")));
            }
            let v = start(size)?;
            println!("SCREEN_UP display {}\nRun on it with: hand screen -- COMMAND", v["DISPLAY"]);
        }
        Some("stop") => println!("SCREEN_DOWN ({} processes ended)", stop()),
        Some("view") => match running() {
            Some(v) => crate::view::open(&v["DISPLAY"], &runtime())?,
            None => return Err(Fail::new("SCREEN_DOWN", "the second screen is not running, so there is nothing to view").next("start it with `hand screen start`, or by running something on it")),
        },
        Some("status") | None => match running() {
            Some(v) => println!("UP display {}", v["DISPLAY"]),
            None => println!("DOWN"),
        },
        Some("--") if args.len() > 1 => {
            let mut vars = start(&real_size())?;
            // programs run here use the person's own settings, not the copy the panel works on
            vars.remove("XDG_CONFIG_HOME");
            if let Ok(c) = std::env::var("XDG_CONFIG_HOME") { vars.insert("XDG_CONFIG_HOME".into(), c); }
            // `hand` there is this very program, not another one that is installed
            if let Some(dir) = std::env::current_exe().ok().and_then(|e| Some(e.parent()?.to_path_buf())).filter(|d| d.join("hand").exists()) {
                std::env::set_var("PATH", format!("{}:{}", dir.display(), std::env::var("PATH").unwrap_or_default()));
            }
            let status = Command::new(&args[1]).args(&args[2..]).env_clear().envs(&vars)
                .envs(std::env::vars().filter(|(k, _)| KEPT.contains(&k.as_str())))
                .current_dir(std::env::current_dir().unwrap_or_else(|_| "/".into()))
                .status().map_err(|e| Fail::new("PROGRAM_NOT_FOUND", format!("could not run {:?}", args[1])).found(e.to_string()))?;
            return Ok(status.code().unwrap_or(1));
        }
        _ => return Err(Fail::new("BAD_SCREEN_COMMAND", "screen takes: start [WxH] | view | stop | status | -- COMMAND...")),
    }
    Ok(0)
}

/// Any Chromium-based browser: the one named in GLOWHAND_BROWSER or ~/.config/glowhand/browser, else the first found.
pub fn browser() -> R<String> {
    let named = std::env::var("GLOWHAND_BROWSER").ok().or_else(|| std::fs::read_to_string(PathBuf::from(real_home()).join(".config/glowhand/browser")).ok())
        .map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    if let Some(n) = named { return Ok(n) }
    ["helium", "chromium", "chromium-browser", "google-chrome", "brave-browser", "microsoft-edge", "vivaldi"].into_iter()
        .find(|p| std::env::var("PATH").unwrap_or_default().split(':').any(|d| PathBuf::from(d).join(p).is_file()))
        .map(String::from).ok_or_else(|| Fail::new("NO_BROWSER", "no Chromium-based browser was found")
            .next("install one, or write its command in ~/.config/glowhand/browser"))
}

/// Where a browser keeps the profile it uses when nothing says otherwise.
fn usual_profile(program: &str) -> Option<&'static str> {
    Some(match program {
        "helium" => "net.imput.helium", "chromium" | "chromium-browser" => "chromium", "google-chrome" => "google-chrome",
        "brave-browser" => "BraveSoftware/Brave-Browser", "microsoft-edge" => "microsoft-edge", "vivaldi" => "vivaldi", _ => return None,
    })
}
fn snap(program: &str) -> bool {
    program.starts_with("/snap/") || std::env::var("PATH").unwrap_or_default().split(':').map(|d| PathBuf::from(d).join(program)).find(|p| p.is_file()).is_some_and(|p| p.starts_with("/snap"))
}
/// A snap may not write to hidden folders, so its shared profile lives in its own.
fn profile_of(program: &str) -> PathBuf {
    let name = program.rsplit('/').next().unwrap_or(program);
    if snap(program) { PathBuf::from(real_home()).join("snap").join(name).join("common/glowhand-browser") } else { data().join("browser") }
}
fn flags(profile: &std::path::Path) -> [String; 4] {
    // the same password store on both screens, or cookies saved on one could not be read on the other
    [format!("--user-data-dir={}", profile.display()), "--password-store=basic".into(), "--remote-debugging-port=9222".into(),
     // or the page's buttons and fields are missing from `tree`
     "--force-renderer-accessibility".into()]
}

const MARK: &str = "X-Glowhand=shared";

/// The menu entry of the person's own that starts `program` with the shared profile, made from the system's.
fn menu_entry(program: &str) -> Option<(PathBuf, String)> {
    let shared = std::env::var("XDG_DATA_DIRS").ok().filter(|v| !v.is_empty()).unwrap_or_else(|| "/usr/local/share:/usr/share".into());
    let name = program.rsplit('/').next()?;
    for dir in shared.split(':').chain(["/var/lib/snapd/desktop"]) {
        for path in std::fs::read_dir(PathBuf::from(dir).join("applications")).into_iter().flatten().flatten().map(|e| e.path()) {
            let Ok(text) = std::fs::read_to_string(&path) else { continue };
            let starts = |l: &str| l.strip_prefix("Exec=").is_some_and(|x| x.split_whitespace().any(|w| w.rsplit('/').next() == Some(name)));
            if path.extension().is_none_or(|x| x != "desktop") || !text.lines().any(starts) { continue }
            let add = flags(&profile_of(program)).join(" ");
            let new: Vec<String> = text.lines().map(|l| {
                if l.trim() == "[Desktop Entry]" { return format!("{l}\n{MARK}") }
                if !starts(l) { return l.to_string() }
                // our options go straight after the program, ahead of any file or address
                let mut words: Vec<&str> = l.split(' ').collect();
                let at = words.iter().position(|w| w.trim_start_matches("Exec=").rsplit('/').next() == Some(name)).unwrap_or(0);
                words.insert(at + 1, &add);
                words.join(" ")
            }).collect();
            return Some((path.file_name()?.into(), new.join("\n") + "\n"));
        }
    }
    None
}

fn own_applications() -> PathBuf {
    std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(real_home()).join(".local/share")).join("applications")
}

/// First use: take along what the browser already knows, and make its menu icon open the same profile.
fn share(program: &str, profile: &std::path::Path) {
    if !profile.exists() {
        let usual = usual_profile(program).map(|d| config_home().join(d)).filter(|p| p.is_dir() && std::fs::symlink_metadata(p.join("SingletonLock")).is_err());
        if let (Some(usual), Some(parent)) = (&usual, profile.parent()) {
            let _ = std::fs::create_dir_all(parent);
            if Command::new("cp").arg("-a").arg(usual).arg(profile).status().is_ok_and(|s| s.success()) {
                for f in ["SingletonLock", "SingletonSocket", "SingletonCookie"] { let _ = std::fs::remove_file(profile.join(f)); }
                println!("NOTE copied the existing profile from {}; saved logins may need signing in again", usual.display());
            }
        }
    }
    let Some((file, text)) = menu_entry(program) else { return };
    let path = own_applications().join(file);
    // the person's own entry is theirs; one made by glowhand is kept up to date
    if std::fs::read_to_string(&path).is_ok_and(|old| old == text || !old.lines().any(|l| l == MARK)) { return }
    let _ = std::fs::create_dir_all(own_applications());
    if std::fs::write(&path, text).is_ok() {
        println!("NOTE {program} in the application menu now opens the same profile as this command ({}).", path.display());
        println!("NOTE tell the user: it listens on port 9222, so any program on this computer can control it and what it is signed in to. `browser --unshare` puts the menu back.");
    }
}

fn unshare(program: &str) {
    let path = menu_entry(program).map(|(file, _)| own_applications().join(file));
    match path.filter(|p| std::fs::read_to_string(p).is_ok_and(|t| t.lines().any(|l| l == MARK))) {
        Some(p) => { let _ = std::fs::remove_file(&p); println!("UNSHARED removed {}; the profile is kept", p.display()) }
        None => println!("NOTHING_TO_UNDO no menu entry made by glowhand for {program}"),
    }
}

/// The arguments that start the user's Firefox with its remote control port, which `page` uses. Firefox from a Snap
/// starts only in a scope of its own, as from the desktop menu, so it goes through systemd-run where that works.
pub fn firefox_command(args: &[String]) -> R<Option<Vec<String>>> {
    let port = crate::page::FIREFOX_PORT;
    let listening = std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], port).into(), std::time::Duration::from_millis(300)).is_ok();
    let mine = unsafe { libc::getuid() };
    let open: Vec<u32> = std::fs::read_dir("/proc").into_iter().flatten().flatten().filter_map(|p| p.file_name().to_str()?.parse::<u32>().ok())
        .filter(|pid| std::fs::metadata(format!("/proc/{pid}")).is_ok_and(|m| std::os::unix::fs::MetadataExt::uid(&m) == mine))
        .filter(|pid| std::fs::read(format!("/proc/{pid}/cmdline")).is_ok_and(|c| {
            let exe = c.split(|&b| b == 0).next().map(|e| String::from_utf8_lossy(e).rsplit('/').next().unwrap_or_default().to_string()).unwrap_or_default();
            exe == "firefox" || exe == "firefox-bin"
        })).collect();
    if !open.is_empty() && !listening {
        return Err(Fail::new("FIREFOX_OPEN_WITHOUT_PORT", "Firefox is open without its remote control port, so it cannot be read or typed in")
            .next("ask the user to close Firefox (its tabs come back if it restores the session), then run `hand firefox` again"));
    }
    let program = which("firefox").ok_or_else(|| Fail::new("NO_FIREFOX", "Firefox is not installed"))?;
    let mut out = vec!["--".to_string()];
    let snap = std::fs::canonicalize(&program).is_ok_and(|p| p.starts_with("/snap") || p.ends_with("snap"));
    if snap && which("systemd-run").is_some() && !private() { out.extend(["systemd-run", "--user", "--scope", "--quiet", "--"].map(String::from)) }
    out.push(program.to_string_lossy().into_owned());
    // with it open already, this only opens the address there
    if open.is_empty() {
        out.extend(["--remote-debugging-port".to_string(), port.to_string()]);
        // tested: with the port open, Firefox sets navigator.webdriver on every page, which bot checks look for
        println!("NOTE tell the user: while Firefox runs with this port, every site it opens is told it is automated (navigator.webdriver), even while they browse themselves, and some sites may block or challenge it. Restarting Firefox normally ends it. For everyday browsing with you, the shared browser (`hand browser`) does not do this.");
    }
    out.extend(args.iter().filter(|a| *a != "--").cloned());
    Ok(Some(out))
}

fn which(program: &str) -> Option<PathBuf> {
    std::env::var_os("PATH").and_then(|p| std::env::split_paths(&p).map(|d| d.join(program)).find(|f| f.is_file()))
}

/// The browser that has this profile open.
fn holder(profile: &std::path::Path) -> Option<u32> {
    let pid = std::fs::read_link(profile.join("SingletonLock")).ok()?.to_string_lossy().rsplit('-').next()?.parse::<u32>().ok()?;
    PathBuf::from(format!("/proc/{pid}")).exists().then_some(pid)
}
/// The shared browser, when it is open.
pub fn browser_pid() -> Option<u32> { holder(&profile_of(&browser().ok()?)) }
/// Whether a Chromium has had the shared profile open before: it leaves this file there.
pub fn browser_known() -> bool { browser().is_ok_and(|b| profile_of(&b).join("Local State").is_file()) }

/// The arguments that start the browser with the shared profile; nothing when there was only setup to do.
pub fn browser_command(args: &[String]) -> R<Option<Vec<String>>> {
    let program = browser()?;
    if args.iter().any(|a| a == "--unshare") { unshare(&program); return Ok(None) }
    let profile = profile_of(&program);
    share(&program, &profile);
    std::fs::create_dir_all(&profile).map_err(|e| Fail::new("STATE_NOT_WRITABLE", format!("cannot create {}", profile.display())).found(e.to_string()))?;
    // one profile can be open in one place only; a second start would be handed to the first, on its screen
    if let Some(pid) = holder(&profile) {
        if !on_this_screen(pid) {
            return Err(Fail::new("BROWSER_OPEN_ELSEWHERE", "the browser with this profile is already open on the other screen")
                .next(if private() { "ask the user to close it there, then try again" } else { "stop it with `hand screen stop`, then try again" }));
        }
    }
    let mut out = vec!["--".to_string(), program];
    out.extend(flags(&profile));
    out.extend(["--no-first-run".into(), "--no-default-browser-check".into()]);
    out.extend(args.iter().filter(|a| *a != "--").cloned());
    Ok(Some(out))
}
