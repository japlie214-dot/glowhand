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
/// More than this many at once is a page that changed, not a hand.
const MOST: usize = 6;
fn file(w: u32) -> std::path::PathBuf { dir().join(format!("fields-{w}")) }
fn number(t: impl Hash) -> u64 { let mut h = std::collections::hash_map::DefaultHasher::new(); t.hash(&mut h); h.finish() }

/// A field that a hand can change: which one, its name, what it holds, and whether the cursor is in it.
struct Field { key: u64, name: String, holds: String, used: bool, ticks: bool, rect: (i32, i32, i32, i32) }
/// What a field holds, in a word: on or off, a number, its text. None where the app does not say.
fn holds(ax: &A11y, n: &Node) -> Option<String> {
    let t = match kind_of(&n.role)? {
        "check" | "toggle" | "radio" => if ax.has_state(n.obj, a11y::CHECKED) { "on".to_string() } else { "off".into() },
        "slider" | "spin" => format!("{}", (ax.number(n) * 100.0).round() / 100.0),
        "combo" => ax.text(n),
        "input" if ax.has_state(n.obj, a11y::EDITABLE) => ax.field_text(n.obj)?,
        _ => return None,
    };
    let t = t.trim_matches(|c: char| c.is_whitespace() || c == '\u{fffc}').to_string();
    (!t.is_empty() || kind_of(&n.role) == Some("input")).then_some(t)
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
            Some(Field { key: number((&one, nth)), name: one.1, holds, used: ax.has_state(n.obj, a11y::FOCUSED), ticks: matches!(kind_of(&n.role), Some("check" | "toggle" | "radio")), rect: n.rect })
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

/// Before the agent does something in this window.
pub fn begin(s: &X, w: u32) {
    if crate::place::is_busy() || crate::screen::private() { return }
    WINDOW.store(w, Ordering::Relaxed);
    let _ = std::fs::remove_file(dir().join(WANTED));
    let (was, since) = (std::fs::read_to_string(file(w)), std::fs::metadata(file(w)).and_then(|m| m.modified()));
    let _ = std::fs::remove_file(file(w));
    let (Ok(was), Ok(since)) = (was, since) else { return };
    if !turn::used_since(w, since) { return }
    let was: std::collections::HashMap<u64, u64> = was.lines().filter_map(|l| { let (a, b) = l.split_once(' ')?; Some((a.parse().ok()?, b.parse().ok()?)) }).collect();
    add(fields(s, w), w, since, |f| was.get(&f.key).is_some_and(|v| *v != number(&f.holds)).then_some(None));
}

/// Which fields there are and what they hold, as this command begins to wait for the person. The one it writes in looks after itself.
pub struct Look(X, u32, Vec<Field>, std::time::SystemTime);
pub fn look() -> Option<Look> {
    let w = WINDOW.load(Ordering::Relaxed);
    if w == 0 { return None }
    // what they did first was a moment before this
    let since = std::time::SystemTime::now() - std::time::Duration::from_millis(1500);
    let s = X::open().ok()?;
    let own = WRITING.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let all = fields(&s, w).into_iter().filter(|f| if own.is_empty() { !f.used } else { plain(&f.name) != own }).collect();
    Some(Look(s, w, all, since))
}
/// And when they are done.
pub fn compare(l: Option<Look>) {
    let Some(Look(s, w, was, since)) = l else { return };
    if was.is_empty() || !s.windows().contains(&w) { return }
    add(fields(&s, w), w, since, |f| was.iter().find(|b| b.key == f.key && b.holds != f.holds).map(|b| Some(b.rect)));
}

/// What they have put into the field of this name, or may have, if it has just changed. What a page did by itself does not count.
pub fn theirs(name: &str) -> Option<String> {
    CHANGES.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|t| t.2 != Whose::Itself && plain(&t.0) == plain(name)).map(|t| t.1.clone())
}
/// For the agent, once the command is done.
pub fn tell() {
    let all = CHANGES.lock().unwrap_or_else(|e| e.into_inner());
    for (name, holds, by) in all.iter() {
        let word = match by { Whose::Theirs => "THEY_CHANGED", Whose::Maybe => "CHANGED_MEANWHILE", Whose::Itself => "CHANGED_BY_ITSELF" };
        println!("{word} {:?}: it held {:?} when they were done", brief::name(name, 60), brief::text(holds, 60, None));
    }
    let any = |w: Whose| all.iter().any(|c| c.2 == w);
    if any(Whose::Theirs) { println!("NOTE the person did that with their own mouse and keyboard, after they gave the order, so it takes the place of what was ordered. Go on with it without asking, and mention it at the end") }
    if any(Whose::Maybe) { println!("NOTE the person was writing in this window, but was not seen in that field: ask them whether CHANGED_MEANWHILE is theirs") }
    if any(Whose::Itself) { println!("NOTE nobody touched what is CHANGED_BY_ITSELF: the page or the program did it. The order stands: see that it holds what was asked for") }
}

/// After a step: the fields as the agent leaves them. `id` is the step.
pub fn wanted(id: &str) { let _ = std::fs::write(dir().join(WANTED), id); }
/// In the helper.
pub fn keep(s: &X, w: u32, id: &str) {
    let wanted = || std::fs::read_to_string(dir().join(WANTED)).is_ok_and(|t| t == id);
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
