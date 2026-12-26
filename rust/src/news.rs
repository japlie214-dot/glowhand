//! What is new on a page since it was last read: `page --changes`. Time that has only passed is no news: "3 minutes ago" that has
//! become "5 minutes ago", or a clock. Told by reckoning, not by the words alone: an age that grew by less than the time between
//! the two readings stands for something newer, and is news.
use crate::error::{Fail, R};
use crate::json::J;
use crate::page::Reading;
use std::io::Write;

/// How this page's language, the browser's and English say how long ago something was, or how soon it will be. The browser knows it
/// for every language: for each unit the words before and after the number, and the seconds in it (less than nothing: to come).
/// Where a word stands for the number ("yesterday"), that word.
pub const AGES: &str = r#"(() => { const out = [], units = { second: 1, minute: 60, hour: 3600, day: 86400, week: 604800, month: 2629746, quarter: 7889238, year: 31556952 };
  for (const lang of new Set([document.documentElement.lang, navigator.language, 'en'])) for (const style of ['long', 'short', 'narrow']) { try {
    const always = new Intl.RelativeTimeFormat(lang, { style, numeric: 'always' }), auto = new Intl.RelativeTimeFormat(lang, { style, numeric: 'auto' });
    for (const [unit, s] of Object.entries(units)) { for (const n of [-1, -2, -3, -5, -11, -21, 1, 2, 3, 5, 11, 21]) {
        const p = always.formatToParts(n, unit), i = p.findIndex(x => x.type === 'integer'); if (i < 0) continue;
        out.push([p.slice(0, i).map(x => x.value).join(''), p.slice(i + 1).map(x => x.value).join(''), n < 0 ? s : -s]) }
      for (const n of [-1, 0, 1]) { const w = auto.format(n, unit); if (!/\d/.test(w)) out.push([w, null, s, -n]) } } } catch (e) {} }
  for (const [w, s] of [['just now', 60], ['moments ago', 60], ['a few seconds ago', 60]]) out.push([w, null, s, 0]);
  for (const [w, s] of [['a second', 1], ['a minute', 60], ['one minute', 60], ['an hour', 3600], ['one hour', 3600], ['a day', 86400], ['a week', 604800], ['a month', 2629746], ['a year', 31556952]]) out.push([w + ' ago', null, s, 1]);
  // what sites write that no language asks for
  for (const [w, s] of [['sec', 1], ['secs', 1], ['min', 60], ['mins', 60], ['hr', 3600], ['hrs', 3600], ['wk', 604800], ['wks', 604800], ['yr', 31556952], ['yrs', 31556952]]) out.push(['', ' ' + w + ' ago', s]);
  const seen = new Set(); return JSON.stringify(out.filter(x => { const k = JSON.stringify(x); return !seen.has(k) && seen.add(k) })) })()"#;

/// Words round a number, or without one how many units they stand for.
struct Age { before: String, after: Option<String>, unit: f64, times: f64 }
#[derive(Default)]
pub struct Ages(Vec<Age>);
impl Ages {
    pub fn of(j: &J) -> Ages {
        let text = |v: Option<&J>| v.and_then(J::str).map(str::to_lowercase);
        let num = |v: Option<&J>| match v { Some(J::Num(n)) if n.is_finite() => Some(*n), _ => None };
        let J::Arr(all) = j else { return Ages::default() };
        Ages(all.iter().take(5000).filter_map(|a| { let J::Arr(a) = a else { return None };
            let age = Age { before: text(a.first())?, after: text(a.get(1)), unit: num(a.get(2))?, times: num(a.get(3)).unwrap_or(0.0) };
            // a word for now is one that would stand in every line, were it empty; and a number needs words that say what it counts
            (!age.before.trim().is_empty() || age.after.as_ref().is_some_and(|a| !a.trim().is_empty())).then_some(age) }).collect())
    }
}

/// When it was, or what a clock showed: from .. to, in seconds.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Moment { Event(f64, f64), Clock(f64, f64) }

/// A letter of a script that writes words apart. After "3 分前" the next word follows at once.
fn cased(c: Option<char>) -> bool { c.is_some_and(|c| c.is_lowercase() || c.is_uppercase() || c.is_ascii_digit()) }
/// The two do not run on into a longer word at either end.
fn stands_alone(line: &str, from: usize, to: usize) -> bool {
    let inner = &line[from..to];
    !(cased(line[..from].chars().next_back()) && cased(inner.chars().next())) && !(cased(line[to..].chars().next()) && cased(inner.chars().next_back()))
}

