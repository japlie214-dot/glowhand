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
struct Field { key: u64, name: String, holds: String, used: bool }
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
            Some(Field { key: number((&one, nth)), name: one.1, holds, used: ax.has_state(n.obj, a11y::FOCUSED) })
        }).collect()
    })
}

/// What they changed while this command ran, or just before it: the name of the field and what it holds now.
static THEIRS: Mutex<Vec<(String, String)>> = Mutex::new(vec![]);
static WINDOW: AtomicU32 = AtomicU32::new(0);
/// The field a form is being filled in at: what comes and goes there is the agent's own.
static WRITING: Mutex<String> = Mutex::new(String::new());
pub fn writing(name: &str) { *WRITING.lock().unwrap_or_else(|e| e.into_inner()) = plain(name) }
fn plain(t: &str) -> String { t.trim().trim_end_matches(':').replace('_', "").to_lowercase() }
fn add(now: Vec<Field>, was: impl Fn(&Field) -> bool) {
    let new: Vec<Field> = now.into_iter().filter(|f| was(f)).collect();
    if new.is_empty() || new.len() > MOST { return }
    let mut all = THEIRS.lock().unwrap_or_else(|e| e.into_inner());
    let mut card = crate::sign::Work::read();
    for f in new {
        all.retain(|a| a.0 != f.name);
        if !card.is_empty() { card.done.push((true, crate::sign::line(&format!("{}{} to {}", crate::sign::CHANGED, f.name, if f.holds.is_empty() { "nothing" } else { &f.holds })))); }
        all.push((f.name, f.holds));
    }
    if !card.is_empty() { card.write() }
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
    add(fields(s, w), |f| was.get(&f.key).is_some_and(|v| *v != number(&f.holds)));
}

/// Which fields there are and what they hold, as this command begins to wait for the person. The one it writes in looks after itself.
pub struct Look(X, u32, Vec<Field>);
pub fn look() -> Option<Look> {
    let w = WINDOW.load(Ordering::Relaxed);
    if w == 0 { return None }
    let s = X::open().ok()?;
    let own = WRITING.lock().unwrap_or_else(|e| e.into_inner()).clone();
    let all = fields(&s, w).into_iter().filter(|f| if own.is_empty() { !f.used } else { plain(&f.name) != own }).collect();
    Some(Look(s, w, all))
}
/// And when they are done.
pub fn compare(l: Option<Look>) {
    let Some(Look(s, w, was)) = l else { return };
    if was.is_empty() || !s.windows().contains(&w) { return }
    add(fields(&s, w), |f| was.iter().any(|b| b.key == f.key && b.holds != f.holds));
}

/// What they have put into the field of this name, if they have just changed it.
pub fn theirs(name: &str) -> Option<String> {
    THEIRS.lock().unwrap_or_else(|e| e.into_inner()).iter().find(|t| plain(&t.0) == plain(name)).map(|t| t.1.clone())
}
/// For the agent, once the command is done.
pub fn tell() {
    let all = THEIRS.lock().unwrap_or_else(|e| e.into_inner());
    for (name, holds) in all.iter() { println!("THEY_CHANGED {:?}: it holds {:?} now", brief::name(name, 60), brief::text(holds, 60, None)) }
    if !all.is_empty() { println!("NOTE the person did that with their own mouse and keyboard, after they gave the order, so it takes the place of what was ordered. Go on with it without asking, and mention it at the end") }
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
    for f in std::fs::read_dir(dir()).into_iter().flatten().flatten() { if f.file_name().to_string_lossy().starts_with("fields-") { let _ = std::fs::remove_file(f.path()); } }
}
