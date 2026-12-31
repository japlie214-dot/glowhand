//! Exactly these words, and nothing else: `select` marks them in any text, as a person does with the mouse and Shift, and looks at what is marked before
//! anything is done with it. `edit` puts others in their place. Where a field is to hold something that is much like what it holds, `differences` says
//! which words are other ones, so that only those are written.
use crate::a11y::{self, A11y, Node};
use crate::error::{Fail, R};
use crate::x::{sleep, Rect, X};
use crate::{access_drawn, brief, fill, focused_field, follow, glow, hidden_too, kind_of, ocr, on_target, place, quietly, turn, Args};

const SHIFT: u32 = 0xffe1;
const LEFT: u32 = 0xff51;
const RIGHT: u32 = 0xff53;
const DELETE: u32 = 0xffff;

/// One place that is different: from which character, how many go, and what comes.
#[derive(Debug, PartialEq, Clone)]
pub struct Change { pub at: usize, pub gone: usize, pub new: String }

/// Words, and each other character by itself.
fn pieces(t: &[char]) -> Vec<&[char]> {
    let mut out = vec![];
    let mut i = 0;
    while i < t.len() {
        let n = if t[i].is_alphanumeric() { t[i..].iter().take_while(|c| c.is_alphanumeric()).count() } else { 1 };
        out.push(&t[i..i + n]);
        i += n;
    }
    out
}

/// What has to be written over in `old` to make it `new`, whole words at a time, from front to back; places are counted in `old`.
pub fn differences(old: &str, new: &str) -> Vec<Change> {
    let (o, n): (Vec<char>, Vec<char>) = (old.chars().collect(), new.chars().collect());
    let (a, b) = (pieces(&o), pieces(&n));
    let front = a.iter().zip(&b).take_while(|(x, y)| x == y).count();
    let back = a[front..].iter().rev().zip(b[front..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (am, bm) = (&a[front..a.len() - back], &b[front..b.len() - back]);
    let mut at: usize = a[..front].iter().map(|p| p.len()).sum();
    let text = |p: &[&[char]]| p.concat().into_iter().collect::<String>();
    let len = |p: &[&[char]]| p.iter().map(|p| p.len()).sum::<usize>();
    if am.is_empty() && bm.is_empty() { return vec![] }
    // the longest row of pieces that both have, unless that is a great deal of work
    if am.len() * bm.len() > 4_000_000 { return vec![Change { at, gone: len(am), new: text(bm) }] }
    let w = bm.len() + 1;
    let mut best = vec![0u32; (am.len() + 1) * w];
    for i in (0..am.len()).rev() { for j in (0..bm.len()).rev() {
        best[i * w + j] = if am[i] == bm[j] { best[(i + 1) * w + j + 1] + 1 } else { best[(i + 1) * w + j].max(best[i * w + j + 1]) };
    } }
    let mut out: Vec<Change> = vec![];
    let (mut i, mut j) = (0, 0);
    // what is the same since the last place
    let mut same = String::new();
    while i < am.len() || j < bm.len() {
        if i < am.len() && j < bm.len() && am[i] == bm[j] { same.extend(am[i]); at += am[i].len(); (i, j) = (i + 1, j + 1); continue }
        let (i0, j0) = (i, j);
        while (i < am.len() || j < bm.len()) && !(i < am.len() && j < bm.len() && am[i] == bm[j]) {
            if j >= bm.len() || i < am.len() && best[(i + 1) * w + j] >= best[i * w + j + 1] { i += 1 } else { j += 1 }
        }
        let (gone, new) = (len(&am[i0..i]), text(&bm[j0..j]));
        // a space or a comma between two of them is not worth the way
        match out.last_mut() {
            Some(l) if same.chars().count() <= 1 => { l.gone += same.chars().count() + gone; l.new += &same; l.new += &new; }
            _ => out.push(Change { at, gone, new }),
        }
        at += gone;
        same.clear();
    }
    out
}

/// The changes, when so much stays that a person would not write all of it again.
pub fn worth(old: &str, new: &str) -> Option<Vec<Change>> {
    let many = old.chars().count();
    if many < 3 || old == new { return None }
    let all = differences(old, new);
    let gone: usize = all.iter().map(|c| c.gone).sum();
    let written: usize = all.iter().map(|c| c.new.chars().count()).sum();
    (all.len() <= 12 && gone * 2 <= many && (many - gone) >= 3 && written < new.chars().count()).then_some(all)
}

/// Where these words stand in a text, counted in characters.
fn places(text: &str, words: &str) -> Vec<usize> {
    if words.is_empty() { return vec![] }
    text.match_indices(words).map(|(i, _)| text[..i].chars().count()).collect()
}
fn chars(t: &str) -> usize { t.chars().count() }
fn cut(t: &str, from: usize, many: usize) -> String { t.chars().skip(from).take(many).collect() }

/// What is meant: which characters of what is found, and in which of several places.
struct Want<'a> { words: &'a str, till: Option<&'a str>, before: bool, after: bool, nth: Option<usize> }
impl Want<'_> {
    fn of(a: &Args) -> R<Want<'_>> {
        let given: Vec<&str> = ["words", "from", "before", "after"].into_iter().filter(|k| a.get(k).is_some()).collect();
        let [one] = given[..] else { return Err(Fail::new(if given.is_empty() { "MISSING_OPTION" } else { "OPTIONS_CONFLICT" }, format!("{} takes one of --words, --from, --before and --after", a.cmd)).next("nothing was sent")) };
        let words = a.need(one)?;
        if words.is_empty() { return Err(Fail::new("MISSING_VALUE", format!("--{one} needs the words as they stand there")).next("nothing was sent")) }
        if (one == "from") != a.get("till").is_some() { return Err(Fail::new("MISSING_OPTION", "--from and --till go together: the first words and the last ones").next("nothing was sent")) }
        let nth = if a.get("nth").is_some() { Some(a.num("nth")?.max(1) as usize) } else { None };
        Ok(Want { words, till: a.get("till"), before: one == "before", after: one == "after", nth })
    }
    /// From where to where, for each place where it stands.
    fn ranges(&self, text: &str) -> Vec<(usize, usize)> {
        places(text, self.words).into_iter().filter_map(|p| {
            let end = p + chars(self.words);
            Some(match self.till {
                Some(t) => { let rest = cut(text, end, usize::MAX); (p, end + places(&rest, t).first()? + chars(t)) }
                None if self.before => (p, p),
                None if self.after => (end, end),
                None => (p, end),
            })
        }).collect()
    }
}