/// The line without its ages and clocks, and the moments these stand for, read at NOW.
fn steady(line: &str, ages: &Ages, now: f64) -> (String, Vec<(Moment, String)>) {
    let line = line.to_lowercase().replace('\u{a0}', " ");
    let mut found: Vec<(usize, usize, Moment)> = vec![];
    let b = line.as_bytes();
    let mut at = 0;
    while at < b.len() {
        if !b[at].is_ascii_digit() { at += 1; continue }
        let end = at + b[at..].iter().take_while(|c| c.is_ascii_digit()).count();
        // 14:05 or 9:05:33, and no part of a longer number
        let two = |i: usize| i + 3 <= b.len() && b[i] == b':' && b[i + 1].is_ascii_digit() && b[i + 2].is_ascii_digit() && !b.get(i + 3).is_some_and(u8::is_ascii_digit);
        if end - at <= 2 && two(end) {
            let n = |from: usize, to: usize| line[from..to].parse::<f64>().unwrap_or(99.0);
            let (h, m, mut to, mut s, mut wide) = (n(at, end), n(end + 1, end + 3), end + 3, 0.0, 60.0);
            if two(to) { s = n(to + 1, to + 3); to += 3; wide = 1.0 }
            if h < 24.0 && m < 60.0 && s < 60.0 { let t = h * 3600.0 + m * 60.0 + s; found.push((at, to, Moment::Clock(t, t + wide))) }
            at = to;
            continue
        }
        if let (true, Ok(n)) = (end - at <= 4, line[at..end].parse::<f64>()) {
            let fit = ages.0.iter().filter_map(|a| { let after = a.after.as_ref()?; (line[..at].ends_with(&a.before) && line[end..].starts_with(after.as_str()) && stands_alone(&line, at - a.before.len(), end + after.len())).then_some((a, after.len())) })
                .max_by_key(|(a, l)| a.before.len() + l);
            // shown is a whole number of units, rounded down or to the nearest
            if let Some((a, l)) = fit { let u = a.unit.abs(); let ago = n * u * a.unit.signum(); found.push((at - a.before.len(), end + l, Moment::Event(now - ago - u, now - ago + u))) }
        }
        at = end;
    }
    for a in ages.0.iter().filter(|a| a.after.is_none()) {
        let mut from = 0;
        while let Some(i) = line[from..].find(&a.before).map(|i| from + i) {
            let to = i + a.before.len();
            if stands_alone(&line, i, to) { let ago = a.times * a.unit; found.push((i, to, Moment::Event(now - ago - a.unit, now - ago + a.unit))) }
            from = to;
        }
    }
    // the longest where they lie in one another
    found.sort_by_key(|f| (f.0, std::cmp::Reverse(f.1)));
    let (mut out, mut when, mut last) = (String::new(), vec![], 0);
    for (from, to, m) in found { if from < last { continue } out += &line[last..from]; out.push('\u{1}'); when.push((m, line[from..to].to_string())); last = to }
    out += &line[last..];
    (out, when)
}

/// Whether only time has passed between these two. Servers and pages keep things for a moment: a minute and a half is allowed for.
fn same_moment(a: Moment, b: Moment, then: f64, now: f64) -> bool {
    const SLACK: f64 = 90.0;
    match (a, b) {
        (Moment::Event(a, b), Moment::Event(c, d)) => a - SLACK <= d && c - SLACK <= b,
        (Moment::Clock(a, _), Moment::Clock(c, _)) if a == c => true,
        // a clock went on by just as much as time did, and shows the time of now somewhere on earth: zones differ by quarters of an hour
        (Moment::Clock(a, wide), Moment::Clock(c, _)) => {
            let off = |x: f64, round: f64| { let r = x.rem_euclid(round); r.min(round - r) };
            let near = (wide - a) + 5.0;
            off((c - a) - (now - then), 43_200.0) <= near && off(c - now, 900.0) <= SLACK
        }
        _ => false,
    }
}

/// What went, what came, and how many lines differ only in the time.
struct Compared<'a> { gone: Vec<&'a str>, new: Vec<&'a str>, passed: usize }
fn compare<'a>(was: &'a str, text: &'a str, ages: &Ages, then: f64, now: f64) -> Compared<'a> {
    let (mut gone, mut new) = (missing(was, text), missing(text, was));
    let olds: Vec<_> = gone.iter().map(|l| steady(l, ages, then)).collect();
    let mut free: Vec<bool> = olds.iter().map(|o| !o.1.is_empty()).collect();
    let mut passed = 0;
    new.retain(|l| {
        let (bare, when) = steady(l, ages, now);
        if when.is_empty() { return true }
        // the same words on both sides are no difference, whatever they mean: "Now 10:07" has two for the time
        let hit = olds.iter().enumerate().position(|(i, o)| free[i] && o.0 == bare && o.1.len() == when.len() && o.1.iter().zip(&when).all(|(a, b)| a.1 == b.1 || same_moment(a.0, b.0, then, now)));
        if let Some(i) = hit { free[i] = false; passed += 1 }
        hit.is_none()
    });
    let mut i = 0;
    gone.retain(|_| { i += 1; free[i - 1] || olds[i - 1].1.is_empty() });
    Compared { gone, new, passed }
}

