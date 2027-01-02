//! `fill`: a whole form in one call. Each field is found by its name and written the way its kind needs, through the
//! app's own controls or, where it reports none, by the words beside a box on the picture.
use crate::error::{Fail, R};
use crate::{a11y, brief, glow, access, access_drawn, hidden_too, follow, dispatch, silently, kind_of, look, ocr, sleep, spots, view_of, Args};
use crate::x::{Rect, X};

pub fn command(cmd: &str, w: u32, opt: &[(&str, &str)]) -> Args {
    Args { cmd: cmd.into(), opt: opt.iter().map(|(k, v)| (k.to_string(), v.to_string())).chain([("id".to_string(), w.to_string())]).collect() }
}

pub fn run(s: &X, w: u32, fields: &str, press: Option<&str>) -> R<()> {
    let waited = crate::turn::waited();
    let mut done = vec![];
    let mut unsure: Vec<&str> = vec![];
    let all: Vec<(&str, &str)> = fields.split('\u{1f}').map(|f| f.split_once('=').map(|(n, v)| (n.trim(), v)).filter(|p| !p.0.is_empty())
        .ok_or_else(|| Fail::new("BAD_FIELD", format!("cannot read the field {f:?}")).next("use --field \"NAME=VALUE\", once for each field; a check box takes on or off"))).collect::<R<_>>()?;
    let all_given = all.clone();
    // before the first is written: a form is not left half done for a field that was never to be filled in
    for (name, _) in &all { refuse_name(s, w, name)? }
    // what the person has just put into one of these fields stays there
    let (mut kept, began): (Vec<&str>, _) = (vec![], std::time::SystemTime::now());
    for (name, value) in &all {
        if crate::noticed::theirs(name).is_some_and(|t| t != *value) { kept.push(name); continue }
        crate::noticed::writing(name);
        glow::doing(&format!("filling in “{}”", brief::name(name, 40)));
        match one(s, w, name, value) {
            Ok(true) => {}
            Ok(false) => unsure.push(*name),
            Err(e) if e.code == THEIRS => { kept.push(name); continue }
            Err(e) => {
            // a window that came in is the reason more often than the field is
            let way = if e.found.iter().any(|f| f.starts_with(crate::aim::DIALOG)) { None } else { access(s, w).ok().and_then(|(ax, nodes)| crate::quietly(|| crate::aim::in_the_way(&ax, &nodes))) };
            let e = match way { Some(d) => e.found(d).next("deal with that dialog first, then send this command again"), None => e };
            let e = e.found(if done.is_empty() { "filled before it: nothing".into() } else { format!("filled before it: {} (not read back yet)", done.join(", ")) });
            return Err(e.next(format!("then look at what the fields hold, and go on from {name:?}")));
            }
        }
        done.push(format!("{name:?}"));
    }
    // also one that was written already, and changed by them after that
    if crate::turn::waited() != waited { crate::noticed::after(s, w, &all, began) }
    for (name, value) in &all { if !kept.contains(name) && crate::noticed::theirs(name).is_some_and(|t| t != *value) { kept.push(name) } }
    let all: Vec<(&str, &str)> = all.into_iter().filter(|f| !kept.contains(&f.0)).collect();
    // the person was here meanwhile: a field that got only a part of its text, and nothing of theirs, is written once more
    if crate::turn::waited() != waited {
        for (name, value) in &all {
            let part = access_drawn(s, w).ok().and_then(|(ax, nodes)| field(&nodes, name).first().filter(|n| matches!(kind_of(&n.role), Some("input"))).and_then(|n| ax.field_text(n.obj)))
                .is_some_and(|t| t != *value && part_of(&t, value));
            if part { one(s, w, name, value)?; }
        }
    }
    let right = tell(s, w, &all, &mut unsure);
    if !right { return Err(Fail::new("NOT_FILLED", "a field does not hold what was asked for").next("look with `shot`; some fields take only their own format, or complete what is typed")) }
    if let Some(p) = press {
        glow::doing(&format!("click {:?}", brief::name(p, 40)));
        let by = if access(s, w).is_ok_and(|(_, n)| n.iter().any(|n| n.name.trim().eq_ignore_ascii_case(p.trim()))) { "match" } else { "seen" };
        dispatch(&command("click", w, &[(by, p)]))?;
    }
    crate::noticed::kept(&kept);
    for k in &kept { println!("KEPT {k:?} as the person has just set it{}; {:?} was not written", crate::noticed::theirs(k).map_or(String::new(), |t| format!(", {:?}", brief::text(&t, 40, None))), all_given.iter().find(|f| f.0 == *k).map_or("", |f| f.1)) }
    // only what was read back counts as filled
    let (sure, clicked) = (all.len() - unsure.len(), press.map(|p| format!(", then clicked {p:?}")).unwrap_or_default());
    if sure > 0 { println!("FILLED {sure} field{}{}", if sure == 1 { "" } else { "s" }, if unsure.is_empty() { &clicked } else { "" }) }
    if !unsure.is_empty() { println!("NOT_VERIFIED {}: written to, but not certain to hold just that{clicked}. Look with `hand shot --id {w}`", unsure.iter().map(|n| format!("{n:?}")).collect::<Vec<_>>().join(", ")) }
    Ok(())
}

pub const THEIRS: &str = "KEPT_THEIRS";
pub const ELSEWHERE: &str = "ELSEWHERE";
/// While this waited for the person they may have changed the very field it was about to write in.
fn mine(name: &str, value: &str) -> R<()> {
    if crate::noticed::theirs(name).is_some_and(|t| t != value) { return Err(Fail::new(THEIRS, format!("the person has just changed {name:?} themselves"))) }
    Ok(())
}
/// Whether all these letters stand in the text in this order: then some went missing, and none was added.
fn part_of(t: &str, whole: &str) -> bool { let mut all = whole.chars(); t.trim_matches('\u{fffc}').chars().all(|c| all.any(|w| w == c)) }

/// A step on the way: nobody reads what it says, and so it does not wait to see what came of it either.
fn go(a: &Args) -> R<()> { silently(|| dispatch(a)) }

