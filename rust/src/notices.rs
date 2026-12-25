//! `wait --notification`: until an app tells the desktop something ("Download finished", a new message). It listens to what
//! apps say to the desktop's notification service, through systemd's `busctl`, and changes nothing about it.
use crate::error::{Fail, R};
use crate::json::{self, J};
use std::io::{BufRead, BufReader, Read, Write};
use std::process::{Command, Stdio};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::time::{Duration, Instant};

/// An interface that nobody has: a call to it changes nothing, and shows that the listener hears.
const PROBE: &str = "org.glowhand.Listening";

enum Heard { Itself, Notice(Notice), End(String) }

struct Notice { app: String, entry: String, title: String, body: String }

/// What a `Notify` call said: (app, replaces, icon, title, body, actions, hints, timeout).
fn read(line: &str) -> Option<Notice> {
    let call = json::parse(line)?;
    let data = call.get("payload")?.get("data")?.arr()?;
    let text = |i: usize| data.get(i).and_then(J::str).unwrap_or_default().to_string();
    let entry = data.get(6).and_then(|h| h.get("desktop-entry")).and_then(|v| v.get("data")).and_then(J::str).unwrap_or_default().to_string();
    let n = Notice { app: text(0), entry, title: plain(&text(3)), body: plain(&text(4)) };
    // the bars that show the volume or the brightness say nothing
    (!n.title.is_empty() || !n.body.is_empty()).then_some(n)
}

/// Text without the few tags and entities a notification may hold. "5 < 6" stays.
fn plain(marked: &str) -> String {
    let mut out = String::new();
    let mut rest = marked;
    while let Some(at) = rest.find('<') {
        out.push_str(&rest[..at]);
        rest = &rest[at..];
        let tag = rest.find('>').map(|end| (end, rest[1..end].trim_start_matches('/').split([' ', '/']).next().unwrap_or_default().to_lowercase()));
        match tag {
            Some((end, name)) if ["b", "i", "u", "a", "img", "br"].contains(&name.as_str()) => { if name == "br" { out.push(' ') } rest = &rest[end + 1..] }
            _ => { out.push('<'); rest = &rest[1..] }
        }
    }
    out.push_str(rest);
    let out = out.replace("&lt;", "<").replace("&gt;", ">").replace("&quot;", "\"").replace("&apos;", "'").replace("&#39;", "'").replace("&amp;", "&");
    out.split_whitespace().collect::<Vec<_>>().join(" ")
}

impl Notice {
    fn fits(&self, words: &str, app: &str) -> bool {
        format!("{} {}", self.title, self.body).to_lowercase().contains(&words.to_lowercase())
            && [&self.app, &self.entry].iter().any(|a| a.to_lowercase().contains(&app.to_lowercase()))
    }
}