/// A text of the window that holds what is meant. `host`: what has the cursor when one writes there, for a paragraph the editor it is in.
struct Found { ax: A11y, n: Node, host: Node, text: String, from: usize, to: usize }

fn several(want: &Want, many: usize, hints: Vec<String>) -> Fail {
    Fail::new("AMBIGUOUS_WORDS", format!("{:?} stands in {many} places", brief::text(want.words, 60, None))).found(brief::list(&hints, 8, "; "))
        .next("give more of the words round it, or --nth N in reading order").next("nothing was sent")
}

/// Looks for it in the field that is named, else in the one with the cursor, else in all the text of the window. None when the app tells no text that holds it.
fn look_up(s: &X, w: u32, a: &Args, want: &Want, write: bool) -> R<Option<Found>> {
    let Ok((ax, nodes)) = access_drawn(s, w) else { return Ok(None) };
    let order = nodes.clone();
    let named = ["match", "index", "role"].iter().any(|k| a.get(k).is_some());
    let own = |n: &Node| ax.own_text(n);
    let may = |n: &Node| !write || ax.has_state(n.obj, a11y::EDITABLE);
    let hits = |nodes: Vec<Node>| -> Vec<(Node, String, (usize, usize))> {
        let all: Vec<(Node, String, Vec<(usize, usize)>)> = nodes.into_iter().map(|n| { let t = if n.role != "password text" && may(&n) { own(&n).unwrap_or_default() } else { String::new() }; let r = want.ranges(&t); (n, t, r) }).collect();
        // a paragraph and what it is made of may tell the same text: it counts once, for the outer one, where words can go on from one part into the next
        let (mut out, mut i) = (vec![], 0);
        while i < all.len() {
            let (n, t, r) = &all[i];
            let end = i + 1 + all[i + 1..].iter().take_while(|o| o.0.depth > n.depth).count();
            let inside: usize = all[i + 1..end].iter().map(|o| o.2.len()).sum();
            if !r.is_empty() && r.len() >= inside { out.extend(r.iter().map(|r| (n.clone(), t.clone(), *r))); i = end } else { i += 1 }
        }
        out
    };
    let all = if named {
        let one = crate::find(s, w, &ax, nodes.clone(), a, &|n| n.rect.2 > 1 && n.rect.3 > 1)?;
        fill::refuse_box(&ax, &one)?;
        // an editor keeps its paragraphs in parts of its own
        let inside: Vec<Node> = nodes.iter().skip_while(|n| n.obj != one.obj).skip(1).take_while(|n| n.depth > one.depth).cloned().collect();
        let h = hits(std::iter::once(one.clone()).chain(inside).collect());
        if h.is_empty() { return Err(Fail::new("WORDS_NOT_FOUND", format!("{:?} does not hold {:?}", brief::name(&one.name, 60), brief::text(want.words, 80, None))).found(format!("it holds {:?}", brief::text(&quietly(|| ax.field_text(one.obj)).unwrap_or_default(), 200, None))).next("letter for letter, as `tree` shows it; nothing was sent")) }
        h
    } else {
        let focused = nodes.iter().rfind(|n| matches!(n.role.as_str(), "text" | "entry" | "paragraph") && ax.has_state(n.obj, a11y::FOCUSED)).cloned();
        let mut h = focused.map(|n| hits(vec![n])).unwrap_or_default();
        if h.is_empty() { h = quietly(|| hits(nodes)) }
        if h.is_empty() { h = quietly(|| hits(hidden_too(s, w, &ax))) }
        h
    };
    if all.is_empty() { return Ok(None) }
    let pick = match (want.nth, all.len()) { (Some(k), m) if k <= m => k - 1, (None, 1) => 0, (_, many) => {
        let hints = all.iter().map(|(n, t, r)| { let at = r.0.saturating_sub(15); format!("{} {:?}: …{}…", kind_of(&n.role).unwrap_or(&n.role), brief::name(&n.name, 30), cut(t, at, r.0 - at + 30).replace('\n', " ")) }).collect();
        return Err(several(want, many, hints))
    } };
    let Some((n, text, (from, to))) = all.into_iter().nth(pick) else { return Ok(None) };
    let mut depth = n.depth;
    let round = order.iter().rev().skip_while(|o| o.obj != n.obj).skip(1).filter(|o| { let up = o.depth < depth; if up { depth = o.depth } up });
    let host = if matches!(n.role.as_str(), "text" | "entry") { None } else { round.take(40).find(|o| matches!(o.role.as_str(), "text" | "entry") && ax.has_state(o.obj, a11y::EDITABLE)).cloned() }.unwrap_or_else(|| n.clone());
    for one in [&n, &host] { fill::refuse_box(&ax, one)? }
    Ok(Some(Found { ax, n, host, text, from, to }))
}