/// What the fields hold now, a line each. True when all hold what they were to; those that do not say go to `unsure`.
fn tell<'a>(s: &X, w: u32, all: &[(&'a str, &str)], unsure: &mut Vec<&'a str>) -> bool {
    let Ok((ax, nodes)) = access(s, w) else { return true };
    let bare = |t: &str| t.split_whitespace().collect::<Vec<_>>().join(" ").to_lowercase();
    let mut right = true;
    // a field that was written first may have been scrolled away for a later one
    let hidden = if all.iter().any(|(name, _)| field(&nodes, name).is_empty()) { hidden_too(s, w, &ax) } else { vec![] };
    for (name, value) in all {
        // one that the app does not report was read off the picture already, or it went away
        let Some(n) = field(&nodes, name).first().or(field(&hidden, name).first()).copied() else { if !unsure.contains(name) && !by_sight(&nodes) { unsure.push(name) } continue };
        let (kind, holds) = match kind_of(&n.role).unwrap_or("") {
            k @ ("check" | "toggle" | "radio") => (k, if ax.has_state(n.obj, a11y::CHECKED) { "on".to_string() } else { "off".into() }),
            k @ ("slider" | "spin") => (k, format!("{}", (ax.number(n) * 100.0).round() / 100.0)),
            k => (k, ax.field_text(n.obj).filter(|_| k != "combo" && n.role != "password text").unwrap_or_else(|| ax.text(n)).trim_matches(|c: char| c.is_whitespace() || c == '\u{fffc}').to_string()),
        };
        let want = match *value { "yes" | "true" | "1" if holds == "on" || holds == "off" => "on", "no" | "false" | "0" if holds == "on" || holds == "off" => "off", v => v };
        // a list may show more than the words it was chosen by, and some lists do not say what they show
        let fits = holds.is_empty() && kind == "combo" || bare(&holds).contains(&bare(want)) && (!want.is_empty() || holds.is_empty());
        // "New" in "NewOld": the app may have completed it, or what was there before is still there
        let number = |t: &str| t.trim().parse::<f64>().ok();
        let more = fits && kind != "combo" && bare(&holds) != bare(want) && (number(&holds).is_none() || number(&holds) != number(want));
        if more { unsure.push(name) }
        let shown = brief::text(&holds, 60, None);
        if holds.is_empty() && kind == "combo" {
            // seen is not verified: the app itself does not say it
            unsure.push(name);
            match read_off(s, &Rect { x: n.rect.0, y: n.rect.1, w: n.rect.2, h: n.rect.3 }, value) {
                Some(v) => println!("{kind} {name:?} shows {v:?} on the picture; the app does not report it"),
                None => println!("{kind} {name:?} was set, but does not say to what"),
            }
        } else { println!("{kind} {name:?} = {shown:?}{}", if more { "   holds more than was asked for" } else if fits { "" } else { "   NOT what was asked for" }) }
        right &= fits;
    }
    right
}

/// The words in this part of the screen, when they are what is looked for: letters read off a picture are no proof of anything else.
fn read_off(s: &X, at: &Rect, value: &str) -> Option<String> {
    if !ocr::installed() { return None }
    let bare = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let (_, pic) = s.picture(*at, None).ok()?;
    ocr::read(&pic, "eng").ok()?.iter().map(|l| ocr::joined(l)).find(|l| !bare(value).is_empty() && bare(l) == bare(value)).map(|_| value.to_string())
}

/// Whether the app reports no fields with names, so that they are found on the picture.
fn by_sight(nodes: &[a11y::Node]) -> bool { !nodes.iter().any(|n| matches!(n.role.as_str(), "text" | "entry") && !n.name.is_empty()) }

/// The fields of this name: a field itself, or the label it goes by. A part of a field that has the field's name too, such as the
/// button that opens a list, is not another one.
fn field<'a>(nodes: &'a [a11y::Node], name: &str) -> Vec<&'a a11y::Node> {
    let bare = |t: &str| t.trim().trim_end_matches(':').replace('_', "").to_lowercase();
    let inside = |i: &a11y::Node, o: &a11y::Node| i.rect.0 >= o.rect.0 && i.rect.1 >= o.rect.1 && i.rect.0 + i.rect.2 <= o.rect.0 + o.rect.2 && i.rect.1 + i.rect.3 <= o.rect.1 + o.rect.3;
    let in_part = name.contains('…') && !nodes.iter().any(|n| bare(&n.name) == bare(name));
    let all: Vec<&a11y::Node> = nodes.iter().filter(|n| if in_part { brief::means(name, &n.name) } else { bare(&n.name) == bare(name) }).filter(|n| kind_of(&n.role).is_some_and(|k| !matches!(k, "btn" | "row" | "item" | "menu" | "tab" | "link")) && n.rect.2 > 1).collect();
    // what holds another comes before it in the list
    all.iter().enumerate().filter(|(i, n)| !all[..*i].iter().any(|o| inside(n, o))).map(|(_, n)| *n).collect()
}

/// Puts the glow on before anything is moved or written. True when that took a while: the window may look different by now.
fn warned() -> R<bool> {
    let start = std::time::Instant::now();
    glow::acquire()?;
    Ok(start.elapsed().as_millis() > 200)
}

