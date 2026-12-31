//! `hand record`: watch the person do a task once. The X server's RECORD extension reports clicks and keys on every
//! window; accessibility says what was under them. Characters are never kept, not even how many there were: a run of
//! typing becomes "typed in this field". Goal, notes, time limit, cancelling and windows left out are conux's ideas.
use crate::a11y::{self, A11y, Node};
use crate::draft::{self, Recording, Step, Win};
use crate::error::{x, Fail, R};
use crate::json::{self, quote, J};
use crate::x::{sleep, Rect, X};
use crate::{glow, look, spots};
use std::io::{BufRead, Read, Write};
use std::os::fd::AsRawFd;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{channel, Receiver, RecvTimeoutError, Sender};
use std::time::{Duration, Instant};
use x11rb::connection::Connection;
use x11rb::protocol::record::{self as rec, ConnectionExt as _};
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

pub const TITLE: &str = "glowhand-recording";
const LIMIT_MIN: u64 = 30;
const RED: (f64, f64, f64) = (0.78, 0.13, 0.13);
/// Windows that are never looked at, by class, program or title.
const PRIVATE: &[&str] = &["keepass", "bitwarden", "1password", "seahorse", "pinentry", "polkit", "gcr-prompter", "kwallet", "authenticat", "lock screen", "password"];
/// Parts of the desktop itself: what they lead to is recorded, not how.
const DESKTOP: &[&str] = &["xfce4-panel", "xfdesktop", "xfce4-appfinder", "whiskermenu", "wrapper-2.0", "wrapper-1.0", "xfce4-notifyd", "plank", "rofi", "ulauncher", "tint2"];
const SECRETS: &[&str] = &["password", "passphrase", "passcode", "pin", "otp", "cvv", "cvc", "secret", "token", "card number", "kata sandi", "sandi"];
const PRESSABLE: &[&str] = &["push button", "button", "toggle button", "check box", "radio button", "menu", "menu item", "check menu item", "radio menu item", "page tab", "combo box", "link", "list item", "tree item",
    "table cell", "icon", "slider", "spin button", "switch", "table column header", "column header", "split button", "scroll bar", "text", "entry", "password text", "terminal", "tab", "option", "label"];

pub fn dir() -> PathBuf { PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into())).join(".local/state/glowhand/recordings") }
fn file(id: &str) -> PathBuf { dir().join(format!("{id}.jsonl")) }
fn control(name: &str) -> PathBuf { glow::dir().join(name) }

// ----- the file -----
fn list(v: &[String]) -> String { format!("[{}]", v.iter().map(|s| quote(s)).collect::<Vec<_>>().join(",")) }
fn ids(v: &[u32]) -> String { format!("{v:?}") }
fn save(r: &Recording) {
    let mut t = format!("{{\"recording\":{},\"goal\":{}}}\n", quote(&r.name), quote(&r.goal));
    for w in &r.wins {
        t += &format!("{{\"win\":{},\"app\":{},\"start\":{},\"title\":{},\"dialog\":{},\"new\":{},\"by\":{},\"w\":{},\"h\":{}}}\n", w.id, quote(&w.app), quote(&w.start), quote(&w.title), w.dialog, w.new,
            w.by.map_or("null".into(), |b| b.to_string()), w.w, w.h);
    }
    for s in &r.steps {
        t += &format!("{{\"step\":{},\"in\":{},\"role\":{},\"name\":{},\"nth\":{},\"menu\":{},\"words\":{},\"icon\":{},\"beside\":{},\"alike\":{},\"x\":{},\"y\":{},\"dx\":{},\"dy\":{},\"button\":{},\"times\":{},\"mods\":{},\"keys\":{},\"value\":{},\"lines\":{},\"fresh\":{},\"closed\":{}}}\n",
            quote(&s.kind), s.win, quote(&s.role), quote(&s.name), s.nth, list(&s.menu), quote(&s.words), quote(&s.icon), quote(&s.beside), s.alike, s.x, s.y, s.dx, s.dy, s.button, s.times, quote(&s.mods), quote(&s.keys), quote(&s.value), s.lines, s.fresh, ids(&s.closed));
    }
    if !r.end.is_empty() { t += &format!("{{\"end\":{},\"changed\":{}}}\n", quote(&r.end), list(&r.changed)); }
    let (to, tmp) = (file(&r.id), dir().join(format!(".{}.tmp", r.id)));
    use std::os::unix::fs::OpenOptionsExt;
    let _ = std::fs::remove_file(&tmp);
    let done = std::fs::OpenOptions::new().create_new(true).write(true).mode(0o600).open(&tmp).and_then(|mut f| f.write_all(t.as_bytes())).and_then(|_| std::fs::rename(&tmp, &to));
    if let Err(e) = done { eprintln!("could not save the recording: {e}"); }
}
fn load(path: &Path) -> Option<Recording> {
    let mut r = Recording { id: path.file_stem()?.to_string_lossy().into_owned(), ..Default::default() };
    for v in std::fs::read_to_string(path).ok()?.lines().filter_map(json::parse) {
        let t = |k: &str| v.get(k).and_then(J::str).unwrap_or("").to_string();
        let n = |k: &str| match v.get(k) { Some(J::Num(n)) => *n as i64, _ => 0 };
        let yes = |k: &str| matches!(v.get(k), Some(J::Bool(true)));
        let many = |k: &str| match v.get(k) { Some(J::Arr(a)) => a.iter().filter_map(|j| j.str().map(String::from)).collect(), _ => vec![] };
        if v.get("recording").is_some() { r.name = t("recording"); r.goal = t("goal"); }
        else if v.get("win").is_some() { r.wins.push(Win { id: n("win") as u32, app: t("app"), start: t("start"), title: t("title"), dialog: yes("dialog"), new: yes("new"), by: matches!(v.get("by"), Some(J::Num(_))).then(|| n("by") as usize), w: n("w") as i32, h: n("h") as i32 }); }
        else if v.get("step").is_some() {
            let closed = match v.get("closed") { Some(J::Arr(a)) => a.iter().filter_map(|j| if let J::Num(n) = j { Some(*n as u32) } else { None }).collect(), _ => vec![] };
            r.steps.push(Step { kind: t("step"), win: n("in") as u32, role: t("role"), name: t("name"), nth: n("nth") as i32, menu: many("menu"), words: t("words"), icon: t("icon"), beside: t("beside"), alike: n("alike") as i32, x: n("x") as i32, y: n("y") as i32, dx: n("dx") as i32, dy: n("dy") as i32,
                button: n("button") as i32, times: n("times") as i32, mods: t("mods"), keys: t("keys"), value: t("value"), lines: yes("lines"), fresh: yes("fresh"), closed });
        }
        else if v.get("end").is_some() { r.end = t("end"); r.changed = many("changed"); }
    }
    Some(r)
}
fn files() -> Vec<PathBuf> {
    let mut f: Vec<PathBuf> = std::fs::read_dir(dir()).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p.extension().is_some_and(|e| e == "jsonl")).collect();
    f.sort(); f.reverse(); f
}
fn pick(id: Option<&String>) -> R<Recording> {
    let all = files();
    let hit = match id { Some(i) => all.iter().find(|p| p.file_stem().is_some_and(|s| s.to_string_lossy() == i.as_str())), None => all.first() };
    hit.and_then(|p| load(p)).ok_or_else(|| Fail::new("NO_SUCH_RECORDING", "no recording matches").next("`hand record list` shows them; `hand record start` makes one"))
}

