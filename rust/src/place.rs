//! Where the agent was: the window, the control and the spot in its text, kept after each step. When the person has used that window before the next
//! one, the text would go to wherever they left the cursor; so it is put back first, as with two cursors in one shared document. What stands there is not
//! kept, only a number made of the last few letters by which the spot is known again.
use crate::a11y::{self, A11y, Node};
use crate::error::{Fail, R};
use crate::glow::dir;
use crate::x::{sleep, X};
use crate::{access_drawn, brief, kind_of, quietly, turn};
use std::hash::{Hash, Hasher};

const FILE: &str = "place";
/// Which look at it is the last one: an older one that is still under way does not count.
const WANTED: &str = "place.want";
/// The place was lost: this window, and the script that was told so. What comes after it in the same script was written before that was known.
const LOST: &str = "place.lost";
/// It has looked, or gone to a place of its own choice.
pub fn looked() { let _ = std::fs::remove_file(dir().join(LOST)); }
/// So many letters before the cursor tell the spot.
const NEAR: usize = 16;

fn number(t: &[char]) -> u64 { let mut h = std::collections::hash_map::DefaultHasher::new(); t.hash(&mut h); h.finish() }

/// The places in a text that stand right after these letters; the one nearest to `at` first.
pub fn after(now: &[char], many: usize, at: usize, same: impl Fn(&[char]) -> bool) -> Option<usize> {
    if many == 0 || many > now.len() { return None }
    (many..=now.len()).filter(|&p| same(&now[p - many..p])).min_by_key(|p| p.abs_diff(at))
}

fn in_use<'a>(ax: &A11y, nodes: &'a [Node]) -> Option<&'a Node> {
    nodes.iter().rfind(|n| ax.has_state_now(n.obj, a11y::FOCUSED) && !matches!(n.role.as_str(), "frame" | "window" | "dialog" | "application" | "document web" | "document frame"))
}

/// While a form is being filled in, which looks after its fields itself.
static BUSY: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
pub fn is_busy() -> bool { BUSY.load(std::sync::atomic::Ordering::Relaxed) }
pub fn busy(on: bool) { forget(); BUSY.store(on, std::sync::atomic::Ordering::Relaxed) }
pub fn forget() { for f in [WANTED, FILE] { let _ = std::fs::remove_file(dir().join(f)); } }

fn line_of(s: &X, w: u32, ax: &A11y, n: &Node) -> Option<String> {
    let c = s.content(w).ok()?;
    let mut line = format!("{w}\t{}\t{}\t{}\t{}\t{}\t{}", n.role, n.rect.0 - c.x, n.rect.1 - c.y, n.rect.2, n.rect.3, n.name.replace(['\t', '\n'], " "));
    if n.role != "password text" { if let (Some(at), Some(near)) = (ax.caret(n), ax.before_caret(n, NEAR as i32)) {
        let near: Vec<char> = near.chars().collect();
        if !near.contains(&'\u{fffc}') { line += &format!("\t{at}\t{}\t{}\t{}", near.len(), number(&near), ax.length(n).unwrap_or(-1)); }
    } }
    Some(line)
}

static NOTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// The same at once, where the field is at hand.
pub fn note(s: &X, w: u32, ax: &A11y, n: &Node) {
    if BUSY.load(std::sync::atomic::Ordering::Relaxed) || crate::screen::private() || !crate::glow::held() || turn::theirs() { return }
    let Some(line) = quietly(|| line_of(s, w, ax, n)) else { return };
    forget();
    let me = std::process::id();
    if !turn::theirs() && std::fs::write(dir().join(WANTED), format!("{w} {me}")).is_ok() && crate::tasks::write_private(&dir().join(FILE), &line).is_ok() { NOTED.store(true, std::sync::atomic::Ordering::Relaxed) }
}

/// After a step that went well: this is where the agent is.
/// It is looked at by a helper, so that the step need not wait for that.
pub fn keep(w: u32) {
    use std::os::unix::process::CommandExt;
    if BUSY.load(std::sync::atomic::Ordering::Relaxed) || crate::screen::private() || !crate::glow::held() { return }
    let noted = NOTED.load(std::sync::atomic::Ordering::Relaxed);
    let me = std::process::id().to_string();
    let Ok(exe) = std::env::current_exe() else { return };
    if !noted { forget(); if std::fs::write(dir().join(WANTED), format!("{w} {me}")).is_err() { return } }
    crate::noticed::wanted(w, &me);
    let null = std::process::Stdio::null;
    let _ = std::process::Command::new(exe).args(["__place", &w.to_string(), &me, if noted { "noted" } else { "" }]).stdin(null()).stdout(null()).stderr(null()).process_group(0).spawn();
}
/// What the helper does.
pub fn look(w: u32, id: &str, noted: bool) {
    let Ok(s) = X::open() else { return };
    let s = &s;
    unsafe { libc::alarm(8); }
    if !noted { place(s, w, id) }
    crate::noticed::keep(s, w, id);
}
fn place(s: &X, w: u32, id: &str) {
    // the app may still be at work on the last key: it counts when it stays as it is for a moment
    let r = quietly(|| {
        let (ax, nodes) = access_drawn(s, w).ok()?;
        let n = in_use(&ax, &nodes)?;
        let mut line = line_of(s, w, &ax, n);
        for _ in 0..6 { sleep(70); let now = line_of(s, w, &ax, n); if now == line { break } line = now }
        line
    });
    // they came while it was looked at: then nobody knows whose place this is
    let wanted = || std::fs::read_to_string(dir().join(WANTED)).is_ok_and(|t| t == format!("{w} {id}"));
    // that they move the mouse changes nothing here yet; a press or a letter in this window does
    let used = std::fs::metadata(dir().join(WANTED)).and_then(|m| m.modified()).is_ok_and(|t| turn::used_since(w, t));
    if let Some(line) = r.filter(|_| !used && wanted()) {
        let file = dir().join(FILE);
        // where there is no cursor in a text, such as among files, it is what is chosen that counts, and that can only be seen
        if line.split('\t').count() < 9 { crate::keep_look_as(s, w, "place") }
        let _ = crate::tasks::write_private(&file, &line);
        // a step that began just then has forgotten it already
        if !wanted() { let _ = std::fs::remove_file(&file); }
    }
}

