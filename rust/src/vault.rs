//! Windows of password managers are black in every picture, whole: what is in their lists is nobody else's business either.
//! They are known by their program. That is a list of names, as no program says of itself that it keeps secrets; the words of a title do not
//! count, since a page called "Reset your password" is an ordinary one.
use crate::x::{Rect, X};

/// Its name begins so: "keepassxc", "pinentry-gtk-2".
const BEGINS: &[&str] = &["1password", "bitwarden", "keepass", "dashlane", "lastpass", "protonpass", "enpass", "nordpass", "roboform", "qtpass", "seahorse", "gcrprompter", "pinentry", "kwallet"];
/// Everyday words: only when that is the whole name.
const WHOLE: &[&str] = &["secrets", "passwords", "authenticator", "buttercup"];

fn squash(t: &str) -> String { t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect() }
/// By the name of the program, or by what its window says it belongs to ("org.keepassxc.KeePassXC" as well).
fn named(name: &str) -> bool {
    [name, name.rsplit('.').next().unwrap_or(name)].map(squash).iter().any(|n| BEGINS.iter().any(|p| n.starts_with(p)) || WHOLE.contains(&&n[..]))
}
pub fn is(s: &X, w: u32) -> bool {
    let program = std::fs::read_to_string(format!("/proc/{}/comm", s.pid(w))).unwrap_or_default();
    named(program.trim()) || s.class(w).split(' ').any(named)
}

/// What is left of a place when these lie over it.
fn uncovered(r: Rect, over: &[Rect]) -> Vec<Rect> {
    over.iter().fold(vec![r], |parts, o| parts.into_iter().flat_map(|p| {
        let (l, t, r, b) = (p.x.max(o.x), p.y.max(o.y), (p.x + p.w).min(o.x + o.w), (p.y + p.h).min(o.y + o.h));
        if r <= l || b <= t { return vec![p] }
        [Rect { x: p.x, y: p.y, w: p.w, h: t - p.y }, Rect { x: p.x, y: b, w: p.w, h: p.y + p.h - b }, Rect { x: p.x, y: t, w: l - p.x, h: b - t }, Rect { x: r, y: t, w: p.x + p.w - r, h: b - t }]
            .into_iter().filter(|q| q.w > 0 && q.h > 0).collect()
    }).collect())
}

/// What of such windows can be seen on this part of the screen. `only`: the picture is this window's own, whatever covers it.
pub fn places(s: &X, area: &Rect, only: Option<u32>) -> Vec<Rect> {
    if let Some(w) = only { return if is(s, w) { vec![*area] } else { vec![] } }
    let (mut over, mut out) = (vec![], vec![]);
    // from the top one down; a menu or a tip has no place in that list and counts as see-through, which hides rather too much than too little
    for w in s.stacked().into_iter().rev().filter(|w| !s.minimized(*w)) {
        // its shadow is not a part of it
        let Ok(g) = s.content(w) else { continue };
        if is(s, w) { out.extend(uncovered(s.outer(w).unwrap_or(g), &over)) }
        over.push(g);
    }
    out.retain(|r| r.x < area.x + area.w && area.x < r.x + r.w && r.y < area.y + area.h && area.y < r.y + r.h);
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_by_the_program_not_by_a_title() {
        for n in ["keepassxc", "KeePassXC", "org.keepassxc.keepassxc", "1password", "bitwarden", "Proton Pass", "seahorse", "secrets", "pinentry-gtk-2", "gcr-prompter"] { assert!(named(n), "{n}") }
        for n in ["firefox", "mousepad", "secretsanta", "passwordsgame", "helium", "claude", ""] { assert!(!named(n), "{n}") }
    }
    #[test]
    fn only_what_can_be_seen_of_it() {
        let r = |x, y, w, h| Rect { x, y, w, h };
        let area = |v: Vec<Rect>| v.iter().map(|r| r.w * r.h).sum::<i32>();
        assert_eq!(area(uncovered(r(0, 0, 100, 100), &[r(20, 20, 50, 50)])), 7500);
        assert_eq!(area(uncovered(r(0, 0, 100, 100), &[r(-5, -5, 60, 200), r(50, 0, 60, 100)])), 0);
        assert_eq!(uncovered(r(0, 0, 10, 10), &[r(50, 50, 5, 5)]), vec![r(0, 0, 10, 10)]);
    }
}