// ----- the command -----
fn lock() -> Option<std::fs::File> {
    let _ = std::fs::create_dir_all(glow::dir());
    let f = std::fs::OpenOptions::new().create(true).append(true).open(control("record.lock")).ok()?;
    (unsafe { libc::flock(f.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } == 0).then_some(f)
}
fn going() -> bool { lock().is_none() }

pub fn command(a: &[String]) -> R<()> {
    let usage = || Fail::new("RECORD_USAGE", "usage: hand record start [--name N] [--goal G] [--minutes M] | wait [--timeout S] | stop | cancel | note TEXT | list | show [ID] | draft [ID] [--out FILE] | forget ID|all");
    let value = |k: &str| a.iter().position(|x| x == k).and_then(|i| a.get(i + 1)).cloned();
    let plain = || a.get(1).filter(|v| !v.starts_with("--"));
    let secs = value("--timeout").map(|v| v.parse::<u64>().map_err(|_| usage())).transpose()?;
    match a.first().map(String::as_str) {
        Some("start") => start(&value("--name").unwrap_or_else(|| "Recorded task".into()), &value("--goal").unwrap_or_default(), value("--minutes").map_or(Ok(LIMIT_MIN), |m| m.parse().map_err(|_| usage()))?),
        Some("wait") => finished(secs.unwrap_or(100)),
        Some("stop") | Some("cancel") if !going() => Err(Fail::new("NOT_RECORDING", "nothing is being recorded").next("`hand record list` shows finished recordings")),
        Some("stop") => { let _ = std::fs::write(control("record.stop"), "stop"); finished(95) }
        Some("cancel") => {
            let _ = std::fs::write(control("record.stop"), "cancel");
            for _ in 0..200 { if !going() { println!("CANCELLED nothing was kept"); return Ok(()) } sleep(100); }
            Err(Fail::new("RECORDER_STUCK", "the recorder did not stop within 20 s"))
        }
        Some("note") => {
            let text = plain().ok_or_else(usage)?;
            if !going() { return Err(Fail::new("NOT_RECORDING", "nothing is being recorded")) }
            let _ = std::fs::write(control("record.note"), text);
            println!("NOTED");
            Ok(())
        }
        Some("list") => { for r in files().iter().filter_map(|p| load(p)) { println!("{}\t{}\t{} steps\t{}", r.id, r.name, r.steps.len(), if r.end.is_empty() { "not finished" } else { &r.end }); } Ok(()) }
        Some("show") => { print!("{}", draft::brief(&pick(plain())?)); Ok(()) }
        Some("draft") => {
            let r = pick(plain())?;
            if !r.steps.iter().any(|s| !matches!(s.kind.as_str(), "desktop" | "note" | "private")) { return Err(Fail::new("NOTHING_TO_DRAFT", "this recording has no steps a script could do")) }
            let hand = std::env::current_exe().map(|p| p.display().to_string()).unwrap_or_else(|_| "hand".into());
            let text = draft::script(&r, &hand);
            let Some(out) = value("--out") else { print!("{text}"); return Ok(()) };
            use std::os::unix::fs::OpenOptionsExt;
            std::fs::OpenOptions::new().create_new(true).write(true).mode(0o755).open(&out).and_then(|mut f| f.write_all(text.as_bytes()))
                .map_err(|e| Fail::new("DRAFT_NOT_SAVED", format!("could not write {out}")).found(e.to_string()).next("an existing file is never overwritten: choose another name"))?;
            println!("DRAFTED {out}");
            Ok(())
        }
        Some("forget") => {
            let which = plain().ok_or_else(usage)?;
            let gone: Vec<PathBuf> = if which == "all" { files() } else { vec![file(&pick(Some(which))?.id)] };
            for p in &gone { std::fs::remove_file(p).map_err(|e| Fail::new("NOT_FORGOTTEN", format!("could not delete {}", p.display())).found(e.to_string()))?; }
            println!("FORGOTTEN {}", gone.len());
            Ok(())
        }
        _ => Err(usage()),
    }
}

fn start(name: &str, goal: &str, minutes: u64) -> R<()> {
    if going() { return Err(Fail::new("ALREADY_RECORDING", "a recording is under way").next("`hand record stop` ends it")) }
    let fail = |why: String| Fail::new("RECORDER_FAILED", "the recorder could not start; nothing is being recorded").found(why);
    use std::os::unix::{fs::DirBuilderExt, process::CommandExt};
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(dir()).map_err(|e| fail(e.to_string()))?;
    let id = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0).to_string();
    let exe = std::env::current_exe().map_err(|e| fail(e.to_string()))?;
    let mut c = std::process::Command::new(exe);
    c.args(["__record", &id, name, goal, &minutes.clamp(1, 120).to_string()]).env_remove("HAND_RUN").stdin(std::process::Stdio::null()).stdout(std::process::Stdio::piped()).stderr(std::process::Stdio::piped());
    unsafe { c.pre_exec(|| { libc::setsid(); Ok(()) }); }
    let mut child = c.spawn().map_err(|e| fail(e.to_string()))?;
    let mut said = String::new();
    if let Some(out) = child.stdout.take() { let _ = std::io::BufReader::new(out).read_line(&mut said); }
    if said.trim() != "READY" {
        let mut why = String::new();
        if let Some(mut e) = child.stderr.take() { let _ = e.read_to_string(&mut why); }
        return Err(fail(why.trim().to_string()));
    }
    println!("RECORDING {id}. A red label at the top of the screen says so, and what was understood.\nThe user does the task once, at a normal pace, and clicks the label to finish. Typed text is never kept.\nnext: hand record wait");
    Ok(())
}

fn finished(limit: u64) -> R<()> {
    let start = Instant::now();
    while going() {
        if start.elapsed().as_secs() >= limit { println!("STILL_RECORDING after {limit} s; run `hand record wait` again"); return Ok(()) }
        sleep(150);
    }
    print!("{}", draft::brief(&pick(None)?));
    println!("next: hand record draft --out FILE.sh, then read the automate guide: test it, and prove its result");
    Ok(())
}

// ----- what the X server reports -----
#[derive(Clone, Debug, Default)]
struct Seen { id: u32, app: String, class: String, title: String, pid: u32, dialog: bool, area: Rect0 }
#[derive(Clone, Copy, Debug, Default)]
struct Rect0 { x: i32, y: i32, w: i32, h: i32 }

/// The window in which the person talks to the agent: "now I show you" and "that was it" are no part of the task, and what is
/// written there is not for a recording. By its name, as nothing else tells an agent's own window from any other.
fn is_claude(w: &Seen) -> bool { w.class.contains("claude") }

struct Press { at: Instant, time: u32, button: u8, x: i32, y: i32, win: Option<Seen>, popup: Option<Seen>, frame: bool, strip: Option<(Rect, image::RgbImage)> }
enum Ev { Press(Box<Press>), Release { button: u8, x: i32, y: i32 }, Key { code: u8, down: bool, win: Option<Seen>, count: i32 } }
/// How many keys went down so far: how fast someone types, to tell an empty field from a filled one.
static PRESSED: std::sync::atomic::AtomicI32 = std::sync::atomic::AtomicI32::new(0);

fn see(s: &X, w: u32) -> Option<Seen> {
    let g = s.content(w).ok()?;
    let pid = s.pid(w);
    let class = s.class(w);
    let comm = std::fs::read_to_string(format!("/proc/{pid}/comm")).unwrap_or_default().trim().to_string();
    // the program, or the script an interpreter runs
    let line = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default();
    let words: Vec<String> = line.split(|b| *b == 0).take(3).map(|b| String::from_utf8_lossy(b).rsplit('/').next().unwrap_or("").split(' ').next().unwrap_or("").to_string()).collect();
    let first = words.iter().find(|f| !comm.is_empty() && f.starts_with(&comm)).cloned().unwrap_or_default();
    // the kernel keeps 15 letters; and an interpreter's name says nothing about the app
    let app = if comm.is_empty() || ["python", "java", "electron", "bwrap", "perl", "ruby", "node", "sh", "bash", "gjs"].iter().any(|r| comm.starts_with(r)) { class.split_whitespace().next().unwrap_or(&comm).to_string() }
        else if !first.is_empty() { first } else { comm };
    Some(Seen { id: w, app, class, title: s.title(w), pid, dialog: s.is_dialog(w), area: Rect0 { x: g.x, y: g.y, w: g.w, h: g.h } })
}

/// What is around a point, small enough to take in an instant.
fn around(s: &X, (px, py): (i32, i32)) -> Option<(Rect, image::RgbImage)> { s.picture(Rect { x: px - 340, y: py - 140, w: 680, h: 280 }, None).ok() }

/// What is written at a point; `icons`: a file's icon is known by the name under it. What is close by is read first, which is quick and mostly enough. Where
/// a line goes on beyond that, or nothing is found, letters may be larger, as on a screen at double size: then all of the picture is read.
fn written(at: Rect, pic: &image::RgbImage, p: (i32, i32), icons: bool) -> Option<String> {
    let (l, t) = ((p.0 - at.x - 170).max(0), (p.1 - at.y - 70).max(0));
    let (w, h) = (340.min(at.w - l), 140.min(at.h - t));
    if w <= 0 || h <= 0 || at.w <= 340 && at.h <= 140 { return words_at(at, pic, p, icons, 1).map(|v| v.0) }
    let near = image::imageops::crop_imm(pic, l as u32, t as u32, w as u32, h as u32).to_image();
    let first = words_at(Rect { x: at.x + l, y: at.y + t, w, h }, &near, p, icons, 1);
    if let Some((t, true)) = first { return Some(t) }
    words_at(at, pic, p, icons, 2).or(first).map(|v| v.0)
}

/// Whether nothing is drawn between two places of a row, and the picture goes that far.
fn empty(pic: &image::RgbImage, from: i32, to: i32, row: &Rect) -> bool {
    if from < 0 || to > pic.width() as i32 { return false }
    let light = |x: i32, y: i32| { let p = pic.get_pixel(x as u32, y as u32).0; (i32::from(p[0]) * 3 + i32::from(p[1]) * 6 + i32::from(p[2])) / 10 };
    let all: Vec<i32> = (row.y.max(0)..(row.y + row.h).min(pic.height() as i32)).flat_map(|y| (from..to).map(move |x| (x, y))).map(|(x, y)| light(x, y)).collect();
    all.iter().max().zip(all.iter().min()).is_none_or(|(a, b)| a - b < 40)
}

