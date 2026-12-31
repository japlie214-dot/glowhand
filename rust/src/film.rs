//! A film of the job, for the person to keep or to send. The glow watches the screen while the agent works and notes only what changed. That
//! stays in memory (the runtime folder is a disk in memory, gone with the session), and the next job takes its place: nothing is saved unless somebody asks for it.
//! What is the person's stays out of it: their own turns are not filmed, password boxes are black, and only the windows the agent
//! worked in are sharp. `hand film` makes a film of it that goes to the places where something happens and hurries through the waits.
use crate::error::{Fail, R};
use crate::glow::{self, dir, TITLE};
use crate::sign::{self, Sheet, Work};
use crate::sleep;
use crate::x::{Rect, X};
use std::io::{Read, Write};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant, SystemTime};
use x11rb::connection::Connection;
use x11rb::protocol::shape::{self, ConnectionExt as _};
use x11rb::protocol::shm::ConnectionExt as _;
use x11rb::protocol::xfixes::ConnectionExt as _;
use x11rb::protocol::xproto::*;

const NAME: &str = "film";
/// More than this is not kept in memory: about an hour of ordinary work.
const MOST: u64 = 220 << 20;
const TILE: (i32, i32) = (128, 32);

fn file() -> PathBuf { dir().join(NAME) }
/// A new job: the film of the one before goes.
pub fn begin() { let _ = std::fs::remove_file(file()); let _ = std::fs::remove_file(dir().join("worked")); }
/// The agent uses this window: it is part of the job, and of the film.
pub fn worked_in(w: u32) {
    crate::stay::left("window", &w.to_string());
    if !glow::held() { return }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir().join("worked")) { let _ = writeln!(f, "{w}"); }
}

/// The windows the agent has worked in so far.
pub fn worked() -> Vec<u32> { std::fs::read_to_string(dir().join("worked")).unwrap_or_default().lines().filter_map(|l| l.parse().ok()).collect() }

/// While an address is typed, a browser proposes pages the person has visited, and a new tab shows some as well: the film shows no window sharp then.
pub struct Apart;
impl Apart { pub fn new() -> Apart { set_apart(); Apart } }
impl Drop for Apart { fn drop(&mut self) { show_again() } }
pub fn set_apart() { if glow::dir().is_dir() || glow::held() { let _ = std::fs::write(dir().join("apart"), b""); } }
pub fn show_again() { let _ = std::fs::remove_file(dir().join("apart")); }
/// The job is over: before the windows go back to how they were, what was done last gets its picture. The recorder looks only now and then, and the last
/// letters may have come after that.
pub fn last_look() {
    if !glow::held() || !file().exists() || crate::turn::theirs() || glow::stopped() { return }
    let f = dir().join("look");
    let _ = std::fs::write(&f, b"");
    for _ in 0..70 { if !f.exists() { return } sleep(10); }
    let _ = std::fs::remove_file(&f);
}
/// Not for ever, as a command may end without a word.
fn apart() -> bool { std::fs::metadata(dir().join("apart")).and_then(|m| m.modified()).is_ok_and(|t| t.elapsed().is_ok_and(|e| e.as_secs() < 60)) }

// ----- watching -----

/// Reads the screen through shared memory: a big one as quickly as a copy takes, instead of through the socket.
struct Eye { seg: u32, mem: *mut u8, shm: i32 }
impl Eye {
    fn new(s: &X, size: usize) -> Option<Eye> {
        s.c.shm_query_version().ok()?.reply().ok()?;
        unsafe {
            let shm = libc::shmget(libc::IPC_PRIVATE, size, libc::IPC_CREAT | 0o600);
            if shm < 0 { return None }
            let mem = libc::shmat(shm, std::ptr::null(), 0);
            let seg = s.c.generate_id().ok()?;
            let on = mem as isize != -1 && s.c.shm_attach(seg, shm as u32, false).ok().is_some_and(|c| c.check().is_ok());
            // it goes by itself once nobody has it open any more, also when this program is killed
            libc::shmctl(shm, libc::IPC_RMID, std::ptr::null_mut());
            if !on { return None }
            Some(Eye { seg, mem: mem as *mut u8, shm })
        }
    }
    fn look(&self, s: &X, m: &Rect) -> Option<&[u8]> {
        let r = s.c.shm_get_image(s.root, m.x as i16, m.y as i16, m.w as u16, m.h as u16, !0, ImageFormat::Z_PIXMAP.into(), self.seg, 0).ok()?.reply().ok()?;
        let _ = self.shm;
        (r.size as usize == (m.w * m.h * 4) as usize).then(|| unsafe { std::slice::from_raw_parts(self.mem, r.size as usize) })
    }
}

struct Reel { out: std::fs::File, size: u64, start: SystemTime }
impl Reel {
    /// Goes on with the film of this job, or begins one.
    fn open(m: &Rect) -> Option<Reel> {
        let path = file();
        if let Some(t) = Take::head(&path) {
            if t.1 == *m { return Some(Reel { size: std::fs::metadata(&path).ok()?.len(), out: std::fs::OpenOptions::new().append(true).open(&path).ok()?, start: t.0 }) }
        }
        use std::os::unix::fs::OpenOptionsExt;
        let _ = std::fs::remove_file(&path);
        let mut out = std::fs::OpenOptions::new().create_new(true).append(true).mode(0o600).open(&path).ok()?;
        let start = SystemTime::now();
        let since = start.duration_since(SystemTime::UNIX_EPOCH).ok()?.as_millis();
        writeln!(out, "glowhand film 1 {since} {} {} {} {}", m.x, m.y, m.w, m.h).ok()?;
        Some(Reel { out, size: 0, start })
    }
    fn put(&mut self, kind: u8, what: &[u8]) {
        let t = self.start.elapsed().unwrap_or_default().as_millis() as u32;
        let mut b = Vec::with_capacity(what.len() + 9);
        b.push(kind); b.extend(t.to_le_bytes()); b.extend((what.len() as u32).to_le_bytes()); b.extend(what);
        if self.out.write_all(&b).is_ok() { self.size += b.len() as u64 }
    }
}

/// What changed from one look to the next, packed: how many tiles, which, and their dots.
fn changed(now: &[u8], was: &mut Vec<u8>, w: i32, h: i32) -> Option<Vec<u8>> {
    let whole = was.len() != now.len();
    if whole { *was = vec![0; now.len()]; }
    let (mut which, mut dots) = (vec![], vec![]);
    let cols = (w + TILE.0 - 1) / TILE.0;
    for n in 0..cols * ((h + TILE.1 - 1) / TILE.1) {
        let (x, y) = (n % cols * TILE.0, n / cols * TILE.1);
        let (tw, th) = (TILE.0.min(w - x), TILE.1.min(h - y));
        let row = |k: i32| { let a = (((y + k) * w + x) * 4) as usize; a..a + (tw * 4) as usize };
        if !whole && (0..th).all(|k| now[row(k)] == was[row(k)]) { continue }
        which.push(n as u16);
        for k in 0..th { let r = row(k); for p in now[r.clone()].chunks_exact(4) { dots.extend_from_slice(&p[..3]) } was[r.clone()].copy_from_slice(&now[r]); }
    }
    if which.is_empty() { return None }
    let mut z = flate2::write::DeflateEncoder::new(Vec::new(), flate2::Compression::fast());
    let _ = z.write_all(&(which.len() as u16).to_le_bytes());
    for n in &which { let _ = z.write_all(&n.to_le_bytes()); }
    let _ = z.write_all(&dots);
    z.finish().ok()
}

/// Which windows lie where, from the lowest up, and whether the agent works in them: `1 id x y w h` each; 2 is the one in front, 3 is not to be shown
/// now whoever works in it, and 4 a small sign of glowhand's own, which moves all the time.
fn layout(s: &X) -> String {
    let worked: Vec<u32> = std::fs::read_to_string(dir().join("worked")).unwrap_or_default().lines().filter_map(|l| l.parse().ok()).collect();
    let programs: Vec<u32> = worked.iter().map(|&w| s.pid(w)).filter(|&p| p != 0).collect();
    let (mut out, apart) = (String::new(), apart());
    let mut add = |kind: u8, w: u32, r: R<Rect>| if let Ok(r) = r { out += &format!("{} {w} {} {} {} {}\n", if apart && kind < 2 { 3 } else { kind }, r.x, r.y, r.w, r.h) };
    let secret = |w: u32| crate::record::is_private(&s.class(w), &s.title(w));
    for w in s.stacked() {
        if s.is_backdrop(w) || s.minimized(w) || s.c.get_window_attributes(w).ok().and_then(|c| c.reply().ok()).is_none_or(|a| a.map_state != MapState::VIEWABLE) { continue }
        // a dialog of the program it works in belongs to the job as well; a second window of it, such as another browser window of theirs, does not
        let sharp = worked.contains(&w) || s.is_dialog(w) && (s.transient_for(w).is_some_and(|o| worked.contains(&o)) || programs.contains(&s.pid(w)));
        // with a frame of the window manager's that is part of it; one that draws its own may add a shadow, which is not
        let clear = s.frame(w) == [0; 4];
        add(u8::from(sharp && !secret(w)), if secret(w) { 0 } else { w }, if clear { s.content(w) } else { s.outer(w) });
    }
    for p in s.popups() {
        if s.title(p) == TITLE {
            let Ok(g) = s.geometry(p) else { continue };
            // the ring of a click is a square one can see through, and a frame has nothing but its four sides: what stands inside is not glowhand's
            if g.w == g.h { continue }
            let own = s.c.shape_get_rectangles(p, shape::SK::BOUNDING).ok().and_then(|c| c.reply().ok()).map(|r| r.rectangles).unwrap_or_default();
            let hollow = own.len() == 4;
            for r in if hollow { own.iter().map(|r| Rect { x: g.x + i32::from(r.x), y: g.y + i32::from(r.y), w: r.width.into(), h: r.height.into() }).collect() } else { vec![g] } { add(if r.w.min(r.h) <= SMALL { 4 } else { 1 }, p, Ok(r)) }
        } else if !s.is_notification(p) && programs.contains(&s.pid(p)) { add(1, p, s.geometry(p)) } else { add(0, 0, s.geometry(p)) }
    }
    let a = s.active();
    if a != 0 && !s.is_backdrop(a) { add(2, 0, if s.frame(a) == [0; 4] { s.content(a) } else { s.outer(a) }) }
    out
}