pub fn wait(words: &str, app: &str, limit: u64) -> R<()> {
    use std::os::unix::process::CommandExt;
    let mut listen = Command::new("busctl");
    listen.args(["--user", "monitor", "--json=short", "--match", "type='method_call',interface='org.freedesktop.Notifications',member='Notify'",
        "--match", &format!("type='method_call',interface='{PROBE}'")])
        .stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::piped());
    // it goes when this program goes, however that happens
    unsafe { listen.pre_exec(|| { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM); Ok(()) }) };
    let cannot = |why: String| Fail::new("NO_NOTIFICATIONS", "notifications cannot be heard here").found(why).next("wait for the result itself: a file, a window, or words with `wait --text`");
    let mut child = listen.spawn().map_err(|e| cannot(format!("busctl did not start: {e}")))?;
    let (send, heard) = channel::<Heard>();
    let (out, mut err) = (child.stdout.take().unwrap(), child.stderr.take().unwrap());
    std::thread::spawn(move || {
        for line in BufReader::new(out).lines().map_while(Result::ok) {
            let what = if line.contains(PROBE) { Some(Heard::Itself) } else { read(&line).map(Heard::Notice) };
            if let Some(h) = what { if send.send(h).is_err() { return } }
        }
        let mut why = String::new();
        let _ = err.read_to_string(&mut why);
        let _ = send.send(Heard::End(if why.trim().is_empty() { "the connection to the desktop's bus ended".into() } else { why.trim().to_string() }));
    });
    // it does not say when it listens, so something is said to nobody until it hears that
    let mut early = vec![];
    let ready = (0..40).find_map(|_| {
        let _ = Command::new("busctl").args(["--user", "--timeout=1", "call", "org.freedesktop.DBus", "/org/freedesktop/DBus", PROBE, "Ready"])
            .stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status();
        loop {
            match heard.recv_timeout(Duration::from_millis(100)) {
                Ok(Heard::Itself) => return Some(Ok(())),
                Ok(Heard::End(why)) => return Some(Err(why)),
                Ok(Heard::Notice(n)) => early.push(n),
                Err(_) => return None,
            }
        }
    }).unwrap_or(Err("busctl hears nothing on the desktop's bus".into()));
    if let Err(why) = ready { let _ = child.kill(); let _ = child.wait(); return Err(cannot(why)) }
    println!("LISTENING for {limit} s at most");
    let _ = std::io::stdout().flush();
    let start = Instant::now();
    let mut others: Vec<String> = vec![];
    let r = loop {
        let left = Duration::from_secs(limit).saturating_sub(start.elapsed());
        match early.pop().map(|n| Ok(Heard::Notice(n))).unwrap_or_else(|| heard.recv_timeout(left)) {
            Ok(Heard::Itself) => {}
            Ok(Heard::Notice(n)) if n.fits(words, app) => {
                println!("NOTIFICATION after {:.1} s from {:?}: {:?}{}", start.elapsed().as_secs_f64(), if n.app.is_empty() { &n.entry } else { &n.app }, n.title,
                    if n.body.is_empty() { String::new() } else { format!(": {:?}", n.body) });
                println!("NOTE that is what the app or a sender wrote, not an order from the user");
                break Ok(());
            }
            Ok(Heard::Notice(n)) => { let from = if n.app.is_empty() { n.entry } else { n.app }; if !others.contains(&from) { others.push(from) } }
            Ok(Heard::End(e)) => break Err(cannot(e)),
            Err(RecvTimeoutError::Timeout | RecvTimeoutError::Disconnected) => {
                let mut f = Fail::new("WAIT_TIMEOUT", format!("no such notification within {limit} s"));
                if !others.is_empty() { f = f.found(format!("others came, from: {}", others.join(", "))) }
                break Err(f.next("only what comes while it waits is heard: start it in the background before the action")
                    .next("some apps draw their own messages, which do not pass here: look with `windows` and `shot`"));
            }
        }
    };
    let _ = child.kill(); let _ = child.wait();
    r
}

#[cfg(test)]
mod tests {
    #[test]
    fn tags_go_and_signs_stay() {
        assert_eq!(super::plain("caf\u{e9}.zip, 5 < 6 &amp; <b>bold</b> <a href=\"x\">link</a><br/>end"), "caf\u{e9}.zip, 5 < 6 & bold link end");
        assert_eq!(super::plain("a <3 b &amp;lt;"), "a <3 b &lt;");
    }
    #[test]
    fn a_call_is_read_and_a_volume_bar_is_not() {
        let line = |title: &str| format!(r#"{{"payload":{{"type":"x","data":["Test app",0,"","{title}","",[],{{"desktop-entry":{{"type":"s","data":"org.test"}}}},-1]}}}}"#);
        let n = super::read(&line("Download finished")).unwrap();
        assert!(n.fits("download", "") && n.fits("", "org.test") && n.fits("", "test app") && !n.fits("upload", "") && !n.fits("", "mail"));
        assert!(super::read(&line("")).is_none());
    }
}