/// The words at a point of a picture, and whether all of the line can be seen there. `times`: how large the letters may be.
fn words_at(at: Rect, pic: &image::RgbImage, (px, py): (i32, i32), icons: bool, times: i32) -> Option<(String, bool)> {
    let (cx, cy) = (px - at.x, py - at.y);
    let lines = crate::ocr::read(pic, "eng").unwrap_or_default();
    let under = lines.iter().filter(|_| icons).map(|l| (crate::ocr::around(l), crate::ocr::joined(l))).filter(|(r, _)| r.y > cy && (r.x + r.w / 2 - cx).abs() < 30 * times).min_by_key(|(r, _)| r.y).map(|v| (v.1, v.0.x > 2 && v.0.x + v.0.w < at.w - 2));
    lines.into_iter().find_map(|l| {
        let i = l.iter().position(|v| cx >= v.area.x - 6 && cx <= v.area.x + v.area.w + 6 && cy >= v.area.y - 8 && cy <= v.area.y + v.area.h + 8)?;
        // the words next to it on the line, up to a wide gap
        let gap = |a: usize| l[a + 1].area.x - l[a].area.x - l[a].area.w > l[a].area.h * 3 / 2;
        let (mut a, mut b) = (i, i);
        while a > 0 && !gap(a - 1) { a -= 1 }
        while b + 1 < l.len() && !gap(b) { b += 1 }
        let cut = |v: &crate::ocr::Word| v.area.x <= 2 || v.area.x + v.area.w >= at.w - 2;
        // a word that the rim runs through is often not read at all: only empty room behind the last one shows that it was the last
        let (room, end) = (l[i].area.h * 3 / 2, l[b].area.x + l[b].area.w);
        let whole = empty(pic, l[a].area.x - room, l[a].area.x - 3, &l[i].area) && empty(pic, end + 3, end + room, &l[i].area);
        Some(if cut(&l[a]) || cut(&l[b]) || b - a > 5 { (l[i].text.clone(), whole || b - a > 5) } else { (crate::ocr::joined(&l[a..=b]), whole) })
    }).or(under).filter(|(t, _)| t.chars().filter(|c| c.is_alphanumeric()).count() > 1)
}

/// The name of the menu item in whose row a point lies: people click anywhere in the row, often between the name on the
/// left and the shortcut on the right.
fn row(lines: &[Vec<crate::ocr::Word>], cy: i32) -> Option<String> {
    let mut words: Vec<&crate::ocr::Word> = lines.iter().flatten().filter(|v| cy >= v.area.y - 6 && cy <= v.area.y + v.area.h + 6).collect();
    // rows stand close: only those as near as the nearest
    let off = |v: &crate::ocr::Word| (v.area.y + v.area.h / 2 - cy).abs();
    let near = words.iter().map(|v| off(v)).min()?;
    words.retain(|v| off(v) <= near + v.area.h / 2);
    words.sort_by_key(|v| v.area.x);
    // a mark in front of the name is no part of it
    let first = words.iter().position(|v| v.text.chars().filter(|c| c.is_alphanumeric()).count() > 1)?;
    let mut name = words[first].text.clone();
    for p in words[first..].windows(2) {
        if p[1].area.x - p[0].area.x - p[0].area.w > p[0].area.h.max(p[1].area.h) * 3 / 2 { break }
        name += " "; name += &p[1].text;
    }
    Some(name)
}

/// The same from a picture. Words on a highlight are often lost among the other rows, so the row is read by itself too,
/// cut at three heights: which one catches every word depends on where in the row the click was. The fullest wins.
fn row_in(pic: &image::RgbImage, cy: i32) -> Option<String> {
    let read = |half: i32| {
        let top = (cy - half).clamp(0, pic.height() as i32 - 1);
        let cut = image::imageops::crop_imm(pic, 0, top as u32, pic.width(), (2 * half as u32).min(pic.height() - top as u32)).to_image();
        row(&crate::ocr::read(&cut, "eng").unwrap_or_default(), cy - top)
    };
    let all: Vec<Option<String>> = std::thread::scope(|s| [70, 20, 16, 12].map(|h| s.spawn(move || read(h))).into_iter().map(|t| t.join().ok().flatten()).collect());
    all.into_iter().flatten().max_by_key(|t| t.chars().filter(|c| c.is_alphanumeric()).count())
}

/// A menu as it was while it was open. A click closes it, and on a busy computer it is gone before anyone can look.
struct Shown { menu: Seen, rows: bool, owner: Option<Seen>, area: Rect, pic: Option<image::RgbImage>, from: u32, gone: Option<u32> }
type Menus = std::sync::Arc<std::sync::Mutex<Vec<Shown>>>;

/// The X server's clock, which its reports of clicks carry too.
fn clock() -> u32 {
    let mut t = libc::timespec { tv_sec: 0, tv_nsec: 0 };
    unsafe { libc::clock_gettime(libc::CLOCK_MONOTONIC, &mut t) };
    (t.tv_sec as u64 * 1000 + t.tv_nsec as u64 / 1_000_000) as u32
}
/// Whether something seen from `from` until `gone` was open at a moment. The clock starts again from 0 every 49 days.
fn open_at(from: u32, gone: Option<u32>, t: u32) -> bool {
    let not_before = |a: u32, b: u32| a.wrapping_sub(b) < u32::MAX / 2;
    not_before(t, from) && gone.is_none_or(|g| not_before(g, t))
}

/// The thread that takes a picture of each menu while it is open. The pictures stay in memory.
fn watch_menus(menus: Menus, not: u32) {
    use x11rb::protocol::Event;
    let Ok(s) = X::open() else { return };
    if s.c.change_window_attributes(s.root, &ChangeWindowAttributesAux::new().event_mask(EventMask::SUBSTRUCTURE_NOTIFY)).is_err() { return }
    let _ = s.c.flush();
    // when to look at which menu, and how often it was looked at
    let mut due: Vec<(u32, Instant, u32)> = vec![];
    loop {
        let next = if due.is_empty() { s.c.wait_for_event().map(Some) } else { s.c.poll_for_event() };
        match next {
            Err(_) => return,
            Ok(Some(Event::MapNotify(e))) if e.override_redirect && e.window != not => {
                let from = clock();
                let Some(menu) = see(&s, e.window).filter(|w| w.area.w > 30 && w.area.h > 20 && !s.is_tooltip(w.id) && !is_any(w, PRIVATE) && !of_desktop(w) && !is_claude(w)
                    // glowhand's own label comes and goes with every picture
                    && w.title != glow::TITLE && w.title != TITLE) else { continue };
                let active = s.active();
                let owner = if active != 0 && s.pid(active) == menu.pid { Some(active) } else { s.windows().into_iter().find(|&w| menu.pid != 0 && s.pid(w) == menu.pid) }.and_then(|w| see(&s, w));
                let a = menu.area;
                due.push((menu.id, Instant::now() + Duration::from_millis(30), 0));
                let Ok(mut all) = menus.lock() else { return };
                if all.len() >= 8 { all.remove(0); }
                all.push(Shown { rows: s.is_menu(menu.id), menu, owner, area: Rect { x: a.x, y: a.y, w: a.w, h: a.h }, pic: None, from, gone: None });
            }
            Ok(Some(Event::UnmapNotify(UnmapNotifyEvent { window, .. }) | Event::DestroyNotify(DestroyNotifyEvent { window, .. }))) => {
                due.retain(|d| d.0 != window);
                let Ok(mut all) = menus.lock() else { return };
                if let Some(m) = all.iter_mut().rev().find(|m| m.menu.id == window && m.gone.is_none()) { m.gone = Some(clock()) }
            }
            Ok(Some(_)) => {}
            Ok(None) => {
                let now = Instant::now();
                for d in due.iter_mut().filter(|d| d.1 <= now) {
                    d.2 += 1;
                    d.1 = now + Duration::from_millis([60, 150, 400][(d.2 as usize - 1).min(2)]);
                    let Ok(g) = s.geometry(d.0) else { continue };
                    let Ok((area, pic)) = s.picture(Rect { x: g.x, y: g.y, w: g.w, h: g.h }, None) else { continue };
                    // it counts only if the menu was still there afterwards
                    if !s.is_popup(d.0) { continue }
                    let Ok(mut all) = menus.lock() else { return };
                    if let Some(m) = all.iter_mut().rev().find(|m| m.menu.id == d.0 && m.gone.is_none()) { m.area = area; m.pic = Some(pic); }
                }
                sleep(15);
            }
        }
    }
}