/// So long a list may take to come and to tell what it offers: some fetch it first, and a busy computer takes longer for everything.
const LIST_MS: u128 = 5000;
/// Opens a list and clicks the value in it, and nowhere else: a button of that name in the window is not meant. When the list does
/// not have it, the list is closed again, so that the next step finds the window as it was, and what it offers is told.
fn pick(s: &X, w: u32, name: &str, value: &str, to: &[(&str, &str)]) -> R<()> {
    let before = s.menus_of(w);
    let known: std::collections::HashSet<_> = access(s, w).map(|(_, n)| n.iter().map(|n| n.obj).collect()).unwrap_or_default();
    let opened = || s.menus_of(w).into_iter().filter(|m| !before.contains(m)).collect::<Vec<u32>>();
    let area = |m: &u32| s.content(*m).ok();
    let gone = || { for _ in 0..20 { if opened().is_empty() { return true } sleep(50) } false };
    go(&command("click", w, to))?;
    // the way of the pointer is not the app's time
    let start = std::time::Instant::now();
    let same = |t: &str| crate::short_name(t) == crate::short_name(value);
    let (mut open, mut offers): (Vec<u32>, Vec<(String, i32, i32)>) = (vec![], vec![]);
    let mut seen: Option<usize> = None;
    sleep(700); // GTK drops a click on a menu that has just opened
    while start.elapsed().as_millis() < LIST_MS {
        let was = open.len();
        open = opened();
        if was == 0 && !open.is_empty() && start.elapsed().as_millis() > 1000 { sleep(700); }
        // where they are drawn: some toolkits leave out the shadow round a list
        let mut nodes: Vec<a11y::Node> = access_drawn(s, w).map(|(_, n)| n).unwrap_or_default();
        for m in &open { if let Ok((ax, own)) = access_drawn(s, *m) { nodes.extend(own); nodes.extend(hidden_too(s, *m, &ax)) } }
        let mut met = known.clone();
        offers = nodes.iter().filter(|n| !n.name.trim().is_empty() && !matches!(n.role.as_str(), "frame" | "window" | "combo box") && met.insert(n.obj))
            .map(|n| (n.name.trim().to_string(), n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2)).collect();
        if offers.iter().any(|o| same(&o.0)) { break }
        // open, and it offers the same as at the last look: that is all there is. One that reports nothing gets a little longer
        if !open.is_empty() && seen == Some(offers.len()) && (!offers.is_empty() || start.elapsed().as_millis() > 1500) { break }
        seen = (!open.is_empty()).then_some(offers.len());
        sleep(250);
    }
    // a list that reports nothing is read off the picture
    let read = offers.is_empty() && ocr::installed();
    if read { for m in &open {
        let Some((at, pic)) = area(m).and_then(|c| s.picture(c, None).ok()) else { continue };
        for l in &ocr::read(&pic, "eng")? { let r = ocr::around(l); offers.push((ocr::joined(l).trim().to_string(), at.x + r.x + r.w / 2, at.y + r.y + r.h / 2)) }
    } }
    let letters = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    if read { offers.sort_by_key(|o| o.2) }
    if let Some((_, x, y)) = offers.iter().find(|o| if read { !letters(value).is_empty() && letters(&o.0) == letters(value) } else { same(&o.0) }) {
        let shows = if open.is_empty() { s.content(w)?.has(*x, *y) } else { open.iter().filter_map(area).any(|c| c.has(*x, *y)) };
        if shows { go(&command("click", w, &[("x", &x.to_string()), ("y", &y.to_string())]))? }
        // further down in a long list: brought into view first
        else { go(&command("click", *open.first().unwrap_or(&w), &[("match", value), ("nth", "1")]))? }
        gone();
        return Ok(());
    }
    // only when a list is open for certain: escape would close the form instead
    let closed = !open.is_empty() && { let _ = go(&command("key", w, &[("keys", "escape")])); gone() };
    let mut names: Vec<String> = vec![];
    for o in &offers { let o = format!("{:?}", o.0); if !names.contains(&o) { names.push(o) } }
    let e = Fail::new("NO_SUCH_CHOICE", format!("the list {name:?} was opened and shows no {value:?}{}", if closed { "; it is closed again" } else { "" }));
    let e = if names.is_empty() { e.found("what it offers could not be read") } else { e.found(format!("it offers{}: {}{}", if read { ", as read off the picture" } else { "" }, brief::list(&names, 20, ", "), "")) };
    Err(if closed { e.next(if names.is_empty() { format!("open it with a click and look with `hand shot --id {w}`") } else { "use one of those, as it is written there".into() }) }
        else { e.next(format!("the list may still be open: look with `hand shot --id {w}`")) })
}

