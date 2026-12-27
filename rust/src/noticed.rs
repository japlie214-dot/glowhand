//! What the person changed in the agent's window with their own hands: a day chosen anew, a box unticked. The agent is told, and does not write over it.
//! After each step the fields are looked at in the background; of what they hold only a number is kept. While a command waits for the person it looks itself.
use crate::a11y::{self, A11y, Node};
use crate::glow::dir;
use crate::x::X;
use crate::{access, brief, kind_of, quietly, turn};
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::Mutex;

const WANTED: &str = "fields.want";
/// So long a field that is out of sight is waited for.
const COVERED_MS: u128 = 300_000;
/// More than this many at once is a page that changed, not a hand.
const MOST: usize = 6;
fn file(w: u32) -> std::path::PathBuf { dir().join(format!("fields-{w}")) }
fn number(t: impl Hash) -> u64 { let mut h = std::collections::hash_map::DefaultHasher::new(); t.hash(&mut h); h.finish() }

/// A field that a hand can change: which one, its name, what it holds, and whether the cursor is in it.
struct Field { key: u64, name: String, holds: String, used: bool, ticks: bool, text: bool, rect: (i32, i32, i32, i32) }
/// What a field holds, in a word: on or off, a number, its text. None where the app does not say.
pub fn holds(ax: &A11y, n: &Node) -> Option<String> {
    let t = match kind_of(&n.role)? {
        "check" | "toggle" | "radio" => if ax.has_state(n.obj, a11y::CHECKED) { "on".to_string() } else { "off".into() },
        // an empty number field reports 0 as its number: its letters say that it is empty
        "spin" if ax.number(n) == 0.0 && ax.field_text(n.obj).is_some_and(|t| t.trim().is_empty()) => String::new(),
        "slider" | "spin" => { let v = ax.number(n); if v.is_nan() { return None } format!("{}", (v * 100.0).round() / 100.0) }
        "combo" => ax.text(n),
        "input" if ax.has_state(n.obj, a11y::EDITABLE) => ax.field_text(n.obj)?,
        _ => return None,
    };
    let t = t.trim_matches(|c: char| c.is_whitespace() || c == '\u{fffc}').to_string();
    (!t.is_empty() || matches!(kind_of(&n.role), Some("input" | "spin"))).then_some(t)
}
fn fields(s: &X, w: u32) -> Vec<Field> {
    quietly(|| {
        let Ok((ax, nodes)) = access(s, w) else { return vec![] };
        let mut met: Vec<(String, String)> = vec![];
        nodes.iter().filter(|n| !n.name.trim().is_empty() && n.role != "password text" && crate::fill::refuse_box(&ax, n).is_ok()).filter_map(|n| {
            let holds = holds(&ax, n)?;
            let one = (n.role.clone(), n.name.trim().trim_end_matches(':').to_string());
            let nth = met.iter().filter(|m| **m == one).count();
            met.push(one.clone());
            Some(Field { key: number((&one, nth)), name: one.1, holds, used: ax.has_state(n.obj, a11y::FOCUSED), ticks: matches!(kind_of(&n.role), Some("check" | "toggle" | "radio")), text: kind_of(&n.role) == Some("input"), rect: n.rect })
        }).collect()
    })
}

/// Who changed a field. A page can change what it likes while the person is there: "theirs" needs a press of their own mouse on the field, or their own keys
/// with the cursor in it.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Whose { Theirs, Maybe, Itself }
fn whose(f: &Field, before: Option<(i32, i32, i32, i32)>, (presses, wrote): &(Vec<(i32, i32)>, bool)) -> Whose {
    // the words beside a box tick it as well
    let on = |r: (i32, i32, i32, i32)| presses.iter().any(|p| p.0 >= r.0 - 4 && p.0 <= r.0 + r.2 + if f.ticks { 200 } else { 4 } && p.1 >= r.1 - 4 && p.1 <= r.1 + r.3 + 4);
    if on(f.rect) || before.is_some_and(on) || f.used && *wrote { Whose::Theirs } else if *wrote { Whose::Maybe } else { Whose::Itself }
}
/// What changed while this command ran, or just before it, and not by the agent: the name of the field, what it holds now, and by whom.
static CHANGES: Mutex<Vec<(String, String, Whose)>> = Mutex::new(vec![]);
static WINDOW: AtomicU32 = AtomicU32::new(0);
/// The field a form is being filled in at: what comes and goes there is the agent's own.
static WRITING: Mutex<String> = Mutex::new(String::new());
pub fn writing(name: &str) { *WRITING.lock().unwrap_or_else(|e| e.into_inner()) = plain(name) }
fn plain(t: &str) -> String { t.trim().trim_end_matches(':').replace('_', "").to_lowercase() }
fn add(now: Vec<Field>, w: u32, since: std::time::SystemTime, was: impl Fn(&Field) -> Option<Option<(i32, i32, i32, i32)>>) {
    let new: Vec<(Field, Option<(i32, i32, i32, i32)>)> = now.into_iter().filter_map(|f| { let b = was(&f)?; Some((f, b)) }).collect();
    if new.is_empty() || new.len() > MOST { return }
    let hands = turn::hands(w, since);
    let mut all = CHANGES.lock().unwrap_or_else(|e| e.into_inner());
    let mut card = crate::sign::Work::read();
    let named = !card.is_empty();
    for (f, before) in new {
        let by = whose(&f, before, &hands);
        all.retain(|a| a.0 != f.name);
        if named && by == Whose::Theirs { card.done.push((true, crate::sign::line(&format!("{}{} to {}", crate::sign::CHANGED, f.name, if f.holds.is_empty() { "nothing" } else { &f.holds })))); }
        all.push((f.name, f.holds, by));
    }
    if named { card.write() }
}

