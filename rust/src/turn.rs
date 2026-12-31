//! Whose turn it is, as with a chess clock. While the glow is on, their own mouse and keyboard are watched: at the first touch the
//! computer is the person's, and the agent's command waits in the middle of what it does. When they have been still for a while it goes on
//! where it was. Only that they press or move is noted, and in which window; never what.
use crate::error::{x, Fail, R};
use crate::glow::{self, dir};
use crate::x::{sleep, Rect, X};
use std::sync::Mutex;
use std::time::{Duration, Instant, SystemTime};
use x11rb::connection::Connection;
use x11rb::protocol::xinput::{self as xi, ConnectionExt as _};
use x11rb::protocol::xproto::{ChangeWindowAttributesAux, ConnectionExt as _, EventMask, GrabMode, GrabStatus};
use x11rb::protocol::Event;

/// The pointer was only moved out of the way: so long they have to be still.
const MOVED: Duration = Duration::from_millis(2500);
/// They pressed or typed something: whoever works makes pauses. Of 4,000 made-up turns 3 s cut short 4 in 10 and 8 s 1 in 30.
const USED: Duration = Duration::from_millis(8000);
/// Twice the longest pause they have made so far, as some read before they go on; but no longer than this.
const SLOWEST: Duration = Duration::from_millis(20_000);
/// The end is counted down, so that they can keep their turn with a touch.
pub const COUNTED: Duration = Duration::from_millis(3000);
/// Nobody is waited for longer than this in one command.
const LONGEST: Duration = Duration::from_secs(600);
/// A knock on the table moves a mouse as well: less than so much, within so short a time, is no turn.
const KNOCK: (f64, Duration) = (15.0, Duration::from_millis(600));
/// After an answer to a question the hand leaves the mouse.
const AFTER_ANSWER: Duration = Duration::from_millis(1500);

/// HAND_REST=20 makes it 20 s, for somebody who wants more time.
fn used() -> Duration {
    static SET: std::sync::OnceLock<Duration> = std::sync::OnceLock::new();
    *SET.get_or_init(|| std::env::var("HAND_REST").ok().and_then(|v| v.parse().ok()).filter(|s| (1..=20).contains(s)).map_or(USED, Duration::from_secs))
}

pub const CODE: &str = "THEIR_TURN";
const TURN: &str = "turn";
const WAITING: &str = "yielding";
/// The window they last worked in themselves.
const OWN: &str = "own";

pub struct Theirs { last: Instant, used: bool, gap: Duration }
impl Theirs {
    fn rest(&self) -> Duration { if self.used { (self.gap * 2).clamp(used(), SLOWEST) } else { MOVED.min(used()) } }
    fn left(&self, now: Instant) -> Duration { self.rest().saturating_sub(now.duration_since(self.last)) }
    fn touch(&mut self, now: Instant, used: bool) {
        if self.used { self.gap = self.gap.max(now.duration_since(self.last)) }
        self.used |= used;
        self.last = now;
    }
}
static NOW: Mutex<Option<Theirs>> = Mutex::new(None);
fn now<T>(f: impl FnOnce(&mut Option<Theirs>) -> T) -> T { f(&mut NOW.lock().unwrap_or_else(|e| e.into_inner())) }