/// Writes one field. False when what came of it could not be seen; a field the app reports is read back at the end.
fn one(s: &X, w: u32, name: &str, value: &str) -> R<bool> {
    refuse_name(s, w, name)?;
    if let Ok((ax, mut nodes)) = access_drawn(s, w) {
        if let Some(n) = field(&nodes, name).first() { refuse_box(&ax, n)? }
        // out of view: looked for among what is scrolled away, and brought in, so that it is written where it can be seen
        // what shows may hold no field with a name at all, while the one that is asked for has one
        if !field(&nodes, name).first().is_some_and(|n| s.content(w).is_ok_and(|c| c.has(n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2))) {
            let mut all = hidden_too(s, w, &ax);
            if let [n] = field(&all, name)[..] {
                refuse_box(&ax, n)?;
                if warned()? { all = hidden_too(s, w, &ax) }
                if let [n] = field(&all, name)[..] { if follow::bring(s, w, &ax, n)?.is_some() { nodes = access_drawn(s, w)?.1 } }
            }
        } else if !by_sight(&nodes) && warned()? { nodes = access_drawn(s, w)?.1 }
        let fields = field(&nodes, name);
        if fields.len() > 1 { return Err(Fail::new("AMBIGUOUS_CONTROL", format!("{} fields are named {name:?}", fields.len())).next("write that one with `set --match --nth`")) }
        if let Some(n) = fields.first() {
            let (role, exact) = (n.role.clone(), n.name.clone());
            let by = [("match", exact.as_str()), ("role", role.as_str())];
            // in sight: its point is known, and need not be looked up again. What covers it is still noticed
            let middle = (n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2);
            let (x, y) = crate::spot_on(&ax, n, |x, y| s.content(w).is_ok_and(|c| c.has(x, y)));
            let seen = s.content(w).is_ok_and(|c| c.has(x, y)) && ax.has_state(n.obj, a11y::SENSITIVE);
            // what lies over it, or moves it, on the way there is noticed as well; one that is covered goes the long way, which waits a little and says by what
            crate::aim::forget();
            let free = match (seen, nodes.first().map(|n| n.obj), a11y::A11y::load()) {
                (true, Some(root), Ok(again)) => crate::quietly(|| crate::aim::at(again, root, (*n).clone(), (x, y), middle, true, &crate::aim::drawn(&ax, &nodes))).ok(),
                _ => Some((x, y)),
            };
            let (seen, (x, y)) = (seen && free.is_some(), free.unwrap_or((x, y)));
            let (px, py) = (x.to_string(), y.to_string());
            let point = [("x", px.as_str()), ("y", py.as_str())];
            let to: &[(&str, &str)] = if seen { &point } else { &by };
            // the person may be here just now: what they do is waited for, and may be in this very field
            if glow::acquire().is_ok() { mine(name, value)? }
            match kind_of(&role).unwrap_or("") {
                "check" | "toggle" | "radio" => {
                    let want = match value.trim().to_lowercase().as_str() { "on" | "yes" | "true" | "1" => "on", "off" | "no" | "false" | "0" => "off", _ => return Err(Fail::new("BAD_FIELD", format!("{name:?} is a {role}: it takes on or off, not {value:?}"))) };
                    if ax.has_state(n.obj, a11y::CHECKED) == (want == "on") { return Ok(true) }
                    go(&command("click", w, &[&by[..], &[("want", want)]].concat()))?
                }
                "combo" if ax.settable(n).is_none() || !ax.has_state(n.obj, a11y::EDITABLE) => {
                    let waited = crate::turn::waited();
                    match pick(s, w, name, value, to) {
                        // a press of the person's closed the list
                        Err(e) if e.code != "PERSON_BUSY" && (crate::turn::theirs() || crate::turn::waited() != waited) => {
                            crate::turn::give_way()?;
                            mine(name, value)?;
                            s.focus(w)?;
                            // still open from the first time, a click would only close it
                            if !s.menus_of(w).is_empty() { go(&command("key", w, &[("keys", "escape")]))?; sleep(200); }
                            pick(s, w, name, value, to)?
                        }
                        r => r?,
                    }
                }
                // a field in a web page takes no value from outside: click it, select what is there and type, as a person does
                _ if ax.settable(n).is_none() => {
                    if !ax.has_state(n.obj, a11y::SENSITIVE) || !ax.has_state(n.obj, a11y::EDITABLE) { return Err(Fail::new("CONTROL_DISABLED", format!("{exact:?} cannot be written in")).next("fill in or select whatever it depends on first")) }
                    follow::show(s, w, &ax, n)?;
                    // what is right already is left alone: written over with the same, nobody could tell that anything had arrived
                    if value.is_empty() || ax.field_text(n.obj).is_none_or(|t| t != value) { typed(s, w, to, value, &by)? }
                }
                // in the open, as a person does it, where the field takes that; else, and for what it makes of it, its value is set
                _ if follow::calm() && ax.settable(n) == Some(true) && !matches!(role.as_str(), "spin button" | "slider") && ax.has_state(n.obj, a11y::EDITABLE) && ax.has_state(n.obj, a11y::SENSITIVE) => {
                    follow::show(s, w, &ax, n)?;
                    match typed(s, w, to, value, &by) {
                        Ok(()) if ax.field_text(n.obj).is_some_and(|t| t == value) => {}
                        // the person has the mouse, the keyboard or another window: it is not ours to go on
                        Err(e) if matches!(e.code, "POINTER_MOVED" | "FIELD_CHANGED" | "FIELD_CHANGED_MIDSEND" | "FOCUS_LOST_MIDSEND" | "KEYBOARD_CHANGED_MIDSEND" | "PASSWORD_FIELD") || e.code == THEIRS => return Err(e),
                        // a part of ours stands in what they wrote: that is said, not only that theirs was kept
                        Err(e) if e.code == "INTERRUPTED_MIDSEND" && mine(name, value).is_err() => return Err(e),
                        _ => go(&command("set", w, &[&by[..], &[("value", value)]].concat()))?,
                    }
                }
                k => match go(&command("set", w, &[&by[..], &[("value", value)]].concat())) {
                    // a number field in a web page says that it takes a value, and does not: then as a person does it
                    Err(e) if e.code == "VALUE_NOT_SET" && k == "spin" => { follow::show(s, w, &ax, n)?; typed(s, w, to, value, &by)? }
                    r => r?,
                },
            }
            return Ok(true);
        }
        if !by_sight(&nodes) {
            let there: Vec<String> = nodes.iter().filter(|n| matches!(kind_of(&n.role), Some("input" | "check" | "combo" | "spin" | "slider" | "radio" | "toggle")) && !n.name.is_empty()).map(|n| format!("{:?}", brief::name(&n.name, 50))).collect();
            let f = Fail::new("CONTROL_NOT_FOUND", format!("no field is named {name:?}"));
            if let Some(d) = crate::aim::in_the_way(&ax, &nodes) { return Err(f.found(d).next("deal with that dialog first, then send this command again")) }
            return Err(f.found(format!("fields here: {}", brief::list(&there, 20, ", "))));
        }
    }
    by_picture(s, w, name, value)
}

/// Clicks a field, selects what is there and writes over it.
fn typed(s: &X, w: u32, to: &[(&str, &str)], value: &str, by: &[(&str, &str)]) -> R<()> {
    let waited = crate::turn::waited();
    for _ in 0..5 { match typed_once(s, w, to, value, by) {
        // they were in another field between the click and the letters: nothing was sent, so it begins again
        Err(e) if e.code == ELSEWHERE => {}
        // the person came between the click and the letters: what they pressed took the cursor out of the field, and it is chosen again
        Err(e) if matches!(e.code, "INTERRUPTED_MIDSEND" | "KEYS_INTERRUPTED" | "FIELD_CHANGED") && crate::turn::waited() != waited && holds_none_of_theirs(s, w, value) => return typed_once(s, w, to, value, by),
        r => return r,
    } }
    Err(Fail::new("PERSON_BUSY", "the person came back to this window each time, so the field was left alone").next("ask in the chat when it suits them"))
}
/// Whether the field in use holds nothing of the person's: it is empty, or has a part of what is being written.
fn holds_none_of_theirs(s: &X, w: u32, value: &str) -> bool {
    let Ok((ax, nodes)) = access_drawn(s, w) else { return false };
    nodes.iter().filter(|n| ax.has_state(n.obj, a11y::FOCUSED)).filter_map(|n| ax.field_text(n.obj)).all(|t| part_of(&t, value))
}
fn typed_once(s: &X, w: u32, to: &[(&str, &str)], value: &str, by: &[(&str, &str)]) -> R<()> {
    match go(&command("click", w, to)) { Err(e) if e.code == "CONTROL_MOVING" => { sleep(200); go(&command("click", w, by))? } r => r? }
    let clicked = crate::turn::waited();
    follow::rest(120);
    // the click may have gone to something else, whose text is not to be written over
    if s.active() != w { return Err(Fail::new("NOT_FOCUSED", "the click did not bring the window to the front")) }
    if let Some((_, name)) = by.first() { mine(name, value)? }
    // it holds nearly that already: only the words that differ are written over
    if let Some((ax, n, held)) = crate::focused_field(s, w)?.filter(|f| f.0.own_text(&f.1).as_ref() == Some(&f.2)) { if let Some(all) = crate::edit::worth(&held, value) {
        match crate::edit::make(s, w, ax, n.clone(), n, &held, &all) { Err(e) if matches!(e.code, "NOT_SELECTED" | "ONE_LINE_FIELD" | "NOT_VERIFIED") => {} r => return r }
    } }
    let clicked = clicked.as_millis().to_string();
    let after = ("waited", clicked.as_str());
    go(&command("key", w, &[("keys", "ctrl+a"), after]))?;
    if value.is_empty() { go(&command("key", w, &[("keys", "delete"), after])) }
    else { go(&command("type", w, &[("text", value), ("into", "field"), after])) }
}