/// The lines of A that B does not have, or has less often.
fn missing<'a>(a: &'a str, b: &str) -> Vec<&'a str> {
    let mut there: std::collections::HashMap<&str, usize> = Default::default();
    for l in b.lines().map(str::trim) { *there.entry(l).or_default() += 1 }
    a.lines().map(str::trim).filter(|l| !l.is_empty()).filter(|l| match there.get_mut(l) { Some(n) if *n > 0 => { *n -= 1; false } _ => true }).collect()
}
fn ago(s: u64) -> String {
    match s { 0..=89 => format!("{s} s ago"), 90..=5399 => format!("{} minutes ago", (s + 30) / 60), 5400..=129_599 => format!("{} hours ago", (s + 1800) / 3600), _ => format!("{} days ago", (s + 43_200) / 86_400) }
}

/// Whether there is news, and what to say.
pub struct News { pub any: bool, pub words: String }

/// Compares a page with how it was when it was last read this way, and keeps it as it is now. A line that only moved is no change.
/// A page that did not come as usual is not compared, and what is kept stays.
pub fn since(url: &str, text: &str, odd: bool, ages: &Ages, how: &Reading) -> R<News> {
    if odd { return Ok(News { any: false, words: "NOT_COMPARED the page did not come as usual; what was kept of it before stays\n".into() }) }
    // what stands behind a # is a place in the page, unless it looks like a path
    let page = match url.split_once('#') { Some((u, h)) if !h.starts_with(['/', '!']) => u, _ => url };
    let mut key = vec![page, if how.main { "" } else { "full" }];
    // asked for other words is another question: what the one has told, the other has not
    if let Some(w) = &how.want { key.push(w) }
    let file = crate::notes::data("pages", &crate::tasks::mark(&key));
    let kept = std::fs::read_to_string(&file).ok();
    let before = kept.as_deref().and_then(|k| { let (head, was) = k.split_once("\n\n")?; Some((head.lines().next()?.parse::<u64>().ok()?, was)) });
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_secs());
    let mut out = String::new();
    let mut any = false;
    match before {
        None => out += "KEPT this is the first time, so there is nothing to compare: the same command tells next time what is new\n",
        Some((then, was)) => {
            let mut c = compare(was, text, ages, then as f64, now as f64);
            let when = ago(now.saturating_sub(then));
            let mut others = 0;
            if let Some(w) = &how.want { for l in [&mut c.gone, &mut c.new] { let all = l.len(); l.retain(|l| l.to_lowercase().contains(w.as_str())); others = others.max(all - l.len()) } }
            any = !(c.gone.is_empty() && c.new.is_empty());
            let about = how.want.as_ref().map(|w| format!(" in lines with {w:?}")).unwrap_or_default();
            out += &if any { format!("CHANGES{about} since it was read {when}: - went, + came\n") } else { format!("NO_CHANGES{about} since it was read {when}\n") };
            let mut left = how.max;
            let all: Vec<String> = c.gone.iter().map(|l| format!("- {l}")).chain(c.new.iter().map(|l| format!("+ {l}"))).collect();
            let shown = all.iter().take_while(|l| { let n = l.chars().count() + 1; let fits = n <= left; left = left.saturating_sub(n); fits }).count();
            for l in &all[..shown] { out += l; out.push('\n') }
            if shown < all.len() { out += &format!("... {} more: read the page without --changes\n", all.len() - shown) }
            if c.passed > 0 { out += &format!("({} differ{} only in a clock or in how long ago something was: left out)\n", lines(c.passed), if c.passed == 1 { "s" } else { "" }) }
            if others > 0 { out += &format!("({} changed without these words)\n", lines(others)) }
        }
    }
    keep(&file, &format!("{now}\n{page}\n\n{text}"))?;
    Ok(News { any, words: out })
}
fn lines(n: usize) -> String { if n == 1 { "1 line".into() } else { format!("{n} lines") } }