/// The thread that listens. It only notes which window was meant, as that can be gone a moment later.
fn listen(to: Sender<Ev>, ready: Sender<R<()>>) {
    let set_up = || -> R<(X, X, u32)> {
        let (data, look) = (X::open()?, X::open()?);
        x(x(data.c.record_query_version(1, 13), "asking for the RECORD extension")?.reply(), "asking for the RECORD extension")?;
        let ctx = x(data.c.generate_id(), "setting up the recorder")?;
        let none = rec::Range8 { first: 0, last: 0 };
        let ext = || rec::ExtRange { major: none, minor: rec::Range16 { first: 0, last: 0 } };
        let range = rec::Range { core_requests: none, core_replies: none, ext_requests: ext(), ext_replies: ext(), delivered_events: none, device_events: rec::Range8 { first: KEY_PRESS_EVENT, last: BUTTON_RELEASE_EVENT }, errors: none, client_started: false, client_died: false };
        x(x(data.c.record_create_context(ctx, 0, &[rec::CS::ALL_CLIENTS.into()], &[range]), "setting up the recorder")?.check(), "setting up the recorder")?;
        Ok((data, look, ctx))
    };
    let (data, s, ctx) = match set_up() { Ok(v) => v, Err(e) => { let _ = ready.send(Err(e)); return } };
    let Ok(replies) = data.c.record_enable_context(ctx) else { let _ = ready.send(Err(Fail::new("RECORDER_FAILED", "the X server refused to report input"))); return };
    let _ = data.c.flush();
    let mut told = false;
    let mut menu: Option<Seen> = None;
    for reply in replies {
        let Ok(reply) = reply else { break };
        if !told { told = true; let _ = ready.send(Ok(())); } // the first one only says it has begun
        if reply.category != 0 { continue }
        for e in reply.data.chunks_exact(32) {
            let at = Instant::now();
            let (kind, detail) = (e[0] & 0x7f, e[1]);
            let time = u32::from_ne_bytes([e[4], e[5], e[6], e[7]]);
            let (px, py) = (i32::from(i16::from_ne_bytes([e[20], e[21]])), i32::from(i16::from_ne_bytes([e[22], e[23]])));
            let ev = match kind {
                KEY_PRESS_EVENT | KEY_RELEASE_EVENT => {
                    let down = kind == KEY_PRESS_EVENT;
                    if down { PRESSED.fetch_add(1, std::sync::atomic::Ordering::SeqCst); }
                    // the application menu takes the keyboard while some window stays the active one; and the key
                    // that chooses in it has closed it by now
                    let open = s.popups().into_iter().filter(|&p| s.geometry(p).is_ok_and(|g| g.w > 60 && g.h > 40) && !s.is_tooltip(p)).filter_map(|p| see(&s, p)).find(|p| of_desktop(p) && !p.class.contains("notifyd"));
                    let win = if down { open.clone().or_else(|| menu.take()).or_else(|| see(&s, s.active())) } else { None };
                    menu = open;
                    Ev::Key { code: detail, down, win, count: PRESSED.load(std::sync::atomic::Ordering::SeqCst) }
                }
                BUTTON_RELEASE_EVENT => Ev::Release { button: detail, x: px, y: py },
                BUTTON_PRESS_EVENT => {
                    menu = None;
                    let under = s.c.query_pointer(s.root).ok().and_then(|c| c.reply().ok()).map_or(0, |p| p.child);
                    let popup = (under != 0 && s.is_popup(under)).then(|| see(&s, under)).flatten();
                    let w = match &popup {
                        Some(p) => { let a = s.active(); if a != 0 && s.pid(a) == p.pid { Some(a) } else { s.windows().into_iter().find(|&w| p.pid != 0 && s.pid(w) == p.pid) } }
                        None => s.window_at(px, py),
                    };
                    let frame = popup.is_none() && w.is_some_and(|w| s.geometry(w).is_ok_and(|g| !g.has(px, py)));
                    let win = w.and_then(|w| see(&s, w));
                    let wheel = (4..=7).contains(&detail);
                    let strip = if wheel || frame { None } else { around(&s, (px, py)) };
                    Ev::Press(Box::new(Press { at, time, button: detail, x: px, y: py, win, popup, frame, strip }))
                }
                _ => continue,
            };
            if to.send(ev).is_err() { return }
        }
    }
}

// ----- making sense of it -----
struct Snap { win: u32, area: Rect0, at: Instant, nodes: Vec<Node>, on: Vec<bool> }
struct Down { press: Press, hit: Step, node: Option<usize>, snap_at: Option<Instant> }

struct Watcher {
    s: X, ax: Option<A11y>, r: Recording, snaps: Vec<Snap>, cost: Duration, keymap: (u8, u8, Vec<u32>), held: Vec<u32>, down: Option<Down>,
    /// the typing under way: its step, not yet in the list
    /// what was around the pointer when it came to rest, before any press changed it
    rest: Option<((i32, i32), Rect, image::RgbImage)>,
    menus: Menus,
    run: Option<Step>, last_click: Option<(u32, i32, i32, u8)>, last_input: Instant, alive: Vec<u32>, pill: u32, skipped: usize, locked: std::sync::Arc<std::sync::atomic::AtomicBool>,
}

/// A window that no picture is kept of, such as a password manager's.
pub fn is_private(class: &str, title: &str) -> bool { let t = format!("{class} {title}").to_lowercase(); PRIVATE.iter().any(|p| t.contains(p)) }
fn is_any(hay: &Seen, list: &[&str]) -> bool { let t = format!("{} {} {}", hay.class, hay.app.to_lowercase(), hay.title.to_lowercase()); list.iter().any(|p| t.contains(p)) }
fn of_desktop(w: &Seen) -> bool { let t = format!("{} {}", w.class, w.app.to_lowercase()); DESKTOP.iter().any(|p| t.contains(p)) }

/// A step in a window that is gone came before its closing, though it was taken in after it: the closing moves to it.
/// Otherwise a draft waits for a dialog to close before it presses the button that closes it.
fn take_closing(steps: &mut [Step], s: &mut Step) {
    for o in steps { if let Some(i) = o.closed.iter().position(|&c| c == s.win) { s.closed.push(o.closed.remove(i)); } }
}

/// A window that has steps, is gone and was never listed: its last step closed it.
fn unseen_closings(steps: &mut [Step], alive: &[u32], now: &[u32]) -> bool {
    let told: Vec<u32> = steps.iter().flat_map(|s| s.closed.iter().copied()).collect();
    let mut any = false;
    for i in (0..steps.len()).rev() {
        let w = steps[i].win;
        if w == 0 || now.contains(&w) || alive.contains(&w) || told.contains(&w) || steps[i + 1..].iter().any(|s| s.win == w) { continue }
        steps[i].closed.push(w);
        any = true;
    }
    any
}

/// Whether the words read at a point are this control's, letter case and marks aside.
fn may_be(read: &str, name: &str) -> bool {
    let bare = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let (t, n) = (bare(read), bare(name));
    !t.is_empty() && !n.is_empty() && (n.contains(&t) || t.contains(&n))
}

/// Which one of these names was read as `text`: the same letters, or else the only one of which one is a part of the other.
fn named(text: &str, names: &[&str]) -> Option<usize> {
    let bare = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let t = bare(text);
    let of = |f: &dyn Fn(&str) -> bool| { let all: Vec<usize> = (0..names.len()).filter(|&i| f(&bare(names[i]))).collect(); (all.len() == 1).then(|| all[0]) };
    if t.is_empty() { return None }
    // a few letters are in many names
    of(&|n| n == t).or_else(|| of(&|n| t.chars().count() >= 4 && may_be(&t, n)))
}