/// The box that belongs to a label: the nearest one to its right in the same row, or else right below it.
fn box_of<'a>(label: &Rect, boxes: impl Iterator<Item = &'a Rect>) -> Option<Rect> {
    let middle = label.y + label.h / 2;
    let right = |b: &Rect| (b.x + 2 >= label.x + label.w && b.y <= middle && middle <= b.y + b.h).then(|| b.x - label.x - label.w);
    let below = |b: &Rect| (b.y + 2 >= label.y + label.h && b.y - label.y - label.h <= label.h * 3 && b.x < label.x + label.w && label.x < b.x + b.w).then(|| 1000 + b.y - label.y);
    boxes.filter(|b| b.w > label.h * 2 && b.h >= label.h && b.h <= label.h * 5 + 20).filter_map(|b| Some((right(b).or_else(|| below(b))?, *b))).min_by_key(|p| p.0).map(|p| p.1)
}

/// The names of the fields a picture shows: words with a long box beside or below them.
pub fn fields_seen(things: &[look::Thing]) -> Vec<String> {
    let long: Vec<Rect> = things.iter().filter(|t| t.kind == "box" && t.area.w > t.area.h * 5).map(|t| t.area).collect();
    let mut taken: Vec<Rect> = vec![];
    let mut names = vec![];
    for t in things.iter().filter(|t| matches!(t.kind.as_str(), "words" | "label") && t.name.chars().filter(|c| c.is_alphabetic()).count() >= 3 && t.name.chars().count() <= 40 && refuse_secret(&t.name).is_ok()) {
        // words in a box are what it holds
        if long.iter().any(|b| b.has(t.area.x + t.area.w / 2, t.area.y + t.area.h / 2)) { continue }
        if let Some(b) = box_of(&t.area, long.iter()) { if !taken.contains(&b) { taken.push(b); names.push(t.name.trim_end_matches([':', '*', ' ']).to_string()) } }
    }
    names
}

/// A box of the window that is not ours to write in: one for passwords, or one whose name says so. A long text may be about anything.
pub fn refuse_box(ax: &crate::a11y::A11y, n: &a11y::Node) -> R<()> {
    if n.role == "password text" { return Err(Fail::new("PASSWORD_FIELD", format!("{} is a password box, and this tool does not write passwords", if n.name.trim().is_empty() { "this".into() } else { format!("{:?}", n.name.trim()) })).next("ask the user to type it")) }
    if ax.has_state(n.obj, a11y::MULTI_LINE) { return Ok(()) }
    if ax.field_text(n.obj).is_some_and(|t| hides(&t)) { return Err(hidden_box()) }
    refuse_secret(&n.name)
}

/// The same by the name alone, before the box is looked for. Only a box the app reports as one for a long text may be called so.
fn refuse_name(s: &X, w: u32, name: &str) -> R<()> {
    let Err(no) = refuse_secret(name) else { return Ok(()) };
    let long = access_drawn(s, w).is_ok_and(|(ax, nodes)| {
        let meant = field(&nodes, name);
        let all = if meant.is_empty() { hidden_too(s, w, &ax) } else { vec![] };
        let meant = if meant.is_empty() { field(&all, name) } else { meant };
        !meant.is_empty() && meant.iter().all(|n| n.role != "password text" && ax.has_state(n.obj, a11y::MULTI_LINE))
    });
    if long { Ok(()) } else { Err(no) }
}

/// Dots instead of letters: a box that does not show what is in it, though the app calls it an ordinary field.
pub fn hides(text: &str) -> bool { let mut c = text.trim().chars(); c.next().is_some_and(|f| "•●∙⚫*".contains(f) && c.all(|o| o == f)) }
pub fn hidden_box() -> Fail { Fail::new("PASSWORD_FIELD", "the field does not show what is in it, as a password box does, and this tool does not write passwords").next("ask the user to type it") }

/// Whatever the app says a field is, its name may tell that it is not ours to write.
pub fn refuse_secret(name: &str) -> R<()> {
    if !names_secret(name) { return Ok(()) }
    Err(Fail::new("PASSWORD_FIELD", "this tool does not write passwords, card numbers or one-time codes").next("ask the user to type it"))
}

/// Whether a name or a sentence is about a password, a card number or a one-time code. The one place that knows such words.
pub fn names_secret(text: &str) -> bool {
    // "Card-number", "card_number" and "CardNumber" are one name; the short ones only count as a word of their own
    let mut spaced = String::new();
    let mut last = ' ';
    for c in text.chars() { if c.is_uppercase() && last.is_lowercase() { spaced.push(' ') } spaced.push(if c.is_alphanumeric() { c } else { ' ' }); last = c; }
    let spaced = spaced.to_lowercase();
    // "smscode" is "sms code"; a postcode or barcode stays one word
    let words: Vec<&str> = spaced.split_whitespace().flat_map(|w| match w.strip_suffix("codes").or(w.strip_suffix("code")) {
        Some(what) if OPENED.contains(&what) || BROUGHT.contains(&what) || ["pin", "otp", "totp"].contains(&what) => vec![what, "code"],
        _ => vec![w],
    }).collect();
    let joined = words.concat();
    // a season pass is none
    joined == "pass" || words.iter().any(|t| ["pin", "passwd", "pwd", "cvv", "cvc", "csc", "secret", "token", "otp", "totp", "iban", "sandi", "senha"].contains(t))
        || ["password", "passwort", "kennwort", "passcode", "passphrase", "seedphrase", "recoveryphrase", "contraseña", "motdepasse", "wachtwoord", "cardnumber", "cardno", "creditcard", "debitcard", "accountnumber", "apikey", "onetimepass", "securitycode", "katasandi",
            "einmalcode", "sicherheitscode", "bestätigungscode", "пароль", "密码", "パスワード", "暗証番号", "認証コード", "验证码", "비밀번호"].iter().any(|p| joined.contains(p))
        || (0..words.len()).any(|i| one_time(&words, i) || on_a_card(&words, i))
}

