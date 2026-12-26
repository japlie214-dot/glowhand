//! What an app or the whole desktop is playing, written to a file for a program that can hear. Never the microphone: left to
//! itself the recorder takes that as soon as what it listens to is gone, so it is told to stop instead.
use crate::error::{Fail, R};
use crate::json::{self, J};
use crate::x::sleep;
use std::io::{Read, Write};
use std::path::PathBuf;
use std::process::{Child, Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::Instant;

/// Enough for speech and for telling sounds apart, at a third less than what is played.
const RATE: usize = 32_000;
/// What is written lags this far behind the clock, so that what comes late still finds its place.
const LAG_MS: u128 = 500;
/// Quieter than this, from 0 to 32767, nobody hears anything.
const SILENT: u16 = 12;

/// One thing that is playing, or could be.
#[derive(Clone, Debug, PartialEq)]
struct Player { serial: String, app: String, program: String, what: String, pid: u32, on: bool }

fn missing() -> Fail {
    let f = Fail::new("NO_SOUND_SYSTEM", "PipeWire, which carries the sound, could not be asked; nothing was recorded");
    if crate::screen::private() { return f.found("this is the second screen, and its apps make no sound").next("on the person's screen `hand sound` works: run it without `hand screen --`") }
    f.next("recording needs `pw-dump` and `pw-record`, in Ubuntu and Debian: sudo apt install pipewire-bin")
}

fn dump() -> R<J> {
    let out = Command::new("pw-dump").stdin(Stdio::null()).stderr(Stdio::null()).output().map_err(|_| missing())?;
    if !out.status.success() { return Err(missing()) }
    json::parse(&String::from_utf8_lossy(&out.stdout)).ok_or_else(missing)
}

fn field(o: &J, k: &str) -> String {
    match o.get("info").and_then(|i| i.get("props")).and_then(|p| p.get(k)) { Some(J::Str(s)) => s.clone(), Some(J::Num(n)) => format!("{n}"), _ => String::new() }
}

fn players(all: &J) -> Vec<Player> {
    let all = all.arr().unwrap_or_default();
    all.iter().filter(|o| field(o, "media.class") == "Stream/Output/Audio").map(|o| {
        // a program that uses PipeWire itself says who it is on its connection only
        let client = all.iter().find(|c| c.get("id").map(J::text) == Some(field(o, "client.id")));
        let either = |k: &str| Some(field(o, k)).filter(|v| !v.is_empty()).or_else(|| client.map(|c| field(c, k))).unwrap_or_default();
        let pid = [either("application.process.id"), client.map(|c| field(c, "pipewire.sec.pid")).unwrap_or_default()].iter().find_map(|p| p.parse().ok()).unwrap_or(0);
        let on = o.get("info").and_then(|i| i.get("state")).and_then(J::str) == Some("running");
        let app = Some(either("application.name")).filter(|a| !a.is_empty()).unwrap_or_else(|| field(o, "node.name"));
        Player { serial: field(o, "object.serial"), app, program: either("application.process.binary"), what: field(o, "media.name"), pid, on }
    }).collect()
}

/// The loudspeaker or headphones in use.
fn output(all: &J) -> Option<String> {
    let name = all.arr()?.iter().filter_map(|o| o.get("metadata")?.arr()).flatten()
        .find(|m| m.get("key").and_then(J::str) == Some("default.audio.sink"))?.get("value")?.get("name")?.str()?.to_string();
    all.arr()?.iter().find(|o| field(o, "media.class").starts_with("Audio/") && field(o, "node.name") == name).map(|o| field(o, "object.serial"))
}

/// Whose sound is wanted.
pub enum Whose { All, App(String), Window { pid: u32, app: String } }

/// The process that started this one, and so on, up to the first.
fn family(pid: u32) -> Vec<u32> {
    let mut line = vec![];
    let mut p = pid;
    while p > 1 && line.len() < 30 {
        line.push(p);
        let stat = std::fs::read_to_string(format!("/proc/{p}/stat")).unwrap_or_default();
        p = stat.rsplit(')').next().and_then(|r| r.split_whitespace().nth(1)).and_then(|v| v.parse().ok()).unwrap_or(0);
    }
    line
}

fn wanted<'a>(all: &'a [Player], whose: &Whose) -> Vec<&'a Player> {
    let named = |name: &str| { let n = name.to_lowercase(); all.iter().filter(|p| !n.is_empty() && [&p.app, &p.program].iter().any(|v| v.to_lowercase().contains(&n))).collect::<Vec<_>>() };
    match whose {
        Whose::All => vec![],
        Whose::App(name) => named(name),
        Whose::Window { pid, app } => {
            // browsers play from a process of their own that they started; in a sandbox the numbers may mean nothing
            let own: Vec<_> = all.iter().filter(|p| *pid > 1 && p.pid > 1 && family(p.pid).contains(pid)).collect();
            if own.is_empty() { named(app) } else { own }
        }
    }
}

