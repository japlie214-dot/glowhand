//! Staying with the person after a job: how its windows and files stood when the computer became theirs is kept on this computer, and compared when they say
//! that it is the agent's turn again. The agent hears in words what is different and goes on from there. Meanwhile nothing is watched, and nothing asks a model.
//! Who did it is not known, only that it was their turn: an app may change something by itself, and the words say so.
use crate::a11y::{self, A11y, Node};
use crate::error::{Fail, R};
use crate::x::X;
use crate::{brief, edit, glow, hidden_too, holds_nothing_secret, kind_of, noticed, quietly, unseen};
use std::os::unix::fs::{DirBuilderExt, MetadataExt};
use std::path::{Path, PathBuf};

/// A copy is kept in memory, so not of everything.
const LARGEST: u64 = 24 << 20;
const TOGETHER: u64 = 64 << 20;
/// So many lines about one window or file say enough: the agent can look for itself.
const MOST: usize = 24;
const LATEST: usize = 8;
fn home() -> PathBuf { glow::dir().join("stay") }

/// Something with words in it, or that can be switched: what kind, its name, and what it holds.
#[derive(Clone, PartialEq, Debug)]
struct Item { kind: String, name: String, holds: String }
impl Item {
    fn line(&self) -> String { [&self.kind, &self.name, &self.holds].map(|t| t.replace('\\', "\\\\").replace('\n', "\\n").replace('\t', "\\t").replace('\r', "\\r")).join("\t") }
    fn read(l: &str) -> Option<Item> {
        let back = |t: &str| { let (mut out, mut c) = (String::new(), t.chars()); while let Some(k) = c.next() { out.push(if k == '\\' { match c.next() { Some('n') => '\n', Some('t') => '\t', Some('r') => '\r', o => o.unwrap_or('\\') } } else { k }) } out };
        let mut p = l.split('\t').map(back);
        Some(Item { kind: p.next()?, name: p.next()?, holds: p.next()? })
    }
}

/// All that a window tells of itself in words, also what is scrolled out of sight.
fn items(s: &X, w: u32) -> Vec<Item> {
    quietly(|| { let Ok(ax) = A11y::load() else { return vec![] }; let nodes = hidden_too(s, w, &ax); of(&ax, &nodes) })
}
fn of(ax: &A11y, nodes: &[Node]) -> Vec<Item> {
    let clean = |t: String| t.replace('\u{fffc}', "").trim().to_string();
    let mut all: Vec<Item> = vec![];
    for (i, n) in nodes.iter().enumerate() {
        if !holds_nothing_secret(ax, n) { continue }
        let name = clean(n.name.clone());
        let one = if let Some(kind) = kind_of(&n.role) {
            let holds = noticed::holds(ax, n).unwrap_or_else(|| if kind == "input" { clean(ax.own_text(n).unwrap_or_default()) } else if kind == "tab" && ax.has_state(n.obj, a11y::SELECTED) { "in front".into() } else { String::new() });
            Item { kind: kind.into(), name, holds }
        } else {
            let own = clean(ax.own_text(n).unwrap_or_default());
            let holds = if !own.is_empty() { own } else if nodes.get(i + 1).is_some_and(|m| m.depth > n.depth) { String::new() } else { name };
            Item { kind: "words".into(), name: String::new(), holds }
        };
        if one.name.is_empty() && one.holds.is_empty() { continue }
        // a paragraph and the words in it tell the same
        if one.kind == "words" && all.last().is_some_and(|l| l.holds == one.holds || l.name == one.holds) { continue }
        all.push(one);
    }
    all
}