/// Fields that are out of sight for now, as an offer lies over the page: `key number since` in each line. They are looked at again when they are back.
/// In the place of a key: the person pressed something that was covered before the fields could be looked at, so it is not known which.
const UNKNOWN: u64 = 0;
fn covered(w: u32) -> std::path::PathBuf { dir().join(format!("fields-{w}-covered")) }
fn at(ms: u128) -> std::time::SystemTime { std::time::UNIX_EPOCH + std::time::Duration::from_millis(ms as u64) }
fn millis(t: std::time::SystemTime) -> u128 { t.duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis()) }
/// These were there with these values; those that are not among the fields of now are kept. What has come back is compared, by what the person did meanwhile:
/// another page may have a field of the same name.
fn back(s: &X, w: u32, now: &[Field], gone: Vec<(u64, u64)>, since: std::time::SystemTime) {
    let old = std::fs::read_to_string(covered(w)).unwrap_or_default();
    let mut all: Vec<(u64, u64, u128)> = old.lines().filter_map(|l| { let mut n = l.split(' '); Some((n.next()?.parse().ok()?, n.next()?.parse().ok()?, n.next()?.parse().ok()?)) }).collect();
    for (k, v) in gone { if !all.iter().any(|a| a.0 == k) { all.push((k, v, millis(since))) } }
    if all.is_empty() { return }
    let late = millis(std::time::SystemTime::now()).saturating_sub(COVERED_MS);
    let (here, away): (Vec<_>, Vec<_>) = all.into_iter().filter(|a| a.2 > late).partition(|a| if a.0 == UNKNOWN { let h = turn::hands(w, at(a.2)); now.iter().any(|f| by_hand(f, &h)) } else { now.iter().any(|f| f.key == a.0) });
    if let Some(first) = here.iter().map(|a| a.2).min() {
        let first = at(first);
        let hands = turn::hands(w, first);
        let theirs: Vec<Field> = fields(s, w).into_iter().filter(|f| here.iter().any(|a| if a.0 == UNKNOWN { by_hand(f, &turn::hands(w, at(a.2))) } else { a.0 == f.key && a.1 != number(&f.holds) && whose(f, None, &hands) == Whose::Theirs })).collect();
        add(theirs, w, first, |_| Some(None));
    }
    let text = away.iter().map(|a| format!("{} {} {}\n", a.0, a.1, a.2)).collect::<String>();
    if text.is_empty() { let _ = std::fs::remove_file(covered(w)); } else { let _ = crate::tasks::write_private(&covered(w), &text); }
}

static BEGAN: Mutex<Option<std::time::SystemTime>> = Mutex::new(None);
/// A step that was cut short is followed by no look at the fields: what their hand did since it began is asked for at the next one. What they changed and the
/// agent has been told of is known already, and may be written when it asks once more.
pub fn cut_short() {
    let w = WINDOW.load(Ordering::Relaxed);
    let Some(began) = *BEGAN.lock().unwrap_or_else(|e| e.into_inner()) else { return };
    if w == 0 || CHANGES.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|c| c.2 != Whose::Itself) { return }
    wanted(w, "short");
    if let Ok(f) = std::fs::File::options().write(true).open(dir().join(WANTED)) { let _ = f.set_modified(began); }
}