/// What a one-time code opens, or what it is for.
const OPENED: &[&str] = &["login", "signin", "security", "access", "auth", "authentication", "authorization", "authorisation", "confirmation", "verification", "unlock", "backup", "recovery", "reset", "bank", "email", "mail", "temporary",
    "onetime", "twofactor", "twostep"];
/// What brings it.
const BROUGHT: &[&str] = &["sms", "texted", "2fa", "mfa", "tfa", "authenticator"];

/// A code is told by how it is described, as nobody can list its names: where it came from, or what it opens.
fn one_time(words: &[&str], i: usize) -> bool {
    if !["code", "codes", "kode", "código", "codigo", "codice"].contains(&words[i]) { return false }
    let before = i.checked_sub(1).map_or("", |b| words[b]);
    if ["zip", "postal", "post", "source", "country", "area", "error", "exit", "status", "promo", "discount", "coupon", "voucher", "qr", "bar", "product", "color", "colour", "booking", "language", "course"].contains(&before) { return false }
    let two = i.checked_sub(2).map_or(String::new(), |b| words[b].to_string() + before);
    let after = &words[i + 1..words.len().min(i + 9)];
    // "código de verificación", "kode masuk"
    let next = after.iter().find(|w| !["de", "di", "du", "da", "d"].contains(w)).copied().unwrap_or_default();
    words.iter().any(|w| BROUGHT.contains(w) || ["digit", "digits"].contains(w))
        || OPENED.contains(&before)
        || ["signin", "login", "onetime", "twofactor", "twostep"].contains(&two.as_str())
        || ["verif", "vérif", "segur", "sécur", "sicur", "keamanan", "confirm", "conferm", "konfirmasi", "acces", "akses", "accès", "masuk", "cadangan"].iter().any(|s| next.starts_with(s))
        || after.iter().any(|w| ["sent", "received", "emailed", "mailed", "dikirim", "diterima"].contains(w))
        || after.windows(2).enumerate().any(|(k, w)| ["from", "by", "via"].contains(&w[0]) && after[k + 1..].iter().take(3).any(|w| ["email", "mail", "text", "message", "phone", "inbox", "bank"].contains(w)))
}

/// "the long number on your card"
fn on_a_card(words: &[&str], i: usize) -> bool {
    words[i] == "number" && !i.checked_sub(1).is_some_and(|b| ["phone", "telephone", "mobile", "house", "street", "fax"].contains(&words[b]))
        && words.get(i + 1).is_some_and(|w| ["on", "from", "of"].contains(w)) && words[i + 1..].iter().take(7).any(|w| *w == "card")
}

/// The small square or circle in front of the words of a check box.
fn mark_of(label: &Rect, things: &[look::Thing]) -> Option<Rect> {
    let middle = label.y + label.h / 2;
    // the words may have been read with their box as a letter in front of them
    things.iter().map(|t| t.area).filter(|a| a.w <= label.h * 2 && a.h <= label.h * 2 && a.w * 3 >= a.h * 2 && a.h * 3 >= a.w * 2 && a.h * 2 >= label.h && (a.y + a.h / 2 - middle).abs() <= label.h / 2 && a.x + a.w <= label.x + label.h && label.x - a.x - a.w <= label.h * 2)
        .max_by_key(|a| a.x)
}

fn tick(s: &X, w: u32, name: &str, want: bool, b: &Rect, v: &crate::View) -> R<bool> {
    let word = |on: bool| if on { "on" } else { "off" };
    if spots::ticked(&v.pic, b) != want {
        let at = follow::spot_in(&Rect { x: v.at.x + b.x, y: v.at.y + b.y, w: b.w, h: b.h }, (0, 0), |_, _| true);
        go(&command("click", w, &[("x", &at.0.to_string()), ("y", &at.1.to_string())]))?;
        sleep(350);
        let c = Rect { x: v.at.x, y: v.at.y, w: v.pic.width() as i32, h: v.pic.height() as i32 };
        let (_, pic) = s.picture(c, None)?;
        if spots::ticked(&pic, b) != want { return Err(Fail::new("NOT_FILLED", format!("{name:?} was clicked and does not look {}", word(want))).next("look with `shot`")) }
    }
    println!("check {name:?} looks {}", word(want));
    Ok(true)
}