/// Runs beside the glow, for as long as that is there.
pub fn watch(m: Rect) -> R<()> {
    let s = X::open()?;
    let _ = s.c.xfixes_query_version(4, 0).ok().and_then(|c| c.reply().ok());
    let eye = Eye::new(&s, (m.w * m.h * 4) as usize);
    let mut reel: Option<Reel> = None;
    let (mut was, mut told, mut at, mut cursor) = (vec![], std::collections::HashMap::<u8, String>::new(), None, 0);
    let (mut next, mut ended) = (Instant::now(), false);
    // whether the last order of the windows that was kept says that the browser is not to be seen
    let mut unseen = false;
    // boxes for passwords, looked for by a helper, as that may take seconds
    let ask: Arc<Mutex<Option<bool>>> = Arc::default();
    let boxes: Arc<Mutex<Option<String>>> = Arc::default();
    { let (ask, boxes) = (ask.clone(), boxes.clone()); std::thread::spawn(move || { let Ok(s) = X::open() else { return }; loop {
        if ask.lock().unwrap_or_else(|e| e.into_inner()).take().is_none() { sleep(150); continue }
        let found = Mutex::new(vec![]); crate::look_for_secrets(&s, &m, None, &found); let found = found.into_inner().unwrap_or_default();
        *boxes.lock().unwrap_or_else(|e| e.into_inner()) = Some(found.iter().map(|r| format!("{} {} {} {}\n", r.x, r.y, r.w, r.h)).collect());
    } }); }
    let (mut looked, mut front) = (Instant::now() - Duration::from_secs(60), (0, String::new()));
    let tell = |r: &mut Reel, told: &mut std::collections::HashMap<u8, String>, kind: u8, t: String| if told.get(&kind) != Some(&t) { r.put(kind, t.as_bytes()); told.insert(kind, t); };
    let read = |n: &str| std::fs::read_to_string(dir().join(n)).unwrap_or_default();
    loop {
        sleep(16);
        let on = glow::held() && !dir().join("waiting").exists() && !glow::stopped();
        let state = if crate::turn::theirs() { "theirs" } else if crate::ask::open() { "asked" } else { "agent" };
        if !on {
            // the last look, once the job is done
            if !ended { if let Some(r) = &mut reel {
                if unseen && !apart() {
                    // it was over so soon after that: what stands there now is only looked at, not kept, as it may be theirs already
                    let all = layout(&s);
                    let same = eye.as_ref().and_then(|e| e.look(&s, &m)).is_some_and(|d| d.len() == was.len() && changed(d, &mut was, m.w, m.h).is_none());
                    tell(r, &mut told, b'L', all);
                    if same { r.put(b'N', b"") }
                    unseen = false;
                }
                r.put(b'E', b"");
                // the last step is ticked when its command is over, which is after this
                for _ in 0..10 { sleep(100); if glow::held() { break } tell(r, &mut told, b'W', read("work")); }
            } (ended, reel) = (true, None); }
            sleep(80);
            continue;
        }
        if reel.is_none() || !file().exists() {
            reel = Reel::open(&m);
            (ended, at, cursor) = (false, None, 0);
            was.clear(); told.clear();
            if reel.is_none() { return Ok(()) }
        }
        let Some(r) = &mut reel else { continue };
        if r.size > MOST { continue }
        tell(r, &mut told, b'T', state.into());
        // their own turn is theirs
        if state != "agent" { was.clear(); looked = Instant::now() - Duration::from_secs(60); continue }
        if let Some(p) = s.pointer_at().filter(|p| at != Some(*p)) { at = Some(p); r.put(b'P', &[(p.0 as i16).to_le_bytes(), (p.1 as i16).to_le_bytes()].concat()); }
        let last = dir().join("look").exists();
        if Instant::now() < next && !last { continue }
        tell(r, &mut told, b'D', if dir().join("idle").exists() { String::new() } else { read("doing") });
        tell(r, &mut told, b'W', read("work"));
        tell(r, &mut told, b'R', read("frame"));
        if let Some(c) = s.c.xfixes_get_cursor_image().ok().and_then(|c| c.reply().ok()).filter(|c| c.cursor_serial != cursor) {
            cursor = c.cursor_serial;
            let mut b = [c.width, c.height, c.xhot, c.yhot].iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>();
            b.extend(c.cursor_image.iter().flat_map(|p| p.to_le_bytes()));
            r.put(b'C', &b);
        }
        let w = s.active();
        let now = (w, s.title(w));
        if looked.elapsed().as_secs() >= 20 || now != front && looked.elapsed().as_millis() > 1500 { (looked, front) = (Instant::now(), now); *ask.lock().unwrap_or_else(|e| e.into_inner()) = Some(true); }
        if let Some(b) = boxes.lock().unwrap_or_else(|e| e.into_inner()).take() { tell(r, &mut told, b'X', b) }
        // while an agent takes a picture, the glow is away for a moment
        if glow::picture_being_taken() { continue }
        let began = Instant::now();
        let old = if eye.is_none() { s.c.get_image(ImageFormat::Z_PIXMAP, s.root, m.x as i16, m.y as i16, m.w as u16, m.h as u16, !0).ok().and_then(|c| c.reply().ok()).map(|i| i.data) } else { None };
        let Some(screen) = eye.as_ref().and_then(|e| e.look(&s, &m)).or(old.as_deref()).filter(|d| d.len() == (m.w * m.h * 4) as usize) else { return Ok(()) };
        if glow::picture_being_taken() || crate::turn::theirs() { continue }
        let all = layout(&s);
        let apart = apart();
        if let Some(f) = changed(screen, &mut was, m.w, m.h) { tell(r, &mut told, b'L', all); r.put(b'F', &f); unseen = apart }
        // the page may stand still by the time it may be seen again: then there is no other picture to say it with
        else if unseen && !apart { tell(r, &mut told, b'L', all); r.put(b'N', b""); unseen = false }
        if last { let _ = std::fs::remove_file(dir().join("look")); }
        // it takes a tenth of the time at most; on a computer so busy that this means seconds, the film goes before that
        next = began + (began.elapsed() * 10).clamp(Duration::from_millis(100), Duration::from_millis(800));
    }
}

// ----- what was seen -----

pub struct Take { m: Rect, events: Vec<(u32, u8, Vec<u8>)> }
impl Take {
    fn head(path: &Path) -> Option<(SystemTime, Rect)> {
        let mut b = [0u8; 120];
        let n = std::fs::File::open(path).ok()?.read(&mut b).ok()?;
        let line = std::str::from_utf8(b[..n].split(|c| *c == b'\n').next()?).ok()?.strip_prefix("glowhand film 1 ")?.to_string();
        let v: Vec<i64> = line.split(' ').filter_map(|n| n.parse().ok()).collect();
        let [t, x, y, w, h] = v[..] else { return None };
        Some((SystemTime::UNIX_EPOCH + Duration::from_millis(t as u64), Rect { x: x as i32, y: y as i32, w: w as i32, h: h as i32 }))
    }
    pub fn read() -> R<Take> {
        let none = || Fail::new("NO_FILM", "there is no film of a job here").found("one is kept in memory of the last job done between `begin` and `end` on the person's screen").next("do the job, then `hand film`");
        let (_, m) = Take::head(&file()).ok_or_else(none)?;
        let b = std::fs::read(file()).map_err(|_| none())?;
        let mut at = b.iter().position(|c| *c == b'\n').ok_or_else(none)? + 1;
        let mut events = vec![];
        while at + 9 <= b.len() {
            let n = |i: usize| u32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
            let (t, len) = (n(at + 1), n(at + 5) as usize);
            if at + 9 + len > b.len() { break }
            events.push((t, b[at], b[at + 9..at + 9 + len].to_vec()));
            at += 9 + len;
        }
        if !events.iter().any(|e| e.1 == b'F') { return Err(none()) }
        Ok(Take { m, events })
    }
    fn of(&self, kind: u8) -> impl Iterator<Item = (u32, &[u8])> { self.events.iter().filter(move |e| e.1 == kind).map(|e| (e.0, &e.2[..])) }
    /// When the job ended. What comes after is only the last tick.
    fn end(&self) -> u32 {
        let last = self.events.last().map_or(0, |e| e.0);
        let seen = self.of(b'F').last().map_or(0, |e| e.0);
        self.of(b'E').last().map(|e| e.0).filter(|e| *e >= seen).unwrap_or(last)
    }
    fn work(&self) -> Work { Work::from(&self.of(b'W').last().map(|w| String::from_utf8_lossy(w.1).into_owned()).unwrap_or_default()) }
    /// What the person told the agent or changed themselves, and when that was heard.
    fn told(&self) -> Vec<(f64, String)> {
        let (mut all, mut had) = (vec![], 0);
        for (t, w) in self.of(b'W') {
            let said: Vec<String> = Work::from(&String::from_utf8_lossy(w)).done.iter().filter_map(|d| d.1.strip_prefix(sign::SAID).map(|t| format!("The person says: \u{201c}{t}\u{201d}")).or(d.1.strip_prefix(sign::CHANGED).map(|t| format!("The person changes {t}")))).collect();
            all.extend(said.iter().skip(had).map(|s| (f64::from(t) / 1000.0, s.clone())));
            had = said.len();
        }
        all
    }
    fn text_at(&self, kind: u8, t: u32) -> String { self.of(kind).take_while(|e| e.0 <= t).last().map(|e| String::from_utf8_lossy(e.1).into_owned()).unwrap_or_default() }
}