/// Before the agent does something in this window.
pub fn begin(s: &X, w: u32) {
    if crate::place::is_busy() || crate::screen::private() { return }
    WINDOW.store(w, Ordering::Relaxed);
    BEGAN.lock().unwrap_or_else(|e| e.into_inner()).get_or_insert_with(std::time::SystemTime::now);
    still(s, w);
    let left = std::fs::read_to_string(dir().join(WANTED)).is_ok_and(|t| t.split(' ').next() == Some(&w.to_string())).then(|| std::fs::metadata(dir().join(WANTED)).and_then(|m| m.modified()).ok()).flatten();
    let _ = std::fs::remove_file(dir().join(WANTED));
    let (was, since) = (std::fs::read_to_string(file(w)), std::fs::metadata(file(w)).and_then(|m| m.modified()));
    let _ = std::fs::remove_file(file(w));
    let (Ok(was), Ok(since)) = (was, since) else {
        let hasty = left.filter(|t| turn::used_since(w, *t));
        if hasty.is_none() && !covered(w).exists() { return }
        let now = fields(s, w);
        back(s, w, &now, vec![], std::time::SystemTime::now());
        if let Some(since) = hasty { unseen(now, w, since) }
        return
    };
    if !turn::used_since(w, since) && !covered(w).exists() { return }
    let was: std::collections::HashMap<u64, u64> = was.lines().filter_map(|l| { let (a, b) = l.split_once(' ')?; Some((a.parse().ok()?, b.parse().ok()?)) }).collect();
    let now = fields(s, w);
    back(s, w, &now, was.iter().filter(|b| !now.iter().any(|f| f.key == *b.0)).map(|b| (*b.0, *b.1)).collect(), since);
    if turn::used_since(w, since) { add(now, w, since, |f| was.get(&f.key).is_some_and(|v| *v != number(&f.holds)).then_some(None)); }
}

/// They were quicker than the look at the fields after the last step, as on a busy computer: what these held before is not known, but where their hand was is.
fn unseen(now: Vec<Field>, w: u32, since: std::time::SystemTime) {
    let hands = turn::hands(w, since);
    let theirs: Vec<Field> = now.into_iter().filter(|f| by_hand(f, &hands)).collect();
    if theirs.is_empty() && !hands.0.is_empty() {
        let old = std::fs::read_to_string(covered(w)).unwrap_or_default();
        let _ = crate::tasks::write_private(&covered(w), &format!("{old}{UNKNOWN} 0 {}\n", millis(since)));
    }
    add(theirs, w, since, |_| Some(None));
}
/// A press ticks a box or turns a number; in a text it only sets the cursor, so there letters are needed as well.
fn by_hand(f: &Field, hands: &(Vec<(i32, i32)>, bool)) -> bool { whose(f, None, hands) == Whose::Theirs && (hands.1 || !f.text) }

/// Which fields there are and what they hold, as this command begins to wait for the person, and whether it is the one that the agent is at: letters of its own
/// may still arrive there, so only what the person wrote in it counts. The look itself takes a moment: the last is when it was done.
pub struct Look(X, u32, Vec<(Field, bool)>, std::time::SystemTime, std::time::SystemTime);
pub fn look() -> Option<Look> {
    let w = WINDOW.load(Ordering::Relaxed);
    if w == 0 { return None }
    // what they did first was a moment before this
    let since = std::time::SystemTime::now() - std::time::Duration::from_millis(1500);
    let s = X::open().ok()?;
    let own = WRITING.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let all = fields(&s, w).into_iter().map(|f| { let at = if own.is_empty() { f.used } else { plain(&f.name) == own }; (f, at) }).collect();
    Some(Look(s, w, all, since, std::time::SystemTime::now()))
}
/// And when they are done.
pub fn compare(l: Option<Look>) {
    let Some(Look(s, w, was, since, looked)) = l else { return };
    if was.is_empty() || !s.windows().contains(&w) { return }
    let now = fields(&s, w);
    back(&s, w, &now, was.iter().filter(|(b, own)| !own && !now.iter().any(|f| f.key == b.key)).map(|(b, _)| (b.key, number(&b.holds))).collect(), since);
    // what they did before it was looked at stands in both looks: there it is their hand that tells
    let early = turn::hands_until(w, since, looked);
    let all = turn::hands(w, since);
    add(now, w, since, |f| was.iter().find(|(b, own)| b.key == f.key && (b.holds != f.holds && (!own || by_hand(f, &all)) || by_hand(f, &early))).map(|(b, _)| Some(b.rect)));
}