/// Before the next letters or keys: back to where the agent was, when the person has used this window since.
pub fn back(s: &X, w: u32) -> R<()> {
    let file = dir().join(FILE);
    // a shell becomes the last command of its script itself, so that one is known by its own number
    let (me, last) = (format!("{w} {}", unsafe { libc::getppid() }), format!("{w} {}", std::process::id()));
    let lost = |why: String| { let _ = std::fs::write(dir().join(LOST), &me); Err(Fail::new("PLACE_LOST", format!("the person used this window meanwhile, and {why}; nothing was sent"))
        .next(format!("look with `tree --id {w} --compact`, click where it is to go, then try again. What they wrote is theirs"))) };
    if std::fs::read_to_string(dir().join(LOST)).is_ok_and(|t| t == me || t == last) { return lost("the step before this one found the place lost".into()) }
    looked();
    let made = |f: &str| std::fs::metadata(dir().join(f)).and_then(|m| m.modified()).ok();
    if made(WANTED).is_none_or(|t| !turn::used_since(w, t)) { return Ok(()) }
    let (Ok(line), Some(since)) = (std::fs::read_to_string(&file), made(FILE)) else {
        // they were quicker than the look at it, or this app does not tell where its cursor is
        let here = std::fs::read_to_string(dir().join(WANTED)).is_ok_and(|t| t.split(' ').next() == Some(&w.to_string()));
        forget();
        return if here { lost("it is not known where the cursor was".into()) } else { Ok(()) }
    };
    let p: Vec<&str> = line.split('\t').collect();
    if p.len() < 7 || p[0] != w.to_string() || !turn::used_since(w, since) { return Ok(()) }
    // it is told once: what the agent does after it has looked is what it wants
    forget();
    let num = |i: usize| p.get(i).and_then(|v| v.parse::<i64>().ok());
    quietly(|| {
        let Ok(c) = s.content(w) else { return Ok(()) };
        let Ok((ax, nodes)) = access_drawn(s, w) else { return Ok(()) };
        let (rect, name) = ((num(2).unwrap_or(0) as i32 + c.x, num(3).unwrap_or(0) as i32 + c.y, num(4).unwrap_or(0) as i32, num(5).unwrap_or(0) as i32), p[6]);
        let alike: Vec<&Node> = nodes.iter().filter(|n| n.role == p[1] && n.name.replace(['\t', '\n'], " ") == name).collect();
        let called = format!("{}{}", kind_of(p[1]).unwrap_or(p[1]), if name.trim().is_empty() { String::new() } else { format!(" {:?}", brief::name(name.trim(), 60)) });
        // the same place first; a field without a name has only that
        let Some(n) = alike.iter().find(|n| n.rect == rect).or(alike.first().filter(|_| alike.len() == 1)) else { return lost(format!("the {called} it was in is not there any more")) };
        if !ax.has_state_now(n.obj, a11y::FOCUSED) {
            ax.focus(n);
            for _ in 0..10 { if ax.has_state_now(n.obj, a11y::FOCUSED) { break } sleep(30) }
            if !ax.has_state_now(n.obj, a11y::FOCUSED) { return lost(format!("the cursor could not be put back into the {called}")) }
        }
        let (Some(at), Some(many), Some(near)) = (num(7), num(8), p.get(9).and_then(|v| v.parse::<u64>().ok())) else {
            let same = matches!((crate::kept_look_as(w, true, "place", 900), crate::look(s, w)), (Some(a), Some(b)) if a.area.w == b.area.w && a.area.h == b.area.h && crate::difference(&a, &b).is_empty());
            return if same { Ok(()) } else { lost("it looks different now; something else may be chosen in it".into()) }
        };
        let Some(text) = ax.field_text(n.obj).map(|t| t.chars().collect::<Vec<char>>()) else { return Ok(()) };
        let spot = if many == 0 { (num(10) == Some(text.len() as i64)).then_some(0) } else { after(&text, many as usize, at as usize, |t| number(t) == near) };
        let Some(spot) = spot else { return lost(format!("what stood before the cursor in the {called} is not there any more")) };
        if !ax.stand_at(n, spot as i32) { return lost(format!("the cursor could not be put back in the {called}")) }
        Ok(())
    })?;
    println!("NOTE the person used this window meanwhile; the cursor is back where you were");
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_spot_is_known_again_when_they_wrote_before_or_after_it() {
        let c = |t: &str| t.chars().collect::<Vec<char>>();
        let near = c("Dear Rosa");
        let find = |now: &str, at: usize| after(&c(now), near.len(), at, |t| number(t) == number(&near));
        assert_eq!(find("Dear Rosa", 9), Some(9));
        assert_eq!(find("milk, eggs\nDear Rosa", 9), Some(20));
        assert_eq!(find("Dear Rosa milk", 9), Some(9));
        assert_eq!(find("Dear Rosa and Dear Rosa", 22), Some(23));
        assert_eq!(find("Dear Ro", 9), None);
        assert_eq!(after(&c(""), 0, 0, |_| true), None);
    }
}