impl Watcher {
    fn read(&self, w: &Seen) -> Option<Snap> {
        let ax = self.ax.as_ref()?;
        let a = w.area;
        let root = ax.root(&w.title, w.pid, (a.x, a.y, a.w, a.h)).ok().flatten()?;
        let nodes = ax.nodes(root, (a.x, a.y, a.w));
        let on = nodes.iter().map(|n| ["check", "radio", "toggle", "switch"].iter().any(|r| n.role.contains(r)) && ax.has_state(n.obj, a11y::CHECKED)).collect();
        Some(Snap { win: w.id, area: a, at: Instant::now(), nodes, on })
    }
    /// The menu item that was read as `text`, by the app's own word: it still knows its items after the menu has closed.
    fn item(&self, w: &Seen, text: &str) -> Option<Step> {
        let ax = self.ax.as_ref()?;
        ax.include_hidden.set(true);
        let all = self.read(w);
        ax.include_hidden.set(false);
        let mut all = all?;
        // what is hidden has no place, or a stale one
        for n in &mut all.nodes { n.rect = (0, 0, 0, 0) }
        let under = self.r.steps.last().filter(|l| l.kind == "click" && l.role == "menu" && l.win == w.id).map(|l| l.name.clone());
        let of: Vec<(usize, Step)> = (0..all.nodes.len()).filter(|&i| { let n = &all.nodes[i]; n.role.contains("menu") && n.role != "menu bar" && !n.name.trim().is_empty() })
            .map(|i| (i, self.aim(&all, i))).filter(|(_, s)| under.as_ref().is_none_or(|u| s.menu.last() == Some(u))).collect();
        let names: Vec<&str> = of.iter().map(|(_, s)| s.name.as_str()).collect();
        let i = named(text, &names)?;
        Some(of[i].1.clone())
    }
    fn look(&mut self, w: &Seen) {
        if is_any(w, PRIVATE) || is_claude(w) || of_desktop(w) { return }
        let t = Instant::now();
        if let Some(s) = self.read(w) { self.snaps.push(s); if self.snaps.len() > 6 { self.snaps.remove(0); } }
        self.cost = t.elapsed();
    }
    /// The control at a point, in a picture of the window from before the press if there is one.
    fn hit(&mut self, seen: &Seen, p: &Press) -> Option<(usize, usize)> {
        let find = |me: &Watcher, before: bool| (0..me.snaps.len()).rev().filter(|&i| { let s = &me.snaps[i]; s.win == seen.id && (s.at < p.at) == before && s.area.w == seen.area.w && s.area.h == seen.area.h })
            .find_map(|i| me.node_at(&me.snaps[i], seen, p.x, p.y, p.popup.is_some()).map(|n| (i, n)));
        // a menu hides the rows behind it, which older pictures still have: an item counts, anything else only later
        let item = |me: &Watcher, h: &(usize, usize)| p.popup.is_none() || me.snaps[h.0].nodes[h.1].role.contains("menu");
        let before = find(self, true);
        if let Some(h) = before.filter(|h| item(self, h)) { return Some(h) }
        // when the recorder is behind, a picture taken for an earlier click is closer to this one than a new one would be
        if let Some(h) = find(self, false).filter(|h| item(self, h)) { return Some(h) }
        self.look(seen);
        find(self, false).or(if p.popup.is_some() { None } else { before })
    }
    fn node_at(&self, s: &Snap, seen: &Seen, px: i32, py: i32, popup: bool) -> Option<usize> {
        let (px, py) = (px - seen.area.x + s.area.x, py - seen.area.y + s.area.y); // it may have been moved since
        let has = |n: &Node| n.rect.2 > 1 && n.rect.3 > 1 && px >= n.rect.0 && py >= n.rect.1 && px < n.rect.0 + n.rect.2 && py < n.rect.1 + n.rect.3;
        let size = |i: &usize| { let n = &s.nodes[*i]; i64::from(n.rect.2) * i64::from(n.rect.3) };
        let all: Vec<usize> = (0..s.nodes.len()).filter(|&i| has(&s.nodes[i])).collect();
        let is_item = |r: &str| r.contains("menu") || matches!(r, "list item" | "table cell" | "option" | "tree item");
        let choose = |f: &dyn Fn(&Node) -> bool| all.iter().copied().filter(|&i| f(&s.nodes[i])).min_by_key(size);
        let best = if popup { choose(&|n| n.role.contains("menu")).or_else(|| choose(&|n| is_item(&n.role))).or_else(|| choose(&|n| PRESSABLE.contains(&n.role.as_str()) && n.role != "label" && !n.name.is_empty() && n.rect.2 <= s.area.w && n.rect.0 >= s.area.x)) }
            else { choose(&|n| PRESSABLE.contains(&n.role.as_str()) && n.role != "label") };
        let Some(b) = best else { return choose(&|n| !n.name.is_empty() && n.role == "label") };
        if s.nodes[b].name.is_empty() && !draft::textual(&s.nodes[b].role) && !matches!(s.nodes[b].role.as_str(), "slider" | "scroll bar" | "combo box") {
            // a row or an icon button without a name of its own: what is written in it stands for it
            let inside = (b + 1..s.nodes.len()).take_while(|&i| s.nodes[i].depth > s.nodes[b].depth).find(|&i| s.nodes[i].role == "label" && !s.nodes[i].name.is_empty() && s.nodes[i].rect.2 > 1);
            return inside.or(Some(b));
        }
        Some(b)
    }
    /// A step that will find this control again.
    fn aim(&self, s: &Snap, i: usize) -> Step {
        let n = &s.nodes[i];
        let usable = |m: &&Node| m.rect.2 > 1 && m.rect.3 > 1;
        let name = n.name.trim().to_lowercase();
        let alike: Vec<*mut std::os::raw::c_void> = s.nodes.iter().filter(usable).filter(|m| m.role == n.role && (n.name.is_empty() || m.name.trim().to_lowercase() == name)).map(|m| m.obj).collect();
        let mut menu = vec![];
        let mut depth = n.depth;
        for m in s.nodes[..i].iter().rev() { if m.depth < depth { depth = m.depth; if m.role == "menu" && !m.name.is_empty() { menu.insert(0, m.name.trim().into()); } } }
        // a combo box goes by what is chosen in it at the moment
        if n.role == "combo box" {
            let all: Vec<_> = s.nodes.iter().filter(usable).filter(|m| m.role == n.role).map(|m| m.obj).collect();
            return Step { role: n.role.clone(), nth: if all.len() > 1 { all.iter().position(|&o| o == n.obj).map_or(0, |p| p as i32 + 1) } else { 0 }, ..Default::default() };
        }
        Step { role: n.role.clone(), name: n.name.trim().into(), nth: if alike.len() > 1 { alike.iter().position(|&o| o == n.obj).map_or(0, |p| p as i32 + 1) } else { 0 }, menu, ..Default::default() }
    }
    fn window(&mut self, w: &Seen) {
        // a click that is still being worked out counts as the last step
        let by = (self.r.steps.len() + usize::from(self.down.is_some() || self.run.is_some())).checked_sub(1);
        let new = !self.alive.contains(&w.id);
        match self.r.wins.iter_mut().find(|o| o.id == w.id) {
            Some(o) => { if o.title.is_empty() { o.title = w.title.clone(); } o.w = w.area.w; o.h = w.area.h; }
            None => self.r.wins.push(Win { id: w.id, app: w.app.clone(), start: starter(&w.app), title: w.title.clone(), dialog: w.dialog, new, by: if new { by } else { None }, w: w.area.w, h: w.area.h }),
        }
    }
    /// None when this window is not to be looked at; the step that stands for it is added here.
    fn allowed(&mut self, w: Option<Seen>) -> Option<Seen> {
        if self.locked.load(std::sync::atomic::Ordering::Relaxed) { return None }
        let kind = match &w { Some(w) if is_claude(w) => { self.skipped += 1; return None } Some(w) if is_any(w, PRIVATE) => "private", Some(w) if of_desktop(w) => "desktop", None => "desktop", _ => return w };
        self.flush();
        if self.r.steps.last().is_none_or(|s| s.kind != kind) { self.add(Step { kind: kind.into(), ..Default::default() }) }
        None
    }
    fn add(&mut self, mut s: Step) {
        if let Some(last) = self.r.steps.last() { draft::item_of(last, &mut s) }
        if self.r.steps.iter().any(|o| o.closed.contains(&s.win)) && !self.s.windows().contains(&s.win) { take_closing(&mut self.r.steps, &mut s); }
        self.r.steps.push(s); self.said(); save(&self.r);
    }
    fn flush(&mut self) { if let Some(s) = self.run.take() { self.add(s) } }