fn told(p: &Player) -> String { format!("{}\t{}\t{:?}\tprogram {}, process {}", if p.on { "playing" } else { "paused" }, p.app, crate::brief::name(&p.what, 80), if p.program.is_empty() { "unknown" } else { &p.program }, p.pid) }

pub fn list() -> R<()> {
    let all = players(&dump()?);
    for p in &all { println!("{}", told(p)) }
    if all.is_empty() { println!("NOTHING_PLAYS: no app has sound open now") }
    else { println!("next: hand sound --record 30 --app {:?}", all.iter().find(|p| p.on).unwrap_or(&all[0]).app) }
    Ok(())
}

/// One recorder at work, what it has brought so far, and where in the recording that belongs.
struct Ear { serial: String, child: Child, heard: Arc<Mutex<Vec<i16>>>, from: usize }
impl Drop for Ear { fn drop(&mut self) { let _ = self.child.kill(); let _ = self.child.wait(); } }

fn listen(serial: &str, whole: bool, from: usize) -> R<Ear> {
    use std::os::unix::process::CommandExt;
    let mut c = Command::new("pw-record");
    // these two keep it from going on with the microphone when what it listens to ends
    c.args(["--target", serial, "-P", &format!("{{ node.dont-fallback=true node.dont-reconnect=true stream.capture.sink={whole} media.name=glowhand }}")])
        .args(["--rate", &RATE.to_string(), "--channels", "1", "--format", "s16", "--raw", "-"]).stdin(Stdio::null()).stdout(Stdio::piped()).stderr(Stdio::null());
    unsafe { c.pre_exec(|| { libc::prctl(libc::PR_SET_PDEATHSIG, libc::SIGTERM); Ok(()) }) };
    let mut child = c.spawn().map_err(|_| missing())?;
    let heard = Arc::new(Mutex::new(vec![]));
    if let Some(mut out) = child.stdout.take() {
        let heard = heard.clone();
        std::thread::spawn(move || {
            let (mut buf, mut odd) = ([0u8; 16_384], None);
            while let Ok(n) = out.read(&mut buf) {
                if n == 0 { break }
                let bytes: Vec<u8> = odd.take().into_iter().chain(buf[..n].iter().copied()).collect();
                if bytes.len() % 2 == 1 { odd = bytes.last().copied() }
                heard.lock().unwrap_or_else(|e| e.into_inner()).extend(bytes.chunks_exact(2).map(|b| i16::from_le_bytes([b[0], b[1]])));
            }
        });
    }
    Ok(Ear { serial: serial.into(), child, heard, from })
}

fn header(samples: usize) -> Vec<u8> {
    let (data, rate) = (samples as u32 * 2, RATE as u32);
    let mut h = b"RIFF".to_vec();
    h.extend((36 + data).to_le_bytes()); h.extend(b"WAVEfmt "); h.extend(16u32.to_le_bytes()); h.extend(1u16.to_le_bytes()); h.extend(1u16.to_le_bytes());
    h.extend(rate.to_le_bytes()); h.extend((rate * 2).to_le_bytes()); h.extend(2u16.to_le_bytes()); h.extend(16u16.to_le_bytes()); h.extend(b"data"); h.extend(data.to_le_bytes());
    h
}

