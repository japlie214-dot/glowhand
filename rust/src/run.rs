//! `hand run`: wrap an automation, record every `hand` step it takes, decide whether it worked, say so in a
//! notification and keep enough to build a report. Typed text and values are never recorded.
use crate::error::{Fail, R};
use crate::json::{self, quote, J};
use std::io::Write;
use std::path::{Path, PathBuf};

pub struct Step { pub at: u64, pub cmd: String, pub what: String, pub ms: u64, pub code: String }
pub struct Run { pub id: String, pub name: String, pub status: String, pub ms: u64, pub steps: Vec<Step> }

fn now_ms() -> u64 { std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis() as u64).unwrap_or(0) }
/// Where runs are written down. The rows of a table have a place of their own, so that they do not push out all others.
pub fn dir() -> PathBuf { if let Some(d) = std::env::var_os("HAND_RUNS_DIR") { return d.into() } PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into())).join(".local/state/glowhand/runs") }
fn private(path: &Path) { use std::os::unix::fs::PermissionsExt; let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)); }
fn append(path: &Path, line: &str) {
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(path) { let _ = writeln!(f, "{line}"); private(path); }
}

/// Called by every `hand` command; does nothing outside `hand run`. Returns where to put a failure picture.
pub fn step(cmd: &str, what: &str, ms: u64, code: &str) -> Option<PathBuf> {
    let log = PathBuf::from(std::env::var_os("HAND_RUN")?);
    append(&log, &format!(r#"{{"at":{},"cmd":{},"what":{},"ms":{ms},"code":{}}}"#, now_ms(), quote(cmd), quote(what), quote(code)));
    (code != "ok").then(|| log.with_extension("png")).filter(|p| !p.exists())
}

fn num(v: &J, key: &str) -> u64 { match v.get(key) { Some(J::Num(n)) => *n as u64, _ => 0 } }
fn text(v: &J, key: &str) -> String { v.get(key).and_then(J::str).unwrap_or("").to_string() }

pub fn load(path: &Path) -> Option<Run> {
    let mut run = Run { id: path.file_stem()?.to_string_lossy().into_owned(), name: String::new(), status: "did not finish".into(), ms: 0, steps: vec![] };
    for line in std::fs::read_to_string(path).ok()?.lines() {
        let Some(v) = json::parse(line) else { continue };
        if let Some(n) = v.get("run").and_then(J::str) { run.name = n.to_string(); }
        else if v.get("end").is_some() { run.status = text(&v, "end"); run.ms = num(&v, "ms"); }
        else { run.steps.push(Step { at: num(&v, "at"), cmd: text(&v, "cmd"), what: text(&v, "what"), ms: num(&v, "ms"), code: text(&v, "code") }); }
    }
    Some(run)
}

/// Every recorded run, newest first.
pub fn all() -> Vec<Run> {
    let mut files: Vec<PathBuf> = std::fs::read_dir(dir()).into_iter().flatten().flatten().map(|f| f.path()).filter(|p| p.extension().is_some_and(|e| e == "jsonl")).collect();
    files.sort();
    files.iter().rev().filter_map(|p| load(p)).collect()
}

/// The typical time of earlier good runs of the same task.
pub fn usual(run: &Run, history: &[Run]) -> Option<u64> {
    let mut times: Vec<u64> = history.iter().filter(|r| r.name == run.name && r.id < run.id && r.status != "failed").take(5).map(|r| r.ms).collect();
    times.sort();
    times.get(times.len() / 2).copied()
}

/// Steps that took far longer than the rest of this run.
pub fn slow(run: &Run) -> Vec<usize> {
    let mut times: Vec<u64> = run.steps.iter().map(|s| s.ms).collect();
    times.sort();
    let median = times.get(times.len() / 2).copied().unwrap_or(0);
    run.steps.iter().enumerate().filter(|(_, s)| s.ms > 1000 && s.ms > median * 3).map(|(i, _)| i).collect()
}

/// What would make the journey shorter or sturdier. Reaching the end does not mean the way there was good.
pub fn advice(run: &Run) -> Vec<String> {
    let mut out = vec![];
    let count = |f: &dyn Fn(&Step) -> bool| run.steps.iter().filter(|s| f(s)).count();
    let failed = count(&|s| s.code != "ok");
    if failed > 0 { out.push(format!("{failed} step(s) failed along the way, even if the run went on")); }
    let blind = count(&|s| s.cmd == "click" && s.what.starts_with("at "));
    if blind > 0 { out.push(format!("{blind} click(s) used screen coordinates; name the control or use a shortcut")); }
    let reads = |c: &str| matches!(c, "tree" | "shot" | "windows");
    let doubled = run.steps.windows(2).filter(|w| reads(&w[0].cmd) && reads(&w[1].cmd) && w[0].cmd == w[1].cmd && w[0].what == w[1].what).count();
    if doubled > 0 { out.push(format!("looked twice in a row {doubled} time(s) without acting in between")); }
    let waiting: u64 = run.steps.iter().filter(|s| s.cmd == "wait").map(|s| s.ms).sum();
    if waiting > 1500 && run.ms > 0 && waiting * 2 > run.ms { out.push(format!("more than half the run ({}) was waiting", secs(waiting))); }
    out
}

pub fn secs(ms: u64) -> String { if ms < 950 { format!("{ms} ms") } else { format!("{:.1} s", ms as f64 / 1000.0) } }
pub fn label(s: &Step) -> String { if s.what.is_empty() { s.cmd.clone() } else { format!("{} {}", s.cmd, s.what) } }

/// A notification: what happened in plain words, and a chart only when it shows something words do not.
pub struct Note { pub title: String, pub body: String, pub chart: bool }
pub fn note(run: &Run, usual: Option<u64>) -> Note {
    let mark = match run.status.as_str() { "done" => "done ✓", "failed" => "failed ✗", _ => "finished (result not checked)" };
    let mut body = format!("{} steps in {}", run.steps.len(), secs(run.ms));
    let slow_steps = slow(run);
    let slower = usual.is_some_and(|u| run.ms > u + u / 3 && run.ms - u > 1000);
    let failed = run.steps.iter().position(|s| s.code != "ok");
    if run.status == "failed" {
        match failed { Some(i) => body += &format!("\nStopped at step {}: {} ({})", i + 1, label(&run.steps[i]), run.steps[i].code.to_lowercase().replace('_', " ")), None => body += "\nThe script or its end check did not succeed" }
    }
    if slower { body += &format!("\nSlower than usual (about {})", secs(usual.unwrap_or(0))); }
    if let Some(&i) = slow_steps.first().filter(|&&i| !(run.status == "failed" && failed == Some(i))) { body += &format!("\nSlowest: step {}, {} ({})", i + 1, label(&run.steps[i]), secs(run.steps[i].ms)); }
    let chart = run.steps.len() > 2 && (run.status == "failed" && failed.is_some() || slower || !slow_steps.is_empty());
    Note { title: format!("{}: {mark}", run.name), body, chart }
}

/// One bar per step: red failed, amber slow, green fine.
fn chart(run: &Run, path: &Path) -> bool {
    let (w, h) = (256u32, 256u32);
    let mut img = image::RgbImage::from_pixel(w, h, image::Rgb([31, 33, 38]));
    let slow_steps = slow(run);
    let shown = &run.steps[run.steps.len().saturating_sub(40)..];
    let skipped = run.steps.len() - shown.len();
    let max = shown.iter().map(|s| s.ms).max().unwrap_or(1).max(1);
    let slot = (w - 16) / shown.len().max(1) as u32;
    for (i, s) in shown.iter().enumerate() {
        let colour = if s.code != "ok" { [232, 72, 72] } else if slow_steps.contains(&(i + skipped)) { [245, 166, 35] } else { [64, 199, 115] };
        let tall = ((h - 24) as u64 * s.ms / max).max(8) as u32;
        for x in 0..(slot * 3 / 4).max(1) { for y in 0..tall { img.put_pixel(8 + i as u32 * slot + x, h - 12 - y, image::Rgb(colour)); } }
    }
    img.save(path).is_ok()
}

fn escape(s: &str) -> String { s.replace('&', "&amp;").replace('<', "&lt;").replace('>', "&gt;").replace('"', "&quot;") }

pub fn html(run: &Run, history: &[Run]) -> String {
    let slow_steps = slow(run);
    let max = run.steps.iter().map(|s| s.ms).max().unwrap_or(1).max(1);
    let start = run.steps.first().map(|s| s.at.saturating_sub(s.ms)).unwrap_or(0);
    let mut h = format!(r#"<!doctype html><meta charset="utf-8"><title>{0}</title><style>
body{{font:15px/1.5 system-ui,sans-serif;max-width:860px;margin:32px auto;padding:0 16px;background:#1f2126;color:#e8e8e8}}
table{{border-collapse:collapse;width:100%}}td,th{{text-align:left;padding:4px 10px 4px 0;border-bottom:1px solid #333;vertical-align:top}}
.bar{{height:10px;border-radius:3px;background:#40c773;min-width:2px}}.slow .bar{{background:#f5a623}}.bad .bar{{background:#e84848}}.bad td{{color:#ff9b9b}}
img{{max-width:100%;border:1px solid #444}}h1{{margin-bottom:0}}small{{color:#999}}</style>
<h1>{0}</h1><p><b>{1}</b> · {2} steps · {3}"#, escape(&run.name), escape(&run.status), run.steps.len(), secs(run.ms));
    if let Some(u) = usual(run, history) { h += &format!(" · usually about {}", secs(u)); }
    h += "</p>";
    let tips = advice(run);
    h += "<h2>Could it go better?</h2>";
    h += &if tips.is_empty() { "<p>Nothing obvious to improve.</p>".to_string() } else { format!("<ul>{}</ul>", tips.iter().map(|t| format!("<li>{}</li>", escape(t))).collect::<String>()) };
    h += "<h2>The journey</h2><table><tr><th>#<th>Started<th>Step<th>Took<th style=\"width:30%\">&nbsp;<th>Result";
    for (i, s) in run.steps.iter().enumerate() {
        let class = if s.code != "ok" { "bad" } else if slow_steps.contains(&i) { "slow" } else { "" };
        h += &format!("<tr class=\"{class}\"><td>{}<td>+{}<td>{}<td>{}<td><div class=\"bar\" style=\"width:{}%\"></div><td>{}", i + 1, secs(s.at.saturating_sub(s.ms).saturating_sub(start)),
            escape(&label(s)), secs(s.ms), s.ms * 100 / max, if s.code == "ok" { "ok".into() } else { escape(&s.code.to_lowercase().replace('_', " ")) });
    }
    h += "</table>";
    if let Ok(png) = std::fs::read(dir().join(format!("{}.png", run.id))) { h += &format!("<h2>Screen at the first failure</h2><img src=\"data:image/png;base64,{}\">", crate::mcp::base64(&png)); }
    let earlier: Vec<&Run> = history.iter().filter(|r| r.name == run.name && r.id != run.id).take(10).collect();
    if !earlier.is_empty() {
        h += "<h2>Other runs of this task</h2><table><tr><th>Run<th>Result<th>Steps<th>Took";
        for r in earlier { h += &format!("<tr><td>{}<td>{}<td>{}<td>{}", escape(&r.id), escape(&r.status), r.steps.len(), secs(r.ms)); }
        h += "</table>";
    }
    h + "<p><small>Made by glowhand. Typed text and field values are not recorded.</small></p>"
}

fn find(id: Option<&str>, name: Option<&str>, history: &[Run]) -> R<usize> {
    history.iter().position(|r| id.map(|i| r.id == i).unwrap_or(true) && name.map(|n| r.name == n).unwrap_or(true))
        .ok_or_else(|| Fail::new("NO_SUCH_RUN", "no recorded run matches").next("`hand runs` lists them; record one with `hand run -- your-script.sh`"))
}

pub fn report(args: &[String]) -> R<()> {
    let value = |k: &str| args.iter().position(|a| a == k).and_then(|i| args.get(i + 1)).map(String::as_str);
    let history = all();
    let run = &history[find(value("--id"), value("--name"), &history)?];
    let out = dir().join(format!("{}.html", run.id));
    std::fs::write(&out, html(run, &history)).map_err(|e| Fail::new("REPORT_NOT_SAVED", "could not write the report").found(e.to_string()))?;
    private(&out);
    println!("REPORT {}", out.display());
    if !args.iter().any(|a| a == "--no-open") { let _ = std::process::Command::new("xdg-open").arg(&out).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn(); }
    Ok(())
}

pub fn list() -> R<()> {
    for r in all().iter().take(20) { println!("{}\t{}\t{}\t{} steps\t{}", r.id, r.name, r.status, r.steps.len(), secs(r.ms)); }
    if all().len() > 20 { println!("+{} older (`report --id RUN` shows any of them)", all().len() - 20) }
    Ok(())
}

/// Stays behind to open the report if the notification's button is pressed.
pub fn notify(args: &[String]) {
    let [id, title, body, icon] = args else { return };
    let mut c = std::process::Command::new("notify-send");
    c.args(["-a", "glowhand", "-t", "20000", "-i", icon, "-A", "open=Open report", title, body]);
    if let Ok(out) = c.output() {
        if String::from_utf8_lossy(&out.stdout).trim() == "open" { let _ = report(&["--id".into(), id.clone()]); }
    }
}

static STOP: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);
extern "C" fn on_stop(sig: libc::c_int) { STOP.store(sig, std::sync::atomic::Ordering::SeqCst); }
fn watch_stop() {
    for s in [libc::SIGTERM, libc::SIGINT, libc::SIGHUP] { unsafe { libc::signal(s, on_stop as extern "C" fn(libc::c_int) as libc::sighandler_t) }; }
}

/// A task that says it needs no screen is held to it, as it runs beside others and beside the person.
pub fn no_screen() -> bool { std::env::var_os("HAND_NO_SCREEN").is_some() }
pub fn needs_screen() -> Fail { Fail::new("NEEDS_SCREEN", "this task says that it needs no screen, and this command does; nothing was sent").next("take the line `# screen: none` out of the script, and add it again with `hand task add`") }
/// One saved task at a time: each command has the screen to itself, but two tasks that begin at the same minute would take turns
/// step by step and work in each other's windows. A run inside another belongs to it.
fn gate() -> R<Option<std::fs::File>> {
    use std::os::fd::AsRawFd;
    if std::env::var_os("HAND_RUN").is_some() || no_screen() { return Ok(None) }
    let path = crate::glow::dir().join("run.lock");
    let fail = |e: std::io::Error| Fail::new("INPUT_LOCK", "could not queue for the screen").found(e.to_string());
    std::fs::create_dir_all(crate::glow::dir()).map_err(fail)?;
    let f = std::fs::OpenOptions::new().create(true).append(true).open(path).map_err(fail)?;
    let start = std::time::Instant::now();
    let mut told = false;
    while unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
        if !told { eprintln!("WAITING for another task to finish"); told = true }
        if STOP.load(std::sync::atomic::Ordering::SeqCst) != 0 { return Err(Fail::new("STOPPED", "stopped while it waited for another task; nothing was started")) }
        if start.elapsed().as_secs() > 3600 { return Err(Fail::new("SCREEN_BUSY", "another task has been running for an hour; nothing was started").next("`hand runs` shows what ran; ask the user before stopping it")) }
        std::thread::sleep(std::time::Duration::from_millis(100));
    }
    Ok(Some(f))
}

/// Run to the end, passing on a stop request to it (and its children) and giving up after `limit` seconds.
/// Its exit status, and whether it was stopped because `limit` seconds were over.
fn finish(mut c: std::process::Command, limit: Option<u64>) -> std::io::Result<(i32, bool)> {
    use std::os::unix::process::{CommandExt, ExitStatusExt};
    use std::sync::atomic::Ordering::SeqCst;
    // its own group so all of it can be stopped, except at a terminal, where it must still read the keyboard
    let grouped = unsafe { libc::isatty(0) } == 0;
    if grouped { c.process_group(0); }
    // killed outright, this program cannot pass anything on: then the script is told by the system
    unsafe { c.pre_exec(|| { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM); Ok(()) }) };
    let mut child = c.spawn()?;
    let target = if grouped { -(child.id() as i32) } else { child.id() as i32 };
    let (start, begun, mut asked) = (std::time::Instant::now(), std::time::SystemTime::now(), None);
    let mut overdue = false;
    // what needs no screen goes on: it is in nobody's way
    let halted = || !no_screen() && crate::glow::stopped_since(begun);
    loop {
        if let Some(s) = child.try_wait()? {
            let code = s.code().unwrap_or_else(|| 128 + s.signal().unwrap_or(0));
            let stop = STOP.load(SeqCst);
            if halted() { eprint!("{}", crate::glow::stopped_fail()); return Ok((130, false)) }
            return Ok(if stop != 0 { (128 + stop, false) } else if overdue { (124, true) } else { (code, false) });
        }
        let late = limit.is_some_and(|l| start.elapsed().as_secs() >= l);
        if asked.is_none() && (STOP.load(SeqCst) != 0 || late || halted()) {
            unsafe { libc::kill(target, libc::SIGTERM) };
            asked = Some(std::time::Instant::now());
            overdue = late && STOP.load(SeqCst) == 0;
        }
        if asked.is_some_and(|t| t.elapsed().as_secs() >= 3) { unsafe { libc::kill(target, libc::SIGKILL) }; }
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
}

/// Keep the newest runs; their pictures and reports go with them.
fn prune(folder: &Path, keep: usize) {
    let mut ids: Vec<String> = std::fs::read_dir(folder).into_iter().flatten().flatten()
        .filter_map(|f| f.file_name().to_str().and_then(|n| n.strip_suffix(".jsonl")).map(String::from)).collect();
    ids.sort();
    for id in ids.iter().take(ids.len().saturating_sub(keep)) {
        for end in [".jsonl", ".html", ".png", "-chart.png"] { let _ = std::fs::remove_file(folder.join(format!("{id}{end}"))); }
    }
}

/// `hand run [--name N] [--check CMD] [--check-timeout S] [--limit S] [--quiet] -- program args...`; returns the exit status to leave with.
pub fn run(args: &[String]) -> R<i32> {
    let usage = || Fail::new("RUN_USAGE", "usage: hand run [--name NAME] [--check 'command'] [--limit SECONDS] [--quiet] -- program args").next("put the script to run after `--`");
    let split = args.iter().position(|a| a == "--").ok_or_else(usage)?;
    let (opts, cmd) = (&args[..split], &args[split + 1..]);
    let program = cmd.first().ok_or_else(usage)?;
    let seconds = |o: &str, v: Option<&String>| v.and_then(|v| v.parse::<u64>().ok()).filter(|n| *n > 0).ok_or_else(|| Fail::new("BAD_LIMIT", format!("{o} takes whole seconds from 1 on{}; nothing was started", v.map(|v| format!(", not {v:?}")).unwrap_or_default())).next("leave it out for no limit of its own"));
    let (mut name, mut check, mut quiet, mut limit, mut longest) = (None, None, false, 120, None);
    let mut it = opts.iter();
    while let Some(o) = it.next() {
        match o.as_str() { "--name" => name = it.next().cloned(), "--check" => check = it.next().cloned(), "--quiet" => quiet = true,
            "--limit" => longest = Some(seconds(o, it.next())?), "--check-timeout" => limit = seconds(o, it.next())?, _ => return Err(usage()) }
    }
    let name: String = name.unwrap_or_else(|| Path::new(program).file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_else(|| "task".into()))
        .chars().map(|c| if c.is_control() { ' ' } else { c }).take(80).collect();
    let folder = dir();
    std::fs::create_dir_all(&folder).map_err(|e| Fail::new("CANNOT_RECORD", "could not create the runs folder").found(e.to_string()))?;
    watch_stop();
    let _gate = gate()?;
    if std::env::var_os("HAND_RUN").is_none() && !no_screen() { crate::glow::after_stop()? }
    let start = now_ms();
    let id = format!("{start}-{}", std::process::id());
    let log = folder.join(format!("{id}.jsonl"));
    append(&log, &format!(r#"{{"run":{}}}"#, quote(&name)));
    // the script finds this same program as `hand` and as $HAND, also when the menu or the clock started it
    let me = std::env::current_exe().map_or_else(|_| "hand".into(), PathBuf::into_os_string);
    let bin = crate::glow::dir().join(format!("bin-{}", std::process::id()));
    let _ = std::fs::create_dir_all(&bin);
    if let Ok(me) = std::env::current_exe() { let _ = std::os::unix::fs::symlink(me, bin.join("hand")); }
    let path = format!("{}:{}", bin.display(), std::env::var("PATH").unwrap_or_default());
    let mut script = std::process::Command::new(program);
    script.args(&cmd[1..]).env_remove("HAND_MCP").env("HAND_RUN", &log).env("PATH", &path).env("HAND", &me);
    let (code, late) = match finish(script, longest) {
        Ok(end) => end,
        Err(e) => { eprintln!("ERROR PROGRAM_NOT_STARTED: {program}: {e}"); (127, false) }
    };
    if late { eprintln!("ERROR TIME_LIMIT: {name:?} was still at work after {} s and was stopped, as --limit says. Next: see how far it got before it is run again; if it needs longer, raise --limit", longest.unwrap_or(0)) }
    let checked = check.as_ref().filter(|_| code == 0).map(|c| {
        let mut test = std::process::Command::new("bash");
        // only the result line belongs on stdout
        test.args(["-c", c]).env("PATH", &path).env("HAND", &me).stdout(std::io::stderr());
        let (code, late) = finish(test, Some(limit)).unwrap_or((127, false));
        if late { eprintln!("ERROR TIME_LIMIT: the check was still at work after {limit} s and was stopped, so nothing is known of the result. Next: if it needs longer, raise --check-timeout") }
        code == 0
    });
    let _ = std::fs::remove_dir_all(&bin);
    let verdict = match (code, checked) { (0, Some(true)) => "done", (0, None) => "finished, not checked", _ => "failed" };
    let ms = now_ms() - start;
    append(&log, &format!(r#"{{"end":{},"ms":{ms}}}"#, quote(verdict)));
    prune(&folder, 200);
    let history = all();
    let Some(this) = history.iter().find(|r| r.id == id) else { return Ok(code) };
    let failed = this.steps.iter().filter(|s| s.code != "ok").count();
    println!(r#"{{"run":{},"name":{},"status":{},"steps":{},"failed_steps":{failed},"ms":{ms}{}}}"#, quote(&id), quote(&name), quote(verdict), this.steps.len(), if late { r#","why":"limit""# } else if checked == Some(false) { r#","why":"check""# } else { "" });
    if !quiet {
        let n = note(this, usual(this, &history));
        let picture = folder.join(format!("{id}-chart.png"));
        let icon = if n.chart && chart(this, &picture) { picture.display().to_string() } else if verdict == "failed" { "dialog-error".into() } else { "emblem-default".into() };
        if let Ok(me) = std::env::current_exe() {
            use std::os::unix::process::CommandExt;
            let _ = std::process::Command::new(me).args(["__notify", &id, &n.title, &n.body, &icon]).process_group(0)
                .stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).spawn();
        }
    }
    Ok(if verdict == "failed" && code == 0 { 1 } else { code })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn step(cmd: &str, what: &str, ms: u64, code: &str) -> Step { Step { at: 0, cmd: cmd.into(), what: what.into(), ms, code: code.into() } }
    fn run(status: &str, steps: Vec<Step>) -> Run { Run { id: "2".into(), name: "export".into(), status: status.into(), ms: 3000, steps } }
    #[test]
    fn a_plain_success_gets_words_only() {
        let n = note(&run("done", vec![step("click", "\"Save\"", 50, "ok"), step("wait", "", 400, "ok"), step("key", "enter", 60, "ok")]), Some(3000));
        assert!(!n.chart && n.title.contains("done") && n.body.starts_with("3 steps"));
    }
    #[test]
    fn failures_and_slow_steps_earn_a_chart_and_say_where() {
        let n = note(&run("failed", vec![step("click", "\"A\"", 50, "ok"), step("wait", "", 2600, "ok"), step("click", "\"Save\"", 40, "CONTROL_NOT_FOUND")]), None);
        assert!(n.chart && n.body.contains("Stopped at step 3") && n.body.contains("control not found") && n.body.contains("Slowest: step 2"));
        let same = note(&self::tests::run("failed", vec![step("a", "", 40, "ok"), step("b", "", 40, "ok"), step("wait", "", 2600, "WAIT_TIMEOUT")]), None);
        assert!(!same.body.contains("Slowest"));
    }
    #[test]
    fn reaching_the_end_can_still_be_a_poor_journey() {
        let tips = advice(&run("done", vec![step("click", "at 10,10", 50, "ok"), step("tree", "compact", 40, "ok"), step("tree", "compact", 40, "ok")]));
        assert_eq!(tips.len(), 2);
    }
    #[test]
    fn html_escapes_names() {
        assert!(html(&run("done", vec![step("click", "\"<b>\"", 5, "ok")]), &[]).contains("&lt;b&gt;"));
    }
}