    fn handle(&mut self, ev: Ev) {
        self.last_input = Instant::now();
        match ev { Ev::Press(p) => self.press(*p), Ev::Release { button, x, y } => self.release(button, x, y), Ev::Key { code, down, win, count } => self.key(code, down, win, count) }
    }
    /// The picture, from while it was open, of the menu that was clicked. A click that was taken in too late to see the
    /// menu itself is put right.
    fn shown(&self, p: &mut Press) -> Option<(Rect, image::RgbImage, bool)> {
        if (4..=7).contains(&p.button) { return None }
        let all = self.menus.lock().ok()?;
        let m = all.iter().rev().find(|m| m.area.has(p.x, p.y) && open_at(m.from, m.gone, p.time))?;
        if p.popup.is_none() {
            p.popup = Some(m.menu.clone());
            p.frame = false;
            if m.owner.is_some() { p.win = m.owner.clone() }
        } else if p.popup.as_ref().is_some_and(|o| o.id != m.menu.id) { return None }
        // the item and what is near it: reading a whole menu takes longer
        let pic = m.pic.as_ref()?;
        let (l, wide) = if m.rows { (0, pic.width().min(700)) } else { ((p.x - m.area.x - 170).max(0), 340) };
        let t = (p.y - m.area.y - 70).max(0);
        let near = image::imageops::crop_imm(pic, l as u32, t as u32, wide.min(pic.width().saturating_sub(l as u32)), 140.min(pic.height().saturating_sub(t as u32))).to_image();
        Some((Rect { x: m.area.x + l, y: m.area.y + t, w: near.width() as i32, h: near.height() as i32 }, near, m.rows))
    }
    fn press(&mut self, mut p: Press) {
        // the label itself, or a button already held
        if p.popup.as_ref().is_some_and(|w| w.id == self.pill) || self.down.is_some() { return }
        let button = p.button;
        let shown = self.shown(&mut p).filter(|_| crate::ocr::installed()).and_then(|(a, i, rows)| {
            if rows { row_in(&i, p.y - a.y) } else { written(a, &i, (p.x, p.y), false) }
        });
        let Some(mut w) = self.allowed(p.win.clone().or_else(|| p.popup.clone())) else { return };
        self.flush();
        self.window(&w);
        if (4..=7).contains(&button) {
            let (dx, dy) = match button { 4 => (0, 1), 5 => (0, -1), 6 => (-1, 0), _ => (1, 0) };
            if let Some(l) = self.r.steps.last_mut().filter(|l| l.kind == "scroll" && l.win == w.id && (l.dx != 0) == (dx != 0)) { l.dx += dx; l.dy += dy; }
            else { self.add(Step { kind: "scroll".into(), win: w.id, dx, dy, ..Default::default() }); }
            return;
        }
        let owner = w.id;
        let mut hit = Step::default();
        let (mut node, mut snap_at) = (None, None);
        let rested = self.rest.take().filter(|r| (r.0.0 - p.x).abs() < 4 && (r.0.1 - p.y).abs() < 4);
        if !p.frame {
            let found = match &p.popup { // an item is in the window's tree or, for a context menu, in the popup's own
                Some(pop) => {
                    let pop = pop.clone();
                    let own = p.win.clone().and_then(|o| self.hit(&o, &p)).filter(|h| self.snaps[h.0].nodes[h.1].role.contains("menu"));
                    own.or_else(|| self.hit(&pop, &p))
                }
                None => None,
            }.or_else(|| { if p.popup.is_some() { w.area = p.win.as_ref().map_or(w.area, |v| v.area); } self.hit(&w, &p) })
            // a click on a popup is never on what lies hidden under it: when the popup's own items were not seen in
            // time (a busy computer), its words are read from the picture taken at the click instead
            .filter(|h| p.popup.is_none() || { let r = self.snaps[h.0].nodes[h.1].role.as_str(); r.contains("menu") || r == "table cell" });
            // a row may lie hidden under the open menu, and what was read for the menu may be the whole window: only the
            // words seen at the point tell which of the two was clicked
            let found = found.filter(|h| {
                let n = &self.snaps[h.0].nodes[h.1];
                if p.popup.is_none() || n.role != "table cell" || !crate::ocr::installed() { return true }
                shown.clone().or_else(|| rested.as_ref().and_then(|(_, a, i)| written(*a, i, (p.x, p.y), false))).or_else(|| p.strip.as_ref().and_then(|(a, i)| written(*a, i, (p.x, p.y), false))).is_some_and(|t| may_be(&t, &n.name))
            });
            // the frame of an opened list is not what was clicked: its item had not been reported yet
            let found = found.filter(|h| { let n = &self.snaps[h.0].nodes[h.1]; !(n.role == "menu" && n.name.trim().is_empty()) });
            if let Some((si, ni)) = found {
                hit = self.aim(&self.snaps[si], ni);
                // seen before the click it was the other way round; seen well after it, it is as the click left it
                let after = self.snaps[si].at > p.at + Duration::from_millis(300);
                if ["check", "switch", "toggle"].iter().any(|r| hit.role.contains(r)) { hit.value = if self.snaps[si].on[ni] == after { "on" } else { "off" }.into(); }
                if hit.role.starts_with("radio") { hit.value = "on".into(); }
                node = Some(ni); snap_at = Some(self.snaps[si].at);
            } else if crate::ocr::installed() {
                // no control there: what is written under the pointer, in a picture from before the press if it rested
                let icons = self.snaps.iter().rev().find(|s| s.win == w.id).is_some_and(|s| s.nodes.iter().any(|n| matches!(n.role.as_str(), "directory pane" | "layered pane") && { let r = n.rect; p.x >= r.0 && p.y >= r.1 && p.x < r.0 + r.2 && p.y < r.1 + r.3 }));
                hit.words = shown.clone()
                    .or_else(|| rested.as_ref().and_then(|(_, a, i)| written(*a, i, (p.x, p.y), icons)))
                    .or_else(|| p.strip.as_ref().and_then(|(a, i)| written(*a, i, (p.x, p.y), icons)))
                    .or_else(|| p.strip.as_ref().and_then(|(a, i)| {
                        // light letters on a highlight are only read from close by
                        let (l, t) = ((p.x - a.x - 60).max(0), (p.y - a.y - 15).max(0));
                        let near = image::imageops::crop_imm(i, l as u32, t as u32, 120.min(i.width() - l as u32), 30.min(i.height() - t as u32)).to_image();
                        written(Rect { x: a.x + l, y: a.y + t, w: near.width() as i32, h: near.height() as i32 }, &near, (p.x, p.y), false)
                    })).unwrap_or_default();
                if shown.is_some() { if let Some(own) = p.win.clone().and_then(|w| self.item(&w, &hit.words)) { hit = own } }
            }
        }
        if hit.name.is_empty() && hit.role.is_empty() { if let (Some((a, i)), Some(of)) = (rested.as_ref().map(|r| (&r.1, &r.2)).or(p.strip.as_ref().map(|s| (&s.0, &s.1))), &p.win) {
            // what it looked like before the press, as a switch or a heart changes with it; its size against the letters, and its row, from the window as it is
            if let Ok((at, pic)) = self.s.picture(Rect { x: of.area.x, y: of.area.y, w: of.area.w, h: of.area.h }, None) {
                hit.icon = look::looks(i, spots::unit(&pic), (p.x - a.x, p.y - a.y)).unwrap_or_default();
                // a drawing can be read as letters; words themselves are wide
                if !hit.words.is_empty() && look::wide(&hit.icon) { hit.icon.clear() }
                if !hit.icon.is_empty() && crate::ocr::installed() {
                    let top = (p.y - at.y - 40).clamp(0, at.h - 1);
                    let row = image::imageops::crop_imm(&pic, 0, top as u32, pic.width(), 80.min(pic.height() - top as u32)).to_image();
                    // others like it: the words in its row tell it apart, unless one of them is in that row too
                    let (cx, cy) = (p.x - at.x, p.y - at.y);
                    let others: Vec<Rect> = look::like(&pic, &hit.icon).unwrap_or_default().into_iter().filter(|r| !Rect { x: r.x - 4, y: r.y - 4, w: r.w + 8, h: r.h + 8 }.has(cx, cy)).collect();
                    hit.alike = others.len() as i32;
                    if hit.alike > 0 && !others.iter().any(|r| (r.y + r.h / 2 - cy).abs() < 12) {
                        hit.beside = look::beside(&crate::ocr::read(&row, "eng").unwrap_or_default(), &Rect { x: cx - 8, y: cy - top - 8, w: 16, h: 16 });
                    }
                }
            }
        } }
        hit.win = owner;
        let area = p.win.as_ref().map_or(w.area, |v| v.area);
        hit.x = p.x - area.x; hit.y = p.y - area.y;
        hit.button = i32::from(button); hit.times = 1;
        hit.mods = self.mods(true);
        hit.kind = "click".into();
        self.down = Some(Down { press: p, hit, node, snap_at });
    }
    fn release(&mut self, button: u8, px: i32, py: i32) {
        let Some(d) = self.down.take() else { return };
        if d.press.button != button { self.down = Some(d); return }
        let Down { press: p, mut hit, node, snap_at } = d;
        if p.frame { return self.frame(&p) }
        let far = (px - p.x).abs() > 8 || (py - p.y).abs() > 8;
        if hit.role == "slider" || hit.role == "scroll bar" {
            if hit.role == "scroll bar" { return }
            let at = self.snaps.iter().find(|s| Some(s.at) == snap_at).zip(node).map(|(s, n)| &s.nodes[n]);
            sleep(60);
            if let (Some(ax), Some(n)) = (&self.ax, at) { let v = ax.number(n); if v.is_finite() { hit.kind = "set".into(); hit.value = format!("{}", (v * 100.0).round() / 100.0); } }
            return self.add(hit);
        }
        if far && hit.role == "menu" {
            // pressed on the menu, let go on an item
            self.add(hit.clone());
            let Some(w) = p.win.clone() else { return };
            let again = Press { at: Instant::now(), x: px, y: py, popup: Some(w.clone()), strip: None, win: Some(w.clone()), ..p };
            self.look(&w);
            if let Some((s, n)) = self.hit(&w, &again) { let mut i = self.aim(&self.snaps[s], n); if i.role.contains("item") { i.kind = "click".into(); i.win = w.id; i.button = 1; i.times = 1; self.add(i); } }
            return;
        }
        if far { hit.kind = "drag".into(); hit.dx = px - p.x; hit.dy = py - p.y; hit.value.clear(); self.last_click = None; return self.add(hit) }
        let again = self.last_click.is_some_and(|(t, x, y, b)| b == button && p.time.wrapping_sub(t) < 450 && (x - p.x).abs() < 6 && (y - p.y).abs() < 6);
        self.last_click = Some((p.time, p.x, p.y, button));
        if let Some(l) = self.r.steps.last_mut().filter(|l| again && l.kind == "click" && l.win == hit.win && !l.role.contains("button") && !l.role.contains("check")) { l.times += 1; self.said(); save(&self.r); return }
        self.add(hit);
    }
    /// The title bar: what became of the window says which button it was.
    fn frame(&mut self, p: &Press) {
        let Some(w) = &p.win else { return };
        let big = self.s.maximized(w.id);
        sleep(450);
        let kind = if !self.s.windows().contains(&w.id) { "close" } else if self.s.minimized(w.id) { "minimize" } else if p.button == 1 && big != self.s.maximized(w.id) { if big { "unmaximize" } else { "maximize" } } else if self.s.modal_over(w.id).is_some() { "close" } else { return };
        self.add(Step { kind: kind.into(), win: w.id, ..Default::default() });
    }
    fn mods(&self, shift: bool) -> String {
        [(0xffe3, 0xffe4, "ctrl"), (0xffe9, 0xffea, "alt"), (0xffeb, 0xffec, "super"), (0xffe1, 0xffe2, "shift")].iter().filter(|m| (m.2 != "shift" || shift) && (self.held.contains(&m.0) || self.held.contains(&m.1))).map(|m| m.2).collect::<Vec<_>>().join("+")
    }
    fn key(&mut self, code: u8, down: bool, win: Option<Seen>, count: i32) {
        let per = self.keymap.1 as usize;
        let sym = code.checked_sub(self.keymap.0).and_then(|i| self.keymap.2.get(i as usize * per)).copied().unwrap_or(0);
        let modifier = matches!(sym, 0xffe1..=0xffee | 0xfe03 | 0xff7f | 0xff14 | 0xff7e);
        if !down { self.held.retain(|&h| h != sym); return }
        if modifier { if !self.held.contains(&sym) { self.held.push(sym); } return }
        let mods = self.mods(false);
        if sym == 0 || sym >= 0x1008_0000 { return } // volume and the like
        if mods.contains("super") || mods == "alt" && sym == 0xff09 { self.allowed(None); return } // the desktop's own
        let Some(w) = self.allowed(win) else { return };
        let named = key_name(sym);
        if self.run.as_ref().is_some_and(|r| r.win != w.id) { self.flush(); }
        self.window(&w);
        // Enter belongs to the text where there are several lines, and Backspace to any
        if mods.is_empty() { if let Some(r) = &self.run { if sym == 0xff08 || r.lines && matches!(sym, 0xff0d | 0xff8d | 0xff09) || named.is_none() { return } } }
        let keep = |me: &mut Watcher, keys: String| {
            me.flush();
            if let Some(l) = me.r.steps.last_mut().filter(|l| l.kind == "key" && l.keys == keys && l.win == w.id && l.closed.is_empty()) { l.times += 1; me.said(); return save(&me.r) }
            me.add(Step { kind: "key".into(), win: w.id, keys, times: 1, ..Default::default() });
        };
        if !mods.is_empty() || named.is_some() {
            let last = named.map(String::from).or_else(|| char::from_u32(if sym & 0xff00_0000 == 0x0100_0000 { sym & 0xff_ffff } else { sym }).map(|c| match c { '+' => "plus".into(), '-' => "minus".into(), ' ' => "space".into(), c => c.to_string() })).unwrap_or_default();
            return keep(self, [self.mods(true), last].iter().filter(|p| !p.is_empty()).cloned().collect::<Vec<_>>().join("+"));
        }
        let focus = self.focused(&w, count);
        if sym == 0x20 && focus.as_ref().is_some_and(|f| f.role.contains("button") || f.role.contains("check")) { return keep(self, "space".into()) }
        let mut step = focus.filter(|f| draft::textual(&f.role)).unwrap_or_default();
        let label = step.name.to_lowercase();
        let secret = step.role == "password text" || label.split(|c: char| !c.is_alphanumeric()).any(|v| SECRETS.contains(&v)) || SECRETS.iter().any(|v| v.contains(' ') && label.contains(v));
        step.kind = if secret { "secret" } else { "type" }.into();
        if secret { step.name.clear(); step.role.clear(); step.words.clear(); }
        step.win = w.id;
        self.run = Some(step);
        self.said();
    }
    fn focused(&mut self, w: &Seen, count: i32) -> Option<Step> {
        self.look(w);
        let ax = self.ax.as_ref()?;
        let s = self.snaps.iter().rev().find(|s| s.win == w.id)?;
        let i = (0..s.nodes.len()).rev().find(|&i| PRESSABLE.contains(&s.nodes[i].role.as_str()) && ax.has_state(s.nodes[i].obj, a11y::FOCUSED))?;
        let mut step = self.aim(s, i);
        step.lines = ax.has_state(s.nodes[i].obj, a11y::MULTI_LINE);
        // nothing but the first letters of what is being typed: it was empty, or all of it was selected
        step.fresh = !step.lines && matches!(step.role.as_str(), "text" | "entry") && ax.length(&s.nodes[i]).is_some_and(|n| n <= PRESSED.load(std::sync::atomic::Ordering::SeqCst) - count + 1);
        Some(step)
    }
    /// Windows that came and went belong to the step before.
    fn changes(&mut self) {
        let now = self.s.windows();
        for &id in now.iter().filter(|i| !self.alive.contains(i)).collect::<Vec<_>>() { if let Some(w) = see(&self.s, id).filter(|w| !of_desktop(w) && !is_claude(w) && !is_any(w, PRIVATE)) { self.window(&w); } }
        let gone: Vec<u32> = self.alive.iter().copied().filter(|i| !now.contains(i)).collect();
        if !gone.is_empty() {
            self.flush();
            let used: Vec<u32> = gone.into_iter().filter(|g| self.r.steps.iter().any(|s| s.win == *g)).collect();
            if let Some(l) = self.r.steps.last_mut() { l.closed.extend(used); }
            save(&self.r);
        }
        // one that opened and closed without a quiet moment in between was never seen here, but its steps tell of it
        if unseen_closings(&mut self.r.steps, &self.alive, &now) { save(&self.r) }
        self.alive = now;
    }
    /// Keep a fresh idea of what is under the pointer, at most a fifth of the time, so that a click that closes its
    /// own window is still understood.
    fn refresh(&mut self, moved: &mut Option<(i32, i32)>) {
        let here = self.s.pointer_at();
        let busy = here != *moved || self.last_input.elapsed() < Duration::from_secs(3);
        let still = here == *moved;
        *moved = here;
        let Some((px, py)) = here else { return };
        if still && self.down.is_none() && self.rest.as_ref().is_none_or(|r| r.0 != (px, py)) { self.rest = around(&self.s, (px, py)).map(|(a, p)| ((px, py), a, p)); }
        let under = self.s.c.query_pointer(self.s.root).ok().and_then(|c| c.reply().ok()).map_or(0, |p| p.child);
        if under == self.pill { return }
        let w = if under != 0 && self.s.is_popup(under) { Some(under) } else { self.s.window_at(px, py) };
        let Some(w) = w.and_then(|w| see(&self.s, w)) else { return };
        let pause = (self.cost * 5).max(Duration::from_millis(if busy { 350 } else { 2500 }));
        if self.snaps.iter().rev().find(|s| s.win == w.id && s.area.w == w.area.w && s.area.h == w.area.h).is_none_or(|s| s.at.elapsed() > pause) && self.snaps.last().is_none_or(|s| s.at.elapsed() > self.cost * 2) { self.look(&w); }
    }
    fn said(&self) {
        let last = self.run.as_ref().or(self.r.steps.last()).map(draft::describe);
        let n = self.r.steps.len() + usize::from(self.run.is_some());
        let t = match last { Some(l) => format!("● Recording · {n}: {l} · click here to finish"), None => "● Recording · do the task once, then click here to finish".into() };
        let _ = self.paint(&t);
    }
    fn paint(&self, text: &str) -> R<()> {
        let c = &self.s.c;
        let screen = &c.setup().roots[self.s.screen];
        use x11rb::protocol::randr::ConnectionExt as _;
        let (mx, my, mw) = c.randr_get_monitors(self.s.root, true).ok().and_then(|k| k.reply().ok()).and_then(|r| r.monitors.iter().find(|m| m.primary).or(r.monitors.first()).map(|m| (i32::from(m.x), i32::from(m.y), i32::from(m.width)))).unwrap_or((0, 0, i32::from(screen.width_in_pixels)));
        let (w, h, pixels) = crate::mark::pill(text, mw, RED)?;
        let (pix, gc) = (x(c.generate_id(), "drawing the label")?, x(c.generate_id(), "drawing the label")?);
        x(c.create_pixmap(screen.root_depth, pix, self.s.root, w, h), "drawing the label")?;
        x(c.create_gc(gc, pix, &CreateGCAux::new()), "drawing the label")?;
        x(c.put_image(ImageFormat::Z_PIXMAP, pix, gc, w, h, 0, 0, 0, screen.root_depth, &pixels), "drawing the label")?;
        x(c.change_window_attributes(self.pill, &ChangeWindowAttributesAux::new().background_pixmap(pix)), "drawing the label")?;
        x(c.configure_window(self.pill, &ConfigureWindowAux::new().x(mx + (mw - i32::from(w)) / 2).y(my).width(u32::from(w)).height(u32::from(h)).stack_mode(StackMode::ABOVE)), "drawing the label")?;
        x(c.clear_area(false, self.pill, 0, 0, 0, 0), "drawing the label")?;
        let _ = c.free_gc(gc); let _ = c.free_pixmap(pix);
        x(c.flush(), "drawing the label")
    }
}