/// Where one character is on the screen. An app may count from its window, or in its own dots: only what lies on the control is believed.
fn letter(s: &X, w: u32, ax: &A11y, n: &Node, at: usize) -> Option<Rect> {
    let c = s.content(w).ok()?;
    let on = Rect { x: n.rect.0 - 2, y: n.rect.1 - 2, w: n.rect.2 + 4, h: n.rect.3 + 4 };
    [(0, 1, (0, 0)), (1, 1, (c.x, c.y)), (0, 2, (0, 0)), (1, 2, (c.x, c.y))].into_iter().find_map(|(kind, by, o)| {
        let r = ax.letter_at(n, at as i32, kind)?;
        let r = Rect { x: r.0 * by + o.0, y: r.1 * by + o.1, w: r.2 * by, h: r.3 * by };
        (r.h > 2 && r.w >= 0 && on.has(r.x, r.y + r.h / 2) && c.has(r.x, r.y + r.h / 2)).then_some(r)
    })
}
/// The gap before a character: the left edge of it, or the right edge of the one before, on the same line as what is to be marked.
fn gap(s: &X, w: u32, f: &Found, at: usize, end: bool) -> Option<(i32, i32)> {
    let left = |r: Rect| (r.x, r.y + r.h / 2);
    let right = |r: Rect| (r.x + r.w, r.y + r.h / 2);
    let own = || letter(s, w, &f.ax, &f.n, at).map(left);
    let last = || (at > 0).then(|| letter(s, w, &f.ax, &f.n, at - 1).map(right)).flatten();
    if end { last().or_else(own) } else { own().or_else(last) }
}