// ----- the cut -----

#[derive(Clone, Copy, PartialEq, Debug)]
enum Pace { Seen, Typing, Dull, Away }
/// A piece of the film: from when to when, and how long it is shown.
#[derive(Clone, Copy, Debug)]
struct Piece { from: f64, to: f64, pace: Pace, shown: f64 }

const SLOT: u32 = 50;
fn cut(k: &Take) -> Vec<Piece> {
    let end = k.end();
    let start = k.of(b'F').next().map_or(0, |e| e.0);
    let n = (end / SLOT + 1) as usize;
    let mut pace = vec![Pace::Dull; n];
    let mut mark = |from: i64, to: i64, p: Pace| for i in (from.max(0) as u32 / SLOT) as usize..((to.max(0) as u32 / SLOT) as usize + 1).min(n) { pace[i] = p };
    let mut typing: Option<u32> = None;
    for (t, d) in k.of(b'D').chain(std::iter::once((end, &b""[..]))) {
        if let Some(a) = typing.take() { mark(i64::from(a), i64::from(t), Pace::Typing) }
        if d.starts_with(b"typing") || d.starts_with(b"filling") || d.starts_with(b"pasting") { typing = Some(t) }
    }
    // where the pointer goes, and where much of the screen changes, one wants to look
    let mut last: Option<(u32, i32, i32)> = None;
    for (t, p) in k.of(b'P') {
        let (x, y) = (i32::from(i16::from_le_bytes([p[0], p[1]])), i32::from(i16::from_le_bytes([p[2], p[3]])));
        if last.is_some_and(|l| (l.1 - x).abs() + (l.2 - y).abs() > 3) { mark(i64::from(t) - 150, i64::from(t) + 350, Pace::Seen) }
        last = Some((t, x, y));
    }
    let tiles = ((k.m.w + TILE.0 - 1) / TILE.0 * ((k.m.h + TILE.1 - 1) / TILE.1)) as usize;
    for (t, f) in k.of(b'F') { if count(f) * 25 > tiles { mark(i64::from(t) - 100, i64::from(t) + 700, Pace::Seen) } }
    let mut away: Option<u32> = None;
    for (t, d) in k.of(b'T') {
        if d == b"agent" { if let Some(a) = away.take() { mark(i64::from(a), i64::from(t), Pace::Away) } } else if away.is_none() { away = Some(t) }
    }
    if let Some(a) = away { mark(i64::from(a), i64::from(end), Pace::Away) }
    let mut out: Vec<Piece> = vec![];
    for (i, p) in pace.iter().enumerate().skip((start / SLOT) as usize) {
        let (a, b) = (f64::from(i as u32 * SLOT) / 1000.0, f64::from((i as u32 + 1) * SLOT) / 1000.0);
        match out.last_mut() { Some(l) if l.pace == *p => l.to = b, _ => out.push(Piece { from: a, to: b, pace: *p, shown: 0.0 }) }
    }
    for p in &mut out {
        let long = p.to - p.from;
        p.shown = match p.pace { Pace::Seen => long, Pace::Typing => (long / 1.6).min(4.0), Pace::Dull => long.min(0.5 + (long / 12.0).min(0.8)), Pace::Away => 2.4 };
    }
    out
}
/// `kind id x y w h` of each window.
fn windows(d: &[u8]) -> Vec<Vec<i32>> { String::from_utf8_lossy(d).lines().map(|l| l.split(' ').filter_map(|n| n.parse::<i32>().ok()).collect::<Vec<_>>()).filter(|v| v.len() == 6).collect() }
/// So many parts of the window have to change at once to count as news.
const NEWS: usize = 8;
/// The parts of the screen that changed.
fn which(f: &[u8]) -> Option<Vec<i32>> {
    let mut b = vec![0; 2 * count(f) + 2];
    flate2::read::DeflateDecoder::new(f).read_exact(&mut b).ok()?;
    Some(b[2..].chunks_exact(2).map(|c| i32::from(u16::from_le_bytes([c[0], c[1]]))).collect())
}
fn count(f: &[u8]) -> usize { let mut b = [0; 2]; flate2::read::DeflateDecoder::new(f).read_exact(&mut b).map_or(0, |()| usize::from(u16::from_le_bytes(b))) }

/// Where the camera looks: the middle and the width of the part of the screen that is shown.
#[derive(Clone, Copy, PartialEq, Debug)]
struct View { x: f64, y: f64, w: f64 }

/// One view for every picture of the film. It moves in on what is used, stays while that stays near, and moves gently.
/// `shape`: how high a view is for its width. One that is higher than the screen shows a part of it at most, and goes nearer, as it is for a phone.
fn camera(k: &Take, times: &[f64], shape: f64, still: impl Fn(usize) -> bool) -> Vec<View> {
    let (w, h) = (f64::from(k.m.w), f64::from(k.m.h));
    let most = w.min(h / shape);
    let tall = most < w * 0.95;
    let (least, round, small) = if tall { (most * 0.52, 1.18, 1.0) } else { (w / 1.9, 1.5, 0.7) };
    let mut whole = View { x: w / 2.0, y: h / 2.0, w: most };
    let points: Vec<(f64, f64, f64)> = k.of(b'P').map(|(t, p)| (f64::from(t) / 1000.0, f64::from(i16::from_le_bytes([p[0], p[1]])) - f64::from(k.m.x), f64::from(i16::from_le_bytes([p[2], p[3]])) - f64::from(k.m.y))).collect();
    // the frame round a field: `x y w h ms`
    let frames: Vec<(f64, [f64; 4])> = k.of(b'R').filter_map(|(t, d)| { let v: Vec<f64> = std::str::from_utf8(d).ok()?.split(' ').filter_map(|n| n.parse().ok()).collect(); Some((f64::from(t) / 1000.0, [*v.first()? - f64::from(k.m.x), *v.get(1)? - f64::from(k.m.y), *v.get(2)?, *v.get(3)?])) }).collect();
    let fronts: Vec<(f64, Rect)> = k.of(b'L').filter_map(|(t, d)| windows(d).iter().find(|v| v[0] == 2).map(|v| (f64::from(t) / 1000.0, Rect { x: v[2] - k.m.x, y: v[3] - k.m.y, w: v[4], h: v[5] }))).collect();
    // where much of the window in front changes: a page that arrives, a list that opens
    let news: Vec<(f64, (f64, f64, f64, f64))> = k.of(b'F').filter_map(|(t, f)| {
        let t = f64::from(t) / 1000.0;
        let r = fronts.iter().take_while(|f| f.0 <= t + 0.3).last()?.1;
        let cols = (k.m.w + TILE.0 - 1) / TILE.0;
        let which = which(f)?;
        let mut all: Vec<(i32, i32)> = which.iter().map(|n| (n % cols * TILE.0, n / cols * TILE.1)).filter(|(x, y)| r.has(x + TILE.0 / 2, y + TILE.1 / 2))
            // the card in its corner tells of the work, and is not the work
            .filter(|(x, y)| x + TILE.0 < k.m.w * 78 / 100 || y + TILE.1 > k.m.h * 22 / 100 && *y < k.m.h * 76 / 100).collect();
        if all.len() < NEWS { return None }
        let edge = |v: Option<i32>, more: i32| f64::from(v.unwrap_or(0) + more);
        // a tall film goes as near as most of it allows: what changes far away at the same time, such as a bar with numbers at the bottom, is left out.
        // Of two alike it is the upper left one, as that is where it is read from
        if tall { for (n, wide) in [least * 0.9, (least + most) / 2.0, most].into_iter().enumerate() {
            let (vw, vh) = (wide as i32, (wide * shape) as i32);
            let starts = |of: fn(&(i32, i32)) -> i32| { let mut v: Vec<i32> = all.iter().map(of).collect(); v.sort_unstable(); v.dedup(); v };
            let (xs, ys) = (starts(|p| p.0), starts(|p| p.1));
            let inside = |p: &(i32, i32), x: i32, y: i32| p.0 >= x && p.0 + TILE.0 - x <= vw && p.1 >= y && p.1 + TILE.1 - y <= vh;
            let mut best = (0, 0, 0);
            for &y in &ys { for &x in &xs { let c = all.iter().filter(|p| inside(p, x, y)).count(); if c * 100 > best.0 * 104 { best = (c, x, y) } } }
            if best.0 * 100 >= all.len() * 72 || n == 2 { all.retain(|p| inside(p, best.1, best.2)); break }
        } }
        Some((t, (edge(all.iter().map(|p| p.0).min(), 0), edge(all.iter().map(|p| p.1).min(), 0), edge(all.iter().map(|p| p.0).max(), TILE.0), edge(all.iter().map(|p| p.1).max(), TILE.1))))
    }).collect();
    let mut out: Vec<View> = Vec::with_capacity(times.len());
    let (mut goal, mut now, mut speed) = (whole, whole, (0.0, 0.0, 0.0));
    for (i, &t) in times.iter().enumerate() {
        if tall && i == 0 { if let Some((_, f)) = fronts.iter().take_while(|f| f.0 <= t + 0.3).last() { whole.x = f64::from(f.x) + f64::from(f.w) / 2.0; } }
        // the end of a tall one stays where the work was
        if still(i) { goal = if tall && i > 30 { goal } else { whole } } else if i % 6 == 0 {
            // what happens from a little before to a little after, by the clock of the film
            let (a, b) = (times[i.saturating_sub(9)], times[(i + 50).min(times.len() - 1)]);
            let mut near = points.iter().filter(|p| p.0 >= a && p.0 <= b).map(|p| (p.1, p.2, p.1, p.2)).chain(frames.iter().filter(|f| f.0 >= a && f.0 <= b).map(|(_, r)| (r[0], r[1], r[0] + r[2].min(w * 0.4), r[1] + r[3].min(h * 0.3)))).chain(news.iter().filter(|n| n.0 >= a && n.0 <= b).map(|n| n.1));
            if let Some(first) = near.next() {
                let b = near.fold(first, |a, b| (a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3)));
                let mut wide = (((b.2 - b.0) * round).max((b.3 - b.1) * round / shape)).clamp(least, most);
                let mut v = View { x: (b.0 + b.2) / 2.0, y: (b.1 + b.3) / 2.0, w: wide };
                if let Some((_, f)) = fronts.iter().take_while(|f| f.0 <= t + 0.3).last() {
                    let (fx, fy, fw, fh) = (f64::from(f.x), f64::from(f.y), f64::from(f.w), f64::from(f.h));
                    // a small window is shown whole, and of a large one no more than itself
                    let all = (fw * 1.1).max(fh * 1.1 / shape);
                    if all < most * small && b.0 >= fx - 40.0 && b.2 <= fx + fw + 40.0 { wide = wide.max(all); v = View { x: fx + fw / 2.0, y: fy + fh / 2.0, w: wide } }
                    else {
                        let (hw, hh) = (wide / 2.0, wide * shape / 2.0);
                        if fw >= wide && b.0 >= fx { v.x = v.x.clamp(fx + hw, fx + fw - hw) }
                        if fh >= hh * 2.0 && b.1 >= fy { v.y = v.y.clamp(fy + hh, fy + fh - hh) }
                    }
                }
                if !tall && wide > w * 0.8 { v = whole }
                let (hw, hh) = (goal.w * 0.4, goal.w * 0.4 * shape);
                let inside = b.0 >= goal.x - hw && b.2 <= goal.x + hw && b.1 >= goal.y - hh && b.3 <= goal.y + hh;
                if !inside || goal.w > v.w * 1.45 || v.w > goal.w * 1.05 { goal = v }
            }
        }
        // never past the edge of the screen
        let g = View { x: goal.x.clamp(goal.w / 2.0, w - goal.w / 2.0), y: goal.y.clamp(goal.w * shape / 2.0, (h - goal.w * shape / 2.0).max(goal.w * shape / 2.0)), w: goal.w };
        let step = 1.0 / FPS;
        let pull = |now: &mut f64, v: &mut f64, to: f64| { let o = 4.2; *v += (o * o * (to - *now) - 2.0 * o * *v) * step; *now += *v * step; };
        pull(&mut now.x, &mut speed.0, g.x); pull(&mut now.y, &mut speed.1, g.y); pull(&mut now.w, &mut speed.2, g.w);
        now.w = now.w.clamp(least * 0.63, most);
        let _ = t;
        out.push(View { x: now.x.clamp(now.w / 2.0, w - now.w / 2.0), y: now.y.clamp(now.w * shape / 2.0, (h - now.w * shape / 2.0).max(now.w * shape / 2.0)), w: now.w });
    }
    out
}