/// A name `hand launch` will start this app by.
fn starter(app: &str) -> String {
    if crate::on_path(app) { return app.into() }
    let apps = crate::menu::apps();
    let runs = |a: &&crate::menu::App| a.command.iter().any(|c| c.rsplit('/').next() == Some(app));
    apps.iter().find(runs).or_else(|| apps.iter().find(|a| a.id.eq_ignore_ascii_case(app))).map(|a| a.id.clone()).unwrap_or_default()
}

/// Keys that are not text.
fn key_name(sym: u32) -> Option<&'static str> {
    const F: [&str; 12] = ["f1", "f2", "f3", "f4", "f5", "f6", "f7", "f8", "f9", "f10", "f11", "f12"];
    Some(match sym {
        0xff0d | 0xff8d => "enter", 0xff1b => "esc", 0xff09 | 0xfe20 => "tab", 0xff08 => "backspace", 0xffff => "delete", 0xff50 => "home", 0xff51 => "left", 0xff52 => "up", 0xff53 => "right", 0xff54 => "down",
        0xff55 => "pageup", 0xff56 => "pagedown", 0xff57 => "end", 0xff61 => "print", 0xff63 => "insert", 0xff67 => "menu", 0xffbe..=0xffc9 => F[(sym - 0xffbe) as usize], _ => return None,
    })
}

/// Files in the person's own folders that changed since: often what the task was for.
fn changed_since(start: std::time::SystemTime) -> Vec<String> {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_default());
    let (began, mut seen, mut out) = (Instant::now(), 0, vec![]);
    let mut stack = vec![(home, 0)];
    while let Some((d, depth)) = stack.pop() {
        for e in std::fs::read_dir(&d).into_iter().flatten().flatten() {
            seen += 1;
            if seen > 40_000 || began.elapsed().as_secs() >= 2 { return out }
            if e.file_name().to_string_lossy().starts_with('.') { continue }
            let Ok(m) = e.metadata() else { continue };
            if m.is_dir() { if depth < 3 && !matches!(e.file_name().to_str(), Some("node_modules" | "target" | "snap")) { stack.push((e.path(), depth + 1)) } }
            else if m.is_file() && m.modified().is_ok_and(|t| t >= start) && out.len() < 10 { out.push(e.path().display().to_string()); }
        }
    }
    out
}