fn keep(file: &std::path::Path, what: &str) -> R<()> {
    use std::os::unix::fs::{OpenOptionsExt, PermissionsExt};
    let lost = |e: std::io::Error| Fail::new("NOT_KEPT", "what was read could not be kept, so the next time compares with an older one").found(format!("{}: {e}", file.display()));
    let dir = file.parent().unwrap_or(file);
    std::fs::create_dir_all(dir).map_err(lost)?;
    let _ = std::fs::set_permissions(dir, std::fs::Permissions::from_mode(0o700));
    let part = file.with_extension(format!("{}.part", std::process::id()));
    std::fs::OpenOptions::new().create(true).truncate(true).write(true).mode(0o600).open(&part).and_then(|mut f| f.write_all(what.as_bytes())).and_then(|_| std::fs::rename(&part, file)).map_err(lost)?;
    // the newest 300 are remembered
    let mut all: Vec<_> = std::fs::read_dir(dir).into_iter().flatten().flatten().filter_map(|f| Some((f.metadata().ok()?.modified().ok()?, f.path()))).collect();
    all.sort();
    for (_, f) in all.iter().take(all.len().saturating_sub(300)) { let _ = std::fs::remove_file(f); }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::json;
    fn ages() -> Ages {
        let mut j = String::from("[");
        for (b, a, s) in [("", " minutes ago", 60), ("", " minute ago", 60), ("", " hours ago", 3600), ("", " days ago", 86400), ("vor ", " Minuten", 60), ("", " 分前", 60), ("", "分前", 60), ("in ", " days", -86400)] { j += &format!("[{b:?},{a:?},{s}],") }
        j += r#"["yesterday",null,86400,1],["just now",null,60,0]]"#;
        Ages::of(&json::parse(&j).unwrap())
    }
    /// A time of day that is a full hour somewhere: 1,000,000 hours after the beginning of all clocks.
    const T: f64 = 3_600_000_000.0;
    fn told(was: &str, is: &str, passed: f64) -> (usize, usize, usize) { let c = compare(was, is, &ages(), T, T + passed); (c.gone.len(), c.new.len(), c.passed) }
    #[test]
    fn time_that_passed_is_no_news() {
        for (was, is, s) in [("Posted 3 minutes ago by Ann", "Posted 5 minutes ago by Ann", 120.0), ("just now", "4 minutes ago", 240.0), ("59 minutes ago", "2 hours ago", 3700.0), ("20 hours ago", "yesterday", 36_000.0),
            ("vor 3 Minuten geändert", "vor 13 Minuten geändert", 600.0), ("3分前に更新", "8分前に更新", 300.0), ("Sale ends in 5 days", "Sale ends in 4 days", 86_400.0),
            ("Now 10:00", "Now 10:07", 420.0), ("just now: 10:00", "just now: 10:07", 420.0), ("9:00:10 pm", "9:30:15 pm", 1805.0), ("23:59 | 3 minutes ago", "00:09 | 13 minutes ago", 600.0)] {
            assert_eq!(told(was, is, s), (0, 0, 1), "{was} / {is}");
        }
    }
    #[test]
    fn everything_else_is() {
        for (was, is, s) in [("Posted 3 days ago by Ann", "Posted 2 minutes ago by Ann", 3600.0), ("Updated 5 minutes ago", "Updated 9 minutes ago", 7200.0), ("Updated yesterday", "Updated just now", 600.0),
            ("Posted 3 minutes ago by Ann", "Posted 5 minutes ago by Ben", 120.0), ("3 comments", "5 comments", 120.0), ("Price 50", "Price 49", 120.0), ("Train 10:00", "Train 10:20", 420.0),
            ("Kick-off 19:30", "Kick-off 20:15", 2700.0 * 3.0), ("Score 10:02", "Score 11:02", 420.0), ("Delivery in 5 days", "Delivery in 9 days", 86_400.0), ("13 minutes agony", "15 minutes agony", 120.0)] {
            let t = told(was, is, s); assert_eq!((t.0, t.1, t.2), (1, 1, 0), "{was} / {is}");
        }
    }
    #[test]
    fn what_came_and_went_is_told_by_the_line() {
        assert_eq!((missing("a\nb\n\nb", "b\na"), missing("b\na", "a\nb\nb")), (vec!["b"], vec![]));
        assert_eq!([5, 95, 7200, 200_000].map(ago), ["5 s ago", "2 minutes ago", "2 hours ago", "2 days ago"]);
    }
    #[test]
    fn each_line_is_reckoned_once() {
        let was = "a 1 minutes ago\na 1 minutes ago\nsame\ngone 2 minutes ago"; let is = "a 3 minutes ago\nsame\na 3 minutes ago\na 3 minutes ago";
        let c = compare(was, is, &ages(), T, T + 120.0);
        assert_eq!((c.gone, c.new, c.passed), (vec!["gone 2 minutes ago"], vec!["a 3 minutes ago"], 2));
        // without any words from the browser it is all told, and nothing breaks
        let c = compare("é 3 minutes ago İ", "é 5 minutes ago İ", &Ages::default(), T, T + 120.0); assert_eq!((c.gone.len(), c.new.len()), (1, 1));
        assert_eq!(told("İ 3 minutes ago ß", "İ 5 minutes ago ß", 120.0), (0, 0, 1));
    }
}
