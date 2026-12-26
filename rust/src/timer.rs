//! `hand task at NAME WHEN`: a saved task that runs by itself. The system's own timers do the waiting (systemd, for the user alone),
//! so nothing of glowhand has to be running. Unless the script says otherwise it works on the second screen: nobody may be there to
//! see the glow, the person may be in the middle of something, and a locked screen takes no input.
use crate::error::{Fail, R};
use crate::json::{self, quote, J};
use crate::tasks::{self, Task};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

/// When, in plain words, and as the system's calendar has it. OFTEN: several times a day, so that a run that went well is not told.
#[derive(Debug, PartialEq)]
struct When { words: String, calendar: String, often: bool }

const DAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

fn when(given: &str) -> R<When> {
    let not = || Fail::new("NOT_A_TIME", format!("{given:?} is not understood; nothing was changed"))
        .next("such as: \"every day 07:00\", \"weekdays 08:30\", \"monday, thursday 09:00\", \"monthly 1 09:00\", \"monthly last 18:00\", \"every 30 minutes\", \"every 2 hours\", or off");
    let low = given.to_lowercase().replace([',', '.'], " ");
    let words: Vec<&str> = low.split_whitespace().filter(|w| !matches!(*w, "at" | "on" | "and" | "the" | "of")).collect();
    let often = |n: u32, unit: &str| -> R<When> {
        // the same minutes each hour and the same hours each day, or it would not be regular
        let (good, calendar) = if unit.starts_with("min") { (n >= 5 && n <= 60 && 60 % n == 0, if n == 60 { "*:00".into() } else { format!("*:0/{n}") }) } else { (n >= 1 && n < 24 && 24 % n == 0, if n == 1 { "*:00".into() } else { format!("0/{n}:00") }) };
        if !good { return Err(not().found("minutes: 5, 6, 10, 12, 15, 20, 30; hours: 1, 2, 3, 4, 6, 8, 12")) }
        let unit = if unit.starts_with("min") { "minutes" } else { "hours" };
        Ok(When { words: if n == 1 || n == 60 && unit == "minutes" { "every hour".into() } else { format!("every {n} {unit}") }, calendar, often: true })
    };
    match words[..] {
        ["hourly"] | ["every", "hour"] => return often(1, "hours"),
        ["every", n, unit @ ("minutes" | "minute" | "min" | "hours" | "hour")] => return often(n.parse().map_err(|_| not())?, unit),
        _ => {}
    }
    let (time, days) = words.split_last().ok_or_else(not)?;
    let time = time.split_once(':').filter(|(h, m)| (1..=2).contains(&h.len()) && m.len() == 2).and_then(|(h, m)| Some((h.parse::<u32>().ok()?, m.parse::<u32>().ok()?))).filter(|(h, m)| *h < 24 && *m < 60).ok_or_else(not)?;
    let (clock, days): (String, Vec<&str>) = (format!("{:02}:{:02}", time.0, time.1), days.iter().copied().filter(|d| *d != "every").collect());
    let (on, words) = match days[..] {
        [] | ["day" | "daily"] => ("*-*-*".to_string(), "every day".to_string()),
        ["weekdays" | "weekday"] => ("Mon..Fri".into(), "weekdays".into()),
        ["weekends" | "weekend"] => ("Sat,Sun".into(), "weekends".into()),
        ["monthly" | "month", "last"] => ("*-*~01".into(), "the last day of every month".into()),
        ["monthly" | "month", d] => { let d = d.trim_end_matches(|c: char| c.is_ascii_lowercase()).parse::<u32>().ok().filter(|d| (1..=31).contains(d)).ok_or_else(not)?; (format!("*-*-{d:02}"), format!("day {d} of every month{}", if d > 28 { " that has one" } else { "" })) }
        ref list => {
            let mut on: Vec<usize> = list.iter().map(|d| DAYS.iter().position(|n| d.len() >= 3 && n.to_lowercase().starts_with(d.trim_end_matches('s')) || *d == n.to_lowercase())).collect::<Option<_>>().ok_or_else(not)?;
            on.sort(); on.dedup();
            let names: Vec<&str> = on.iter().map(|&i| DAYS[i]).collect();
            let said = match &names[..] { [one] => one.to_string(), [most @ .., last] => format!("{} and {last}", most.join(", ")), [] => return Err(not()) };
            (on.iter().map(|&i| &DAYS[i][..3]).collect::<Vec<_>>().join(","), format!("every {said}"))
        }
    };
    Ok(When { words: format!("{words} at {clock}"), calendar: format!("{on} {clock}"), often: false })
}