/// The `__record ID NAME GOAL MINUTES` process.
pub fn watch(a: &[String]) -> R<()> {
    let [id, name, goal, minutes] = a else { return Err(Fail::new("RECORD_USAGE", "started the wrong way")) };
    let Some(_lock) = lock() else { return Err(Fail::new("ALREADY_RECORDING", "a recording is under way")) };
    for f in ["record.stop", "record.note"] { let _ = std::fs::remove_file(control(f)); }
    let (tx, rx): (Sender<Ev>, Receiver<Ev>) = channel();
    let (ready, is_ready) = channel();
    std::thread::spawn(move || listen(tx, ready));
    is_ready.recv_timeout(Duration::from_secs(5)).map_err(|_| Fail::new("RECORDER_FAILED", "the X server did not start reporting input"))??;
    let s = X::open()?;
    let c = &s.c;
    let per = { let set = c.setup(); let (min, max) = (set.min_keycode, set.max_keycode); let m = x(x(c.get_keyboard_mapping(min, max - min + 1), "reading the keyboard")?.reply(), "reading the keyboard")?; (min, m.keysyms_per_keycode, m.keysyms) };
    let pill = x(c.generate_id(), "making the label")?;
    x(c.create_window(x11rb::COPY_DEPTH_FROM_PARENT, pill, s.root, 0, 0, 10, 10, 0, WindowClass::INPUT_OUTPUT, 0, &CreateWindowAux::new().override_redirect(1).event_mask(EventMask::BUTTON_PRESS)), "making the label")?;
    x(c.change_property8(PropMode::REPLACE, pill, AtomEnum::WM_NAME, AtomEnum::STRING, TITLE.as_bytes()), "making the label")?;
    let alive = s.windows();
    let locked = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    { let l = locked.clone(); std::thread::spawn(move || loop { l.store(glow::locked_screen(), std::sync::atomic::Ordering::Relaxed); sleep(1500); }); }
    let menus = Menus::default();
    { let m = menus.clone(); std::thread::spawn(move || watch_menus(m, pill)); }
    let mut w = Watcher { s, ax: A11y::load().ok(), r: Recording { id: id.clone(), name: name.clone(), goal: goal.clone(), ..Default::default() }, snaps: vec![], cost: Duration::ZERO, keymap: per, held: vec![], down: None, rest: None, menus: menus.clone(), run: None, last_click: None,
        last_input: Instant::now(), alive, pill, skipped: 0, locked };
    w.said();
    x(w.s.c.map_window(pill), "showing the label")?;
    x(w.s.c.flush(), "showing the label")?;
    save(&w.r);
    println!("READY");
    let _ = std::io::stdout().flush();
    // whoever started this is gone now, and a note about a big window must not end it
    unsafe { let null = libc::open(b"/dev/null\0".as_ptr().cast(), libc::O_RDWR); if null >= 0 { libc::dup2(null, 1); libc::dup2(null, 2); libc::close(null); } }
    let (begun, from) = (Instant::now(), std::time::SystemTime::now());
    let limit = Duration::from_secs(minutes.parse::<u64>().unwrap_or(LIMIT_MIN) * 60);
    let mut pointer = None;
    let mut tick = Instant::now();
    // windows that closed are told to the last step only when no input waits: then every step before the closing
    // has been taken in, and a busy recorder does not pin a dialog's closing on the typing before the click on its button
    let mut quiet;
    let end = loop {
        match rx.recv_timeout(Duration::from_millis(30)) {
            Ok(ev) => { quiet = false; w.handle(ev) }
            Err(RecvTimeoutError::Disconnected) => break "the X server stopped reporting",
            Err(RecvTimeoutError::Timeout) => {
                quiet = true;
                let mut clicked = false;
                while let Ok(Some(e)) = w.s.c.poll_for_event() { if matches!(&e, x11rb::protocol::Event::ButtonPress(b) if b.event == pill) { clicked = true } }
                if clicked { break "done" }
                w.refresh(&mut pointer);
            }
        }
        if tick.elapsed() < Duration::from_millis(100) { continue }
        tick = Instant::now();
        if quiet { w.changes(); }
        let _ = w.s.c.configure_window(pill, &ConfigureWindowAux::new().stack_mode(StackMode::ABOVE));
        let _ = w.s.c.flush();
        if let Ok(t) = std::fs::read_to_string(control("record.note")) { let _ = std::fs::remove_file(control("record.note")); w.flush(); w.add(Step { kind: "note".into(), value: t.trim().into(), ..Default::default() }); }
        if let Ok(how) = std::fs::read_to_string(control("record.stop")) {
            let _ = std::fs::remove_file(control("record.stop"));
            if how == "cancel" { let _ = std::fs::remove_file(file(id)); return Ok(()) }
            break "done";
        }
        if begun.elapsed() > limit { break "stopped at the time limit" }
    };
    // naming what was clicked takes time, so on a busy computer the recorder runs behind the person: what they did
    // before stopping is still on its way, and is kept, until the input has been quiet for a moment
    let catch_up = Instant::now();
    while catch_up.elapsed() < Duration::from_secs(90) {
        match rx.recv_timeout(Duration::from_millis(500)) { Ok(ev) => w.handle(ev), Err(_) => break }
    }
    w.flush();
    w.changes();
    w.r.end = end.into();
    if w.skipped > 0 { w.r.end += "; what was done in Claude's windows is left out"; }
    let _ = w.paint(&format!("✓ Recorded {} steps", w.r.steps.len()));
    w.r.changed = changed_since(from);
    let used: Vec<u32> = w.r.steps.iter().map(|s| s.win).collect();
    w.r.wins.retain(|o| used.contains(&o.id));
    save(&w.r);
    for old in files().iter().skip(50) { let _ = std::fs::remove_file(old); }
    sleep(1200);
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_was_read_goes_by_the_name_the_app_gives_it() {
        let names = ["New Tab", "New Window", "Create Folder...", "Create Document"];
        assert_eq!(named("create folde", &names), Some(2));
        assert_eq!(named("New Window", &names), Some(1));
        assert_eq!(named("Create", &names), None); // two of them
        assert_eq!(named("", &names), None);
        assert_eq!(named("os", &["New", "Close"]), None);
    }
    #[test]
    fn a_dialog_that_came_and_went_unseen_was_closed_by_its_last_step() {
        let of = |win: u32| Step { win, ..Default::default() };
        let mut steps = vec![of(1), of(7), of(7), of(1), of(0)];
        assert!(unseen_closings(&mut steps, &[1], &[1]));
        assert_eq!(steps.iter().map(|s| s.closed.clone()).collect::<Vec<_>>(), [vec![], vec![], vec![7], vec![], vec![]]);
        assert!(!unseen_closings(&mut steps, &[1], &[1]), "told once");
        // one that was listed is told of the ordinary way
        assert!(!unseen_closings(&mut [of(3)], &[3], &[]));
    }
    #[test]
    fn a_menu_item_is_known_wherever_its_row_is_clicked() {
        let w = |t: &str, x: i32, y: i32, w: i32| crate::ocr::Word { text: t.into(), area: Rect { x, y, w, h: 12 }, sure: 90.0 };
        let lines = vec![vec![w("New", 32, 38, 28), w("Window", 64, 38, 50), w("Ctrl+N", 230, 38, 40)], vec![w("v", 12, 65, 8), w("Create", 32, 65, 40), w("Folder...", 76, 65, 50)], vec![w("Shift+Ctrl+N", 194, 66, 76)]];
        assert_eq!(row(&lines, 71).as_deref(), Some("Create Folder..."));
        assert_eq!(row(&lines, 44).as_deref(), Some("New Window"));
        assert_eq!(row(&lines, 120), None);
    }
    #[test]
    fn a_click_belongs_to_the_menu_open_at_that_moment() {
        assert!(open_at(100, None, 200) && open_at(100, Some(200), 200) && open_at(100, Some(260), 200));
        assert!(!open_at(300, None, 200) && !open_at(100, Some(150), 200));
        assert!(open_at(u32::MAX - 50, Some(40), 10) && !open_at(10, None, u32::MAX - 50));
    }
    #[test]
    fn a_row_under_a_menu_is_not_what_was_clicked() {
        assert!(!may_be("Create Folder...", "Places"));
        assert!(!may_be("", "Places") && !may_be("Places", ""));
        assert!(may_be("create folder", "Create Folder...") && may_be("| Large", "Large"));
    }
    #[test]
    fn letters_have_no_name_and_so_are_never_kept() {
        assert!((0x20..0x100).all(|s| key_name(s).is_none()));
        assert_eq!((key_name(0xff0d), key_name(0xffbe)), (Some("enter"), Some("f1")));
    }
    #[test]
    fn a_closing_moves_to_a_step_taken_in_late() {
        let on = |win: u32, closed: Vec<u32>| Step { win, closed, ..Default::default() };
        let (mut steps, mut click) = (vec![on(1, vec![]), on(2, vec![2, 3])], on(2, vec![]));
        take_closing(&mut steps, &mut click);
        assert_eq!((steps[1].closed.clone(), click.closed), (vec![3], vec![2]));
    }
    #[test]
    fn private_windows_are_known() {
        let w = |class: &str, title: &str| Seen { class: class.into(), title: title.into(), ..Default::default() };
        assert!(is_any(&w("keepassxc keepassxc", "Vault"), PRIVATE) && is_any(&w("zenity", "Enter password"), PRIVATE) && !is_any(&w("mousepad", "notes"), PRIVATE));
    }
}
