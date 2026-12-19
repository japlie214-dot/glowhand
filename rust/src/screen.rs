//! A screen of the agent's own: an invisible X server with its own window manager, panel, D-Bus, accessibility
//! bus, clipboard and home folder, so agent and person can both type and click without meeting. The home folder is
//! kept between restarts. And one browser with a profile of its own, usable on either screen.
use crate::error::{Fail, R};
use std::collections::HashMap;
use std::os::unix::process::CommandExt;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::time::{Duration, Instant};

/// Variables of the person's session that must not reach the private screen, or the other way round.
const KEPT: &[&str] = &["PATH", "LANG", "LC_ALL", "TERM", "HAND_MCP", "HAND_SHOTS_FILE", "HAND_CWD_FILE", "HAND_RUN", "GLOWHAND_BROWSER"];

const SESSION: &str = r#"
exec 3>"$XDG_RUNTIME_DIR/display"
Xvfb -displayfd 3 -screen 0 "$1x24" -nolisten tcp >/dev/null 2>&1 &
x=$!
for _ in $(seq 100); do [ -s "$XDG_RUNTIME_DIR/display" ] && break; sleep 0.1; done
[ -s "$XDG_RUNTIME_DIR/display" ] || exit 1
export DISPLAY=":$(cat "$XDG_RUNTIME_DIR/display")"
exec dbus-run-session -- bash -c '
  xfwm4 --compositor=on >/dev/null 2>&1 &
  xfce4-panel >/dev/null 2>&1 &
  gsettings set org.gnome.desktop.interface toolkit-accessibility true 2>/dev/null
  for _ in $(seq 50); do xprop -root _NET_SUPPORTING_WM_CHECK 2>/dev/null | grep -q window && break; sleep 0.1; done
  sleep 1
  env > "$XDG_RUNTIME_DIR/env.new" && mv "$XDG_RUNTIME_DIR/env.new" "$XDG_RUNTIME_DIR/env"
  while kill -0 '"$x"' 2>/dev/null; do sleep 1; done'
"#;

pub fn private() -> bool { std::env::var_os("GLOWHAND_PRIVATE").is_some() }
/// The person's own home, also from inside the private screen.
fn real_home() -> String { std::env::var("GLOWHAND_HOME").or_else(|_| std::env::var("HOME")).unwrap_or_else(|_| "/".into()) }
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
    let (run, home) = (runtime(), data().join("screen-home"));
    stop();
    use std::os::unix::fs::DirBuilderExt;
    for d in [&run, &home] { std::fs::DirBuilder::new().recursive(true).mode(0o700).create(d).map_err(|e| fail(format!("{}: {e}", d.display())))? }
    let mut c = Command::new("bash");
    c.args(["-c", SESSION, "glowhand-screen", size]).env_clear()
        .envs(std::env::vars().filter(|(k, _)| ["PATH", "LANG", "LC_ALL"].contains(&k.as_str())))
        .env("HOME", &home).env("XDG_RUNTIME_DIR", &run).env("GLOWHAND_HOME", real_home()).env("GLOWHAND_PRIVATE", "1")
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
    n
}

/// `screen start [WIDTHxHEIGHT] | stop | status | -- COMMAND...`
pub fn run(args: &[String]) -> R<i32> {
    if private() { return Err(Fail::new("ALREADY_PRIVATE", "this command is already on the private screen").next("run it without `screen`")) }
    match args.first().map(String::as_str) {
        Some("start") => {
            let size = args.get(1).map(String::as_str).unwrap_or("1920x1200");
            if !size.split_once('x').is_some_and(|(w, h)| [w, h].iter().all(|n| n.parse::<u32>().is_ok_and(|n| (200..=8000).contains(&n)))) {
                return Err(Fail::new("BAD_SIZE", format!("{size:?} is not a size like 1920x1200")));
            }
            let v = start(size)?;
            println!("SCREEN_UP display {}\nRun on it with: hand screen -- COMMAND", v["DISPLAY"]);
        }
        Some("stop") => println!("SCREEN_DOWN ({} processes ended; its home folder is kept)", stop()),
        Some("status") | None => match running() {
            Some(v) => println!("UP display {}, home {}", v["DISPLAY"], v.get("HOME").cloned().unwrap_or_default()),
            None => println!("DOWN"),
        },
        Some("--") if args.len() > 1 => {
            let vars = start("1920x1200")?;
            let status = Command::new(&args[1]).args(&args[2..]).env_clear().envs(&vars)
                .envs(std::env::vars().filter(|(k, _)| KEPT.contains(&k.as_str())))
                .current_dir(std::env::current_dir().unwrap_or_else(|_| "/".into()))
                .status().map_err(|e| Fail::new("PROGRAM_NOT_FOUND", format!("could not run {:?}", args[1])).found(e.to_string()))?;
            return Ok(status.code().unwrap_or(1));
        }
        _ => return Err(Fail::new("BAD_SCREEN_COMMAND", "screen takes: start [WxH] | stop | status | -- COMMAND...")),
    }
    Ok(0)
}

/// Any Chromium-based browser: the one named in GLOWHAND_BROWSER or ~/.config/glowhand/browser, else the first found.
fn browser() -> R<String> {
    let named = std::env::var("GLOWHAND_BROWSER").ok().or_else(|| std::fs::read_to_string(PathBuf::from(real_home()).join(".config/glowhand/browser")).ok())
        .map(|s| s.trim().to_string()).filter(|s| !s.is_empty());
    if let Some(n) = named { return Ok(n) }
    ["helium", "chromium", "chromium-browser", "google-chrome", "brave-browser", "microsoft-edge", "vivaldi"].into_iter()
        .find(|p| std::env::var("PATH").unwrap_or_default().split(':').any(|d| PathBuf::from(d).join(p).is_file()))
        .map(String::from).ok_or_else(|| Fail::new("NO_BROWSER", "no Chromium-based browser was found")
            .next("install one, or write its command in ~/.config/glowhand/browser"))
}

/// The arguments that start the browser with its own profile. The DevTools port is opened only on the private screen
/// (or with --debug), where `page` needs it and nobody is signing in.
pub fn browser_command(args: &[String]) -> R<Vec<String>> {
    let profile = data().join("browser");
    std::fs::create_dir_all(&profile).map_err(|e| Fail::new("STATE_NOT_WRITABLE", format!("cannot create {}", profile.display())).found(e.to_string()))?;
    // one profile can be open in one place only; a second start would be handed to the first, on its screen
    let holder = std::fs::read_link(profile.join("SingletonLock")).ok().and_then(|l| l.to_string_lossy().rsplit('-').next()?.parse::<u32>().ok());
    if let Some(pid) = holder.filter(|p| PathBuf::from(format!("/proc/{p}")).exists()) {
        let here = format!("DISPLAY={}", std::env::var("DISPLAY").unwrap_or_default());
        if !environ(pid).contains(&here) {
            return Err(Fail::new("BROWSER_OPEN_ELSEWHERE", "the browser with this profile is already open on the other screen")
                .next(if private() { "ask the user to close it there, then try again" } else { "stop it with `hand screen stop`, then try again" }));
        }
    }
    let mut out = vec!["--".into(), browser()?, format!("--user-data-dir={}", profile.display()),
        // the same store on both screens, or cookies saved on one could not be read on the other
        "--password-store=basic".into(), "--no-first-run".into(), "--no-default-browser-check".into()];
    let debug = args.iter().any(|a| a == "--debug");
    if private() || debug { out.push("--remote-debugging-port=9222".into()) }
    out.extend(args.iter().filter(|a| *a != "--debug" && *a != "--").cloned());
    Ok(out)
}