/// Whether just this is marked: as the app says, else as the desktop has it, which every app tells what was marked last.
fn marked(s: &X, f: &Found, from: usize, to: usize) -> bool {
    if let Some(r) = quietly(|| f.ax.selection(&f.n)) { return r == (from as i32, to as i32) }
    if from == to { return quietly(|| f.ax.caret(&f.n)) == Some(from as i32) }
    s.primary_get().ok().flatten().is_some_and(|t| same(&t, &cut(&f.text, from, to - from)))
}
fn same(a: &str, b: &str) -> bool { a.split_whitespace().eq(b.split_whitespace()) }

fn press(s: &X, w: u32, at: (i32, i32), shift: bool) -> R<()> {
    on_target(s, w, at.0, at.1)?;
    follow::glide(s, w, at.0, at.1)?;
    sleep(40);
    s.still_over(w, at.0, at.1)?;
    if shift { s.hold(&[SHIFT], true)?; }
    let r = s.click(1, follow::press_ms(true));
    if shift { s.hold(&[SHIFT], false)?; }
    r
}

/// Marks from one character to another, or puts the cursor there. Nothing is typed.
fn mark(s: &X, w: u32, f: &Found, from: usize, to: usize) -> R<()> {
    let (ax, n) = (&f.ax, &f.n);
    let writes = ax.has_state(n.obj, a11y::EDITABLE);
    if letter(s, w, ax, n, from).is_none() { quietly(|| ax.show_text(n, from as i32, to as i32)); sleep(120); }
    let theirs = || if turn::theirs() { Err(turn::fail()) } else { Ok(()) };
    let settle = |from: usize, to: usize| (0..12).any(|_| { let ok = marked(s, f, from, to); if !ok { sleep(25) } ok });
    let (start, end) = (gap(s, w, f, from, false), gap(s, w, f, to, true));
    // the picture of a click on a word twice in a row is a double one, which marks the word
    follow::rest(if start.is_some() { 60 } else { 0 });
    if writes {
        match start { Some(p) => press(s, w, p, false)?, None => { if !quietly(|| ax.has_state_now(f.host.obj, a11y::FOCUSED)) { quietly(|| ax.focus(&f.host)); sleep(120); } } }
        // a press between two letters may count for either side
        if !(0..8).any(|_| { let ok = quietly(|| ax.caret(n)) == Some(from as i32); if !ok { sleep(20) } ok }) || start.is_none() { quietly(|| ax.stand_at(n, from as i32)); }
        theirs()?;
        if from == to { return if settle(from, to) { Ok(()) } else { Err(not_marked(f, from, to)) } }
        let many = to - from;
        if many <= 40 || end.is_none() && many <= 400 { for _ in 0..many { theirs()?; s.chord(&[SHIFT, RIGHT])?; sleep(if follow::calm() { 12 } else { 4 }); } }
        else if let Some(p) = end { sleep(450); press(s, w, p, true)?; }
        // off by a few: a sign that counts as two, or a press on the wrong side
        for _ in 0..3 {
            if settle(from, to) { return Ok(()) }
            theirs()?;
            let Some((a, b)) = quietly(|| ax.selection(n)) else { break };
            let off = to as i32 - b;
            if a != from as i32 || off == 0 || off.abs() > 40 { break }
            for _ in 0..off.abs() { s.chord(&[SHIFT, if off > 0 { RIGHT } else { LEFT }])?; sleep(8); }
        }
    } else if let (Some(a), Some(b), true) = (start, end, from != to && !ax.in_link(n.obj)) {
        // what is only read has no cursor: from one end to the other with the button down
        on_target(s, w, a.0, a.1)?;
        follow::glide(s, w, a.0, a.1)?;
        sleep(40);
        s.still_over(w, a.0, a.1)?;
        s.button(1, true)?;
        let r = follow::carry(s, a, b);
        sleep(40);
        s.button(1, false)?;
        r?;
    }
    if settle(from, to) { return Ok(()) }
    // some take it from outside only
    if from != to && quietly(|| ax.mark(n, from as i32, to as i32)) && settle(from, to) { return Ok(()) }
    Err(not_marked(f, from, to))
}
fn not_marked(f: &Found, from: usize, to: usize) -> Fail {
    Fail::new("NOT_SELECTED", if from == to { "the text cursor did not go to that place, so nothing was typed".into() } else { format!("{:?} could not be marked by itself, so nothing was typed", brief::text(&cut(&f.text, from, to - from), 60, None)) })
        .found(match quietly(|| f.ax.selection(&f.n)) { Some((a, b)) if a != b => format!("marked is {:?}", brief::text(&cut(&f.text, a.max(0) as usize, (b - a).max(0) as usize), 60, None)), _ => "nothing is marked".into() })
        .next("the app may not let it be marked, or the text has changed: look with `tree --match`")
}

