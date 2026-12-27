//! Opening an address in the shared browser the way a person does. When the page in front has a link to it, that link is
//! clicked; else it is typed into the address bar. So the person sees where it goes, the site is told where the visit came
//! from just when it came from somewhere, and nobody has to think of an option. It always gets a tab of its own: what the
//! person has open stays. `hand pace quick` hands the address to the browser at once, as does anything that is not plain.
use crate::error::{Fail, R};
use crate::fill::command;
use crate::x::{sleep, X};
use crate::{a11y, dispatch, film, focused_field, follow, glow, held, launch, on_target, page, quietly, screen, silently};
use std::time::{Duration, Instant};

pub fn browser(args: &[String]) -> R<()> {
    let Some(whole) = screen::browser_command(args)? else { return Ok(()) };
    glow::doing("open the shared browser");
    let _apart = film::Apart::new();
    let given: Vec<&String> = args.iter().filter(|a| *a != "--").collect();
    let Some(address) = (match given[..] { [one] if follow::calm() => typed(one), _ => None }) else { return launch(&whole) };
    held::watch_signals();
    if screen::browser_pid().is_none() {
        // the first time it is not known yet whether it will tell that it is open: a second start could be a second window
        if !screen::browser_known() { return launch(&whole) }
        launch(&whole[..whole.len() - 1])?;
    }
    glow::acquire()?;
    let s = X::open()?;
    let r = match ready(&s) {
        Some((w, port)) => open(&s, w, port, &address),
        // nothing has been done yet: then as it was before
        None => { println!("NOTE the browser's window or its port was not found, so the address was handed to it directly"); launch(&whole) }
    };
    let _ = glow::stamp("until", glow::LINGER);
    glow::unframe();
    r
}

/// What a person would type for this: an address, a file as an address, or words to search for. None for what is not typed.
fn typed(given: &str) -> Option<String> {
    let t = given.trim();
    if t.is_empty() || t.starts_with('-') || t.chars().any(char::is_control) { return None }
    if let Some(address) = file(t) { return Some(address) }
    let known = ["http://", "https://", "file://", "about:", "chrome://"].iter().any(|k| t.to_lowercase().starts_with(k));
    // "host:8000" is an address; "javascript:..." would run in the page
    let scheme = !known && !t.contains(' ') && t.split_once(':').is_some_and(|(_, rest)| !rest.starts_with(|c: char| c.is_ascii_digit()));
    (!scheme).then(|| t.to_string())
}

/// The address of a file that is there.
pub fn file(name: &str) -> Option<String> {
    let file = std::fs::canonicalize(name).ok()?;
    let plain = |b: u8| b.is_ascii_alphanumeric() || b"/._-~".contains(&b);
    Some(format!("file://{}", std::os::unix::ffi::OsStrExt::as_bytes(file.as_os_str()).iter().map(|&b| if plain(b) { (b as char).to_string() } else { format!("%{b:02X}") }).collect::<String>()))
}

/// An address to look for among the links; words to search for are none.
fn is_address(t: &str) -> bool { !t.contains(' ') && (t.contains("://") || t.contains('.') || t.starts_with("localhost")) }

/// The browser's window in front of its others, and its port. Waits for one that is just opening.
fn ready(s: &X) -> Option<(u32, u16)> {
    let start = Instant::now();
    while start.elapsed() < Duration::from_secs(10) {
        if let Some(pid) = screen::browser_pid() {
            // a window of an app or a popup has no address bar, and says that it is one
            let window = s.stacked().into_iter().rev().filter(|&w| s.pid(w) == pid && !s.is_dialog(w)).find(|&w| matches!(s.role(w).as_str(), "" | "browser"));
            let port = page::port_of(pid).filter(|&p| page::open_tabs(p).is_ok_and(|t| !t.is_empty()));
            if let (Some(w), Some(p)) = (window, port) { return Some((w, p)) }
        }
        sleep(200);
    }
    None
}

fn open(s: &X, w: u32, port: u16, address: &str) -> R<()> {
    s.focus(w)?;
    if is_address(address) {
        if let Some(link) = page::link(port, s, w, address) {
            let r = by_link(s, w, port, address, &link);
            link.back();
            if r? { return Ok(()) }
        }
    }
    by_typing(s, w, port, address)
}