/// Where two rows of things differ: each a piece that went and a piece that came in its place.
fn apart<T: PartialEq>(a: &[T], b: &[T]) -> Vec<(std::ops::Range<usize>, std::ops::Range<usize>)> {
    let front = a.iter().zip(b).take_while(|(x, y)| x == y).count();
    let back = a[front..].iter().rev().zip(b[front..].iter().rev()).take_while(|(x, y)| x == y).count();
    let (am, bm) = (&a[front..a.len() - back], &b[front..b.len() - back]);
    if am.is_empty() && bm.is_empty() { return vec![] }
    if am.len() * bm.len() > 4_000_000 { return vec![(front..a.len() - back, front..b.len() - back)] }
    let w = bm.len() + 1;
    let mut best = vec![0u32; (am.len() + 1) * w];
    for i in (0..am.len()).rev() { for j in (0..bm.len()).rev() { best[i * w + j] = if am[i] == bm[j] { best[(i + 1) * w + j + 1] + 1 } else { best[(i + 1) * w + j].max(best[i * w + j + 1]) } } }
    let (mut out, mut i, mut j) = (vec![], 0, 0);
    while i < am.len() || j < bm.len() {
        if i < am.len() && j < bm.len() && am[i] == bm[j] { (i, j) = (i + 1, j + 1); continue }
        let (i0, j0) = (i, j);
        while (i < am.len() || j < bm.len()) && !(i < am.len() && j < bm.len() && am[i] == bm[j]) { if j >= bm.len() || i < am.len() && best[(i + 1) * w + j] >= best[i * w + j + 1] { i += 1 } else { j += 1 } }
        out.push((front + i0..front + i, front + j0..front + j));
    }
    out
}

/// What became of a text, in words: only the words that are other ones, where most of it stayed.
fn became(old: &str, new: &str) -> String {
    let show = |t: &str| format!("{:?}", brief::text(t, 160, None));
    match edit::worth(old, new) {
        Some(all) => edit::said(old, &all),
        None if old.is_empty() => format!("{} put in", show(new)),
        None if new.is_empty() => format!("{} taken out", show(old)),
        None => format!("{} -> {}", show(old), show(new)),
    }
}
fn called(i: &Item) -> String { if i.name.is_empty() { i.kind.clone() } else { format!("{} {:?}", i.kind, brief::name(&i.name, 60)) } }
fn whole(i: &Item) -> String { if i.holds.is_empty() { called(i) } else { format!("{} {:?}", called(i), brief::text(&i.holds, 160, None)) } }

/// What is different in a window, a line for each.
fn differences(old: &[Item], new: &[Item]) -> Vec<String> {
    let mut out = vec![];
    for (a, b) in apart(old, new) {
        let (mut gone, mut came): (Vec<&Item>, Vec<&Item>) = (old[a].iter().collect(), new[b].iter().collect());
        // the same field with something else in it; then what stands where another of its kind stood
        for alike in [(|x: &Item, y: &Item| x.kind == y.kind && x.name == y.name && !x.name.is_empty()) as fn(&Item, &Item) -> bool, |x, y| x.kind == y.kind && x.name == y.name && edit::worth(&x.holds, &y.holds).is_some(), |x, y| x.kind == "input" && y.kind == "input" && x.name == y.name] {
            let mut i = 0;
            while i < gone.len() {
                let Some(j) = came.iter().position(|y| alike(gone[i], y)) else { i += 1; continue };
                let (x, y) = (gone.remove(i), came.remove(j));
                let short = |t: &str| !t.contains(' ') && t.len() < 24 && !t.is_empty();
                if x.holds != y.holds { out.push(format!("{}: {}", called(x), if short(&x.holds) && short(&y.holds) { format!("{:?} -> {:?}", x.holds, y.holds) } else { became(&x.holds, &y.holds) })) }
            }
        }
        // moved, not changed
        gone.retain(|x| if let Some(j) = came.iter().position(|y| y == x) { came.remove(j); false } else { true });
        out.extend(gone.iter().map(|x| format!("gone: {}", whole(x))));
        out.extend(came.iter().map(|y| format!("new: {}", whole(y))));
    }
    // what only moved to another part of the window
    let mut i = 0;
    while i < out.len() {
        let twin = out[i].strip_prefix("gone: ").map(|t| format!("new: {t}")).and_then(|t| out.iter().position(|o| *o == t));
        match twin { Some(j) => { out.remove(i.max(j)); out.remove(i.min(j)); i = 0 } None => i += 1 }
    }
    out
}