/// Their fields that the agent has heard of, but was not yet stopped at: a step that failed for another reason is often sent again as it was.
static STILL: Mutex<Vec<(String, String)>> = Mutex::new(vec![]);
fn heard_of(w: u32) -> std::path::PathBuf { dir().join(format!("fields-{w}-theirs")) }
fn numbers(p: &std::path::Path) -> Vec<u64> { std::fs::read_to_string(p).unwrap_or_default().lines().filter_map(|l| l.parse().ok()).collect() }
fn still(s: &X, w: u32) {
    let names = numbers(&heard_of(w));
    if names.is_empty() { return }
    *STILL.lock().unwrap_or_else(|e| e.into_inner()) = fields(s, w).into_iter().filter(|f| names.contains(&number(plain(&f.name)))).map(|f| (f.name, f.holds)).collect();
}
/// The agent was stopped at these fields and told why: when it writes there again, it means it.
pub fn told(names: &[&str]) {
    let p = heard_of(WINDOW.load(Ordering::Relaxed));
    let mut all = numbers(&p);
    for c in CHANGES.lock().unwrap_or_else(|e| e.into_inner()).iter().filter(|c| c.2 != Whose::Itself) { let n = number(plain(&c.0)); if !all.contains(&n) { all.push(n) } }
    all.retain(|n| !names.iter().any(|k| number(plain(k)) == *n));
    if all.is_empty() { let _ = std::fs::remove_file(p); } else { let _ = crate::tasks::write_private(&p, &all.iter().map(|n| format!("{n}\n")).collect::<String>()); }
}
/// A field that holds something else than was written into it since then, with their hand on it: the look at the fields came too late for that one.
pub fn after(s: &X, w: u32, written: &[(&str, &str)], since: std::time::SystemTime) {
    let hands = turn::hands(w, since);
    if hands.0.is_empty() && !hands.1 { return }
    let known = |name: &str| CHANGES.lock().unwrap_or_else(|e| e.into_inner()).iter().any(|c| plain(&c.0) == plain(name));
    let new: Vec<Field> = fields(s, w).into_iter()
        .filter(|f| written.iter().any(|(n, v)| plain(n) == plain(&f.name) && *v != f.holds && v.trim() != f.holds) && !known(&f.name) && whose(f, None, &hands) == Whose::Theirs).collect();
    add(new, w, since, |_| Some(None));
}
/// What they have put into the field of this name, or may have, if it has just changed. What a page did by itself does not count.
pub fn theirs(name: &str) -> Option<String> {
    CHANGES.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|t| t.2 != Whose::Itself && plain(&t.0) == plain(name)).map(|t| t.1.clone())
        .or_else(|| STILL.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|t| plain(&t.0) == plain(name)).map(|t| t.1.clone()))
}
/// For the agent, once the command is done.
pub fn tell() {
    let all = CHANGES.lock().unwrap_or_else(|e| e.into_inner());
    for (name, holds, by) in all.iter() {
        let word = match by { Whose::Theirs => "THEY_CHANGED", Whose::Maybe => "MAYBE_THEIRS", Whose::Itself => "CHANGED_BY_ITSELF" };
        println!("{word} {:?}: it held {:?} when they were done", brief::name(name, 60), brief::text(holds, 60, None));
    }
    if all.iter().any(|c| c.2 != Whose::Itself) && !STOPPED_AT.load(Ordering::Relaxed) { drop(all); told(&[]); return note() }
    drop(all);
    note()
}
/// Whether `fill` has said by itself which fields it left.
static STOPPED_AT: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn kept(names: &[&str]) { if !names.is_empty() { STOPPED_AT.store(true, Ordering::Relaxed); told(names) } }
fn note() {
    let all = CHANGES.lock().unwrap_or_else(|e| e.into_inner());
    let any = |w: Whose| all.iter().any(|c| c.2 == w);
    if any(Whose::Theirs) { println!("NOTE the person did that with their own mouse and keyboard, after they gave the order, so it takes the place of what was ordered. Go on with it without asking, and mention it at the end") }
    if any(Whose::Maybe) { println!("NOTE the person was writing in this window, but was not seen in that field: ask them whether what is MAYBE_THEIRS was their doing") }
    if any(Whose::Itself) { println!("NOTE nobody touched what is CHANGED_BY_ITSELF: the page or the program did it. The order stands: see that it holds what was asked for") }
}

/// After a step: the fields as the agent leaves them. `id` is the step.
pub fn wanted(w: u32, id: &str) { let _ = std::fs::write(dir().join(WANTED), format!("{w} {id}")); }
/// In the helper.
pub fn keep(s: &X, w: u32, id: &str) {
    let wanted = || std::fs::read_to_string(dir().join(WANTED)).is_ok_and(|t| t == format!("{w} {id}"));
    let Ok(since) = std::fs::metadata(dir().join(WANTED)).and_then(|m| m.modified()) else { return };
    let text = fields(s, w).iter().map(|f| format!("{} {}\n", f.key, number(&f.holds))).collect::<String>();
    if text.is_empty() || turn::used_since(w, since) || !wanted() { return }
    let _ = crate::tasks::write_private(&file(w), &text);
    if !wanted() { let _ = std::fs::remove_file(file(w)); }
}
/// When control is taken anew, or given back.
pub fn forget() {
    let _ = std::fs::remove_file(dir().join(WANTED));
    for f in std::fs::read_dir(dir()).into_iter().flatten().flatten() { if ["fields-", "hands-"].iter().any(|n| f.file_name().to_string_lossy().starts_with(n)) { let _ = std::fs::remove_file(f.path()); } }
}