fn units() -> PathBuf { std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| tasks::home().join(".config")).join("systemd/user") }
/// The name the system knows it by, which takes plain letters only.
fn unit(slug: &str) -> String { if slug.is_ascii() { format!("glowhand-{slug}") } else { format!("glowhand-{}", tasks::mark(&[slug])) } }
fn note(slug: &str) -> PathBuf { tasks::folder().join(format!("{slug}.when")) }
fn last(slug: &str) -> PathBuf { tasks::folder().join(format!("{slug}.last")) }

fn system(args: &[&str]) -> Result<String, String> {
    let mut c = Command::new("systemctl");
    // the second screen has a place of its own for such things, inside the person's, where their timers are
    if crate::screen::private() { if let Some(real) = std::env::var_os("XDG_RUNTIME_DIR").map(PathBuf::from).and_then(|d| Some(d.parent()?.to_path_buf())) { c.env("XDG_RUNTIME_DIR", real).env_remove("DBUS_SESSION_BUS_ADDRESS"); } }
    let o = c.arg("--user").args(args).stdin(Stdio::null()).output().map_err(|e| format!("systemctl: {e}"))?;
    if o.status.success() { Ok(String::from_utf8_lossy(&o.stdout).trim().into()) } else { Err(String::from_utf8_lossy(&o.stderr).trim().into()) }
}
/// "Sun 2027-01-03 07:00", without the seconds and the time zone.
fn next(slug: &str) -> String {
    let t = system(&["show", "--value", "-p", "NextElapseUSecRealtime", &format!("{}.timer", unit(slug))]).unwrap_or_default();
    match t.split_whitespace().collect::<Vec<_>>()[..] { [d, date, time, ..] => format!("{d} {date} {}", time.get(..5).unwrap_or(time)), _ => t }
}

fn read(p: &Path) -> Option<J> { json::parse(&std::fs::read_to_string(p).ok()?) }
fn text(j: &J, k: &str) -> String { j.get(k).and_then(J::str).unwrap_or_default().into() }

/// For the list and the window: when it runs, when next, and what came of it last. Empty when it does not run by itself.
pub fn state(slug: &str) -> [String; 3] {
    let Some(n) = read(&note(slug)) else { return Default::default() };
    [text(&n, "when"), next(slug), read(&last(slug)).map(|l| format!("{} {}", text(&l, "at"), text(&l, "words"))).unwrap_or_default()]
}

/// Takes the timer away. True when there was one.
pub fn off(slug: &str) -> bool {
    let there = note(slug).exists();
    if there {
        let timer = format!("{}.timer", unit(slug));
        let _ = system(&["disable", "--now", &timer]);
        // or a timer that is set again months later would find that it had missed something, and run at once
        let _ = system(&["clean", "--what=state", &timer]);
        for end in ["timer", "service"] { let _ = std::fs::remove_file(units().join(format!("{}.{end}", unit(slug)))); }
        let _ = system(&["daemon-reload"]);
        for f in [note(slug), last(slug)] { let _ = std::fs::remove_file(f); }
    }
    there
}