/// The files a window shows: those named in its title, looked for where the app was started, in what it was started with, and among the files opened lately,
/// a list that all desktops keep.
fn shown(s: &X, w: u32) -> Vec<PathBuf> {
    let (title, pid) = (s.title(w), s.pid(w));
    if let Some(f) = unseen::in_title(&title) { return vec![f.into()] }
    let titles = [title];
    let names = |p: &Path| p.is_file() && p.file_name().is_some_and(|n| unseen::shows(&titles, &n.to_string_lossy()));
    let cwd = std::fs::read_link(format!("/proc/{pid}/cwd")).unwrap_or_default();
    // the first word is the program itself
    let given: Vec<PathBuf> = std::fs::read(format!("/proc/{pid}/cmdline")).unwrap_or_default().split(|b| *b == 0).skip(1).filter(|a| !a.is_empty() && !a.starts_with(b"-")).map(|a| cwd.join(String::from_utf8_lossy(a).as_ref())).filter(|p| names(p)).collect();
    if !given.is_empty() { return given }
    let list = std::env::var_os("XDG_DATA_HOME").map(PathBuf::from).unwrap_or_else(|| crate::tasks::home().join(".local/share")).join("recently-used.xbel");
    let lately = std::fs::read_to_string(list).unwrap_or_default();
    // two of the same name: the one that was used last
    let mut found: Vec<(&str, PathBuf)> = lately.split("<bookmark ").skip(1).filter_map(|b| {
        let has = |k: &str| b.split_once(k)?.1.split('"').next();
        let p = plain(has("href=\"file://")?);
        names(&p).then(|| (has("modified=\"").unwrap_or(""), p))
    }).collect();
    found.sort();
    found.pop().map(|f| f.1).into_iter().collect()
}
/// The path in an address: `%20` is a space, and `&amp;` an ampersand.
fn plain(t: &str) -> PathBuf {
    use std::os::unix::ffi::OsStringExt;
    let t = t.replace("&amp;", "&").replace("&apos;", "'").replace("&quot;", "\"");
    let (b, mut out, mut i) = (t.as_bytes(), vec![], 0);
    while i < b.len() {
        match (b[i] == b'%').then(|| t.get(i + 1..i + 3).and_then(|h| u8::from_str_radix(h, 16).ok())).flatten() { Some(c) => { out.push(c); i += 3 } None => { out.push(b[i]); i += 1 } }
    }
    std::ffi::OsString::from_vec(out).into()
}

/// What Right Hand's own hands have worked in and written in this conversation, also in a small job without `begin`. Other agents' work is not among it.
fn work() -> PathBuf { glow::dir().join("stay.work") }
pub fn left(kind: &str, what: &str) {
    if std::env::var_os("GLOWHAND_RIGHT").is_none() || crate::screen::private() || what.contains('\n') { return }
    let line = format!("{kind} {what}\n");
    let was = std::fs::read_to_string(work()).unwrap_or_default();
    if was.ends_with(&line) { return }
    // the latest last
    let _ = std::fs::create_dir_all(glow::dir());
    let _ = crate::tasks::write_private(&work(), &(was.split_inclusive('\n').filter(|l| *l != line).collect::<String>() + &line));
}
/// The latest of a kind, no more than are looked through in a moment.
fn latest(kind: &str) -> Vec<String> {
    let all = std::fs::read_to_string(work()).unwrap_or_default();
    all.lines().rev().filter_map(|l| l.strip_prefix(kind)?.strip_prefix(' ')).take(LATEST).map(str::to_string).collect()
}
fn worked(s: &X) -> Vec<u32> {
    let open = s.windows();
    latest("window").iter().filter_map(|w| w.parse().ok()).filter(|&w| open.contains(&w) && !s.is_popup(w) && !s.is_backdrop(w) && !s.is_pane(w)).collect()
}