/// Adds `more`, which begins at sample `from`, to the stretch that begins at `start`, and drops what is now used or too late.
fn mix(into: &mut [i16], start: usize, more: &mut Vec<i16>, from: &mut usize) {
    let end = start + into.len();
    for (i, v) in more.iter().enumerate() {
        let at = *from + i;
        if at >= end { break }
        if at >= start { into[at - start] = into[at - start].saturating_add(*v); }
    }
    let used = end.saturating_sub(*from).min(more.len());
    more.drain(..used);
    *from += used;
}

/// Where recordings go when no file is named: in the home, as what hears may open nothing else. After a day they are removed.
fn new_file() -> R<PathBuf> {
    use std::os::unix::fs::DirBuilderExt;
    let home = std::env::var("HOME").unwrap_or_else(|_| "/tmp".into());
    let dir = std::env::var_os("XDG_CACHE_HOME").map(PathBuf::from).unwrap_or_else(|| PathBuf::from(home).join(".cache")).join("glowhand/sound");
    std::fs::DirBuilder::new().recursive(true).mode(0o700).create(&dir).map_err(|e| Fail::new("CANNOT_WRITE", format!("no folder for recordings at {}", dir.display())).found(e.to_string()).next("name a file with --out"))?;
    for f in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let old = f.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|a| a.as_secs() > 86_400);
        if old && f.file_name().to_string_lossy().starts_with("sound-") { let _ = std::fs::remove_file(f.path()); }
    }
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |d| d.as_millis());
    Ok(dir.join(format!("sound-{now}.wav")))
}