// ----- in the glow: the one who watches -----
fn touched(used: bool, window: u32) {
    let at = Instant::now();
    now(|t| match t {
        Some(t) => t.touch(at, used),
        None => { *t = Some(Theirs { last: at, used, gap: Duration::ZERO }); let _ = std::fs::write(dir().join(TURN), ""); }
    });
    if used && window != 0 { let _ = std::fs::write(dir().join(format!("touched-{window}")), ""); let _ = std::fs::write(dir().join(OWN), window.to_string()); }
}
/// A list or a menu that the agent has open would swallow their first press, which only closes it: it is closed for them. What was open
/// before they touched anything is not theirs.
fn clear_the_way(s: &X) {
    use x11rb::protocol::xproto::{KEY_PRESS_EVENT, KEY_RELEASE_EVENT};
    use x11rb::protocol::xtest::ConnectionExt as _;
    if !(s.mouse_seized() || s.seized()) || !s.popups().into_iter().any(|p| s.is_menu(p)) { return }
    let Some(&esc) = s.codes_of(0xff1b).first() else { return };
    glow::own_escape();
    for kind in [KEY_PRESS_EVENT, KEY_RELEASE_EVENT] { let _ = s.c.xtest_fake_input(kind, esc, 0, s.root, 0, 0, 0); }
    let _ = s.c.flush();
}
/// Their turn is over at once: they said so, or everything has ended.
pub fn over() { now(|t| *t = None); let _ = std::fs::remove_file(dir().join(TURN)); }
/// Looks at the clock. How long it is still their turn, if it is.
pub fn clock() -> Option<Duration> {
    let left = now(|t| t.as_ref().map(|t| t.left(Instant::now())))?;
    if left.is_zero() { over(); return None }
    Some(left)
}
/// Where the sign is that they can press to end their turn.
static SIGN: Mutex<Option<Rect>> = Mutex::new(None);
pub fn sign(at: Option<Rect>) { *SIGN.lock().unwrap_or_else(|e| e.into_inner()) = at }

/// Where the button is with which they can tell the agent something.
/// It, and the card it is on.
static BUTTON: Mutex<Option<(Rect, Rect)>> = Mutex::new(None);
pub fn button(at: Option<(Rect, Rect)>) { *BUTTON.lock().unwrap_or_else(|e| e.into_inner()) = at }

/// The programs the agent has started, by their numbers, and whether it is starting one just now.
const GUESTS: &str = "guests";
const LAUNCHING: &str = "launching";
pub fn started(pid: u32) {
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir().join(GUESTS)) { let _ = writeln!(f, "{pid}"); }
}
pub struct Launching;
impl Launching { pub fn new() -> Launching { let _ = std::fs::write(dir().join(LAUNCHING), ""); Launching } }
impl Drop for Launching { fn drop(&mut self) { let _ = std::fs::remove_file(dir().join(LAUNCHING)); } }

/// What their own hands did in a window: where they pressed, and that they wrote; never what. It is the proof for "the person changed this".
fn hand(window: u32, at: Option<(i32, i32)>) {
    use std::io::Write;
    if window == 0 { return }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(dir().join(format!("hands-{window}"))) {
        let ms = SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
        let _ = match at { Some((x, y)) => writeln!(f, "{ms} {x} {y}"), None => writeln!(f, "{ms}") };
    }
}
/// The presses in this window since then, and whether they wrote in it.
pub fn hands(window: u32, since: SystemTime) -> (Vec<(i32, i32)>, bool) { hands_until(window, since, SystemTime::now()) }
pub fn hands_until(window: u32, since: SystemTime, until: SystemTime) -> (Vec<(i32, i32)>, bool) {
    let ms = |t: SystemTime| t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let (from, to) = (ms(since), ms(until));
    let all = std::fs::read_to_string(dir().join(format!("hands-{window}"))).unwrap_or_default();
    let of = all.lines().map(|l| l.split(' ').filter_map(|n| n.parse::<i128>().ok()).collect::<Vec<_>>()).filter(|v| v.first().is_some_and(|t| *t >= from as i128 && *t <= to as i128)).collect::<Vec<_>>();
    (of.iter().filter(|v| v.len() == 3).map(|v| (v[1] as i32, v[2] as i32)).collect(), of.iter().any(|v| v.len() == 1))
}