fn picture(w: u32, to: &Path) -> bool {
    let Ok(me) = std::env::current_exe() else { return false };
    // through `shot`, which paints over passwords
    std::process::Command::new(me).args(["shot", "--id", &w.to_string(), "--out"]).arg(to).stdout(std::process::Stdio::null()).stderr(std::process::Stdio::null()).status().is_ok_and(|s| s.success())
}
fn stamp(f: &Path) -> Option<(i128, u64)> { let m = std::fs::metadata(f).ok().filter(|m| m.is_file())?; Some((i128::from(m.mtime()) * 1_000_000_000 + i128::from(m.mtime_nsec()), m.len())) }

/// How everything stands now. `files`: what the agent wrote without a window.
fn keep(files: &[String]) -> R<()> {
    let s = X::open()?;
    forget();
    let failed = |e: std::io::Error| Fail::new("STATE_NOT_WRITABLE", "what the job left cannot be kept").found(e.to_string());
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(home()).map_err(failed)?;
    let all = worked(&s);
    let mut list = String::new();
    let mut kept: Vec<PathBuf> = files.iter().map(PathBuf::from).collect();
    kept.extend(latest("file").into_iter().map(PathBuf::from));
    for &w in &all {
        kept.extend(shown(&s, w));
        crate::tasks::write_private(&home().join(format!("words-{w}")), &items(&s, w).iter().map(|i| i.line() + "\n").collect::<String>())?;
        picture(w, &home().join(format!("{w}.png")));
        list += &format!("window\t{w}\t{}\t{}\n", s.pid(w), s.title(w).replace(['\n', '\t'], " "));
    }
    let mut done: Vec<PathBuf> = vec![];
    let mut room = TOGETHER;
    for f in kept.into_iter().filter_map(|f| f.canonicalize().ok()) {
        let Some((time, size)) = stamp(&f) else { continue };
        if done.contains(&f) || f.to_string_lossy().contains(['\n', '\t']) { continue }
        let copy = home().join(format!("{}-{}", done.len() + 1, f.file_name().unwrap_or_default().to_string_lossy()));
        if size <= LARGEST.min(room) && std::fs::copy(&f, &copy).is_ok() { room -= size }
        list += &format!("file\t{time}\t{size}\t{}\n", f.display());
        done.push(f);
    }
    crate::tasks::write_private(&home().join("list"), &list)?;
    println!("KEPT {} windows, {} files", all.len(), done.len());
    Ok(())
}