/// By what can be seen, in an app that tells no text: the words are read off the picture, marked with the mouse, and what the desktop then holds as marked is
/// compared. Where that is a letter too much or too little, the ends are moved.
fn by_picture(s: &X, w: u32, want: &Want) -> R<Rect> {
    let not = |why: &str| Fail::new("WORDS_NOT_FOUND", why.to_string()).next("read what is there with `text`; nothing was sent");
    if want.till.is_some() || want.before || want.after { return Err(not("this app tells no text that holds those words, and by the picture only --words can be marked")) }
    if !ocr::installed() { return Err(not("this app tells no text that holds those words, and without tesseract its picture cannot be read")) }
    let (at, pic) = s.picture(s.content(w)?, None)?;
    let find = |lines: Vec<Vec<ocr::Word>>| -> Vec<(Rect, Rect)> {
        lines.iter().filter_map(|l| { let hit = ocr::matching(l, want.words)?; Some((ocr::around(hit), ocr::part_of(hit, want.words))) }).collect()
    };
    let mut hits = find(ocr::read(&pic, "eng")?);
    if hits.is_empty() { hits = find(ocr::read_closely(&pic, "eng")?) }
    let (line, r) = match (want.nth, &hits[..]) {
        (None, [one]) => *one, (Some(k), all) if k <= all.len() => all[k - 1],
        (_, []) => return Err(not(&format!("{:?} is in no text the app tells, and could not be read off its picture", brief::text(want.words, 60, None)))),
        (_, all) => return Err(several(want, all.len(), all.iter().map(|h| format!("at {},{}", at.x + h.1.x, at.y + h.1.y)).collect())),
    };
    follow::point_out(&Rect { x: at.x + line.x, y: at.y + line.y, w: line.w, h: line.h });
    let (y, wide) = (at.y + line.y + line.h / 2, f64::from(r.w) / chars(want.words).max(1) as f64);
    let (mut a, mut b) = (f64::from(at.x + r.x) - 1.0, f64::from(at.x + r.x + r.w) + 1.0);
    let mut got = String::new();
    for tries in 0..6 {
        if tries > 0 { sleep(450) } // or it would count as a double click
        s.primary_clear()?;
        let (p, q) = ((a.round() as i32, y), (b.round() as i32, y));
        // one press takes away what was marked before, and gives the field the cursor
        press(s, w, p, false)?;
        sleep(420);
        s.still_over(w, p.0, p.1)?;
        s.button(1, true)?;
        let r = follow::carry(s, p, q);
        sleep(40);
        s.button(1, false)?;
        r?;
        sleep(80);
        got = s.primary_get()?.unwrap_or_default();
        if got == want.words { return Ok(Rect { x: p.0, y: at.y + line.y, w: q.0 - p.0, h: line.h }) }
        let (g, t) = (got.to_string(), want.words);
        // which end is off, and by how many letters
        if let Some(p) = places(&g, t).first() { a += *p as f64 * wide; b -= (chars(&g) - p - chars(t)) as f64 * wide; }
        else if let Some(p) = places(t, &g).first().filter(|_| !g.is_empty()) { a -= *p as f64 * wide; b += (chars(t) - p - chars(&g)) as f64 * wide; }
        else if tries < 2 { a -= wide * 0.4; b += wide * 0.4; }
        else { break }
    }
    Err(Fail::new("NOT_SELECTED", format!("{:?} was read off the picture, but could not be marked by itself, so nothing was typed", want.words))
        .found(if got.is_empty() { "the app does not tell what is marked, or marks nothing with the mouse".into() } else { format!("marked was {:?}", brief::text(&got, 60, None)) }).next("look with `shot`"))
}