// ----- drawing -----

const FPS: f64 = 30.0;
/// How strongly the rest of the screen is out of focus: one dot stands for so many.
const SOFT: i32 = 24;
const DARK: [u8; 3] = [33, 29, 27];
/// A sign beside the pointer, or an edge of the glow, is this thin at most.
const SMALL: i32 = 90;
/// A window is known a moment before it is painted, and one that goes is still in the picture: so long, in seconds, both the old order and the new one count.
const SETTLES: f64 = 0.5;

/// 0 out of focus, 1 as it was, 4 a small sign.
type Lies = (u8, Rect);

struct Stage<'a> { k: &'a Take, dots: Vec<u8>, soft: Vec<f32>, size: (i32, i32), next: usize, layout: Vec<Lies>, past: Vec<(f64, Vec<Lies>)>, front: Option<Rect>, used: Vec<i32>, hidden: Vec<Rect>, cursor: Option<(i32, i32, i32, i32, Vec<u8>)> }
impl<'a> Stage<'a> {
    fn new(k: &'a Take) -> Stage<'a> {
        let size = ((k.m.w + SOFT - 1) / SOFT, (k.m.h + SOFT - 1) / SOFT);
        Stage { k, dots: vec![0; (k.m.w * k.m.h * 3) as usize], soft: vec![0.0; (size.0 * size.1 * 3) as usize], size, next: 0, layout: vec![], past: vec![], front: None, used: k.of(b'L').flat_map(|(_, d)| windows(d)).filter(|v| v[0] == 1 && v[1] != 0).map(|v| v[1]).collect::<std::collections::HashSet<_>>().into_iter().collect(), hidden: vec![], cursor: None }
    }
    /// The screen as it was at that time.
    fn go_to(&mut self, t: f64) {
        let mut new = false;
        while let Some((_, kind, d)) = self.k.events.get(self.next).filter(|e| f64::from(e.0) / 1000.0 <= t) {
            self.next += 1;
            let (ox, oy) = (self.k.m.x, self.k.m.y);
            match kind {
                b'F' => { self.unpack(d); new = true }
                b'L' => { let all = windows(d); self.front = all.iter().find(|v| v[0] == 2).map(|v| Rect { x: v[2] - ox, y: v[3] - oy, w: v[4], h: v[5] }); 
                    let kind = |v: &[i32]| match v[0] { 4 => 4, 3 => 0, 1 => 1, _ => u8::from(self.used.contains(&v[1])) };
                    let new: Vec<Lies> = all.iter().filter(|v| v[0] != 2).map(|v| (kind(v), Rect { x: v[2] - ox, y: v[3] - oy, w: v[4], h: v[5] })).collect();
                    let old = std::mem::replace(&mut self.layout, new);
                    // until the next picture as well, when that comes late: only it is sure to be of the new order
                    let at = f64::from(self.k.events[self.next - 1].0) / 1000.0;
                    let later = self.k.events[self.next..].iter().filter(|e| e.1 == b'F').map(|e| f64::from(e.0) / 1000.0).nth(1).filter(|f| *f < at + 1.0);
                    if !old.is_empty() { self.past.push((later.map_or(at + SETTLES, |f| f.max(at + SETTLES)), old)) }
                }
                // the picture was compared with the screen in this very order: nothing of an older one is left in it
                b'N' => self.past.clear(),
                b'C' if d.len() > 8 => { let n = |i: usize| i32::from(u16::from_le_bytes([d[i], d[i + 1]])); self.cursor = Some((n(0), n(2), n(4), n(6), d[8..].to_vec())) }
                _ => {}
            }
        }
        if new { self.blur() }
        self.past.retain(|p| p.0 > t);
        // a box is found a moment after it came: it is black from before that until after the next look
        let at = (t * 1000.0) as u32;
        let looks: Vec<(u32, &[u8])> = self.k.of(b'X').collect();
        let i = looks.iter().take_while(|l| l.0 <= at).count();
        self.hidden = looks.iter().enumerate().filter(|(n, l)| *n + 1 == i || *n == i && l.0 < at + 30_000 || *n + 2 == i && at < looks[i - 1].0 + 1500)
            .flat_map(|(_, l)| String::from_utf8_lossy(l.1).lines().filter_map(|l| { let v: Vec<i32> = l.split(' ').filter_map(|n| n.parse().ok()).collect(); let [x, y, w, h] = v[..] else { return None }; Some(Rect { x: x - self.k.m.x - 4, y: y - self.k.m.y - 4, w: w + 8, h: h + 8 }) }).collect::<Vec<_>>()).collect();
    }
    /// How much there is to see in the window in front: the places where light and dark meet.
    fn ink(&self) -> u32 {
        let Some(f) = self.front else { return 0 };
        let (w, h) = (self.k.m.w, self.k.m.h);
        let mut n = 0;
        for y in (f.y.max(0)..(f.y + f.h).min(h)).step_by(3) { for x in (f.x.max(0)..(f.x + f.w).min(w) - 2).step_by(2) {
            let i = ((y * w + x) * 3) as usize;
            if (i32::from(self.dots[i + 1]) - i32::from(self.dots[i + 7])).abs() > 60 { n += 1 }
        } }
        n
    }
    fn unpack(&mut self, d: &[u8]) {
        let mut b = vec![];
        if flate2::read::DeflateDecoder::new(d).read_to_end(&mut b).is_err() || b.len() < 2 { return }
        let (w, h) = (self.k.m.w, self.k.m.h);
        let n = usize::from(u16::from_le_bytes([b[0], b[1]]));
        let cols = (w + TILE.0 - 1) / TILE.0;
        let mut at = 2 + 2 * n;
        for i in 0..n {
            let t = i32::from(u16::from_le_bytes([b[2 + 2 * i], b[3 + 2 * i]]));
            let (x, y) = (t % cols * TILE.0, t / cols * TILE.1);
            let (tw, th) = (TILE.0.min(w - x), TILE.1.min(h - y));
            for k in 0..th { let (to, len) = ((((y + k) * w + x) * 3) as usize, (tw * 3) as usize); if at + len > b.len() || to + len > self.dots.len() { return } self.dots[to..to + len].copy_from_slice(&b[at..at + len]); at += len; }
        }
    }
    fn blur(&mut self) {
        let (w, h, (sw, sh)) = (self.k.m.w, self.k.m.h, self.size);
        for sy in 0..sh { for sx in 0..sw {
            let (mut sum, mut n) = ([0f32; 3], 0f32);
            for y in (sy * SOFT..((sy + 1) * SOFT).min(h)).step_by(4) { for x in (sx * SOFT..((sx + 1) * SOFT).min(w)).step_by(4) { let i = ((y * w + x) * 3) as usize; for c in 0..3 { sum[c] += f32::from(self.dots[i + c]) } n += 1.0; } }
            for c in 0..3 { self.soft[((sy * sw + sx) * 3) as usize + c] = sum[c] / n.max(1.0) }
        } }
    }
    fn soft_at(&self, x: f64, y: f64) -> [f32; 3] {
        let (sw, sh) = self.size;
        let (fx, fy) = ((x / f64::from(SOFT) - 0.5).clamp(0.0, f64::from(sw - 1)), (y / f64::from(SOFT) - 0.5).clamp(0.0, f64::from(sh - 1)));
        let (x0, y0) = (fx as i32, fy as i32);
        let (ax, ay) = ((fx - f64::from(x0)) as f32, (fy - f64::from(y0)) as f32);
        let p = |x: i32, y: i32, c: usize| self.soft[((y.min(sh - 1) * sw + x.min(sw - 1)) * 3) as usize + c];
        std::array::from_fn(|c| ((p(x0, y0, c) * (1.0 - ax) + p(x0 + 1, y0, c) * ax) * (1.0 - ay) + (p(x0, y0 + 1, c) * (1.0 - ax) + p(x0 + 1, y0 + 1, c) * ax) * ay) * 0.62)
    }
    /// The part of the screen in this view, as rows of blue, green and red.
    fn show(&self, v: &View, out: &mut [u8], (ow, oh): (i32, i32), pointer: Option<(f64, f64)>, threads: usize) {
        let w = self.k.m.w;
        let scale = v.w / f64::from(ow);
        let (left, top) = (v.x - v.w / 2.0, v.y - v.w * f64::from(oh) / f64::from(ow) / 2.0);
        let rows = (oh as usize).div_ceil(threads);
        // for each dot of a row: the two dots of the screen it lies between, and how near to the second, in 256 parts
        let across: Vec<(usize, usize, u32)> = (0..ow).map(|x| { let f = (left + (f64::from(x) + 0.5) * scale - 0.5).clamp(0.0, f64::from(w - 1)); let a = f as i32; (a as usize * 3, (a + 1).min(w - 1) as usize * 3, (f.fract() * 256.0) as u32) }).collect();
        let across = &across;
        std::thread::scope(|sc| for (n, part) in out.chunks_mut(rows * ow as usize * 3).enumerate() { sc.spawn(move || {
            let (mut kind, mut before) = (vec![0u8; ow as usize], vec![0u8; ow as usize]);
            for (r, line) in part.chunks_mut(ow as usize * 3).enumerate() {
                let sy = top + (f64::from((n * rows + r) as i32) + 0.5) * scale;
                kind.fill(0);
                let span = |a: i32, b: i32| ((f64::from(a) - left) / scale).round().clamp(0.0, f64::from(ow)) as usize..((f64::from(b) - left) / scale).round().clamp(0.0, f64::from(ow)) as usize;
                let lay = |all: &[Lies], signs: bool, on: &mut [u8]| for (k, q) in all { if (*k == 4) == signs && sy >= f64::from(q.y) && sy < f64::from(q.y + q.h) { let s = span(q.x, q.x + q.w); if s.start < s.end { on[s].fill((*k).min(1)) } } };
                lay(&self.layout, false, &mut kind);
                for (_, old) in &self.past { before.fill(0); lay(old, false, &mut before); for (k, b) in kind.iter_mut().zip(&before) { *k = (*k).min(*b) } }
                lay(&self.layout, true, &mut kind);
                for q in &self.hidden { if sy >= f64::from(q.y) && sy < f64::from(q.y + q.h) { let s = span(q.x, q.x + q.w); if s.start < s.end { kind[s].fill(2) } } }
                let fy = (sy - 0.5).clamp(0.0, f64::from(self.k.m.h - 1));
                let (y0, ay) = (fy as i32, (fy.fract() * 256.0) as u32);
                let row = |y: i32| { let a = (y * w * 3) as usize; &self.dots[a..a + (w * 3) as usize] };
                let (up, down) = (row(y0), row((y0 + 1).min(self.k.m.h - 1)));
                for x in 0..ow as usize {
                    let sx = left + (x as f64 + 0.5) * scale;
                    let p = &mut line[x * 3..x * 3 + 3];
                    match kind[x] {
                        1 => {
                            let (a, b, ax) = across[x];
                            for n in 0..3 { let g = |l: &[u8]| u32::from(l[a + n]) * (256 - ax) + u32::from(l[b + n]) * ax; p[n] = ((g(up) * (256 - ay) + g(down) * ay + 32768) >> 16) as u8 }
                        }
                        0 => { let s = self.soft_at(sx, sy); for (n, p) in p.iter_mut().enumerate() { *p = s[n] as u8 } }
                        _ => p.copy_from_slice(&[38, 32, 30]),
                    }
                }
            }
        }); });
        // the pointer, a little larger than it was, so that it can be followed on a small screen
        if let (Some((px, py)), Some((cw, ch, hx, hy, dots))) = (pointer, &self.cursor) {
            let big = 1.25 / scale;
            let (x0, y0) = ((px - left) / scale - f64::from(*hx) * big, (py - top) / scale - f64::from(*hy) * big);
            for y in y0.floor() as i32..(y0 + f64::from(*ch) * big).ceil() as i32 { for x in x0.floor() as i32..(x0 + f64::from(*cw) * big).ceil() as i32 {
                if x < 0 || y < 0 || x >= ow || y >= oh { continue }
                let (fx, fy) = ((f64::from(x) + 0.5 - x0) / big - 0.5, (f64::from(y) + 0.5 - y0) / big - 0.5);
                let at = |x: i32, y: i32, c: usize| if x < 0 || y < 0 || x >= *cw || y >= *ch { 0.0 } else { f64::from(dots.get(((y * cw + x) * 4) as usize + c).copied().unwrap_or(0)) };
                let (x1, y1) = (fx.floor() as i32, fy.floor() as i32);
                let (ax, ay) = (fx - fx.floor(), fy - fy.floor());
                let v = |c: usize| (at(x1, y1, c) * (1.0 - ax) + at(x1 + 1, y1, c) * ax) * (1.0 - ay) + (at(x1, y1 + 1, c) * (1.0 - ax) + at(x1 + 1, y1 + 1, c) * ax) * ay;
                let a = v(3) / 255.0;
                if a > 0.0 { let o = ((y * ow + x) * 3) as usize; for c in 0..3 { out[o + c] = (f64::from(out[o + c]) * (1.0 - a) + v(c)).clamp(0.0, 255.0) as u8 } }
            } }
        }
    }
}

/// Lays a drawing over the picture, as strongly as `a`.
fn lay(out: &mut [u8], (ow, oh): (i32, i32), s: &Sheet, (x0, y0): (i32, i32), a: f64) {
    if a <= 0.0 { return }
    for y in 0..s.h { for x in 0..s.w {
        let (tx, ty) = (x0 + x, y0 + y);
        if tx < 0 || ty < 0 || tx >= ow || ty >= oh { continue }
        let (i, o) = (((y * s.w + x) * 4) as usize, ((ty * ow + tx) * 3) as usize);
        let k = f64::from(s.px[i + 3]) / 255.0 * a;
        if k > 0.0 { for c in 0..3 { out[o + c] = (f64::from(out[o + c]) * (1.0 - k) + f64::from(s.px[i + c]) * a).min(255.0) as u8 } }
    } }
}
fn dim(out: &mut [u8], a: f64) {
    if a <= 0.0 { return }
    let table: [[u8; 256]; 3] = std::array::from_fn(|c| std::array::from_fn(|v| (v as f64 * (1.0 - a) + f64::from(DARK[c]) * a) as u8));
    for p in out.chunks_exact_mut(3) { for c in 0..3 { p[c] = table[c][usize::from(p[c])] } }
}
/// From nothing to all of it in so many seconds.
fn ease(t: f64, long: f64) -> f64 { let t = (t / long).clamp(0.0, 1.0); t * t * (3.0 - 2.0 * t) }

pub fn spell(s: f64) -> String { let s = s.round() as u64; if s < 100 { format!("{s} seconds") } else { format!("{} min {} s", s / 60, s % 60) } }

/// How far the film is that is being made, in percent.
pub fn progress() -> u32 { std::fs::read_to_string(dir().join("film.made")).ok().and_then(|t| t.trim().parse().ok()).unwrap_or(0) }
/// How long the job has taken so far, without their own turns.
pub fn took() -> Option<f64> { let k = Take::read().ok()?; Some(cut(&k).iter().filter(|p| p.pace != Pace::Away).map(|p| p.to - p.from).sum()) }
/// Whether something is here that can write a film. Only looked for, not tried.
pub fn can_be_made() -> bool {
    let own = std::env::var("HOME").map(|h| format!("{h}/.local/bin")).unwrap_or_default();
    let all = format!("{}:{own}", std::env::var("PATH").unwrap_or_default());
    let there = |d: &str| ["ffmpeg", "gst-launch-1.0"].iter().any(|f| Path::new(d).join(f).exists());
    all.split(':').any(there)
}

// ----- the file -----

/// What can make a film here, with what it is told. All of them read the pictures one after another.
fn makers(size: (i32, i32), out: &str) -> Vec<std::process::Command> {
    let mut all = vec![];
    let has = |c: &str, args: &[&str], word: &str| std::process::Command::new(c).args(args).stderr(std::process::Stdio::null()).output().is_ok_and(|o| o.status.success() && String::from_utf8_lossy(&o.stdout).contains(word));
    let own = std::env::var("HOME").map(|h| format!("{h}/.local/bin/ffmpeg")).unwrap_or_default();
    for f in ["ffmpeg", &own] {
        let Some(with) = ["libx264", "libopenh264"].into_iter().find(|e| has(f, &["-hide_banner", "-encoders"], &format!(" {e} "))) else { continue };
        let how: &[&str] = if with == "libx264" { &["-preset", "veryfast", "-crf", "22"] } else { &["-b:v", "6M"] };
        let mut c = std::process::Command::new(f);
        c.args(["-hide_banner", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "bgr24", "-s", &format!("{}x{}", size.0, size.1), "-r", "30", "-i", "-",
            "-c:v", with]).args(how).args(["-vf", "scale=out_color_matrix=bt709:out_range=tv", "-colorspace", "bt709", "-color_primaries", "bt709", "-color_trc", "bt709", "-pix_fmt", "yuv420p", "-movflags", "+faststart", "-map_metadata", "-1", "-f", "mp4", out]);
        all.push(c);
        break;
    }
    if has("gst-inspect-1.0", &["x264enc"], "x264") && has("gst-inspect-1.0", &["mp4mux"], "mp4") {
        let mut c = std::process::Command::new("gst-launch-1.0");
        c.args(["-q", "fdsrc", "fd=0", &format!("blocksize={}", size.0 * size.1 * 3), "!", "rawvideoparse", "format=bgr", &format!("width={}", size.0), &format!("height={}", size.1), "framerate=30/1", "!", "videoconvert", "!",
            "video/x-raw,format=I420,colorimetry=bt709", "!", "x264enc", "pass=quant", "quantizer=22", "speed-preset=veryfast", "!", "mp4mux", "faststart=true", "!", "filesink", &format!("location={out}")]);
        all.push(c);
    }
    all
}

/// The tall film, and how much of it below the work is for the steps. It is what one gets, as a film is sent to a phone: there the writing on it is 1.7
/// times as large as on one that is as wide as the screen.
const TALL: (i32, i32) = (1080, 1440);
const BAND: i32 = 470;
/// Makes the film: (how long it is, how long the work took).
pub fn make(out: &Path, tall: bool) -> R<(f64, f64)> {
    let k = Take::read()?;
    let pieces = cut(&k);
    // even numbers, which every player needs, and no larger than a phone or a screen shows
    let shrink = (1920.0 / f64::from(k.m.w)).min(1.0);
    let size = ((f64::from(k.m.w) * shrink) as i32 & !1, (f64::from(k.m.h) * shrink) as i32 & !1);
    // for a phone: the work above, near enough to be read, and the steps below it
    let size = if tall { TALL } else { size };
    let stage_h = if tall { TALL.1 - BAND } else { size.1 };
    let em = if tall { size.0 / 34 } else { size.0 / 62 };
    let end = k.end();
    let work = k.work();
    let took: f64 = pieces.iter().filter(|p| p.pace != Pace::Away).map(|p| p.to - p.from).sum();
    // which moment each picture shows, and in which piece
    let (title, close) = (if work.job.is_empty() { 0.0 } else { 2.2 }, 4.6);
    let mut times: Vec<(f64, usize, f64)> = vec![];
    for (n, p) in pieces.iter().enumerate() { let many = (p.shown * FPS).round().max(1.0) as usize; for i in 0..many { let part = i as f64 / many as f64; times.push((p.from + (p.to - p.from) * part, n, p.shown * part)); } }
    let (before, after) = ((title * FPS) as usize, (close * FPS) as usize);
    let clock: Vec<f64> = std::iter::repeat_n(times[0].0, before).chain(times.iter().map(|t| t.0)).chain(std::iter::repeat_n(f64::from(end) / 1000.0, after)).collect();
    let (film, all) = (times.len(), clock.len());
    let views = camera(&k, &clock, f64::from(stage_h) / f64::from(size.0), |i| i < before + 20 || i + 25 > before + film);
    let first = sign::poster(&work.job, None, em, size.0)?;
    let last = sign::poster(&work.job, Some((&work, &if took >= 5.0 { format!("{} of work. The waits are cut short here", spell(took)) } else { spell(took) })), em, size.0)?;
    // what they said stands where their turn is on the film
    let told: Vec<(usize, Sheet)> = k.told().into_iter().filter_map(|(t, s)| Some((pieces.iter().rposition(|p| p.pace == Pace::Away && p.from <= t)?, sign::notice(&s, em * 5 / 4, size.0).ok()?))).collect();
    let away = [(b"theirs", "The person takes the mouse. The agent waits, then goes on"), (b"asked\0", "The agent asks first, and waits for the answer")]
        .map(|(k, t)| (k, sign::notice(t, em * 5 / 4, size.0)));
    let mut said: (String, Option<Sheet>, f64) = (String::new(), None, 0.0);
    let steps: Vec<(f64, String)> = k.of(b'W').map(|(t, w)| (f64::from(t) / 1000.0, Work::from(&String::from_utf8_lossy(w)).now)).filter(|s| !s.1.is_empty()).collect();
    // the card, as large as the film is wide
    let cards: Vec<(f64, Sheet)> = if tall { k.of(b'W').filter_map(|(t, w)| Some((f64::from(t) / 1000.0, sign::band(&Work::from(&String::from_utf8_lossy(w)), size.0, BAND).ok()?))).collect() } else { vec![] };
    let track: Vec<(f64, f64, f64)> = k.of(b'P').map(|(t, p)| (f64::from(t) / 1000.0, f64::from(i32::from(i16::from_le_bytes([p[0], p[1]])) - k.m.x), f64::from(i32::from(i16::from_le_bytes([p[2], p[3]])) - k.m.y))).collect();
    let path = out.to_string_lossy();
    let mut all_makers = makers(size, &path).into_iter();
    let mut cmd = all_makers.next().ok_or_else(|| Fail::new("NO_FILM_MAKER", "nothing here can write a film: neither ffmpeg nor GStreamer with x264").next("the person can install one: `sudo apt install ffmpeg`, then run `hand film` again"))?;
    let mut child = cmd.stdin(std::process::Stdio::piped()).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::piped()).spawn().map_err(|e| Fail::new("FILM_FAILED", "the film could not be written").found(e.to_string()))?;
    // when it gives up, its own words tell why: not the pipe that breaks
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_IGN) };
    let mut pipe = child.stdin.take();
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get() * 2 / 3).clamp(1, 12);
    let mut stage = Stage::new(&k);
    let mut pic = vec![0u8; (size.0 * size.1 * 3) as usize];
    let middle = |s: &Sheet| ((size.0 - s.w) / 2, (size.1 - s.h) / 2);
    let mut failed = false;
    for i in 0..all {
        let t = clock[i];
        stage.go_to(t);
        let at = track.partition_point(|p| p.0 <= t);
        let pointer = match (at.checked_sub(1).and_then(|n| track.get(n)), track.get(at)) {
            // between two looks it goes in a straight line, but does not crawl through a pause
            (Some(a), Some(b)) if b.0 - a.0 < 0.2 => { let f = (t - a.0) / (b.0 - a.0).max(0.001); Some((a.1 + (b.1 - a.1) * f, a.2 + (b.2 - a.2) * f)) }
            (Some(a), _) => Some((a.1, a.2)), (None, Some(b)) => Some((b.1, b.2)), _ => None,
        };
        stage.show(&views[i], &mut pic[..(size.0 * stage_h * 3) as usize], (size.0, stage_h), pointer, threads);
        if tall { if let Some((_, c)) = cards.iter().rev().find(|c| c.0 <= t).or(cards.first()) { lay(&mut pic, size, c, (0, stage_h), 1.0) } }
        let secs = i as f64 / FPS;
        let inside = i.checked_sub(before).filter(|n| *n < film).map(|n| times[n]);
        // the step, in the agent's own words, where the card is out of sight
        let step = steps.iter().rev().find(|s| s.0 <= t).map(|s| s.1.clone()).unwrap_or_default();
        if !tall && step != said.0 { said = (step.clone(), sign::caption(&step, em * 5 / 4, sign::GROUND).ok().filter(|_| !step.is_empty()), secs); }
        let near = ease(1.0 - views[i].w / f64::from(k.m.w), 0.3);
        // nor where the card itself comes into sight, in its corner
        let (w, h, v) = (f64::from(k.m.w), f64::from(k.m.h), &views[i]);
        let near = near * (1.0 - ((v.x + v.w / 2.0 - w * 0.86) / (w * 0.04)).min((v.y + v.w * h / w / 2.0 - h * 0.88) / (h * 0.04)).clamp(0.0, 1.0));
        if let (Some(s), Some((_, n, _))) = (&said.1, inside) { if pieces[n].pace != Pace::Away { lay(&mut pic, size, s, ((size.0 - s.w) / 2, size.1 - s.h - em * 2), near * ease(secs - said.2, 0.25)) } }
        if let Some((_, n, since)) = inside.filter(|p| pieces[p.1].pace == Pace::Away) {
            let a = ease(since, 0.3).min(ease(pieces[n].shown - since, 0.3));
            dim(&mut pic, a * 0.45);
            let state = k.text_at(b'T', (pieces[n].from * 1000.0) as u32 + SLOT);
            if let Some((_, s)) = told.iter().find(|s| s.0 == n) { lay(&mut pic, size, s, ((size.0 - s.w) / 2, (stage_h - s.h) / 2), a) }
            else if let Some((_, Ok(s))) = away.iter().find(|w| w.0.starts_with(state.as_bytes()) && !state.is_empty()) { lay(&mut pic, size, s, ((size.0 - s.w) / 2, (stage_h - s.h) / 2), a) }
        }
        if i < before + 12 && before > 0 { let a = 1.0 - ease(secs - title, 0.4); dim(&mut pic, a * 0.9); lay(&mut pic, size, &first, middle(&first), a.min(ease(secs, 0.3) + 0.2)); }
        if i >= before + film { let a = ease(secs - (before + film) as f64 / FPS - 1.4, 0.5); dim(&mut pic, a * 0.9); lay(&mut pic, size, &last, middle(&last), a); }
        if i % 15 == 0 { let _ = std::fs::write(dir().join("film.made"), (i * 100 / all).to_string()); }
        if pipe.as_mut().is_none_or(|p| p.write_all(&pic).is_err()) { failed = true; break }
    }
    drop(pipe.take());
    let _ = std::fs::remove_file(dir().join("film.made"));
    let done = child.wait_with_output().map_err(|e| Fail::new("FILM_FAILED", "the film could not be written").found(e.to_string()))?;
    if failed || !done.status.success() { return Err(Fail::new("FILM_FAILED", "the film could not be written").found(String::from_utf8_lossy(&done.stderr).lines().take(3).collect::<Vec<_>>().join("; ")).next("see that there is room on the disk, then try again")) }
    Ok((all as f64 / FPS, took))
}