/// What is different since then.
fn tell() -> R<()> {
    let list = std::fs::read_to_string(home().join("list")).map_err(|_| Fail::new("NOTHING_KEPT", "how the job was left is not known").next("look at its windows and files yourself"))?;
    let s = X::open()?;
    let open = s.windows();
    let was: Vec<Vec<&str>> = list.lines().map(|l| l.splitn(4, '\t').collect()).filter(|l: &Vec<&str>| l.len() == 4).collect();
    let mut out: Vec<(String, Vec<String>)> = vec![];
    let (mut before, mut now) = (vec![], vec![]);
    // what was found to be as it was, how far that is known, and whether something could not be compared at all
    let (mut same, mut unknown) = (vec![], false);
    let q = |t: &str| format!("{:?}", brief::name(t, 90));
    let windows: Vec<(u32, u32, &str)> = was.iter().filter(|l| l[0] == "window").filter_map(|l| Some((l[1].parse().ok()?, l[2].parse().ok()?, l[3]))).collect();
    let mut new_files: Vec<PathBuf> = vec![];
    // files whose window looks as it did
    let mut stale: Vec<(PathBuf, u32)> = vec![];
    for &(w, _, title) in &windows {
        if !open.contains(&w) { out.push((format!("window {} was closed", q(title)), vec![])); continue }
        let is = s.title(w);
        let files: Vec<PathBuf> = shown(&s, w).into_iter().filter_map(|f| f.canonicalize().ok()).collect();
        let old: Vec<Item> = std::fs::read_to_string(home().join(format!("words-{w}"))).unwrap_or_default().lines().filter_map(Item::read).collect();
        let new = items(&s, w);
        // an app that has told words once and none the other time was not heard: that is no difference
        let deaf = old.is_empty() != new.is_empty();
        let mut said = if deaf { vec![] } else { differences(&old, &new) };
        if is != title { said.insert(0, format!("its title is now {}", q(&is))) }
        let named = |t: &str| format!("window {} (id {w})", q(t));
        let mut known = String::new();
        if said.is_empty() {
            // an app that tells little of itself: its picture still shows that something is different
            let (pic, then) = (home().join(format!("{w}-now.png")), home().join(format!("{w}.png")));
            let dots = if then.exists() && picture(w, &pic) { image::open(&then).ok().zip(image::open(&pic).ok()).map(|(a, b)| other(&a.to_rgb8(), &b.to_rgb8())) } else { None };
            let seen = format!("How it looked: {}. How it looks now: {}", then.display(), pic.display());
            let words = if deaf { "its words could not be compared" } else if old.is_empty() { "it tells no words" } else { "its words are as they were" };
            match dots {
                Some((_, true)) => said.push(format!("it looks different; {words}. {seen}")),
                Some((0, _)) => known = format!("{words}, and it looks as it did; what is out of sight is not known"),
                Some((n, _)) => known = format!("{words}, and it looks almost as it did: {n} dots differ, as much as a cursor makes, or a small change. {seen}"),
                None => { known = format!("{words}, and its picture could not be compared: look at it yourself"); unknown |= deaf || old.is_empty() }
            }
        }
        unknown |= deaf && said.is_empty();
        if said.is_empty() { stale.extend(files.iter().map(|f| (f.clone(), w))); same.push(format!("{}: {known}", named(title))) } else { out.push((named(title), said)) }
        before.extend(old); now.extend(new); new_files.extend(files);
    }
    for w in open.iter().filter(|&&w| !windows.iter().any(|o| o.0 == w) && !s.is_popup(w) && !s.is_pane(w) && windows.iter().any(|o| o.1 != 0 && o.1 == s.pid(w))) { out.push((format!("a window was opened: {} (id {w})", q(&s.title(*w))), vec![])) }
    let mut known: Vec<PathBuf> = vec![];
    for (n, l) in was.iter().filter(|l| l[0] == "file").enumerate() {
        let f = PathBuf::from(l[3]);
        known.push(f.clone());
        let at = f.display().to_string();
        let Some((time, size)) = stamp(&f) else { out.push((format!("file {at} is not there any more"), vec![])); continue };
        if l[1] == time.to_string() && l[2] == size.to_string() { continue }
        let copy = home().join(format!("{}-{}", n + 1, f.file_name().unwrap_or_default().to_string_lossy()));
        let read = |p: &Path| std::fs::metadata(p).ok().filter(|m| m.len() < 2 << 20).and_then(|_| std::fs::read_to_string(p).ok()).filter(|t| !t.contains('\0'));
        if copy.exists() && size <= LARGEST && std::fs::read(&copy).ok() == std::fs::read(&f).ok() { continue }
        let head = format!("file {at} was saved again");
        let told = out.len();
        match (read(&copy), read(&f)) {
            // its window has told it already
            (Some(_), Some(b)) if now.iter().any(|i: &Item| i.holds.trim() == b.trim()) && !before.iter().any(|i: &Item| i.holds.trim() == b.trim()) => out.push((head, vec![])),
            (Some(a), Some(b)) => {
                let (a, b): (Vec<&str>, Vec<&str>) = (a.lines().collect(), b.lines().collect());
                out.push((head, apart(&a, &b).into_iter().map(|(x, y)| format!("line {}: {}", y.start + 1, became(&a[x].join("\n"), &b[y].join("\n")))).collect()))
            }
            _ if copy.exists() => out.push((format!("{head}: {size} bytes, it had {}", l[2]), vec![format!("as it was before: {}. Compare the two to see what is different", copy.display())])),
            _ => out.push((format!("{head}: {size} bytes, it had {}; how it was before was not kept", l[2]), vec![])),
        }
        if let (Some((_, w)), Some(o)) = (stale.iter().find(|o| o.0 == f), out.get_mut(told)) { o.1.insert(0, format!("window {w} shows this file, and looks as it did: it may not know of this. Open the file anew there before anything is saved in it, or this is written over")) }
    }
    new_files = new_files.into_iter().filter(|f| !known.contains(f)).collect();
    new_files.dedup();
    for f in new_files { out.push((format!("a window of the job shows this file now: {}", f.display()), vec![])) }
    if out.is_empty() { println!("{}", if unknown { "NOT_KNOWN whether something is different: not all that the job left could be compared" } else { "NO_CHANGE seen so far in what the job left" }) }
    else { println!("CHANGED while it was the person's turn:") }
    for (head, lines) in out {
        println!("- {head}");
        for l in lines.iter().take(MOST) { println!("  - {l}") }
        if lines.len() > MOST { println!("  - and {} more: look for yourself", lines.len() - MOST) }
    }
    for l in same { println!("- {l}") }
    Ok(())
}
/// How many dots differ, and whether that is more than a cursor that blinks.
fn other(a: &image::RgbImage, b: &image::RgbImage) -> (u64, bool) {
    if a.dimensions() != b.dimensions() { return (u64::from(b.width()) * u64::from(b.height()), true) }
    let area = u64::from(a.width()) * u64::from(a.height());
    let n = a.pixels().zip(b.pixels()).filter(|(x, y)| (0..3).any(|i| x[i] != y[i])).count() as u64;
    (n, n > 150.max(area / 20_000))
}
/// Only what this module has put there: its folder holds nothing else.
fn forget() { let _ = std::fs::remove_dir_all(home()); }