/// Where the person is writing. A window of the agent's that comes up then takes the keyboard, and with it their next letters: it is given back at once.
#[derive(Default)]
struct Writing { window: u32, at: Option<Instant>, known: Vec<u32> }
/// So long after a letter they are still at it.
const WRITES: Duration = Duration::from_millis(2500);
impl Writing {
    /// They pressed a key while this window had the keyboard.
    fn key(&mut self, s: &X, window: u32) -> u32 {
        hand(window, None);
        // with one of these held it is no writing: they may be going to another window themselves
        let held = s.c.query_pointer(s.root).ok().and_then(|c| c.reply().ok()).is_some_and(|p| u16::from(p.mask) & 0b0100_1100 != 0);
        if held { self.at = None; return window }
        if window != self.window && self.back(s, window) { return self.window }
        (self.window, self.at) = (window, Some(Instant::now()));
        self.known = s.windows();
        window
    }
    /// They pressed the mouse in this window: what they write next is meant for it.
    fn press(&mut self, s: &X, window: u32, at: (i32, i32)) {
        hand(window, Some(at));
        (self.window, self.at) = (window, (window != 0).then(Instant::now)); self.known = s.windows(); }
    /// A window is about to come up. Their letters wait for a moment; when it is one of the agent's, until the keyboard is back with them. None goes astray.
    fn comes(&self, s: &X, window: u32) {
        if self.window == 0 || window == self.window || !self.at.is_some_and(|a| a.elapsed() < WRITES) { return }
        // held first and looked at after that: it is a matter of milliseconds
        let held = Held::keys(s);
        if !guest(s, window, self.window, &self.known) { return }
        let start = Instant::now();
        let until = |done: &dyn Fn() -> bool, ms: u128| { while start.elapsed().as_millis() < ms { if done() { return true } sleep(3) } false };
        if until(&|| !matches!(s.active(), a if a == self.window || a == 0), 300) { self.returns(s) }
        drop(held);
    }
    /// Asks for the keyboard until their window has it. A busy computer takes its time, and what they write waits as long.
    fn returns(&self, s: &X) {
        for i in 0..500 {
            if s.active() == self.window || !s.windows().contains(&self.window) { return }
            if i % 50 == 0 { s.give_back(self.window) }
            sleep(3);
        }
    }
    /// This window has the keyboard now. True when it was taken from them and has been given back.
    fn back(&self, s: &X, window: u32) -> bool {
        if window == 0 || window == self.window || !self.at.is_some_and(|a| a.elapsed() < WRITES) || !guest(s, window, self.window, &self.known) { return false }
        let held = Held::keys(s);
        self.returns(s);
        drop(held);
        true
    }
}
/// What is pressed meanwhile waits in the server, and goes to whoever has the keyboard afterwards.
struct Held<'a>(Option<&'a X>);
impl<'a> Held<'a> {
    fn keys(s: &'a X) -> Held<'a> {
        let r = s.c.grab_keyboard(false, s.root, x11rb::CURRENT_TIME, GrabMode::ASYNC, GrabMode::SYNC).ok().and_then(|c| c.reply().ok());
        Held(r.is_some_and(|r| r.status == GrabStatus::SUCCESS).then_some(s))
    }
}
impl Drop for Held<'_> { fn drop(&mut self) { if let Some(s) = self.0 { let _ = s.c.ungrab_keyboard(x11rb::CURRENT_TIME); let _ = s.c.flush(); } } }
/// Whether a window is one of the agent's, and not one that came out of the window the person is in.
fn guest(s: &X, w: u32, theirs: u32, known: &[u32]) -> bool {
    let (pid, own) = (s.pid(w), s.pid(theirs));
    if pid != 0 && pid == own || s.transient_for(w) == Some(theirs) { return false }
    let numbers = |f: &str| std::fs::read_to_string(dir().join(f)).unwrap_or_default().lines().filter_map(|l| l.trim().parse::<u32>().ok()).collect::<Vec<_>>();
    let started = numbers(GUESTS);
    let parent = |p: u32| std::fs::read_to_string(format!("/proc/{p}/stat")).ok().and_then(|t| t.rsplit_once(')')?.1.split_whitespace().nth(1)?.parse::<u32>().ok());
    let mut up = Some(pid).filter(|p| *p > 1);
    for _ in 0..12 { let Some(p) = up else { break }; if started.contains(&p) { return true } up = parent(p).filter(|p| *p > 1); }
    // a program that was running already opens the window itself; and one the agent works in brings up its own dialogs
    !known.contains(&w) && (dir().join(LAUNCHING).exists() || pid != 0 && crate::film::worked().iter().any(|&o| s.pid(o) == pid))
}

/// Runs beside the glow for as long as it is there.
pub fn watch() -> R<()> {
    let s = X::open()?;
    let doing = "watching for the person's own mouse and keyboard";
    x(x(s.c.xinput_xi_query_version(2, 2), doing)?.reply(), doing)?;
    over();
    if crate::ask::idle(&s).is_some_and(|i| i < Duration::from_secs(2)) { touched(false, 0) }
    let mask = xi::XIEventMask::RAW_KEY_PRESS | xi::XIEventMask::RAW_BUTTON_PRESS | xi::XIEventMask::RAW_MOTION;
    x(x(s.c.xinput_xi_select_events(s.root, &[xi::EventMask { deviceid: xi::Device::ALL_MASTER.into(), mask: vec![mask] }]), doing)?.check(), doing)?;
    let mut devices = Devices::default();
    // which window is in front is written on the desktop itself
    let front = s.atom("_NET_ACTIVE_WINDOW")?;
    x(s.c.change_window_attributes(s.root, &ChangeWindowAttributesAux::new().event_mask(EventMask::PROPERTY_CHANGE | EventMask::SUBSTRUCTURE_NOTIFY)), doing)?;
    let mut writing = Writing::default();
    let (mut way, mut began, mut asked) = (0.0, Instant::now(), None::<Instant>);
    loop {
        let e = x(s.c.wait_for_event(), doing)?;
        let (source, used, far) = match &e {
            Event::XinputRawKeyPress(e) => (e.sourceid, true, 0.0),
            // the wheel is a button as well
            Event::XinputRawButtonPress(e) => (e.sourceid, true, 0.0),
            Event::XinputRawMotion(e) => (e.sourceid, false, devices.way(&s, e)),
            Event::ReparentNotify(e) if e.parent != s.root => { if !glow::stopped() { writing.comes(&s, e.window) } continue }
            Event::PropertyNotify(e) if e.atom == front => { if !glow::stopped() { writing.back(&s, s.active()); } continue }
            _ => continue,
        };
        if devices.of_programs(&s, source) || glow::stopped() { continue }
        if crate::ask::open() { asked = Some(Instant::now()); continue }
        if !used {
            if asked.is_some_and(|a| a.elapsed() < AFTER_ANSWER) { continue }
            if began.elapsed() > KNOCK.1 { (way, began) = (0.0, Instant::now()) }
            way += far;
            let new = now(|t| t.is_none());
            if way < KNOCK.0 && new { continue }
            if new && glow::cooling() { let _ = std::fs::write(dir().join(glow::COOLED), ""); continue }
            touched(false, 0);
            if new { before(&s); clear_the_way(&s) }
            continue
        }
        // the job is over: they need not wait for the glow to go out, and nobody waits for them
        if glow::cooling() && now(|t| t.is_none()) { let _ = std::fs::write(dir().join(glow::COOLED), ""); continue }
        let button = matches!(e, Event::XinputRawButtonPress(_));
        let at = if button { s.pointer_at() } else { None };
        if let (Some(r), Some(p)) = (*SIGN.lock().unwrap_or_else(|e| e.into_inner()), at) { if r.has(p.0, p.1) { over(); continue } }
        if let (Some((r, card)), Some(p)) = (*BUTTON.lock().unwrap_or_else(|e| e.into_inner()), at) { if r.has(p.0, p.1) { touched(true, 0); crate::said::open(&card); continue } }
        // first the turn, then the question in which window it was, which takes a moment
        touched(true, 0);
        if !dir().join(BEFORE).exists() { before(&s) }
        let _ = std::fs::write(dir().join(PRESSED), "");
        touched(true, match at { Some((px, py)) => { let w = s.window_at(px, py).unwrap_or(0); writing.press(&s, w, (px, py)); w }, None if button => s.active(), None => writing.key(&s, s.active()) });
    }
}

/// The devices through which programs press, and where those that report places were last.
#[derive(Default)]
struct Devices { known: Vec<(u16, bool, bool)>, last: std::collections::HashMap<u16, (f64, f64)> }
impl Devices {
    fn get(&mut self, s: &X, id: u16) -> (bool, bool) {
        if !self.known.iter().any(|k| k.0 == id) {
            let all = s.c.xinput_xi_query_device(xi::Device::ALL).ok().and_then(|c| c.reply().ok()).map(|r| r.infos).unwrap_or_default();
            self.known = all.iter().map(|d| (d.deviceid, String::from_utf8_lossy(&d.name).contains("XTEST"),
                d.classes.iter().any(|c| matches!(&c.data, xi::DeviceClassData::Valuator(v) if v.number < 2 && v.mode == xi::ValuatorMode::ABSOLUTE)))).collect();
            // not told any more: it counts as theirs
            if !self.known.iter().any(|k| k.0 == id) { self.known.push((id, false, false)) }
        }
        self.known.iter().find(|k| k.0 == id).map_or((false, false), |k| (k.1, k.2))
    }
    fn of_programs(&mut self, s: &X, id: u16) -> bool { self.get(s, id).0 }
    /// How far it was moved: a mouse tells steps, a tablet or a touch screen places.
    fn way(&mut self, s: &X, e: &xi::RawMotionEvent) -> f64 {
        let absolute = self.get(s, e.sourceid).1;
        let mut given = e.axisvalues.iter().map(|v| f64::from(v.integral) + f64::from(v.frac) / 4_294_967_296.0);
        let mut axis = |n: u32| if e.valuator_mask.first().is_some_and(|m| m & (1 << n) != 0) { given.next() } else { None };
        let (dx, dy) = (axis(0), axis(1));
        if !absolute { return dx.unwrap_or(0.0).abs() + dy.unwrap_or(0.0).abs() }
        let was = self.last.get(&e.sourceid).copied();
        let at = (dx.or(was.map(|w| w.0)).unwrap_or(0.0), dy.or(was.map(|w| w.1)).unwrap_or(0.0));
        self.last.insert(e.sourceid, at);
        was.map_or(0.0, |w| (at.0 - w.0).abs() + (at.1 - w.1).abs())
    }
}

// ----- in a command: the one who waits -----
/// Whether the computer is theirs at this moment.
pub fn theirs() -> bool { !crate::screen::private() && dir().join(TURN).exists() }
/// The pointer is not where it was put: is it them? The one who watches may need a moment more.
pub fn theirs_soon() -> bool { (0..5).any(|i| { if i > 0 { sleep(15) } theirs() }) }
/// Nothing was pressed yet, so the command begins again when it is the agent's turn.
pub fn fail() -> Fail {
    Fail::new(CODE, "the person is using the computer; nothing was pressed").next("wait, or ask them")
}
/// Whether a command is waiting for them, so that its time does not run.
pub fn waiting_in(group: i32) -> bool {
    std::fs::read_to_string(dir().join(WAITING)).ok().and_then(|p| p.trim().parse::<i32>().ok()).is_some_and(|p| p > 0 && unsafe { libc::getpgid(p) } == group)
}
pub fn waited_for() -> bool { dir().join(WAITING).exists() }

static WAITED: Mutex<Duration> = Mutex::new(Duration::ZERO);
pub fn waited() -> Duration { *WAITED.lock().unwrap_or_else(|e| e.into_inner()) }
/// They agreed to what this command is about to do: when it has to wait for them after that, they are not asked again.
static AGREED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn agree() { AGREED.store(true, std::sync::atomic::Ordering::Relaxed) }
pub fn agreed() -> bool { AGREED.load(std::sync::atomic::Ordering::Relaxed) }
/// For the agent, once the command is done: that there was a pause, and what it may have changed.
pub fn tell() {
    if !theirs() { settle() }
    let (long, did) = (waited(), DID.lock().unwrap_or_else(|e| e.into_inner()));
    let waited = if long.is_zero() { String::new() } else { format!(": this waited {} s for them, then went on", long.as_secs().max(1)) };
    if did.is_empty() { if !long.is_zero() { println!("NOTE the person used the computer meanwhile{waited}. What they opened or moved is theirs") } return }
    println!("THEIR_TURN the person used the computer themselves{waited}. With their own mouse and keyboard:");
    for d in did.iter() { println!("  - {d}") }
    println!("  This is their doing, not yours, and what they want now: look at it, and go on from there");
}

/// Waits until it is the agent's turn. True when that took any time.
pub fn give_way() -> R<bool> {
    if !theirs() { settle(); return Ok(false) }
    // the time limit of the command is for its own work
    let limit = unsafe { libc::alarm(0) };
    let start = Instant::now();
    glow::unframe();
    let _ = std::fs::write(dir().join(WAITING), std::process::id().to_string());
    let mut stamped = None::<Instant>;
    let fields = crate::noticed::look();
    let r = loop {
        // they told the agent something: it hears that before it goes on
        if !theirs() { break crate::said::heard(true).map(|()| true) }
        if start.elapsed() > LONGEST {
            break Err(Fail::new("PERSON_BUSY", format!("the person has been using the computer for {} minutes, so this was not done", LONGEST.as_secs() / 60))
                .next("ask in the chat when it suits them, or work on the second screen: `hand screen -- COMMAND`"))
        }
        if stamped.is_none_or(|t| t.elapsed().as_secs() >= 2) {
            // the one who watches is gone, and with it the turn
            if glow::gone() { over(); break Ok(true) }
            let _ = glow::stamp("until", 60.0);
            if glow::held() { let _ = glow::stamp("hold", glow::HOLD); }
            stamped = Some(Instant::now());
        }
        sleep(30);
    };
    let _ = std::fs::remove_file(dir().join(WAITING));
    if r.is_ok() { crate::noticed::compare(fields); settle() }
    *WAITED.lock().unwrap_or_else(|e| e.into_inner()) += start.elapsed();
    if limit > 0 { unsafe { libc::alarm(limit.max(30)) }; }
    r
}

// ----- what they did in it -----
/// The windows as they were when the person's turn began, mostly with the mouse on its way to its first press: when that was, and in each line a window and its title.
const BEFORE: &str = "turn.before";
/// They pressed or typed something in it: who has only moved the mouse has done nothing.
const PRESSED: &str = "turn.pressed";
fn listed(s: &X) -> Vec<(u32, String)> { s.windows().into_iter().filter(|&w| !s.is_backdrop(w) && s.class(w).split(' ').next() != Some("righthand")).map(|w| (w, s.title(w).replace(['\n', '\t'], " "))).collect() }
fn before(s: &X) {
    let ms = SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis()).saturating_sub(300);
    let all: String = listed(s).iter().map(|(w, t)| format!("{w}\t{t}\n")).collect();
    let _ = crate::tasks::write_private(&dir().join(BEFORE), &format!("{ms}\n{all}"));
}
static DID: Mutex<Vec<String>> = Mutex::new(vec![]);
/// Their turn is over, and nothing was done since: what is different now is their doing. The agent hears it with this command.
fn settle() {
    let Ok(t) = std::fs::read_to_string(dir().join(BEFORE)) else { return };
    let _ = std::fs::remove_file(dir().join(BEFORE));
    if std::fs::remove_file(dir().join(PRESSED)).is_err() { return }
    let Some((ms, rest)) = t.split_once('\n') else { return };
    let (Ok(ms), Ok(s)) = (ms.parse::<u64>(), X::open()) else { return };
    let since = std::time::UNIX_EPOCH + Duration::from_millis(ms);
    let was: Vec<(u32, &str)> = rest.lines().filter_map(|l| { let (w, t) = l.split_once('\t')?; Some((w.parse().ok()?, t)) }).collect();
    let now = listed(&s);
    let q = |t: &str| format!("{:?}", crate::brief::name(t, 90));
    let mut said = vec![];
    for (w, title) in &now {
        let (presses, wrote) = hands(*w, since);
        let old = was.iter().find(|o| o.0 == *w).map(|o| o.1);
        let did = match (presses.len(), wrote) { (0, false) => String::new(), (0, true) => "they typed".into(), (n, t) => format!("they pressed the mouse {n} time{}{}", if n == 1 { "" } else { "s" }, if t { " and typed" } else { "" }) };
        // a title may change by itself, as with a clock in it: it is theirs only where their hand was
        match old {
            None => said.push(format!("opened {}{}", q(title), if did.is_empty() { String::new() } else { format!(": {did} in it") })),
            Some(o) if !did.is_empty() => said.push(if o == title { format!("in {} {did}", q(title)) } else { format!("in the window that was {} {did}; now it is {}", q(o), q(title)) }),
            _ => (),
        }
    }
    said.extend(was.iter().filter(|o| !now.iter().any(|n| n.0 == o.0)).map(|o| format!("closed: {}", q(o.1))));
    if said.is_empty() { return }
    let front = s.active();
    if let Some((_, t)) = now.iter().find(|n| n.0 == front) { said.push(format!("in front now: {}", q(t))) }
    DID.lock().unwrap_or_else(|e| e.into_inner()).extend(said);
}