fn ids(port: u16) -> Vec<String> { page::open_tabs(port).map(|t| t.into_iter().map(|t| t.2).collect()).unwrap_or_default() }
/// The tab that was not there before.
fn fresh(port: u16, before: &[String], wait: u64) -> Option<String> {
    let start = Instant::now();
    loop {
        if let Some(new) = ids(port).into_iter().find(|t| !before.contains(t)) { return Some(new) }
        if start.elapsed() > Duration::from_millis(wait) { return None }
        sleep(100);
    }
}

/// Clicks the link so that it opens in a new tab in front. False when it was not under the pointer or opened nothing.
fn by_link(s: &X, w: u32, port: u16, address: &str, link: &page::Link) -> R<bool> {
    let r = link.area;
    follow::point_out(&r);
    // in the middle of its line, as every link: that is where the page was asked whether something lies over it
    let (x, y) = (r.x + r.w / 2, r.y + r.h / 2);
    on_target(s, w, x, y)?;
    follow::glide(s, w, x, y)?;
    sleep(120);
    // the place was worked out from the window's edges: the page itself says whether the pointer is on the link
    if !link.under_pointer() { return Ok(false) }
    let before = ids(port);
    let (x, y) = (x.to_string(), y.to_string());
    silently(|| dispatch(&command("click", w, &[("x", &x), ("y", &y), ("framed", ""), ("mod", "ctrl+shift")])))?;
    match fresh(port, &before, 4000) {
        Some(tab) => { tell(port, &tab, String::new(), address, "clicked the link to it on the page in front"); Ok(true) }
        None => { println!("NOTE the page has a link to it, but clicking that opened no tab; the address is typed instead"); Ok(false) }
    }
}

fn by_typing(s: &X, w: u32, port: u16, address: &str) -> R<()> {
    let before = page::open_tabs(port)?;
    let title = s.title(w);
    // an empty tab in front is used, as it is what a person would do
    let empty = before.iter().find(|t| is_empty_tab(&t.1) && !t.0.is_empty() && title.starts_with(&t.0)).map(|t| t.2.clone());
    let key = |keys: &str| silently(|| dispatch(&command("key", w, &[("keys", keys)])));
    key(if empty.is_some() { "ctrl+l" } else { "ctrl+t" })?;
    let known: Vec<String> = before.into_iter().map(|t| t.2).collect();
    let Some(tab) = empty.or_else(|| fresh(port, &known, 4000)) else {
        return Err(Fail::new("NO_NEW_TAB", "ctrl+t opened no tab in the browser, so the address was not typed").next(format!("look with `hand shot --id {w}`: a dialog may be in the way")).next("HAND_PACE=quick hands the address to the browser without the keyboard"));
    };
    // the address bar has the focus a moment after the tab is there; a browser that does not report it is trusted to
    let start = Instant::now();
    let mut bar = None;
    while bar.is_none() && start.elapsed() < Duration::from_millis(1500) { bar = quietly(|| focused_field(s, w))?; if bar.is_none() { sleep(100) } }
    if let Some((ax, n, _)) = &bar { follow::show(s, w, ax, n)? }
    let long = address.chars().count() > follow::TYPED;
    if long { silently(|| dispatch(&command("paste", w, &[("text", address)])))? } else { s.type_text(w, address, &|_| Ok(()))?; }
    sleep(60);
    // a browser completes what is typed to a page visited before, with the rest selected: that rest is not what was asked for
    key("delete")?;
    if let Some(wrong) = differs(&bar, address) {
        key("ctrl+a")?;
        silently(|| dispatch(&command("paste", w, &[("text", address)])))?;
        key("delete")?;
        if differs(&bar, address).is_some() {
            return Err(Fail::new("ADDRESS_NOT_TYPED", "the address bar does not hold what was typed, so Enter was not pressed").found(format!("it held {wrong:?}")).next(format!("look with `hand shot --id {w}`")));
        }
    }
    follow::rest(150);
    let was = page::open_tabs(port)?.into_iter().find(|t| t.2 == tab).map(|t| t.0).unwrap_or_default();
    key("enter")?;
    tell(port, &tab, was, address, if is_address(address) { "typed into the address bar" } else { "typed into the address bar as words to search for" });
    Ok(())
}