/// `__stay keep [FILE...]`, `tell`, `forget`: for Right Hand.
pub fn command(args: &[String]) -> R<()> {
    match args.first().map(String::as_str) { Some("keep") => keep(&args[1..]), Some("tell") => tell(), Some("forget") => { forget(); let _ = std::fs::remove_file(work()); Ok(()) } _ => Err(Fail::new("BAD_OPTION", "`__stay` is for Right Hand: keep, tell or forget")) }
}

#[cfg(test)]
mod tests {
    use super::*;
    fn item(kind: &str, name: &str, holds: &str) -> Item { Item { kind: kind.into(), name: name.into(), holds: holds.into() } }
    #[test]
    fn what_is_kept_comes_back_as_it_was() {
        for t in ["", "a\tb", "two\nlines\\n", "\\", "é \r x"] { let i = item("input", t, t); assert_eq!(Item::read(&i.line()), Some(i)); }
        assert_eq!(plain("/a/My%20file%25.txt&amp;b%zz"), PathBuf::from("/a/My file%.txt&b%zz"));
    }
    #[test]
    fn a_change_is_told_in_words_and_a_move_is_not() {
        let old = [item("input", "Name", "Ann"), item("check", "Post", "off"), item("words", "", "Total 12"), item("btn", "Save", "")];
        assert!(differences(&old, &old).is_empty());
        let new = [item("input", "Name", "Ben"), item("check", "Post", "on"), item("words", "", "Total 12"), item("btn", "Save", ""), item("row", "Tea", "")];
        assert_eq!(differences(&old, &new), ["input \"Name\": \"Ann\" -> \"Ben\"", "check \"Post\": \"off\" -> \"on\"", "new: row \"Tea\""]);
        let moved = [old[3].clone(), old[0].clone(), old[1].clone(), old[2].clone()];
        assert!(differences(&old, &moved).is_empty());
        let long = |t: &str| [item("input", "", t)];
        assert_eq!(differences(&long("Dear all, the picnic is on Sunday at noon."), &long("Dear all, the picnic is on Friday at noon.")), ["input: \"Sunday\" -> \"Friday\""]);
    }
    #[test]
    fn rows_are_compared_by_what_stayed() {
        assert_eq!(apart(&["a", "b", "c", "d"], &["a", "x", "c"]), [(1..2, 1..2), (3..4, 3..3)]);
        assert_eq!(apart::<u8>(&[], &[]), []);
        assert_eq!(apart(&[1, 2], &[1, 2, 3]), [(2..2, 2..3)]);
    }
}