/// `select`: marks words, or puts the cursor before or behind them.
pub fn select(s: &X, w: u32, a: &Args) -> R<()> {
    let want = Want::of(a)?;
    s.focus(w)?;
    let Some(f) = look_up(s, w, a, &want, false)? else {
        by_picture(s, w, &want)?;
        println!("SELECTED {:?}, verified: the desktop has just that as marked", brief::text(want.words, 80, None));
        return Ok(())
    };
    follow::show(s, w, &f.ax, &f.n)?;
    if f.from == f.to && !f.ax.has_state(f.n.obj, a11y::EDITABLE) { return Err(Fail::new("READ_ONLY", "that text cannot be written in, so it has no place for a cursor").next("mark words of it with --words; nothing was sent")) }
    mark(s, w, &f, f.from, f.to)?;
    glow::unframe();
    let name = if f.n.name.trim().is_empty() || !matches!(kind_of(&f.n.role), Some("input")) { String::new() } else { format!(" in {:?}", brief::name(&f.n.name, 60)) };
    if f.from == f.to { println!("CURSOR {} {:?}{name}, read back: verified", if want.before { "before" } else { "behind" }, brief::text(want.words, 60, None)) }
    else { println!("SELECTED {} character{} {:?}{name}, read back: verified", f.to - f.from, if f.to - f.from == 1 { "" } else { "s" }, brief::text(&cut(&f.text, f.from, f.to - f.from), 80, None)) }
    place::note(s, w, &f.ax, &f.host);
    Ok(())
}

/// Makes these changes in a field, one after the other, each looked at before the next. `text` is what it holds now.
pub fn make(s: &X, w: u32, ax: A11y, n: Node, host: Node, text: &str, all: &[Change]) -> R<()> {
    let lines = ax.has_state(host.obj, a11y::MULTI_LINE);
    if !lines && all.iter().any(|c| c.new.contains('\n')) { return Err(Fail::new("ONE_LINE_FIELD", "nothing says that this field takes several lines, and a line break might send it").next("nothing was sent")) }
    let mut f = Found { ax, n, host, text: text.into(), from: 0, to: 0 };
    let mut moved = 0i64;
    for (i, c) in all.iter().enumerate() {
        let at = (c.at as i64 + moved) as usize;
        mark(s, w, &f, at, at + c.gone)?;
        // the person may have come between marking and writing, and their press takes the mark away
        if turn::theirs() { return Err(turn::fail()) }
        if !marked(s, &f, at, at + c.gone) { return Err(not_marked(&f, at, at + c.gone)) }
        let now: String = f.text.chars().take(at).chain(c.new.chars()).chain(f.text.chars().skip(at + c.gone)).collect();
        if c.new.is_empty() { s.chord(&[DELETE])? }
        else if c.new.contains('\n') { crate::type_lines(s, w, &f.ax, &f.host, &c.new)?; }
        else { crate::type_into(s, w, &f.ax, &f.host, &c.new)?; }
        let mut holds = String::new();
        for pause in [5, 20, 50].into_iter().chain([120; 10]) {
            sleep(pause);
            holds = f.ax.own_text(&f.n).unwrap_or_default();
            if holds == now { break }
        }
        if holds != now {
            return Err(Fail::new("NOT_VERIFIED", format!("{} of {} changes went in, but the text then reads otherwise than expected", i + 1, all.len()))
                .found(format!("round it stands {:?}", brief::text(&cut(&holds, at.saturating_sub(20), chars(&c.new) + 40), 120, None))).next("the app may write it in its own way: read it with `tree --match` before going on"))
        }
        moved += chars(&c.new) as i64 - c.gone as i64;
        f.text = now;
    }
    place::note(s, w, &f.ax, &f.host);
    Ok(())
}