/// Whether they pressed or typed anything in this window since then.
pub fn used_since(w: u32, t: SystemTime) -> bool { std::fs::metadata(dir().join(format!("touched-{w}"))).and_then(|m| m.modified()).is_ok_and(|m| m >= t) }

/// When control is taken anew, what was before is over.
pub fn begin() {
    for f in [GUESTS, BEFORE, PRESSED] { let _ = std::fs::remove_file(dir().join(f)); }
    crate::said::forget(); crate::noticed::forget(); let _ = std::fs::remove_file(dir().join(OWN)); }
/// At the end: the window they worked in meanwhile, if it is still there.
pub fn own(s: &X) -> Option<u32> {
    let w = std::fs::read_to_string(dir().join(OWN)).ok()?.trim().parse().ok()?;
    (!theirs() && s.active() != w && s.windows().contains(&w) && !s.minimized(w) && !s.is_backdrop(w)).then_some(w)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn who_works_is_waited_for_longer_than_who_moved_the_mouse() {
        let t = Instant::now();
        let at = |ms: u64| t + Duration::from_millis(ms);
        let mut a = Theirs { last: t, used: false, gap: Duration::ZERO };
        assert_eq!(a.left(at(2500)), Duration::ZERO);
        a.touch(at(1000), false);
        assert!(!a.left(at(3400)).is_zero() && a.left(at(3500)).is_zero(), "each touch begins the count anew");
        a.touch(at(3000), true);
        assert_eq!(a.rest(), USED);
        // a pause of 7 s in which they read: the next one may be as long
        a.touch(at(10_000), true);
        assert_eq!(a.rest(), Duration::from_secs(14));
        a.touch(at(60_000), true);
        assert_eq!(a.rest(), SLOWEST);
    }
}