/// `task at NAME WHEN [QUESTION=ANSWER ...] [--table FILE]`, `task at NAME off`, `task at NAME`
pub fn at(name: &str, args: &[String]) -> R<()> {
    let t = tasks::load(name)?;
    let js = args.iter().any(|a| a == "--json");
    let args: Vec<&String> = args.iter().filter(|a| *a != "--json").collect();
    let say = |words: String| if js { let [w, n, l] = state(&t.slug); println!(r#"{{"event":"timer","when":{},"next":{},"last":{}}}"#, quote(&w), quote(&n), quote(&l)) } else { println!("{words}") };
    let Some(given) = args.first() else {
        let [w, n, l] = state(&t.slug);
        say(if w.is_empty() { format!("NO_TIMER {:?} runs only when it is started", t.title) } else { format!("TIMER {:?} runs {w}{}{}", t.title, if n.is_empty() { String::new() } else { format!("; next {n}") }, if l.is_empty() { String::new() } else { format!("; last {l}") }) });
        return Ok(())
    };
    if matches!(given.as_str(), "off" | "never") { let was = off(&t.slug); say(if was { format!("TIMER_OFF {:?} runs only when it is started", t.title) } else { format!("NO_TIMER {:?} did not run by itself", t.title) }); return Ok(()) }
    let w = when(given)?;
    let (answers, table) = tasks::answers(&t, &args[1..])?;
    if let Err(e) = system(&["show", "-p", "Version"]) { return Err(Fail::new("NO_TIMERS", "the timers of the system cannot be reached, so nothing was set").found(e).next("this needs systemd, as most desktops have; elsewhere put `hand task run` into the crontab")) }
    let share = tasks::refresh()?;
    off(&t.slug);
    let (name, dir) = (unit(&t.slug), units());
    // in these files % and \ mean something, and a line ends the entry
    let plain = |s: &str| s.replace('\\', "\\\\").replace('%', "%%").replace(['\n', '\r'], " ");
    let quoted = |s: &str| format!("\"{}\"", plain(s).replace('"', "\\\"").replace('$', "$$"));
    let given: Vec<String> = answers.iter().map(|(k, v)| format!("{}:{}", quote(k), quote(v))).collect();
    let files = [(note(&t.slug), format!(r#"{{"when":{},"often":{},"answers":{{{}}},"table":{},"path":{}}}"#, quote(&w.words), w.often, given.join(","), quote(&table.map(|t| t.display().to_string()).unwrap_or_default()), quote(&std::env::var("PATH").unwrap_or_default()))),
        (dir.join(format!("{name}.service")), format!("[Unit]\nDescription=glowhand: {}\n[Service]\nType=oneshot\nExecStart={} task due {}\n", plain(&t.title), quoted(&share.display().to_string()), quoted(&t.slug))),
        // what was missed while the computer was off is made up for once, unless it comes round again soon anyway
        (dir.join(format!("{name}.timer")), format!("[Unit]\nDescription=glowhand: {} ({})\n[Timer]\nOnCalendar={}\nPersistent={}\nAccuracySec=30s\n[Install]\nWantedBy=timers.target\n", plain(&t.title), w.words, w.calendar, !w.often))];
    for (p, what) in &files { if let Some(d) = p.parent() { std::fs::create_dir_all(d).map_err(tasks::unwritten(d))? } tasks::write_private(p, what)?; }
    if let Err(e) = system(&["daemon-reload"]).and_then(|_| system(&["enable", "--now", &format!("{name}.timer")])) {
        off(&t.slug);
        return Err(Fail::new("NO_TIMERS", "the system did not take the timer, and it was taken away again").found(e))
    }
    let n = next(&t.slug);
    say(format!("TIMER_SET {:?} runs {}{}\nIt works {}. `hand task at {} off` ends it.", t.title, w.words, if n.is_empty() { String::new() } else { format!("; next {n}") }, place(&t).1, t.slug));
    Ok(())
}

/// Whether it goes to the second screen, and how that is said.
fn place(t: &Task) -> (bool, &'static str) {
    match t.screen.as_str() { "none" => (false, "without a screen, beside whatever is going on"), "mine" => (false, "on the person's own screen, which must not be locked then, with the glow"), _ => (true, "on the second screen, so nobody is disturbed") }
}

/// What the timer starts: runs it with the answers that were given, and tells the person when it matters.
pub fn due(name: &str) -> R<i32> {
    let t = tasks::load(name)?;
    let n = read(&note(&t.slug)).ok_or_else(|| Fail::new("NO_TIMER", format!("{:?} is not set to run by itself", t.title)))?;
    if !text(&n, "path").is_empty() { std::env::set_var("PATH", text(&n, "path")) }
    let me = std::env::current_exe().map_err(|e| Fail::new("PROGRAM_NOT_STARTED", "cannot find this program").found(e.to_string()))?;
    let (second, _) = place(&t);
    let screen = |what: &str| Command::new(&me).args(["screen", what]).stdin(Stdio::null()).output().map(|o| String::from_utf8_lossy(&o.stdout).into_owned()).unwrap_or_default();
    let ours = second && screen("status").starts_with("DOWN");
    let mut c = Command::new(&me);
    if second { c.args(["screen", "--"]).arg(&me); }
    c.args(["task", "run", &t.slug, "--json"]);
    if let Some(J::Obj(o)) = n.get("answers") { for (k, v) in o { if let Some(v) = v.str() { c.arg(format!("{k}={v}")); } } }
    if !text(&n, "table").is_empty() { c.arg("--table").arg(text(&n, "table")); }
    let o = c.env("HAND_DUE", "1").stdin(Stdio::null()).output().map_err(|e| Fail::new("PROGRAM_NOT_STARTED", "the task could not be started").found(e.to_string()))?;
    // what was started for this alone goes again
    if ours { screen("stop"); }
    let said = String::from_utf8_lossy(&o.stdout);
    let end = said.lines().rev().filter_map(json::parse).find(|j| matches!(text(j, "event").as_str(), "end" | "over" | "error"));
    let num = |j: &J, k: &str| match j.get(k) { Some(J::Num(n)) => *n as u64, _ => 0 };
    let (good, quiet, words) = match &end {
        Some(j) if text(j, "event") == "end" => { let s = text(j, "status"); (s.starts_with("done"), false, [s, text(j, "said")].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(": ")) }
        Some(j) if text(j, "event") == "over" => { let (d, r, f) = (num(j, "done"), num(j, "rows"), num(j, "failed")); (f == 0 && d == r, false, format!("{d} of {r} rows done{}", if f > 0 { format!(", {f} failed") } else { String::new() })) }
        // no new rows in the table is the usual thing
        Some(j) if text(j, "code") == "NOTHING_LEFT" => (true, true, "nothing new in the table".into()),
        Some(j) => { let found: Vec<String> = match j.get("found") { Some(J::Arr(f)) => f.iter().filter_map(J::str).map(String::from).collect(), _ => vec![] }; (false, false, [vec![text(j, "what")], found].concat().join("; ")) }
        None => (false, false, String::from_utf8_lossy(&o.stderr).lines().find(|l| !l.trim().is_empty()).unwrap_or("it ended without saying why").into()),
    };
    // the same trouble every half hour is told once
    let before = read(&last(&t.slug)).map(|l| text(&l, "words")).unwrap_or_default();
    let often = n.get("often") == Some(&J::Bool(true));
    let _ = tasks::write_private(&last(&t.slug), &format!(r#"{{"at":{},"good":{good},"words":{}}}"#, quote(&tasks::day_and_time()), quote(&words)));
    if !(quiet || often && (good || before == words)) { tasks::notify(&t, if good { "done" } else { "failed" }, if good { words.strip_prefix("done: ").or(words.strip_prefix("done")).unwrap_or(&words) } else { &words }, good); }
    println!("{} {words}", if good { "DONE" } else { "FAILED" });
    Ok(i32::from(!good))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn plain_words_become_a_calendar() {
        for (given, words, calendar) in [("07:00", "every day at 07:00", "*-*-* 07:00"), ("Every day at 7:05", "every day at 07:05", "*-*-* 07:05"), ("weekdays 08:30", "weekdays at 08:30", "Mon..Fri 08:30"),
            ("thu, Monday 09:00", "every Monday and Thursday at 09:00", "Mon,Thu 09:00"), ("on Sundays at 21:15", "every Sunday at 21:15", "Sun 21:15"), ("monthly 1 09:00", "day 1 of every month at 09:00", "*-*-01 09:00"),
            ("monthly 31st 9:00", "day 31 of every month that has one at 09:00", "*-*-31 09:00"), ("monthly last 18:00", "the last day of every month at 18:00", "*-*~01 18:00"),
            ("every 30 minutes", "every 30 minutes", "*:0/30"), ("every hour", "every hour", "*:00"), ("every 6 hours", "every 6 hours", "0/6:00"), ("every 60 minutes", "every hour", "*:00")] {
            let w = when(given).unwrap_or_else(|e| panic!("{given}: {e}"));
            assert_eq!((w.words.as_str(), w.calendar.as_str()), (words, calendar), "{given}");
        }
        for bad in ["", "soon", "every day", "25:00", "7", "7:5", "every 7 minutes", "every 2 minutes", "every 5 hours", "every 24 hours", "monthly 32 09:00", "monthly 09:00", "someday 09:00", "mo 09:00", "every 0 minutes", "every day 07:00; rm"] { assert_eq!(when(bad).unwrap_err().code, "NOT_A_TIME", "{bad}") }
    }
}