/// `edit`: other words in the place of these, or new ones before or behind them. The rest of the text is not touched.
pub fn edit(s: &X, w: u32, a: &Args) -> R<()> {
    let (want, new) = (Want::of(a)?, a.need("text")?);
    s.focus(w)?;
    let Some(f) = look_up(s, w, a, &want, true)? else {
        // text that is there to be read is no place to write in
        if look_up(s, w, a, &Want { nth: Some(1), ..want }, false)?.is_some() { return Err(Fail::new("READ_ONLY", format!("{:?} stands in the window, but in no field that can be written in", brief::text(want.words, 60, None))).next("nothing was sent")) }
        if new.contains('\n') { return Err(Fail::new("ONE_LINE_FIELD", "nothing says that this field takes several lines, and a line break might send it").next("nothing was sent")) }
        let _ = focused_field(s, w)?;
        let at = by_picture(s, w, &want)?;
        if new.is_empty() { s.chord(&[DELETE])? } else { crate::type_patiently(s, w, new)?; }
        glow::unframe();
        sleep(250);
        let round = Rect { x: (at.x - 200).max(0), y: at.y - at.h, w: at.w + 400, h: at.h * 3 };
        let read = s.picture(round, None).ok().and_then(|p| ocr::read(&p.1, "eng").ok()).unwrap_or_default();
        let there = !new.trim().is_empty() && read.iter().any(|l| ocr::matching(l, new.trim()).is_some());
        println!("EDITED {:?} -> {:?}, {}", brief::text(want.words, 60, None), brief::text(new, 60, None), if there { "and it can be read there" } else { "not verified: this app tells no text, look with `shot`" });
        return Ok(())
    };
    follow::show(s, w, &f.ax, &f.n)?;
    let old = cut(&f.text, f.from, f.to - f.from);
    // words that were only given to say which place is meant stay as they are
    let all: Vec<Change> = differences(&old, new).into_iter().map(|c| Change { at: c.at + f.from, ..c }).collect();
    if all.is_empty() { println!("ALREADY {:?} (nothing was typed)", brief::text(new, 60, None)); return Ok(()) }
    let (text, name) = (f.text.clone(), brief::name(&f.n.name, 60));
    make(s, w, f.ax, f.n, f.host, &text, &all)?;
    glow::unframe();
    println!("EDITED {}{}, the rest untouched, read back: verified", said(&text, &all), if name.trim().is_empty() { String::new() } else { format!(" in {name:?}") });
    Ok(())
}
/// The changes in words.
pub fn said(text: &str, all: &[Change]) -> String {
    let list: Vec<String> = all.iter().map(|c| { let old = brief::text(&cut(text, c.at, c.gone), 40, None); match (c.gone, c.new.is_empty()) { (0, _) => format!("{:?} put in", brief::text(&c.new, 40, None)), (_, true) => format!("{old:?} taken out"), _ => format!("{old:?} -> {:?}", brief::text(&c.new, 40, None)) } }).collect();
    brief::list(&list, 6, ", ")
}

#[cfg(test)]
mod tests {
    use super::*;
    fn made(old: &str, all: &[Change]) -> String {
        let (o, mut out, mut at) = (old.chars().collect::<Vec<_>>(), String::new(), 0);
        for c in all { out.extend(&o[at..c.at]); out += &c.new; at = c.at + c.gone; }
        out.extend(&o[at..]);
        out
    }
    #[test]
    fn only_the_words_that_differ_are_written() {
        let one = |a, b| differences(a, b);
        assert_eq!(one("Meet on Monday at ten", "Meet on Tuesday at ten"), vec![Change { at: 8, gone: 6, new: "Tuesday".into() }]);
        assert_eq!(one("The quik fox and the lasy dog", "The quick fox and the lazy dog").len(), 2);
        assert_eq!(one("Hello", "Hello world"), vec![Change { at: 5, gone: 0, new: " world".into() }]);
        assert_eq!(one("a big red car", "a red car"), vec![Change { at: 2, gone: 4, new: "".into() }]);
        assert!(one("same", "same").is_empty());
        for (a, b) in [("", "x y"), ("one two three four", "one 2 three 4 five"), ("日本語 テスト x", "日本 テスト y"), ("a\nb\nc", "a\nB\nc\nd"), ("x x x x", "x x"), ("né à 😀 k", "ne à 😀😀 k")] { assert_eq!(made(a, &one(a, b)), b, "{a:?} {b:?}") }
    }
    #[test]
    fn another_text_is_written_as_a_whole() {
        assert!(worth("Rosa Lind", "Peter Holm").is_none() && worth("12", "13").is_none() && worth("", "x").is_none() && worth("1200", "1300").is_none());
        assert!(worth("Dear Rosa, see you on Monday", "Dear Rosa, see you on Friday").is_some() && worth("report", "report final").is_some());
    }
    #[test]
    fn words_are_found_by_the_letter() {
        let w = |words, till, before, after| Want { words, till, before, after, nth: None };
        assert_eq!(w("é b", None, false, false).ranges("né b é b"), vec![(1, 4), (5, 8)]);
        assert_eq!(w("one", Some("three"), false, false).ranges("one two three"), vec![(0, 13)]);
        assert_eq!((w("two", None, true, false).ranges("one two"), w("two", None, false, true).ranges("one two")), (vec![(4, 4)], vec![(7, 7)]));
    }
}