/// A list that opens: the value is clicked where it can be read now and could not before.
fn choose(s: &X, w: u32, name: &str, value: &str, field: &Rect, v: &crate::View) -> R<bool> {
    let bare = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    // as it is on the screen, with a list that is a window of its own over it
    let read = |r: Rect| -> R<(Rect, image::RgbImage, Vec<Rect>)> {
        let (at, pic) = s.picture(r, None)?;
        let hits = ocr::read(&pic, "eng")?.iter().filter(|l| bare(&ocr::joined(l)) == bare(value)).map(|l| ocr::around(l)).collect();
        Ok((at, pic, hits))
    };
    let own = Rect { x: v.at.x + field.x, y: v.at.y + field.y, w: field.w - field.h, h: field.h };
    if !read(own)?.2.is_empty() { println!("combo {name:?} reads {value:?}, as it was"); return Ok(true) }
    let (sw, sh) = s.screen_size();
    let (up, down) = ((own.y - 500).max(0), (own.y + own.h + 700).min(sh));
    let near = Rect { x: own.x.max(0), y: up, w: (field.w + 40).min(sw - own.x.max(0)), h: down - up };
    let (_, closed, _) = read(near)?;
    let (x, y) = follow::spot_in(&own, (0, 0), |_, _| true);
    go(&command("click", w, &[("x", &x.to_string()), ("y", &y.to_string())]))?;
    sleep(500);
    let (at, open, hits) = read(near)?;
    let changed = |r: &Rect| (r.y..r.y + r.h).step_by(2).any(|y| (r.x..r.x + r.w).step_by(2).any(|x| { let (p, q) = (closed.get_pixel(x as u32, y as u32).0, open.get_pixel(x as u32, y as u32).0); p.iter().zip(q).any(|(p, q)| p.abs_diff(q) > 40) }));
    let fresh: Vec<&Rect> = hits.iter().filter(|r| changed(r)).collect();
    let [one] = fresh[..] else {
        let _ = go(&command("key", w, &[("keys", "escape")]));
        return Err(Fail::new("CONTROL_NOT_FOUND", format!("the list of {name:?} was opened, and {value:?} was read {} times in it", fresh.len())).next("open it with a click and look with `shot`; a long list may have to be scrolled"));
    };
    let (x, y) = follow::spot_in(&Rect { x: at.x + one.x, y: at.y + one.y, w: one.w, h: one.h }, (0, 0), |_, _| true);
    go(&command("click", w, &[("x", &x.to_string()), ("y", &y.to_string())]))?;
    sleep(400);
    let sure = !read(own)?.2.is_empty();
    if !sure { println!("combo {name:?}: {value:?} was clicked in its list, but could not be read back: check with `shot`") } else { println!("combo {name:?} reads {value:?}") }
    Ok(sure)
}

/// Whether nothing came into a field between two pictures of it: they are the same, but for a cursor and the frame around it.
fn untouched(before: &image::RgbImage, after: &image::RgbImage) -> bool {
    if before.dimensions() != after.dimensions() { return false }
    let (w, h) = before.dimensions();
    let edge = (h / 6).max(4);
    let changed = (edge..w.saturating_sub(edge)).filter(|&x| (edge..h.saturating_sub(edge)).any(|y| before.get_pixel(x, y).0.iter().zip(after.get_pixel(x, y).0).any(|(p, q)| p.abs_diff(q) > 40))).count();
    changed <= 2 + h as usize / 40
}