/// The job on one picture: a panel for each step, as it was when the step was done.
fn picture(out: &Path) -> R<usize> {
    let k = Take::read()?;
    let work = k.work();
    // from when to when each step was the one at work
    let end = f64::from(k.end()) / 1000.0;
    let mut steps: Vec<(String, f64, f64)> = vec![];
    let mut now: Option<(String, f64)> = None;
    for (t, w) in k.of(b'W').map(|(t, w)| (f64::from(t) / 1000.0, Work::from(&String::from_utf8_lossy(w)).now)).chain(std::iter::once((end, String::new()))) {
        if now.as_ref().is_some_and(|n| n.0 == w) { continue }
        // the same step tried once more is one step
        if let Some((said, from)) = now.take() { if steps.last().is_some_and(|s| s.0 == said) { steps.pop(); } steps.push((said, from, t.min(end))) }
        if !w.is_empty() { now = Some((w, t)) }
    }
    if steps.is_empty() { steps.push(("The last thing seen".into(), 0.0, end)) }
    // a page that loads shows little: of each step the moment with the most to see is taken, or the later one of two alike. The last step shows how it ended
    let mut best: Vec<(f64, u32)> = steps.iter().map(|s| (s.1.max(s.2 - 0.05), 0)).collect();
    // it is over when another window comes to the front, not already with its command: what is seen is written down up to a second later
    if let (Some(s), Some(b)) = (steps.last(), best.last_mut()) {
        let front = |d: &[u8]| windows(d).into_iter().find(|v| v[0] == 2);
        let all: Vec<(f64, Option<Vec<i32>>)> = k.of(b'L').map(|(t, d)| (f64::from(t) / 1000.0, front(d))).collect();
        let was = all.iter().rfind(|l| l.0 <= b.0).map(|l| l.1.clone());
        b.0 = all.iter().find(|l| l.0 > b.0 && was.as_ref().is_some_and(|w| *w != l.1)).map_or(end, |l| l.0 - 0.001).max(s.2 - 0.05);
    }
    let mut look = Stage::new(&k);
    let seen: Vec<f64> = k.of(b'F').map(|f| f64::from(f.0) / 1000.0).collect();
    for (i, t) in seen.iter().enumerate() {
        // as it stood when the next look found a change
        let until = seen.get(i + 1).map_or(end, |n| n - 0.001);
        let Some(n) = steps.iter().position(|s| *t >= s.1 - 0.001 && *t < s.2).filter(|n| n + 1 < steps.len()) else { continue };
        if until - t < 0.25 { continue }
        look.go_to(*t);
        let ink = look.ink();
        if ink * 20 >= best[n].1 * 19 { best[n] = (until.min(steps[n].2 - 0.001).max(*t), ink.max(best[n].1)) }
    }
    let cell = (960, (960 * k.m.h / k.m.w) & !1);
    let (em, gap) = (24, 28);
    // steps after which the screen looks the same share one panel, the later one; and when there are many, those that are most alike do
    let unlike = |a: &[f32], b: &[f32]| a.iter().zip(b).filter(|(a, b)| (*a - *b).abs() > 6.0).count() as f64 / a.len().max(1) as f64;
    let mut panels: Vec<(Vec<usize>, Vec<f32>)> = vec![];
    let mut look = Stage::new(&k);
    for n in 0..steps.len() {
        look.go_to(best[n].0);
        match panels.last_mut() {
            Some((all, was)) if unlike(was, &look.soft) < 0.035 => { all.push(n); *was = look.soft.clone() }
            _ => panels.push((vec![n], look.soft.clone())),
        }
    }
    while panels.len() > 8 {
        // the last one shows how it ended, and stays by itself
        let alike = |n: &usize| unlike(&panels[*n].1, &panels[n + 1].1) * (1.0 + (panels[*n].0.len() + panels[n + 1].0.len()) as f64 / 4.0);
        let n = (0..panels.len() - 2).min_by(|a, b| alike(a).total_cmp(&alike(b))).unwrap_or(0);
        let (all, soft) = panels.remove(n + 1);
        panels[n].0.extend(all); panels[n].1 = soft;
    }
    let cols = if panels.len() == 1 { 1 } else { 2 };
    let told = k.told();
    // what the person said stands under the step that it changed
    let line = |n: &usize| told.iter().filter(|s| steps.iter().rposition(|p| p.1 <= s.0).unwrap_or(0) == *n).fold(format!("{}  {}", n + 1, steps[*n].0), |l, s| l + "\n" + &s.1);
    let label = |p: &Vec<usize>| mark_words(&if p.len() > 3 { format!("{}\n{}\n{}", line(&p[0]), format_args!("and {} more, until", p.len() - 2), line(&p[p.len() - 1])) } else { p.iter().map(line).collect::<Vec<_>>().join("\n") }, em, cell.0 - 2 * gap, false, sign::WHITE);
    let title = mark_words(if work.job.is_empty() { "The agent at work" } else { &work.job }, 40, (cell.0 + gap) * cols - gap, true, sign::WHITE)?;
    let took: f64 = cut(&k).iter().filter(|p| p.pace != Pace::Away).map(|p| p.to - p.from).sum();
    let foot = mark_words(&format!("{} of work, done by an agent with glowhand", spell(took)), em, (cell.0 + gap) * cols - gap, false, sign::PALE)?;
    let labels = panels.iter().map(|p| label(&p.0)).collect::<R<Vec<_>>>()?;
    let rows = panels.len().div_ceil(cols as usize);
    let under: Vec<i32> = (0..rows).map(|r| labels.iter().skip(r * cols as usize).take(cols as usize).map(|l| l.h).max().unwrap_or(0) + gap / 2).collect();
    let size = ((cell.0 + gap) * cols + gap, gap * 2 + title.h + rows as i32 * (cell.1 + gap) + under.iter().sum::<i32>() + foot.h + gap);
    let mut all: Vec<u8> = [sign::GROUND[2], sign::GROUND[1], sign::GROUND[0]].repeat((size.0 * size.1) as usize);
    let words = |t: &crate::mark::Words, x0: i32, y0: i32, all: &mut Vec<u8>| for y in 0..t.h.min(size.1 - y0) { for x in 0..t.w.min(size.0 - x0) { let (i, o) = (((y * t.w + x) * 4) as usize, (((y0 + y) * size.0 + x0 + x) * 3) as usize); all[o..o + 3].copy_from_slice(&t.px[i..i + 3]); } };
    words(&title, gap, gap, &mut all);
    let mut stage = Stage::new(&k);
    let mut pic = vec![0u8; (cell.0 * cell.1 * 3) as usize];
    let mut top = gap * 2 + title.h;
    for (n, p) in panels.iter().enumerate() {
        let t = best[p.0[p.0.len() - 1]].0;
        stage.go_to(t);
        let (w, h) = (f64::from(k.m.w), f64::from(k.m.h));
        // the window in front, whole
        let view = stage.front.map_or(View { x: w / 2.0, y: h / 2.0, w }, |f| {
            let wide = (f64::from(f.w) * 1.06).max(f64::from(f.h) * 1.06 * w / h).clamp((w / 4.0).max(600.0).min(w), w);
            // nearly all of it: then all, with the card in the corner
            let wide = if wide > w * 0.75 { w } else { wide };
            View { x: (f64::from(f.x) + f64::from(f.w) / 2.0).clamp(wide / 2.0, w - wide / 2.0), y: (f64::from(f.y) + f64::from(f.h) / 2.0).clamp(wide * h / w / 2.0, h - wide * h / w / 2.0), w: wide }
        });
        let at = k.of(b'P').take_while(|p| f64::from(p.0) / 1000.0 <= t).last().map(|(_, p)| (f64::from(i32::from(i16::from_le_bytes([p[0], p[1]])) - k.m.x), f64::from(i32::from(i16::from_le_bytes([p[2], p[3]])) - k.m.y)));
        stage.show(&view, &mut pic, cell, at, 4);
        let left = gap + (n as i32 % cols) * (cell.0 + gap);
        for y in 0..cell.1 { let (i, o) = ((y * cell.0 * 3) as usize, (((top + y) * size.0 + left) * 3) as usize); all[o..o + (cell.0 * 3) as usize].copy_from_slice(&pic[i..i + (cell.0 * 3) as usize]); }
        words(&labels[n], left, top + cell.1 + gap / 3, &mut all);
        if n as i32 % cols == cols - 1 || n + 1 == panels.len() { top += cell.1 + gap + under[n / cols as usize]; }
    }
    words(&foot, gap, top, &mut all);
    for p in all.chunks_exact_mut(3) { p.swap(0, 2) }
    let made = image::RgbImage::from_raw(size.0 as u32, size.1 as u32, all).ok_or_else(|| Fail::new("FILM_FAILED", "the picture could not be put together"))?;
    made.save_with_format(out, image::ImageFormat::Png).map_err(|e| Fail::new("FILM_FAILED", format!("the picture could not be written to {}", out.display())).found(e.to_string()).next("name a file with --out in a folder that exists"))?;
    Ok(steps.len())
}
fn mark_words(t: &str, size: i32, wrap: i32, bold: bool, ink: [u8; 3]) -> R<crate::mark::Words> { crate::mark::words(t, f64::from(size), wrap, bold, sign::GROUND, ink) }