/// Records for `seconds`. An app may stop, and go on with a new stream: gaps stay as silence, so that times are right.
/// `patience`: how long to wait for it to begin.
pub fn record(whose: &Whose, seconds: u64, patience: u64, out: Option<&str>) -> R<()> {
    use std::os::unix::fs::{FileExt, OpenOptionsExt};
    let begun = Instant::now();
    let whole = matches!(whose, Whose::All);
    loop {
        let all = dump()?;
        if whole { if output(&all).is_some() { break } return Err(Fail::new("NO_SOUND_OUTPUT", "this computer has no loudspeaker or headphones in use, so there is nothing to record").next("`hand sound --record S --app NAME` records one app without them")) }
        let playing = players(&all);
        if wanted(&playing, whose).iter().any(|p| p.on) { break }
        if begun.elapsed().as_secs() >= patience {
            let f = Fail::new("NOTHING_PLAYS", format!("that app plays no sound{}; nothing was recorded", if patience > 0 { format!(", also not within {patience} s") } else { " now".into() }));
            let f = if playing.is_empty() { f.found("no app has sound open") } else { f.found(format!("sound open now:\n      {}", playing.iter().map(told).collect::<Vec<_>>().join("\n      "))) };
            return Err(f.next("start it playing, or give it time with --timeout S"));
        }
        sleep(200);
    }
    let path = match out { Some(o) => PathBuf::from(o), None => new_file()? };
    let fail = |e: std::io::Error| Fail::new("CANNOT_WRITE", format!("could not write {}", path.display())).found(e.to_string()).next("name another file with --out, or make room on the disk");
    let mut file = std::fs::OpenOptions::new().write(true).create(true).truncate(true).mode(0o600).open(&path).map_err(fail)?;
    file.write_all(&header(0)).map_err(fail)?;
    println!("RECORDING into {}; stopped early, it holds what was heard until then", std::fs::canonicalize(&path).unwrap_or_else(|_| path.clone()).display());
    let (mut ears, mut names): (Vec<Ear>, Vec<String>) = (vec![], vec![]);
    let (total, start) = (seconds as usize * RATE, Instant::now());
    let (mut written, mut peak, mut loud, mut looked) = (0, 0u16, 0usize, None::<Instant>);
    while written < total {
        let clock = |ms: u128| (ms * RATE as u128 / 1000) as usize;
        let due = clock(start.elapsed().as_millis().saturating_sub(LAG_MS)).min(total);
        // who plays now: something new may have begun, and what is over is gone
        if looked.is_none_or(|t| t.elapsed().as_millis() > 400) && clock(start.elapsed().as_millis()) < total {
            looked = Some(Instant::now());
            ears.retain_mut(|e| !matches!(e.child.try_wait(), Ok(Some(_))) || !e.heard.lock().unwrap_or_else(|e| e.into_inner()).is_empty());
            let all = dump()?;
            let found: Vec<(String, String)> = if whole { output(&all).map(|s| (s, "everything that plays".to_string())).into_iter().collect() } else { wanted(&players(&all), whose).iter().map(|p| (p.serial.clone(), p.app.clone())).collect() };
            for (serial, name) in found {
                if ears.iter().any(|e| e.serial == serial) { continue }
                ears.push(listen(&serial, whole, clock(start.elapsed().as_millis()))?);
                if !names.contains(&name) { names.push(name) }
            }
        }
        if due > written {
            let mut part = vec![0i16; due - written];
            for e in &mut ears { mix(&mut part, written, &mut e.heard.lock().unwrap_or_else(|e| e.into_inner()), &mut e.from) }
            peak = peak.max(part.iter().map(|v| v.unsigned_abs()).max().unwrap_or(0));
            loud += part.iter().filter(|v| v.unsigned_abs() > SILENT).count();
            file.write_all(&part.iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>()).map_err(fail)?;
            written = due;
            // the length is right all along: whatever ends this early, what was heard until then can be listened to
            file.write_all_at(&header(written), 0).map_err(fail)?;
        }
        sleep(50);
    }
    let from = names.iter().map(|n| crate::brief::name(n, 60)).collect::<Vec<_>>().join(", ");
    let path = std::fs::canonicalize(&path).unwrap_or(path);
    if peak <= SILENT { println!("SILENT {}\n{seconds} s of {from}, and nothing to be heard in it: is it paused, muted or turned down in the app?", path.display()); return Ok(()) }
    println!("RECORDED {}\n{seconds} s of {from}, with sound in {:.0} % of it; loudest {:.0} dB\nnext: this is a file to listen to, with a tool that hears, such as those of the earshot plugin. Remove it when you are done", path.display(), (loud as f64 / written as f64 * 100.0).min(100.0), 20.0 * (f64::from(peak) / 32_768.0).log10());
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn two_streams_become_one_and_gaps_stay_silent() {
        let mut out = vec![0i16; 6];
        let (mut a, mut at) = (vec![5, 5, 5, 5], 12);
        mix(&mut out, 10, &mut a, &mut at);
        let (mut b, mut bt) = (vec![i16::MAX; 3], 9);
        mix(&mut out, 10, &mut b, &mut bt);
        assert_eq!(out, [i16::MAX, i16::MAX, 5, 5, 5, 5]);
        assert!(a.is_empty() && b.is_empty() && at == 16);
        // what is still to come is kept for the next stretch
        let (mut c, mut ct, mut next) = (vec![7; 4], 14, vec![0i16; 2]);
        mix(&mut out, 10, &mut c, &mut ct); mix(&mut next, 16, &mut c, &mut ct);
        assert_eq!(next, [7, 7]);
    }
    #[test]
    fn who_plays_is_read_from_the_stream_and_its_connection() {
        let all = json::parse(r#"[{"id":7,"info":{"props":{"application.name":"tool","application.process.binary":"tool-bin","pipewire.sec.pid":42}}},
            {"id":9,"info":{"state":"running","props":{"media.class":"Stream/Output/Audio","client.id":7,"object.serial":130,"media.name":"A song"}}},
            {"id":10,"info":{"state":"running","props":{"media.class":"Stream/Input/Audio","client.id":7,"object.serial":131}}}]"#).unwrap();
        let p = players(&all);
        assert_eq!(p, [Player { serial: "130".into(), app: "tool".into(), program: "tool-bin".into(), what: "A song".into(), pid: 42, on: true }]);
        assert_eq!(wanted(&p, &Whose::App("TOOL".into())).len(), 1);
        assert_eq!(wanted(&p, &Whose::App("other".into())).len(), 0);
        assert!(output(&all).is_none(), "no loudspeaker is named, so none is guessed");
    }
}