fn by_picture(s: &X, w: u32, name: &str, value: &str) -> R<bool> {
    if !ocr::installed() { return Err(Fail::new("CONTROL_NOT_FOUND", format!("the app reports no field named {name:?}, and without tesseract its picture cannot be read"))) }
    let v = view_of(s, w, true)?;
    let bare = |t: &str| t.trim().trim_end_matches([':', '*', ' ']).to_lowercase();
    // the square of a check box is often read as a letter or two in front of its words
    let is = |t: &str| bare(t) == bare(name) || bare(t).split_once(' ').is_some_and(|(sign, rest)| sign.chars().count() <= 2 && rest == bare(name));
    let labels: Vec<&look::Thing> = v.things.iter().filter(|t| is(&t.name)).collect();
    let [label] = labels[..] else { return Err(Fail::new("CONTROL_NOT_FOUND", format!("{:?} is written {} times in the window", name, labels.len())).next(format!("click the field by its number from `look --id {w} --marks`, then `type`"))) };
    let field = box_of(&label.area, v.things.iter().filter(|t| t.kind == "box" || t.kind == "input").map(|t| &t.area))
        // several lines high: nothing is listed for it, as it looks like any empty place
        .or_else(|| {
            let l = label.area;
            let all = spots::panels(&v.pic, spots::unit(&v.pic));
            let beside = all.iter().filter(|p| p.x + 2 >= l.x + l.w && p.x - l.x - l.w <= l.h * 8 && p.y <= l.y + l.h / 2 && p.y + p.h >= l.y + l.h / 2).min_by_key(|p| p.x);
            beside.or_else(|| all.iter().filter(|p| p.x <= l.x + l.w / 2 && p.x + p.w >= l.x + l.w / 2 && p.y + 2 >= l.y + l.h && p.y - l.y - l.h <= l.h * 2).min_by_key(|p| p.y)).copied()
        });
    let switch = matches!(value.trim().to_lowercase().as_str(), "on" | "off" | "yes" | "no" | "true" | "false");
    if switch { if let Some(b) = mark_of(&label.area, &v.things).or_else(|| spots::mark_before(&v.pic, &label.area)) { return tick(s, w, name, matches!(value.trim().to_lowercase().as_str(), "on" | "yes" | "true"), &b, &v) } }
    let field = field.ok_or_else(|| Fail::new("CONTROL_NOT_FOUND", format!("no field was seen beside or below {name:?}")).next(format!("click the field by its number from `look --id {w} --marks`, then `type`")))?;
    // a cursor right behind the words in a field cuts it in two for the eye: what stands on the same ground just before it is a part of it
    let ground = |x: i32, y: i32| (x >= 0 && y >= 0 && x < v.pic.width() as i32 && y < v.pic.height() as i32).then(|| v.pic.get_pixel(x as u32, y as u32).0);
    let mut field = field;
    if let Some(t) = v.things.iter().filter(|t| t.kind == "words" && !std::ptr::eq(*t, label)).map(|t| t.area)
        .find(|t| t.x > label.area.x + label.area.w && t.x < field.x && field.x - t.x - t.w <= field.h / 2 && t.y + t.h / 2 > field.y && t.y + t.h / 2 < field.y + field.h) {
        let same = match (ground(t.x + t.w / 2, field.y + 3), ground(field.x + field.w - 6, field.y + 3)) { (Some(p), Some(q)) => p.iter().zip(q).all(|(p, q)| p.abs_diff(q) <= 8), _ => false };
        if same { field.w += field.x - t.x + 4; field.x = t.x - 4; }
    }
    // a small arrow at its right end: a list to choose from
    let end = field.x + field.w;
    let arrow = field.h <= 4 * label.area.h && v.things.iter().filter(|t| t.name.is_empty()).map(|t| &t.area).any(|a| a.w <= field.h && a.h <= field.h + 6 && (a.y + a.h / 2 - field.y - field.h / 2).abs() <= field.h / 5
        // in the field, or on a button of its own right beside it, where a drawing as high as wide would be a search or a calendar
        && if a.x + a.w <= end + 2 { a.x > end - 2 * field.h && a.w * 4 >= a.h } else { let d = spots::drawing(&v.pic, a); a.x < end + field.h && d.w * 10 >= d.h * 12 });
    if arrow { return choose(s, w, name, value, &field, &v) }
    let at = follow::spot_in(&Rect { x: v.at.x + field.x, y: v.at.y + field.y, w: field.w, h: field.h }, (0, 0), |_, _| true);
    let before = s.picture(Rect { x: v.at.x + field.x - 4, y: v.at.y + field.y - 4, w: field.w + 8, h: field.h + 8 }, None)?.1;
    go(&command("click", w, &[("x", &at.0.to_string()), ("y", &at.1.to_string())]))?;
    // all that is in it: ctrl+a goes to the start of the line in some toolkits, these do the same in all, for one line and for many
    go(&command("key", w, &[("keys", "ctrl+home home ctrl+shift+end shift+end")]))?;
    if value.is_empty() { go(&command("key", w, &[("keys", "delete")]))? } else { go(&command("type", w, &[("text", value)]))? }
    // read back off the picture
    let own = Rect { x: v.at.x + field.x - 4, y: v.at.y + field.y - 4, w: field.w + 8, h: field.h + 8 };
    let letters = |t: &str| t.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase).collect::<String>();
    let (mut pic, mut got) = (image::RgbImage::new(1, 1), String::new());
    for wait in [250, 600, 1200] {
        sleep(wait);
        pic = s.picture(own, None)?.1;
        got = ocr::read(&pic, "eng")?.iter().map(|l| ocr::joined(l)).collect::<Vec<_>>().join(" ");
        if value.trim().is_empty() || !untouched(&before, &pic) { break }
    }
    let sure = !letters(value).is_empty() && (letters(&got) == letters(value) || letters(&got).strip_prefix(&letters(value)).is_some_and(|more| more.len() <= 2 && value.len() > 3));
    // empty before and after: it takes no text. One that held something may have held just this, so there it proves nothing
    let empty = image::RgbImage::from_pixel(pic.width(), pic.height(), *pic.get_pixel(pic.width() / 2, pic.height() - (pic.height() / 6).max(4) - 1));
    if !sure && !value.trim().is_empty() && untouched(&before, &pic) && untouched(&empty, &pic) {
        return Err(Fail::new("NOT_FILLED", format!("{name:?} is as empty as before the typing")).next("it may be locked, or fill itself in: look with `shot`"));
    }
    println!("{name:?} {}", if sure { "reads as written".into() } else { format!("could not be read back surely (it looks like {got:?})") });
    Ok(sure)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_text_with_letters_missing_is_a_part_and_one_with_others_is_not() {
        assert!(part_of("osa Lind", "Rosa Lind") && part_of("", "x") && part_of("Rosa", "Rosa Lind"));
        assert!(!part_of("Rosa HALLO", "Rosa Lind") && !part_of("Lind Rosa", "Rosa Lind"));
    }
    #[test]
    fn secrets_are_known_however_they_are_written() {
        for n in ["Card number", "Card-number", "card_number", "CardNumber", "Credit card no.", "PIN", "Your PIN:", "New Password", "API key", "CVV2 / CVC", "One-time code", "Verification code", "Pass", "pass:", "pwd"] { assert!(refuse_secret(n).is_err(), "{n}") }
        for n in ["Name", "Season pass", "Passenger", "Pinned", "Postcard text", "Spinning", "Opinion", "Number of cards"] { assert!(refuse_secret(n).is_ok(), "{n}") }
    }
    #[test]
    fn a_one_time_code_is_known_by_how_it_is_described() {
        for t in ["Enter the code we sent you by SMS", "Your login code from the email", "Your 2FA code", "SMS code", "What is the 6-digit code?", "The code you received", "The code from the text message", "Sign-in code", "Backup codes",
            "Which code does your authenticator app show?", "The code from your bank", "Email code", "Two-factor code", "Kode yang dikirim ke HP", "Kode masuk", "Código de verificación", "Code de sécurité", "Sicherheitscode",
            "The long number on the front of your card", "Security code"] { assert!(names_secret(t), "{t}") }
        for t in ["Postal code", "Your zip code and email", "The discount code we sent you by email", "Which source code did you get from the bank?", "Error code", "Country code", "Which code shall I review first?", "What should the code do?",
            "Name, email and course code", "Phone number on the card", "Number of the house", "What shall the message say?", "A code name for the project"] { assert!(!names_secret(t), "{t}") }
    }
    #[test]
    fn a_secret_is_known_by_its_name_however_it_is_written() {
        // all that fields and recordings refused before there was one list, and codes run together
        for t in ["pin", "passwd", "pwd", "cvv", "cvc", "csc", "secret", "token", "otp", "iban", "pass", "password", "passwort", "passcode", "passphrase", "cardnumber", "cardno", "creditcard", "debitcard", "securitycode", "accountnumber", "apikey",
            "katasandi", "sandi", "card number", "kata sandi", "Kata Sandi", "SecurityCode", "security_code", "newpassword2", "mycardnumber", "cardsecuritycode",
            "smscode", "SMSCode", "logincode", "verificationcode", "onetimecode", "2facode", "otpcode", "backupcodes", "emailcode"] { assert!(names_secret(t), "{t}") }
        for t in ["postcode", "zipcode", "barcode", "qrcode", "discountcode", "countrycode", "sourcecode", "errorcode", "codes", "encode", "season pass", "shopping"] { assert!(!names_secret(t), "{t}") }
    }
    #[test]
    fn a_label_has_the_box_beside_it_or_else_below() {
        let r = |x, y, w, h| Rect { x, y, w, h };
        let boxes = [r(100, 10, 200, 26), r(320, 10, 200, 26), r(10, 90, 300, 26), r(10, 300, 300, 26)];
        assert_eq!(box_of(&r(10, 15, 60, 14), boxes.iter()), Some(boxes[0]));
        assert_eq!(box_of(&r(10, 70, 60, 14), boxes.iter()), Some(boxes[2]));
        assert_eq!(box_of(&r(10, 200, 60, 14), boxes.iter()), None);
    }
}