const NOTE: &str = "NOTE the person's own turns are left out, password boxes are black, and windows the agent did not use and addresses while they are typed are out of focus. They look at it before it goes to anybody";
/// The person's folder for films, or the home folder.
fn place(job: &str) -> PathBuf {
    let home = PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| "/tmp".into()));
    let own = std::fs::read_to_string(std::env::var_os("XDG_CONFIG_HOME").map(PathBuf::from).unwrap_or_else(|| home.join(".config")).join("user-dirs.dirs")).unwrap_or_default();
    let named = own.lines().find_map(|l| l.trim().strip_prefix("XDG_VIDEOS_DIR=")).map(|v| PathBuf::from(v.trim_matches('"').replace("$HOME", &home.to_string_lossy())));
    let dir = named.into_iter().chain([home.join("Videos")]).find(|d| d.is_dir()).unwrap_or(home);
    let words: String = job.chars().map(|c| if c.is_alphanumeric() || " -,'".contains(c) { c } else { ' ' }).collect::<String>().split_whitespace().collect::<Vec<_>>().join(" ").chars().take(60).collect();
    let name = if words.trim().is_empty() { "The agent at work".to_string() } else { words.trim().to_string() };
    (1..).map(|n| dir.join(if n == 1 { format!("{name}.mp4") } else { format!("{name} ({n}).mp4") })).find(|p| !p.exists()).unwrap_or_default()
}
/// `hand film`: the last job as a film, in the person's folder or where `out` says.
pub fn save(out: Option<&str>, tall: bool) -> R<()> {
    let k = Take::read()?;
    let job = k.work().job;
    drop(k);
    if let Some(o) = out.filter(|o| o.to_lowercase().ends_with(".png")) {
        let n = picture(Path::new(o))?;
        println!("PICTURE {o} ({n} step{})\n{NOTE}", if n == 1 { "" } else { "s" });
        return Ok(());
    }
    if let Some(o) = out.filter(|o| !o.to_lowercase().ends_with(".mp4")) { return Err(Fail::new("BAD_NAME", format!("{o:?} is neither a film nor a picture")).next("name it .mp4 for a film, or .png for one picture with a panel for each step")) }
    let to = match out { Some(o) => PathBuf::from(o), None => place(&job) };
    // made beside it under another name, so that nobody finds half a film
    let part = to.with_extension(format!("{}.part.mp4", std::process::id()));
    let r = make(&part, tall);
    let (long, took) = match r { Ok(v) => v, Err(e) => { let _ = std::fs::remove_file(&part); return Err(e) } };
    std::fs::rename(&part, &to).map_err(|e| Fail::new("FILM_FAILED", format!("the film could not be put at {}", to.display())).found(e.to_string()).next("name a file with --out in a folder that exists"))?;
    let size = std::fs::metadata(&to).map_or(0, |m| m.len());
    println!("FILM {} ({}, {:.1} MB; the work took {})", to.display(), spell(long), size as f64 / 1e6, spell(took));
    println!("{NOTE}");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    fn take(events: Vec<(u32, u8, Vec<u8>)>) -> Take { Take { m: Rect { x: 0, y: 0, w: 1920, h: 1080 }, events } }
    fn point(t: u32, x: i16, y: i16) -> (u32, u8, Vec<u8>) { (t, b'P', [x.to_le_bytes(), y.to_le_bytes()].concat()) }
    fn picture(v: u8, was: &mut Vec<u8>) -> Vec<u8> { changed(&vec![v; 1920 * 1080 * 4], was, 1920, 1080).unwrap() }
    /// The middle of the screen in the film at that time: whether what is fine on it can still be seen.
    fn clear(k: &Take, t: f64) -> bool {
        let mut s = Stage::new(k); s.go_to(t);
        let mut out = vec![0; 200 * 100 * 3];
        s.show(&View { x: 960.0, y: 540.0, w: 200.0 }, &mut out, (200, 100), None, 1);
        out.chunks(3).map(|p| p[0]).max().unwrap() - out.chunks(3).map(|p| p[0]).min().unwrap() > 60
    }
    /// Fine lines, which only a sharp picture shows; and another set of them.
    fn lines(d: usize, was: &mut Vec<u8>) -> Vec<u8> { changed(&(0..1920 * 1080 * 4).map(|i| if (i / 4 / 3 + d) % 2 == 0 { 0 } else { 240 }).collect::<Vec<u8>>(), was, 1920, 1080).unwrap() }
    #[test]
    fn a_window_that_comes_to_the_front_does_not_show_what_was_there_before() {
        let (theirs, both, was) = (b"0 5 0 0 1920 1080\n".to_vec(), b"0 5 0 0 1920 1080\n1 7 0 0 1920 1080\n".to_vec(), &mut vec![]);
        // at 1.0 s the agent's window is known, and the picture is still that of theirs; at 1.1 s it is painted
        let k = take(vec![(0, b'L', theirs.clone()), (0, b'F', lines(0, was)), (1000, b'L', both.clone()), (1000, b'F', lines(1, was)), (1100, b'F', lines(0, was)), (9000, b'E', vec![])]);
        assert_eq!([0.5, 1.05, 1.2, 1.7].map(|t| clear(&k, t)), [false, false, false, true]);
        // and the other way round: theirs is not in the way any more, and still in the picture, until the next one at 1.7 s
        let k = take(vec![(0, b'L', [both, theirs].concat()), (0, b'F', lines(1, was)), (1000, b'L', b"1 7 0 0 1920 1080\n".to_vec()), (1000, b'F', lines(0, was)), (1700, b'F', lines(1, was)), (9000, b'E', vec![])]);
        assert_eq!([0.5, 1.05, 1.6, 1.8].map(|t| clear(&k, t)), [false, false, false, true]);
    }
    #[test]
    fn while_an_address_is_typed_no_window_is_sharp() {
        let was = &mut vec![];
        let k = take(vec![(0, b'L', b"1 7 0 0 1920 1080\n".to_vec()), (0, b'F', lines(0, was)), (1000, b'L', b"3 7 0 0 1920 1080\n".to_vec()), (1000, b'F', lines(1, was)), (3000, b'L', b"1 7 0 0 1920 1080\n".to_vec()), (3000, b'F', lines(0, was)), (9000, b'E', vec![])]);
        assert_eq!([0.5, 1.05, 2.0, 3.1, 3.6].map(|t| clear(&k, t)), [true, false, false, false, true]);
    }
    #[test]
    fn what_changed_is_all_that_is_kept_and_comes_back_as_it_was() {
        let (w, h) = (300, 70);
        let mut screen: Vec<u8> = (0..w * h * 4).map(|i| (i % 251) as u8).collect();
        let mut was = vec![];
        let first = changed(&screen, &mut was, w, h).unwrap();
        assert!(changed(&screen, &mut was, w, h).is_none());
        screen[((69 * w + 299) * 4) as usize] = 7;
        let second = changed(&screen, &mut was, w, h).unwrap();
        assert_eq!((count(&first), count(&second)), (9, 1));
        let k = Take { m: Rect { x: 0, y: 0, w, h }, events: vec![] };
        let mut s = Stage::new(&k);
        s.unpack(&first); s.unpack(&second);
        assert!(screen.chunks(4).zip(s.dots.chunks(3)).all(|(a, b)| a[..3] == *b));
    }
    #[test]
    fn waits_are_short_and_what_happens_is_not() {
        let mut was = vec![];
        let k = take(vec![(0, b'T', b"agent".to_vec()), (0, b'F', picture(9, &mut was)), point(100, 10, 10), point(30_000, 10, 10), point(30_300, 300, 300), point(30_600, 600, 300), (40_000, b'T', b"theirs".to_vec()), (90_000, b'T', b"agent".to_vec()), (91_000, b'E', vec![])]);
        let p = cut(&k);
        let shown: f64 = p.iter().map(|p| p.shown).sum();
        assert!(shown < 9.0, "{p:?}");
        assert!(p.iter().any(|p| p.pace == Pace::Seen && p.from < 30.3 && p.to > 30.7 && (p.shown - (p.to - p.from)).abs() < 0.01), "{p:?}");
        assert!(p.iter().any(|p| p.pace == Pace::Away && p.shown < 3.0), "{p:?}");
    }
    #[test]
    fn the_camera_goes_near_and_never_past_the_edge() {
        let k = take((0..100).map(|i| point(i * 50, 1900 - (i as i16 % 20), 5)).collect());
        let times: Vec<f64> = (0..150).map(|i| f64::from(i) / 30.0).collect();
        let v = camera(&k, &times, 9.0 / 16.0, |i| i < 5);
        assert!(v[0].w > 1900.0 && v[140].w < 1100.0, "{:?} {:?}", v[0], v[140]);
        assert!(v.iter().all(|v| v.x - v.w / 2.0 >= -0.01 && v.x + v.w / 2.0 <= 1920.01 && v.y - v.w * 9.0 / 32.0 >= -0.01), "past the edge");
    }
}