fn is_empty_tab(url: &str) -> bool {
    let u = url.to_lowercase();
    u == "about:blank" || u.split_once("://").is_some_and(|(scheme, rest)| !scheme.starts_with("http") && scheme != "file" && ["newtab", "new-tab-page", "startpage"].iter().any(|n| rest.starts_with(n)))
}

/// What the address bar holds when it is not this. It may leave out how an address begins.
fn differs(bar: &Option<(a11y::A11y, a11y::Node, String)>, address: &str) -> Option<String> {
    let (ax, n, _) = bar.as_ref()?;
    let mut now = String::new();
    for _ in 0..8 {
        now = quietly(|| ax.field_text(n.obj))?;
        if now.trim() == address || (!now.trim().is_empty() && address.split_once("://").is_some_and(|(_, rest)| rest == now.trim())) { return None }
        sleep(60);
    }
    Some(now)
}

/// Where it came out, once the tab has left for there.
fn tell(port: u16, tab: &str, mut was: String, address: &str, how: &str) {
    let start = Instant::now();
    let (mut last, mut there) = (None, false);
    while start.elapsed() < Duration::from_secs(10) {
        let now = page::open_tabs(port).unwrap_or_default().into_iter().enumerate().find(|(_, t)| t.2 == tab);
        if let Some((i, (title, url, _))) = now {
            let left = !url.is_empty() && (!is_empty_tab(&url) || is_empty_tab(address));
            // until the page has told its title a tab is called by its address, or still as when it was empty
            if is_empty_tab(&url) { was = title.clone() }
            let named = !title.is_empty() && !url.contains(&title) && title != was;
            last = Some((i + 1, title, url, left));
            // one without a title of its own is asked whether it is there; on a busy computer that can take a while
            if left && (named || there) { break }
            // its title may have come since it was read above: one more look
            there = left && start.elapsed() > Duration::from_secs(1) && page::arrived(port, tab).is_some_and(|at| !is_empty_tab(&at) || is_empty_tab(address));
        }
        sleep(150);
    }
    match last {
        Some((n, title, url, true)) => println!("OPENED tab {n}  {}  {url}  ({how})\nread it: hand page --tab {n}", if title.is_empty() || url.contains(&title) || title == was { "(no title yet)".into() } else { format!("{title:?}") }),
        _ => println!("NOT_VERIFIED: after 10 s the browser does not say that it went to {address}; look with `shot`"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_typed_is_an_address_or_words() {
        let t = |s: &str| typed(s);
        for a in ["https://example.org/a?b=1#c", "example.org", "localhost:8000/x", "127.0.0.1:80", "about:blank", "duck farming", "what is 3:4 in art"] { assert_eq!(t(a).as_deref(), Some(a)) }
        for a in ["javascript:alert(1)", "JavaScript:alert(1)", "data:text/html,x", "view-source:https://a.b", "--incognito", "", "a\nb"] { assert_eq!(t(a), None, "{a}") }
        let d = std::env::temp_dir().join(format!("hand visit {}#1.html", std::process::id()));
        std::fs::write(&d, "").unwrap();
        let got = t(d.to_str().unwrap()).unwrap();
        std::fs::remove_file(&d).unwrap();
        assert!(got.starts_with("file:///") && got.contains("hand%20visit%20") && got.ends_with("%231.html"), "{got}");
    }
    #[test]
    fn words_are_not_looked_for_among_the_links() {
        assert!(is_address("example.org") && is_address("localhost:1") && is_address("http://a/b") && !is_address("duck farming") && !is_address("ducks"));
    }
    #[test]
    fn a_new_tab_is_empty_and_a_page_is_not() {
        for u in ["about:blank", "chrome://newtab/", "helium://new-tab-page/", "vivaldi://startpage"] { assert!(is_empty_tab(u), "{u}") }
        for u in ["https://newtab.org/", "https://example.org/newtab", "chrome://settings/", "file:///newtab"] { assert!(!is_empty_tab(u), "{u}") }
    }
}
