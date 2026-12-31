//! What a press is meant for, looked at once more right before it. Between finding a control and pressing it the pointer travels for half a second,
//! and pages do not wait: an advert loads and moves the button, a window in the page jumps in. The desktop's accessibility layer tells
//! in a millisecond or two what lies at a point, whatever the app is made with. Where it does not, everything goes on as before.
use crate::a11y::{A11y, Node, FOCUSED, MODAL, SHOWING};
use crate::brief;
use std::cell::RefCell;

struct Aim { ax: A11y, root: *mut std::os::raw::c_void, n: Node, place: [(i32, i32, i32, i32); 2], ask_at: Option<(i32, i32)> }
thread_local! { static AIM: RefCell<Option<Aim>> = const { RefCell::new(None) } }

pub const DIALOG: &str = "a dialog inside the window is in the way";
pub enum Now { Same, Moved, Covered(String) }

/// The controls of a window in the order they are drawn, with what they are called.
pub fn drawn(ax: &A11y, nodes: &[Node]) -> Vec<Node> { nodes.iter().filter(|n| matches!(crate::kind_of(&n.role), Some("btn" | "link" | "toggle" | "check")) && n.rect.2 > 1 && n.rect.3 > 1 && ax.has_state(n.obj, SHOWING)).cloned().collect() }

/// This control is to be pressed there. `root` is the window it is in. Where something in the window lies over that spot the answer is another
/// one on it that is free, or, when there is none, what lies there. `then` is tried after `to`, also where no other place of it will do.
pub fn at(ax: A11y, root: *mut std::os::raw::c_void, n: Node, to: (i32, i32), then: (i32, i32), free: bool, drawn: &[Node]) -> Result<(i32, i32), String> {
    let place = ax.place(&n);
    let has = |r: (i32, i32, i32, i32), p: (i32, i32)| p.0 >= r.0 && p.1 >= r.1 && p.0 < r.0 + r.2 && p.1 < r.1 + r.3;
    // an app at double size may count in its own dots: the way of counting in which the point lies on the control is the right one
    let Some(by) = [1, 2].into_iter().find(|k| has(place[0], (to.0 / k, to.1 / k))) else { return Ok(to) };
    let (x, y, w, h) = n.rect;
    let others = [(1, 2), (3, 2), (2, 1), (2, 3), (1, 1), (3, 3), (1, 3), (3, 1)].map(|(i, j)| (x + w * i / 4, y + h * j / 4));
    // A page says what is on top. Many other apps name the first control that has the point in it, whatever is drawn over that: of two in one place the later one
    // is on top, when neither is a part of the other
    let later: Vec<&Node> = if ax.in_page(n.obj) { vec![] } else { drawn.iter().skip_while(|o| o.obj != n.obj).skip(1).filter(|o| o.rect != n.rect || o.name != n.name).collect() };
    let mut over = None;
    for p in [to, then].into_iter().chain(others.into_iter().filter(|_| free)) {
        let ask = (p.0 / by, p.1 / by);
        let Some(hit) = ax.at_point(root, ask) else { return Ok(to) };
        let same = ax.akin(hit, n.obj) || ax.beside(hit, n.obj);
        // an app that names something hidden, or something that is elsewhere, does not know what lies there: then it is pressed as before
        if !same && !(ax.has_state(hit, SHOWING) && has(ax.place_of(hit), ask)) { return Ok(to) }
        if let Some(o) = later.iter().find(|o| same && has(o.rect, p) && !ax.akin(o.obj, n.obj)) { over.get_or_insert_with(|| ax.words_of(o.obj)); continue }
        if same {
            AIM.with(|a| *a.borrow_mut() = Some(Aim { ax, root, n, place, ask_at: Some(ask) }));
            return Ok(p)
        }
        over.get_or_insert_with(|| ax.words_of(hit));
    }
    over.map_or(Ok(to), Err)
}
pub fn forget() { AIM.with(|a| *a.borrow_mut() = None) }

/// How it is now. It counts for one press.
pub fn now() -> Now {
    let Some(a) = AIM.with(|a| a.borrow_mut().take()) else { return Now::Same };
    let place = a.ax.place(&a.n);
    let gone = |p: &(i32, i32, i32, i32)| p.2 <= 0 || p.3 <= 0;
    if place != a.place && !gone(&a.place[0]) && !gone(&place[0]) { return Now::Moved }
    let Some(p) = a.ask_at else { return Now::Same };
    let Some(h) = a.ax.at_point(a.root, p) else { return if gone(&place[0]) { Now::Moved } else { Now::Same } };
    if a.ax.akin(h, a.n.obj) || a.ax.beside(h, a.n.obj) { return Now::Same }
    Now::Covered(a.ax.words_of(h))
}

/// A window inside the window, such as a page's own, that takes everything for itself: its words and what can be pressed in it.
pub fn in_the_way(ax: &A11y, nodes: &[Node]) -> Option<String> {
    let (i, d) = nodes.iter().enumerate().rev().filter(|(_, n)| matches!(n.role.as_str(), "dialog" | "alert" | "alert dialog")).find(|(i, n)| {
        n.depth > 0 && (ax.has_state(n.obj, MODAL) || nodes[i + 1..].iter().take_while(|c| c.depth > n.depth).any(|c| ax.has_state(c.obj, FOCUSED)))
    })?;
    let inside: Vec<&Node> = nodes[i + 1..].iter().take_while(|c| c.depth > d.depth).collect();
    let presses: Vec<String> = inside.iter().filter(|c| matches!(c.role.as_str(), "button" | "push button" | "link") && !c.name.trim().is_empty()).map(|c| format!("{:?}", brief::name(c.name.trim(), 40))).collect();
    if presses.is_empty() { return None }
    let title = if d.name.trim().is_empty() { inside.iter().find(|c| !c.name.trim().is_empty() && !matches!(c.role.as_str(), "button" | "push button" | "link")).map(|c| c.name.trim()).unwrap_or("") } else { d.name.trim() };
    Some(format!("{DIALOG}: {:?}, with {}", brief::name(title, 60), brief::list(&presses, 6, ", ")))
}

