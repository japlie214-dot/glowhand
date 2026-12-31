mod a11y;
mod aim;
mod ask;
mod field;
mod typed;
mod brief;
mod clip;
mod unseen;
mod error;
mod farewell;
mod fill;
mod film;
mod follow;
mod glow;
mod held;
mod json;
mod look;
mod mark;
mod mcp;
mod menu;
mod notes;
mod notices;
mod ocr;
mod news;
mod ownwin;
mod page;
mod demo;
mod diary;
mod draft;
mod draw;
mod edit;
mod record;
mod righthand;
mod noticed;
mod place;
mod places;
mod run;
mod said;
mod screen;
mod session;
mod sign;
mod stay;
mod sheets;
mod shortcuts;
mod sound;
mod spot;
mod spots;
mod tasks;
mod term;
mod timer;
mod turn;
mod vault;
mod view;
mod visit;
mod x;

use a11y::A11y;
use error::{Fail, R};
use std::collections::HashMap;
use std::io::{Read, Write};
use std::process::{Command, Stdio};
use x::{sleep, Rect, X};

pub const HELP: &str = "glowhand: see and operate an Xfce/X11 desktop. Coordinates are screen pixels.
  demo                                 a made-up shop to show the person what this can do, and how to do it
  doctor                               check this machine
  begin | end                          hold / release control (blue glow); begin lists the windows and the front one's controls
  launch -- PROGRAM [ARGS]             open an app, only after the warning has been shown; its menu name works too
  apps    [--match W]                  the apps in the application menu
  screen  start [WxH] | stop | status | -- CMD   a second screen, to work in parallel; CMD runs on it
  screen  view                         show the second screen live in a window on the user's (view only)
  browser [--unshare] [ADDRESS]        the Chromium browser you and the user share: one profile, port 9222. An ADDRESS, or words in
                                       quotes to search for, opens in a tab of its own: by clicking the link to it when the
                                       page in front has one, else typed into the address bar
  firefox [URL]                        the user's Firefox with port 9223, so `page` can read and type in it, until it
                                       is restarted; sites see it as automated meanwhile
  windows                              list windows with ids
  find    (--app A | --title T) [--dialog] [--not ID,ID] [--timeout S]   the id of one window, waiting for it to open; nothing else is printed
  tree    --id ID [--compact [--changes]] [--match W] [--max N] [--full]
                                       read controls and text; --compact = controls only, centre points;
                                       a long name or text is shown in part, with a …: --full shows it whole. --match goes
                                       through all of it, and `click --match` takes a name as it is shown;
                                       --changes = only what differs from the last --compact
  look    --id ID [--match W] [--marks] [--plain] [--changes] [--full] | --name N=NAME
                                       everything clickable in one numbered list, whatever the app: its controls, what
                                       the picture shows (box, icon) and words; --marks draws the numbers on a picture;
                                       `click|hover --seen N` uses one, `--seen NAME` looks and clicks in one go
                                       (`\"=7\"` for something called 7);
                                       --name keeps a name for an icon, known again from then on in that app;
                                       --changes tells only what came and went since the last look;
                                       --plain skips reading words, for speed
  wait    --id ID [--text T | --gone T | --closed] [--timeout S]   until text appears/goes, the window closes, or it
                                       stops changing
  wait    --notification \"WORDS\" [--app A] [--timeout S]   until an app tells the desktop something with these words (\"\" = anything)
  press   --id ID --match NAME [--role R] [--action A]   do a control's action without the pointer
  set     --id ID [--match NAME] --value V   write a field or slider directly (default: the focused one)
  fill    --id ID \"NAME=VALUE\" [\"NAME=VALUE\" ...] [--press \"Save\"]
                                       a whole form in one call: text, numbers, check boxes (on/off), choices
  notes   [--app A | --id ID] [--add \"T\"] [--forget N]   what you found out about an app; `launch` shows it next time
  shot    [--id ID] [--out f.png] [--max-width 1280]     boxes for passwords and card numbers are blacked out where the app
                                       reports them
  shot ... --mark x,y,w,h=NOTE [--mark ...] [--show]   red boxes and notes (or x,y=NOTE, or \"Control=NOTE\"); --show opens it
  shot ... --pointer                   with a dot where the pointer is
  shot ... --without ID                the screen as it is without that window, and what is in front then (needs the compositor)
  text    [--id ID] [--region x,y,w,h] [--match T] [--lang eng]
                                       read text off the screen (needs tesseract): for what `tree` cannot see
  ask     --text \"QUESTION\" [--timeout S]   yes or no from the person, in a small window on their screen: YES, or an error when they
                                       say no or do not answer. Only their own mouse can press Yes. Without --timeout a question
                                       waits 2 minutes, or 5 when they have not touched mouse or keyboard for 2 minutes
  ask     --text \"QUESTION\" --choice \"LABEL (Recommended)=WHAT IT MEANS\" --choice \"LABEL=...\" [--many]   two to four answers to choose from,
                                       and a last row for a short one of their own: ANSWER A \"LABEL\", or ANSWER in their own words: \"...\".
                                       --many: boxes to tick, for several answers. Several questions in one go, up to 6: each --text begins the next
                                       one, with its own --choice behind it. They come one after the other, \"2 of 4\", and print a line each
  ask     --text \"QUESTION\" --write   a question they answer by writing, in a field with room for it: ANSWER in their own words: \"...\"
  draw    --id ID --mark \"Control=NOTE\" [--mark ...] [--shape circle|box|arrow] [--wait] [--timeout S]   circles, boxes and arrows on the
                                       live screen, numbered when there are several, to show the person where to press; also --mark x,y,w,h=NOTE
                                       or x,y=NOTE. Each goes when it is pressed, all with Esc or after S seconds (120). --wait: until all are
                                       pressed (DONE, or NOT_DONE and what is left)
  draw    --clear                      take them away
  click|key ... --ask \"QUESTION\"        the same beside what is to be pressed, which is then pressed only after a yes
  sound                                which apps play sound now
  sound   --record SECONDS [--app A | --id ID] [--timeout S] [--out F.wav]
                                       write what that app plays to a file (without --app: all that is heard), for a program
                                       that can hear; --timeout waits until it plays. Never the microphone
  panes   [--pane %N] [--lines N]      tmux panes, or what one shows
  panes   --pane %N --new [--timeout N]     only what it wrote since you last looked; --timeout waits until the command is over
  send    --pane %N [--text T] [--keys K] [--timeout N]     type into a tmux pane without taking the focus; after enter it shows
                                       what the command wrote, and whether it still runs
  page    [--tab N] [--full] [--max N]   read a Chromium page as Markdown through its DevTools port (--port 9222)
  page    ADDRESS [...]                the same of an address, out of sight: no tab opens, the person's screen stays as it is
  page ... --numbered                  with numbers before the lines, to point at one; or
  page ... --changes                   only what came and went since this address was last read with --changes. A clock, or an
                                       age such as 3 minutes ago that only grew, is no change
  page ... --match WORDS               only lines with these words, also of the changes
  page ... --changes --timeout S [--every S]   wait until something is new, and look every 300 s: run it in the background
  page    [--tab N] --check            whether sites can see that a program drives this browser; no site is asked
  page    [--tab N] [--into FIELD [--nth N]] [--words W] [--type T] [--keys K]   type into it in the background: the real keyboard and
                                       pointer stay free. --words marks just those words in it, and --type then writes over them
  type    --id ID (--text T | --file F)   key by key, however long; F may be - for a pipe. Never presses Enter; a line break is typed as one
  type    --id ID --match NAME --text T    what the field of that name shall hold, read back: the same as `fill`
  edit    --id ID --words \"OLD\" --text \"NEW\" [--match FIELD] [--nth N]   other words in the place of these, in any text that can be
                                       written in; the rest is not touched. --text \"\" takes them out; --before W or --after W, in the
                                       place of --words, puts the new ones in there
  select  --id ID (--words W | --from W --till W) [--match FIELD] [--nth N]   marks just these words, also in a text that is only to be
                                       read, and looks at what is marked. Then `key` (ctrl+b, ctrl+c, delete), `type` or `drag` acts on them;
                                       --before W or --after W puts the text cursor there
  paste   --id ID (--text T | --file F)   a table into a spreadsheet, or more than 10000 characters; anything else is typed.
                                       --keys ctrl+v: pasted all the same, when the person asks for that
  key     --id ID --keys \"ctrl+s enter\"
  shortcuts [--id ID] [--match W]      keyboard shortcuts of the desktop, or of one app, in `key --keys` form
  hover   --id ID (--x N --y N | --match NAME)   point without clicking (tooltips, hover menus)
  run     [--name N] [--check CMD] [--check-timeout S] [--limit S] [--quiet] -- script    record steps, check the result, notify
  task    add FILE.sh | list | open NAME | remove NAME   a saved script as a small app: in the menu, with a window that asks
  task    run NAME [QUESTION=ANSWER ...] [--table FILE] [--again failed|all] [--plan]   without the window; a table goes row
                                       by row, and the same command goes on where it stopped
  task    at NAME WHEN [QUESTION=ANSWER ...] [--table FILE]   by itself: 'weekdays 08:30', 'monthly 1 09:00', 'every 30 minutes';
                                       off ends it, and without WHEN it tells when it runs next and what came of it last
  record  start [--name N] | wait | stop | list | show [ID] | draft [ID] [--out F] | forget ID|all
                                       watch the user do a task once, then draft a script that does it
  film    [--out FILE.mp4 | FILE.png] [--wide]   the last job as a film for a phone (or a large screen), or on one picture
  diary   [--days N] [--match WORD]    what was done on this computer, day by day (off, on, forget)
  pace    [calm | quick]               calm (as it comes): what is used is scrolled into view and framed, the pointer travels
                                       and text is typed, so that the user can follow; quick leaves that out. HAND_PACE=quick
                                       before a command does so once
  runs | report [--id RUN | --name N]  past runs; an HTML report of one
  righthand [--quiet]                  the person's own assistant in the notification area; --quiet shows only its icon
  (also: click --mod ctrl+shift --triple, scroll --mod ctrl, key --hold SECONDS, shot --region x,y,w,h)
  click   --id ID (--x N --y N | --match NAME [--role R]) [--button 3] [--double]
          --timeout S waits for the control; --nth N takes the Nth of several alike; --role R alone also works;
          --want on|off leaves a check box alone that is already so; --ocr \"Words\" clicks what is written there;
          --at X,Y counts from the window's corner; --pic X,Y is a point as you see it on the last `shot` of it,
          refused when that spot shows something else by now
          --hold S keeps the button down that long, or with --until WORDS until they are in the window
          --button left, middle, right, or 1-9: 8 back, 9 forward
          a named or seen thing is pressed at a slightly different spot each time, as by hand; --spot 90%,50% is just that part of
          it (how far along, how far down), --spot middle its middle: for a slider, a split button, one end of a bar
  drag    --id ID FROM TO [--button N]     FROM: --match NAME, --seen N, --ocr WORDS, --pic X,Y, --at X,Y or --x N --y N, with --spot;
          TO: --onto NAME (or \"#N\" of `look`; --onto-id ID when it is in another window, --onto-spot 50%,90%), --by DX,DY or --x2 N --y2 N
  scroll  --id ID --amount N [--match NAME | --x N --y N]     positive = up; over the thing that is named
  scroll  --id ID --to \"WORDS\" [--x N --y N]  until they show; jumps through sorted lists, says where they are
  tile    --id ID --to left|right|top|bottom|full
  move    --id ID [--x N --y N] [--width N --height N]
  focus | maximize | unmaximize | minimize | close  --id ID
  fullscreen --id ID [--off]
  workspace --to N
After click, press, key and type a line says what it did: OPENED, CLOSED, CHANGED x,y,w,h, NO_CHANGE, or BUSY (it does not answer yet: wait, do not repeat).
A window may be given as --title TEXT instead of --id: part of its title, or its app where no title fits.";

const COMMANDS: &[(&str, &[&str])] = &[("doctor", &["json"]), ("demo", &[]), ("begin", &["job"]), ("launch", &[]), ("end", &[]), ("windows", &[]), ("find", &["app", "title", "timeout", "dialog", "not"]), ("shortcuts", &["id", "title", "match", "max"]), ("hover", &["id", "title", "x", "y", "match", "role", "index", "nth", "timeout", "at", "seen", "pic", "ocr", "spot"]),
    ("fill", &["id", "title", "field", "press"]), ("notes", &["id", "title", "app", "add", "forget"]), ("look", &["id", "title", "match", "max", "marks", "out", "plain", "name", "changes", "full"]), ("tree", &["id", "title", "match", "max", "full", "compact", "changes"]), ("press", &["id", "title", "match", "role", "action", "index", "nth", "timeout"]),
    ("wait", &["id", "title", "text", "gone", "timeout", "closed", "notification", "app"]), ("set", &["id", "title", "match", "role", "value", "index", "nth", "timeout"]),
    ("shot", &["id", "title", "out", "max-width", "region", "mark", "show", "pointer", "without"]), ("film", &["out", "wide"]), ("draw", &["id", "title", "mark", "shape", "timeout", "wait", "clear"]), ("text", &["id", "title", "region", "match", "lang", "max"]), ("apps", &["match"]), ("ask", &["text", "choice", "many", "write", "timeout"]), ("sound", &["record", "app", "id", "title", "timeout", "out"]), ("panes", &["pane", "lines", "new", "timeout"]), ("send", &["pane", "text", "keys", "timeout"]),
    ("page", &["open", "port", "tab", "check", "max", "full", "numbered", "changes", "match", "timeout", "every", "into", "nth", "type", "keys", "words"]), ("type", &["id", "title", "text", "file", "direct", "match"]),
    ("select", &["id", "title", "words", "from", "till", "before", "after", "match", "role", "index", "nth"]), ("edit", &["id", "title", "words", "from", "till", "before", "after", "match", "role", "index", "nth", "text"]),
    ("paste", &["id", "title", "text", "file", "keys", "direct"]), ("key", &["id", "title", "keys", "hold", "ask"]),
    ("click", &["id", "title", "x", "y", "button", "double", "match", "role", "index", "direct", "mod", "triple", "nth", "timeout", "want", "hold", "until", "ocr", "at", "seen", "cell", "pic", "like", "beside", "near", "ask", "spot"]), ("drag", &["id", "title", "match", "role", "index", "nth", "timeout", "ocr", "seen", "pic", "x", "y", "x2", "y2", "button", "at", "by", "spot", "onto", "onto-id", "onto-spot"]),
    ("scroll", &["id", "title", "to", "amount", "x", "y", "sideways", "mod", "match", "role", "index", "nth", "timeout", "at", "seen", "pic", "ocr", "spot"]), ("tile", &["id", "title", "to"]),
    ("move", &["id", "title", "x", "y", "width", "height"]), ("focus", &["id", "title"]),
    ("maximize", &["id", "title"]), ("unmaximize", &["id", "title"]), ("fullscreen", &["id", "title", "off"]), ("minimize", &["id", "title"]), ("close", &["id", "title"]), ("workspace", &["to"])];

/// Options that stand alone, without a value.
const FLAGS: &[&str] = &["many", "write", "new", "wait", "clear", "double", "compact", "changes", "sideways", "direct", "json", "triple", "show", "full", "off", "pointer", "closed", "marks", "plain", "dialog", "check", "wide", "numbered"];

/// The line that was probably meant when words stand without an option: all of them as one text, under the option such words
/// are for. Only a line that is accepted is given, so it is tried here first.
fn suggested(v: &[String], allowed: &[&str]) -> Option<Vec<String>> {
    let (mut line, mut bare, mut i) = (vec![v[0].clone()], vec![], 1);
    while i < v.len() {
        match v[i].strip_prefix("--") {
            Some(k) if FLAGS.contains(&k) => { line.push(v[i].clone()); i += 1 }
            Some(_) => { line.extend_from_slice(v.get(i..i + 2)?); i += 2 }
            None => { bare.push(v[i].as_str()); i += 1 }
        }
    }
    let option = ["match", "text", "keys", "to"].iter().find(|o| allowed.contains(o) && !(line[0] == "type" && **o == "match") && !line.iter().any(|w| w.strip_prefix("--") == Some(o)))?;
    if bare.is_empty() || bare[0].starts_with('-') { return None }
    line.extend([format!("--{option}"), bare.join(" ")]);
    Args::parse(line.clone()).is_ok().then_some(line)
}

/// A word as a shell takes it back unchanged.
fn shell_word(w: &str) -> String {
    if !w.is_empty() && w.chars().all(|c| c.is_alphanumeric() || "-_./:=,+@%".contains(c)) { w.into() } else { format!("'{}'", w.replace('\'', "'\\''")) }
}

/// Nothing may hang for ever; long texts and long waits get longer, and the person's time to answer or to press is not the command's.
fn time_limit(a: &Args) -> u32 {
    let text = a.get("text").map(|t| t.len() as u32 / 20).unwrap_or(0) + a.get("record").and_then(|t| t.parse::<u32>().ok()).unwrap_or(0).min(3600);
    let timeout = a.get("timeout").and_then(|t| t.parse::<u32>().ok());
    let questions = 1 + a.get("more").map_or(0, |m| m.split('\u{1e}').filter(|w| *w == "--text").count().min(ask::SEVERAL) as u32);
    let person = ask::LONGEST_WAIT.max(draw::LONGEST) as u32 + 100;
    90 + text + if a.cmd == "ask" || a.get("ask").is_some() { person * questions } else {
        // without --timeout a drawing stays for a time of its own
        let extra = timeout.unwrap_or(if a.cmd == "draw" { draw::STAYS as u32 } else { 0 });
        extra.min(if a.cmd == "page" { 86_500 } else if a.get("notification").is_some() || a.cmd == "sound" { 3600 } else if a.cmd == "draw" { person } else { 300 })
    }
}

struct Args { cmd: String, opt: HashMap<String, String> }

impl Args {
    fn parse(mut v: Vec<String>) -> R<Args> {
        let usage = |f: Fail| f.next("run with no arguments to see the full usage");
        let cmd = v[0].clone();
        let Some((_, allowed)) = COMMANDS.iter().find(|c| c.0 == cmd) else {
            return Err(usage(Fail::new("UNKNOWN_COMMAND", format!("there is no command {cmd:?}"))
                .found(format!("commands: {}", COMMANDS.iter().map(|c| c.0).collect::<Vec<_>>().join(" ")))));
        };
        let mut opt: HashMap<String, String> = HashMap::new();
        // each --text of `ask` begins a question of its own, with the choices behind it
        if cmd == "ask" {
            if let Some(next) = v.iter().enumerate().filter(|(i, w)| *w == "--text" && v[i - 1] != "--choice").map(|p| p.0).nth(1) {
                let rest = v.split_off(next);
                opt.insert("more".into(), rest.join("\u{1e}"));
            }
        }
        let mut i = 1;
        while i < v.len() {
            // a form's fields need no --field before each
            if cmd == "fill" && !v[i].starts_with("--") && v[i].contains('=') { v.insert(i, "--field".into()) }
            // nor do the words that say what the job is
            if cmd == "begin" && !v[i].starts_with("--") { let words = v.split_off(i).join(" "); v.extend(["--job".into(), words]); }
            // nor does an address to read
            if cmd == "page" && !v[i].starts_with("--") && (v[i].contains(['.', '/']) || v[i].starts_with("localhost")) { v.insert(i, "--open".into()) }
            let Some(k) = v[i].strip_prefix("--").filter(|k| allowed.contains(k)) else {
                let mut f = Fail::new("UNKNOWN_OPTION", format!("{cmd} does not take {:?}", v[i]));
                if let Some(line) = suggested(&v, allowed) { f = f.next(format!("say what it is: hand {}", line.iter().map(|w| shell_word(w)).collect::<Vec<_>>().join(" "))) }
                return Err(usage(f.found(format!("options for {cmd}: {}", allowed.iter().map(|a| format!("--{a}")).collect::<Vec<_>>().join(" ")))));
            };
            if FLAGS.contains(&k) { opt.insert(k.into(), String::new()); i += 1; continue }
            let val = v.get(i + 1).ok_or_else(|| usage(Fail::new("MISSING_VALUE", format!("--{k} needs a value"))))?;
            // --mark may be given several times
            if k == "mark" || k == "field" || k == "choice" || k == "name" && cmd == "look" { opt.entry(k.into()).and_modify(|v: &mut String| { v.push('\u{1f}'); v.push_str(val) }).or_insert_with(|| val.clone()); }
            else { opt.insert(k.into(), val.clone()); }
            i += 2;
        }
        if cmd == "type" && opt.contains_key("file") {
            if opt.contains_key("text") { return Err(usage(Fail::new("TWO_TEXTS", "type takes --text or --file, not both").next("nothing was sent"))) }
            let t = words(&Args { cmd: cmd.clone(), opt: opt.clone() })?;
            opt.remove("file"); opt.insert("text".into(), whole_file(&t).into());
        }
        // text for a field that is named is the same as filling it in: found, written and read back
        if let ("type", Some(name), Some(text)) = (cmd.as_str(), opt.get("match").cloned(), opt.get("text").cloned()) {
            if name.contains('=') { return Err(Fail::new("BAD_FIELD", format!("{name:?} cannot be the name of a field here, as it holds a =")).next("name a part of it without the =")) }
            opt.retain(|k, _| k == "id" || k == "title");
            opt.insert("field".into(), format!("{name}={text}"));
            return Ok(Args { cmd: "fill".into(), opt });
        }
        Ok(Args { cmd, opt })
    }
    fn get(&self, k: &str) -> Option<&str> { self.opt.get(k).map(|s| s.as_str()) }
    fn need(&self, k: &str) -> R<&str> {
        self.get(k).ok_or_else(|| Fail::new("MISSING_OPTION", format!("{} needs --{k}", self.cmd)).next("run with no arguments to see the full usage"))
    }
    fn num(&self, k: &str) -> R<i32> {
        let v = self.need(k)?;
        v.parse().map_err(|_| Fail::new("NOT_A_NUMBER", format!("--{k} must be a whole number, got {v:?}")).next("write it in digits only, without units or decimals"))
    }
}

fn listing(s: &X) -> Vec<(u32, Rect, String)> {
    // managed windows (the taskbar included), then open menus and launchers
    let managed = s.windows().into_iter().filter_map(|w| s.geometry(w).ok().map(|g| (w, g, s.title(w))))
        .filter(|(_, g, _)| g.w > 20 && g.h > 20);   // small dialogs are real windows
    let popups = s.popups().into_iter().filter_map(|w| s.geometry(w).ok().map(|g| (w, g, format!("(popup) {}", s.title(w)))))
        .filter(|(_, g, _)| g.w > 60 && g.h > 40);
    managed.chain(popups).filter(|(_, _, t)| !t.ends_with(glow::TITLE)).collect()
}
fn lines(v: &[(u32, Rect, String)]) -> String {
    v.iter().map(|(w, g, t)| format!("{w}  {}  {t:?}", g.text())).collect::<Vec<_>>().join("\n      ")
}

fn target(s: &X, a: &Args) -> R<u32> {
    let all = listing(s);
    if let Some(id) = a.get("id") {
        let n = id.strip_prefix("0x").map(|h| u32::from_str_radix(h, 16)).unwrap_or_else(|| id.parse());
        return match n.ok().filter(|n| s.windows().contains(n) || s.is_popup(*n)) {
            Some(w) => Ok(w),
            None => Err(Fail::new("NO_SUCH_WINDOW", format!("no open window has id {id:?}; it may have closed or been reopened"))
                .found(format!("open now:\n      {}", lines(&all))).next("retry with one of these ids")),
        };
    }
    let Some(t) = a.get("title") else {
        return Err(Fail::new("NO_TARGET", format!("{} needs --id or --title", a.cmd)).found(format!("open now:\n      {}", lines(&all))));
    };
    let mut hit: Vec<_> = all.iter().filter(|w| w.2.to_lowercase().contains(&t.to_lowercase())).cloned().collect();
    // terminals and editors change their title all the time: their app does not
    if hit.is_empty() { hit = all.iter().filter(|w| s.class(w.0).contains(&t.to_lowercase())).cloned().collect(); }
    match hit.len() {
        1 => Ok(hit[0].0),
        0 => Err(Fail::new("WINDOW_NOT_FOUND", format!("no window title or app contains {t:?}"))
            .found(format!("open now (current workspace and others):\n      {}", lines(&all)))
            .next("retry with --id from this list; if the app is not there, start it and wait a few seconds")),
        n => Err(Fail::new("AMBIGUOUS_TITLE", format!("{n} windows match {t:?}; guessing could act on the wrong one"))
            .found(format!("matches:\n      {}", lines(&hit))).next("retry with --id")),
    }
}

fn on_target(s: &X, w: u32, px: i32, py: i32) -> R<()> {
    let rects = s.own_rects(w)?;
    if rects.iter().any(|r| r.has(px, py)) {
        // inside our window, but something else may be lying on top of that spot
        let in_popup = rects.iter().skip(1).any(|r| r.has(px, py));
        let mut on_top = s.window_at(px, py);
        // a notification over the spot closes by itself: wait for it rather than give up, since a click would go to it
        let until = std::time::Instant::now() + std::time::Duration::from_secs(8);
        while let Some(top) = on_top.filter(|&t| !in_popup && t != w && s.is_notification(t)) {
            if std::time::Instant::now() > until {
                return Err(Fail::new("COVERED", format!("a notification has been on top of {px},{py} for 8 s; nothing was sent"))
                    .found(format!("on top: {top} ({:?}); a click there would go to the notification and could start its action", s.title(top)))
                    .next("wait for it to close, or `move` or `tile` the window clear of that corner"));
            }
            std::thread::sleep(std::time::Duration::from_millis(200));
            on_top = s.window_at(px, py);
        }
        // the pane of the assistant is glowhand's own, and in the way of its own hands
        if let Some(top) = on_top.filter(|&t| !in_popup && t != w && s.is_pane(t)) {
            if turn::theirs() { return Err(turn::fail()) }
            s.let_behind(top)?;
            s.raise(w)?;
            for _ in 0..20 { std::thread::sleep(std::time::Duration::from_millis(50)); on_top = s.window_at(px, py); if on_top != Some(top) { break } }
        }
        return match on_top {
            Some(top) if !in_popup && top != w => Err(Fail::new("COVERED", format!("another window is on top of {px},{py}; nothing was sent"))
                .found(format!("on top: {top} ({:?})", s.title(top)))
                .next(format!("`move` or `tile` window {w} clear of it, or `minimize --id {top}` if that is yours to hide"))),
            _ => Ok(()),
        };
    }
    let (sw, sh) = s.screen_size();
    let at = s.window_at(px, py).map(|o| format!("that point belongs to {o} ({:?})", s.title(o))).unwrap_or_else(|| "nothing of yours is at that point".into());
    let mut f = Fail::new("NOT_ON_TARGET", format!("{px},{py} is outside the target window; nothing was sent"))
        .found(format!("target covers {}; screen is {sw}x{sh}", rects[0].text())).found(at);
    // the usual slip: a point read off a picture
    if px <= rects[0].w && py <= rects[0].h { f = f.found("the point fits inside the window's size: you may have used window-relative or screenshot coordinates").next(format!("a point read off the last picture goes in as it is: `click --id {w} --pic {px},{py}`")); }
    Err(f.next("take screen coordinates from `tree` or `look`"))
}

/// `--mod ctrl+shift` as key symbols: modifiers only.
fn modifiers(a: &Args) -> R<Vec<u32>> {
    let Some(m) = a.get("mod") else { return Ok(vec![]) };
    m.split('+').map(|n| match n.to_lowercase().as_str() {
        "ctrl" | "control" => Ok(0xffe3), "shift" => Ok(0xffe1), "alt" => Ok(0xffe9), "super" => Ok(0xffeb),
        other => Err(Fail::new("NOT_A_MODIFIER", format!("{other:?} cannot be held for a click or scroll")).next("use ctrl, shift, alt or super, joined with +")),
    }).collect()
}

/// "ctrl+shift+t" -> its key names; "ctrl++" and "+" mean the plus key itself.
fn parts(combo: &str) -> Vec<&str> {
    match combo.strip_suffix('+') {
        Some(rest) if rest.is_empty() || rest.ends_with('+') => rest.split('+').filter(|p| !p.is_empty()).chain(["+"]).collect(),
        _ => combo.split('+').collect(),
    }
}

fn keysym(name: &str) -> R<u32> {
    let l = name.to_lowercase();
    Ok(match l.as_str() {
        "ctrl" | "control" => 0xffe3, "shift" => 0xffe1, "alt" => 0xffe9, "super" | "win" | "meta" => 0xffeb,
        "enter" | "return" => 0xff0d, "esc" | "escape" => 0xff1b, "tab" => 0xff09, "backspace" => 0xff08,
        "delete" | "del" => 0xffff, "space" => 0x20, "left" => 0xff51, "up" => 0xff52, "right" => 0xff53, "down" => 0xff54,
        "cmd" | "command" => 0xffe3, "option" => 0xffe9, "altgr" => 0xfe03, "menu" | "contextmenu" => 0xff67,
        "capslock" => 0xffe5, "numlock" => 0xff7f, "scrolllock" => 0xff14, "pause" => 0xff13, "plus" => 0x2b, "minus" => 0x2d,
        "arrowleft" => 0xff51, "arrowup" => 0xff52, "arrowright" => 0xff53, "arrowdown" => 0xff54, "pgup" => 0xff55, "pgdn" => 0xff56,
        "kp_enter" => 0xff8d, "kp_add" => 0xffab, "kp_subtract" => 0xffad, "kp_multiply" => 0xffaa, "kp_divide" => 0xffaf, "kp_decimal" => 0xffae,
        k if k.len() == 4 && k.starts_with("kp_") && k.as_bytes()[3].is_ascii_digit() => 0xffb0 + u32::from(k.as_bytes()[3] - b'0'),
        "volumeup" => 0x1008_ff13, "volumedown" => 0x1008_ff11, "mute" => 0x1008_ff12, "playpause" => 0x1008_ff14,
        "nexttrack" => 0x1008_ff17, "prevtrack" => 0x1008_ff16, "brightnessup" => 0x1008_ff02, "brightnessdown" => 0x1008_ff03,
        "home" => 0xff50, "end" => 0xff57, "pageup" => 0xff55, "pagedown" => 0xff56, "print" => 0xff61, "insert" => 0xff63,
        _ => {
            if let Some(n) = l.strip_prefix('f').and_then(|n| n.parse::<u32>().ok()).filter(|n| (1..=24).contains(n)) { 0xffbd + n }
            else if l.chars().count() == 1 { l.chars().next().unwrap() as u32 }
            else {
                return Err(Fail::new("UNKNOWN_KEY", format!("{name:?} is not a key name"))
                    .found("known: ctrl shift alt super enter esc tab backspace delete space arrows home end pageup pagedown insert print f1-f24 menu capslock kp_0..kp_9 kp_enter volumeup volumedown mute playpause and single characters")
                    .next("join with + for chords, separate presses with spaces; use `type` for words"));
            }
        }
    })
}

pub fn on_path(program: &str) -> bool {
    std::env::var("PATH").unwrap_or_default().split(':').any(|d| std::path::Path::new(d).join(program).is_file())
}

const MENU_REST_MS: u64 = 600;

/// Which mouse button `--button` asks for.
fn button(a: &Args) -> R<u8> {
    if a.get("button").is_none() { return Ok(1) }
    // by its name too, as people call it
    if let Some(n) = a.get("button").and_then(|b| ["left", "middle", "right"].iter().position(|n| b.eq_ignore_ascii_case(n))) { return Ok(n as u8 + 1) }
    let known = "left, middle, right, or 8 back, 9 forward; use `scroll` for the wheel";
    match a.num("button").map_err(|_| Fail::new("BAD_BUTTON", format!("there is no mouse button {:?}", a.get("button").unwrap_or(""))).next(known))? {
        n @ (1..=3 | 8 | 9) => Ok(n as u8),
        n => Err(Fail::new("BAD_BUTTON", format!("there is no mouse button {n} to press")).next(known)),
    }
}

fn paste_keys(s: &X, w: u32) -> String {
    let cls = s.class(w);
    if cls.contains("kitty") {
        let conf = std::env::var("HOME").ok().and_then(|h| std::fs::read_to_string(h + "/.config/kitty/kitty.conf").ok()).unwrap_or_default();
        if conf.lines().any(|l| l.starts_with("map ctrl+v paste_from_clipboard")) { return "ctrl+v".into() }
        return "ctrl+shift+v".into();
    }
    if ["terminal", "ptyxis", "alacritty", "tilix", "konsole"].iter().any(|t| cls.contains(t)) { "ctrl+shift+v".into() } else { "ctrl+v".into() }
}

fn serve_clipboard(items: &[clip::Item]) -> R<std::process::Child> {
    let fail = |e: std::io::Error| Fail::new("CLIPBOARD_HELPER", "could not start the clipboard helper; nothing was pasted").found(e.to_string()).next("use `type` for short text");
    let mut child = Command::new(std::env::current_exe().map_err(fail)?).arg("__clip")
        .stdin(Stdio::piped()).stdout(Stdio::null()).stderr(Stdio::null()).spawn().map_err(fail)?;
    child.stdin.take().unwrap().write_all(&clip::encode(items)).map_err(fail)?;
    Ok(child)
}

/// Gives the person back what they had copied. The helper is waited for: what they paste next must not be the agent's text.
fn give_back(s: &X, old: &[clip::Item]) -> R<()> {
    let clip = s.atom("CLIPBOARD")?;
    let was = s.owner(clip);
    if old.is_empty() { return s.clipboard_clear() }
    let _ = serve_clipboard(old)?;
    for _ in 0..200 { let now = s.owner(clip); if now != 0 && now != was { return Ok(()) } sleep(15); }
    println!("NOTE the previous clipboard is not back yet, 3 s after the paste; check before relying on it");
    Ok(())
}

/// A file ends its last line; what is written from it does not begin another one.
fn whole_file(t: &str) -> &str { t.strip_suffix('\n').unwrap_or(t) }

/// What is to be written: said in the command, in a file, or through a pipe.
fn words(a: &Args) -> R<String> {
    let mut t = String::new();
    match a.get("file") {
        Some("-") => { std::io::stdin().read_to_string(&mut t).map_err(|e| Fail::new("CANNOT_READ_FILE", "what came through the pipe is not text").found(e.to_string()))?; Ok(t) }
        Some(f) => { std::fs::File::open(f).and_then(|mut h| h.read_to_string(&mut t))
            .map_err(|e| Fail::new("CANNOT_READ_FILE", format!("cannot read {f:?} as text")).found(e.to_string()).next("pass an existing UTF-8 file"))?; Ok(t) }
        None => a.get("text").map(String::from).ok_or_else(|| Fail::new("MISSING_OPTION", format!("{} needs --text or --file", a.cmd))),
    }
}

fn paste(s: &X, w: u32, text: &str, keys: Option<&str>) -> R<()> {
    if text.len() > 1 << 20 {
        return Err(Fail::new("TEXT_TOO_LARGE", format!("{} bytes is more than the 1 MiB paste limit", text.len())).next("write the file to disk and open it in the app instead"));
    }
    s.focus(w)?;
    let (old, lost) = s.clipboard_save()?;
    let mut helper = serve_clipboard(&s.clipboard_text_items(text)?)?;
    let mut ok = false;
    for _ in 0..80 { sleep(30); if s.clipboard_get()?.as_deref() == Some(text) { ok = true; break } }
    if !ok {
        // or it would take the clipboard later on, when nobody expects it
        let _ = helper.kill();
        let _ = helper.wait();
        sleep(30);
        if s.owner(s.atom("CLIPBOARD")?) == 0 { give_back(s, &old)? }
        return Err(Fail::new("CLIPBOARD_MISMATCH", "the clipboard did not hold the text, so nothing was pasted")
            .found("a clipboard manager may be overriding it").next("retry once; if it repeats, use `type`"));
    }
    let ours = s.owner(s.atom("CLIPBOARD")?);
    s.focus(w)?;
    let combo = keys.map(String::from).unwrap_or_else(|| paste_keys(s, w));
    let syms = parts(&combo).into_iter().map(keysym).collect::<R<Vec<_>>>()?;
    s.chord(&syms)?;
    sleep(500);
    // never leave the pasted text behind, and never overwrite what has been copied since
    if s.owner(s.atom("CLIPBOARD")?) != ours && s.clipboard_get()?.as_deref() != Some(text) {
        println!("NOTE something new was copied during the paste; it was left on the clipboard");
    } else { give_back(s, &old)? }
    if lost { println!("NOTE part of the previous clipboard could not be kept") }
    println!("PASTED {} chars with {combo} (no Enter sent)", text.chars().count());
    Ok(())
}

/// libatspi prints its own warnings to stderr; keep them out of our error messages.
fn quietly<T>(f: impl FnOnce() -> T) -> T {
    unsafe {
        // not for programs started meanwhile: a helper that stays would keep the caller's pipe open, which then never ends
        let saved = libc::fcntl(2, libc::F_DUPFD_CLOEXEC, 3);
        let null = libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);
        libc::dup2(null, 2);
        let r = f();
        libc::dup2(saved, 2);
        libc::close(saved); libc::close(null);
        r
    }
}

/// The same for what is printed.
fn silently<T>(f: impl FnOnce() -> T) -> T {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    unsafe {
        let saved = libc::fcntl(1, libc::F_DUPFD_CLOEXEC, 3);
        let null = libc::open(c"/dev/null".as_ptr(), libc::O_WRONLY | libc::O_CLOEXEC);
        libc::dup2(null, 1);
        let r = f();
        let _ = std::io::stdout().flush();
        libc::dup2(saved, 1);
        libc::close(saved); libc::close(null);
        r
    }
}

fn access(s: &X, w: u32) -> R<(A11y, Vec<a11y::Node>)> {
    quietly(|| read_access(s, w))
}

/// As `access`, with the controls where the picture shows them, for toolkits that only add up where they are.
fn access_drawn(s: &X, w: u32) -> R<(A11y, Vec<a11y::Node>)> {
    let (ax, mut nodes) = access(s, w)?;
    if ax.added_up.get() {
        if let Ok((at, pic)) = s.content(w).and_then(|c| s.picture(c, None)) { places::correct(&pic, (at.x, at.y), &mut nodes, |r| kind_of(r).is_some()) }
    }
    Ok((ax, nodes))
}

/// Whether what this holds may be kept or told: no password, card or code.
fn holds_nothing_secret(ax: &A11y, n: &a11y::Node) -> bool { n.role != "password text" && !ax.secret(n) && (kind_of(&n.role) != Some("input") || fill::refuse_box(ax, n).is_ok()) }

/// Every control of a window, those that are scrolled out of view as well.
fn hidden_too(s: &X, w: u32, ax: &A11y) -> Vec<a11y::Node> {
    let w = frame_of(s, w);
    let Ok(view) = s.content(w) else { return vec![] };
    ax.include_hidden.set(true);
    let root = ax.root(&s.title(w), s.pid(w), (view.x, view.y, view.w, view.h)).ok().flatten();
    let all = root.map(|r| quietly(|| { let mut n = ax.nodes(r, (view.x, view.y, view.w)); borrow_names(ax, &mut n); n })).unwrap_or_default();
    ax.include_hidden.set(false);
    all
}

fn root_of(s: &X, w: u32) -> R<(A11y, *mut std::os::raw::c_void)> {
    let a = A11y::load()?;
    let g = s.content(w)?;
    let root = a.root(&s.title(w), s.pid(w), (g.x, g.y, g.w, g.h)).ok().flatten()
        .ok_or_else(|| Fail::new("NO_ACCESSIBILITY", "this app does not expose its controls").next("`hand tree --id` on it says why"))?;
    Ok((a, root))
}

/// The window an open menu belongs to, for anything else itself. Apps tell of a menu as a part of that window: its size and place are
/// what theirs are to be compared with, and at double size the menu's own would make everything half as large.
fn frame_of(s: &X, w: u32) -> u32 {
    if !s.is_popup(w) { return w }
    let pid = s.pid(w);
    let same = |o: &u32| pid != 0 && *o != w && s.pid(*o) == pid;
    let all = s.windows();
    // the window it says it stands before; else the one in use
    let before = s.transient_for(w).filter(|o| all.contains(o) && same(o));
    before.or_else(|| Some(s.active()).filter(|o| all.contains(o) && same(o))).or_else(|| all.iter().copied().rev().find(same)).unwrap_or(w)
}

/// What is in a menu that belongs to no window, or in one that opens out of it. Under it lies the window of the app, whose controls are not the menu's.
fn free_menu(s: &X, a: &A11y, w: u32) -> Option<Vec<a11y::Node>> {
    if !s.is_popup(w) { return None }
    let (pid, at) = (s.pid(w), s.content(w).ok()?);
    if pid == 0 { return None }
    // the app counts the soft shadow round it, or not
    let read = |p: u32| [s.geometry(p), s.content(p)].into_iter().flatten().find_map(|g| Some(a.nodes(a.free_menu(pid, (g.x, g.y, g.w, g.h))?, (g.x, g.y, g.w))));
    if let Some(n) = read(w) { return Some(n) }
    s.popups().into_iter().filter(|p| *p != w && s.pid(*p) == pid).filter_map(read)
        .find(|n| n.iter().any(|n| n.role.contains("menu item") && at.has(n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2)))
}

fn read_access(s: &X, w: u32) -> R<(A11y, Vec<a11y::Node>)> {
    let owner = s.pid(w);
    let state = std::fs::read_to_string(format!("/proc/{owner}/stat")).ok().and_then(|t| t.rsplit(')').next().and_then(|r| r.trim().chars().next()));
    if matches!(state, Some('T' | 't')) {
        return Err(Fail::new("APP_NOT_ANSWERING", format!("the app behind window {w} is paused (stopped process {owner}), so nothing was read or sent"))
            .next("ask the user to resume it, or close it if they agree"));
    }
    let a = A11y::load()?;
    if let Some(nodes) = free_menu(s, &a, w) { return Ok((a, nodes)) }
    let frame = frame_of(s, w);
    let title = s.title(frame);
    let g = s.content(frame)?;
    let found = a.root(&title, s.pid(w), (g.x, g.y, g.w, g.h)).map_err(|()| Fail::new("TWIN_WINDOWS", format!("two windows of this app are both titled {title:?} and cannot be told apart, so none was read"))
        .next("use `shot` and `click`, or `move` one of them elsewhere and retry"))?;
    let Some(root) = found else {
        let maps = std::fs::read_to_string(format!("/proc/{owner}/maps")).unwrap_or_default();
        let exe = std::fs::read_link(format!("/proc/{owner}/exe")).ok();
        let chromium = exe.and_then(|e| e.parent().map(|d| d.join("chrome_100_percent.pak").exists())).unwrap_or(false);
        let mut f = Fail::new("NO_ACCESSIBILITY", format!("{title:?} does not expose its controls; `tree` and `press` cannot see it"));
        let apps = a.apps();
        if chromium { f = f.found("it is built on Chromium or Electron, which only exposes controls when started with --force-renderer-accessibility"); }
        else if maps.contains("libQt") { f = f.found("it is a Qt app, which may need QT_ACCESSIBILITY=1 when started"); }
        f = f.found(format!("apps that do expose them: {}", if apps.is_empty() { "none".into() } else { apps.join(", ") }));
        let pid = s.pid(w);
        if std::fs::read_to_string(format!("/proc/{pid}/cgroup")).map(|c| c.contains("/snap.")).unwrap_or(false) {
            return Err(f.found(format!("process {pid} is a Snap package; its AppArmor confinement can block the accessibility bus, so restarting it does not help"))
                .next("continue with `shot` and `click`; `text` reads what is written there, with points to click")
                .next("if controls by name are essential, ask the user about a non-Snap install of this app"));
        }
        f = match a11y::setting_on() {
            Some(false) => f.found("the system accessibility setting is OFF")
                .next("continue with `shot` and `click`; `text` reads what is written there, with points to click")
                .next("optionally ask the user to turn on Settings > Accessibility > Enable assistive technologies, run `gsettings set org.gnome.desktop.interface toolkit-accessibility true`, and restart the app"),
            _ => f.found("the system accessibility setting is on, so this app was opened before it was turned on, or does not support it")
                .next("continue with `shot` and `click`; `text` reads what is written there, with points to click")
                .next("if the app holds no unsaved work, ask the user whether to restart it; Chromium and Electron apps also need --force-renderer-accessibility"),
        };
        return Err(f);
    };
    let mut nodes = a.nodes(root, (g.x, g.y, g.w));
    borrow_names(&a, &mut nodes);
    Ok((a, nodes))
}

const CONTROLS: &[&str] = &["text", "password text", "entry", "button", "push button", "toggle button", "check box",
    "radio button", "combo box", "spin button", "slider", "link", "menu item", "page tab"];

fn tree(s: &X, w: u32, a: &Args) -> R<()> {
    let (ax, nodes) = access_drawn(s, w)?;
    let want = a.get("match").map(|m| m.to_lowercase());
    if a.get("compact").is_some() { return compact(s, w, a, &ax, &nodes, want) }
    let max = if a.get("max").is_some() { a.num("max")? as usize } else { 200 };
    let mut shown = 0;
    for n in &nodes {
        let text = ax.text(n);
        if n.name.is_empty() && text.is_empty() && !CONTROLS.contains(&n.role.as_str()) { continue }
        if let Some(m) = &want { if !format!("{} {text}", n.name).to_lowercase().contains(m) { continue } }
        if shown == max { println!("... stopped at {max} lines; narrow with --match or raise --max"); break }
        let mut line = format!("{}{} {:?}", "  ".repeat(n.depth.min(12)), n.role, if kind_of(&n.role).is_some() { brief::name(&n.name, 80) } else { brief::text(&n.name, 80, want.as_deref()) });
        if !text.is_empty() && text != n.name { line += &format!(" text={:?}", brief::text(&text, 200, want.as_deref())) }
        let (x, y, wd, h) = n.rect;
        line += &format!(" @{x},{y} {wd}x{h}");
        for (label, state) in [(" focused", a11y::FOCUSED), (" checked", a11y::CHECKED), (" selected", a11y::SELECTED)] {
            if ax.has_state(n.obj, state) { line += label }
        }
        println!("{line}");
        shown += 1;
    }
    tell_cut();
    if shown == 0 {
        match want {
            Some(m) => println!("NO_MATCH for {m:?} among the {} controls this window tells about. It may show more than it tells, such as the files in a folder. Next: `hand look --id {w} --match '{}'` finds it on the picture; or scroll, and try again.", nodes.len(), m.replace('\'', "'\\''")),
            None => println!("NOTHING_EXPOSED: the window has no readable controls. Next: use `shot`."),
        }
    }
    Ok(())
}

/// A field or a switch without a name goes by the label beside it, as a person reads it: the nearest one in its row with
/// no other control in between, before it or else after it; for a field also the one right above.
fn borrow_names(ax: &A11y, nodes: &mut [a11y::Node]) {
    // some lists are called by what is chosen in them, and by something else after each choice: the label beside them stays
    let mut values = vec![];
    for (i, n) in nodes.iter_mut().enumerate() {
        if n.role == "combo box" && !n.name.trim().is_empty() && quietly(|| ax.choice(n.obj)).is_some_and(|c| c == n.name) { values.push((i, std::mem::take(&mut n.name))) }
    }
    // a number beside a field is a value, and a long text an explanation: neither is what it is called
    let words = |n: &a11y::Node| n.role == "label" && n.name.chars().filter(|c| c.is_alphabetic()).count() >= 2 && n.name.chars().count() <= 60 && n.rect.2 > 1 && n.rect.3 > 1;
    let control = |n: &a11y::Node| kind_of(&n.role).is_some_and(|k| k != "row") && n.rect.2 > 1;
    let mut names = vec![];
    for (i, n) in nodes.iter().enumerate() {
        let (x, y, w, h) = n.rect;
        if !n.name.trim().is_empty() || w <= 1 || !matches!(kind_of(&n.role), Some("input" | "password" | "toggle" | "check" | "combo" | "spin" | "slider")) || h > 120 { continue }
        let row = |o: &a11y::Node| { let m = o.rect.1 + o.rect.3 / 2; m >= y && m < y + h };
        let free = |from: i32, to: i32| !nodes.iter().any(|o| control(o) && row(o) && o.rect.0 >= from && o.rect.0 + o.rect.2 <= to && !std::ptr::eq(o, n));
        let before = nodes.iter().filter(|o| words(o) && row(o) && o.rect.0 + o.rect.2 <= x + 4 && free(o.rect.0 + o.rect.2, x)).min_by_key(|o| x - o.rect.0 - o.rect.2);
        let after = || nodes.iter().filter(|o| words(o) && row(o) && o.rect.0 + 4 >= x + w && o.rect.0 - x - w < 40 && free(x + w, o.rect.0)).min_by_key(|o| o.rect.0 - x - w);
        let above = || nodes.iter().filter(|o| matches!(kind_of(&n.role), Some("input" | "password" | "combo")) && words(o) && o.rect.1 + o.rect.3 <= y + 4 && y - o.rect.1 - o.rect.3 < o.rect.3 && o.rect.0 < x + w && x < o.rect.0 + o.rect.2).max_by_key(|o| o.rect.1);
        if let Some(l) = before.or_else(after).or_else(above) { names.push((i, l.name.trim().trim_end_matches(':').to_string())) }
    }
    for (i, name) in names { nodes[i].name = name }
    for (i, name) in values { if nodes[i].name.is_empty() { nodes[i].name = name } }
}

/// What a control is called for short: its first line, without the marks of menus and forms.
fn short_name(n: &str) -> String { n.trim().lines().next().unwrap_or("").trim().trim_end_matches(['…', ':']).trim_end_matches("...").trim().to_lowercase() }

fn is_within(a: (i32, i32, i32, i32), b: (i32, i32, i32, i32)) -> bool { a.0 >= b.0 && a.1 >= b.1 && a.0 + a.2 <= b.0 + b.2 && a.1 + a.3 <= b.1 + b.3 }

/// The short word for a kind of control, for those a person can use.
fn kind_of(role: &str) -> Option<&'static str> {
    Some(match role {
        "button" | "push button" => "btn", "toggle button" => "toggle", "check box" => "check", "radio button" => "radio",
        "text" | "entry" => "input", "password text" => "password", "combo box" => "combo", "spin button" => "spin",
        "slider" => "slider", "link" => "link", "menu item" | "check menu item" | "radio menu item" => "item",
        "menu" => "menu", "page tab" => "tab", "list item" | "tree item" | "table cell" => "row", _ => return None,
    })
}

/// One short line per usable control, with the point to click. Much cheaper to read than the full tree.
/// Every control on screen, in reading order: (position in the node list, kind, label, centre).
/// Their place in this list is the number `--index` takes, whatever --match or --max show.
fn controls(ax: &A11y, nodes: &[a11y::Node], area: Rect) -> (Vec<(usize, &'static str, String, i32, i32)>, usize) {
    let (mut out, mut outside) = (vec![], 0);
    let mut seen = std::collections::HashSet::new();
    for (i, n) in nodes.iter().enumerate() {
        let Some(short) = kind_of(&n.role) else { continue };
        let (x, y, wd, h) = n.rect;
        let (cx, cy) = (x.saturating_add(wd / 2), y.saturating_add(h / 2));
        let mut label: String = n.name.chars().filter(|c| *c != '\u{fffc}').collect::<String>().trim().replace('\n', " ");
        // a button without a name is still a button: leaving it out would hide that it is there
        if label.is_empty() && matches!(short, "btn" | "toggle" | "check" | "radio" | "combo" | "slider" | "spin" | "link") { label = "?".into() }
        if label.is_empty() && !matches!(short, "input" | "password") { continue }
        if wd <= 1 || h <= 1 || !area.has(cx, cy) { outside += 1; continue }
        if !seen.insert((short, label.clone(), cx, cy)) { continue }
        out.push((i, short, label, cx, cy));
    }
    let _ = ax;
    (out, outside)
}

/// Says it when a name or text above was shown in part.
fn tell_cut() { if brief::was_cut() { println!("NOTE … stands where part of a long name or text is left out: --full shows it whole, --match finds words anywhere in it") } }

fn compact(s: &X, w: u32, a: &Args, ax: &A11y, nodes: &[a11y::Node], want: Option<String>) -> R<()> {
    let max = if a.get("max").is_some() { a.num("max")? as usize } else { 80 };
    let (all, outside) = controls(ax, nodes, s.geometry(w)?);
    let (mut shown, mut more) = (0, 0);
    let (mut lines, mut prints): (Vec<String>, Vec<u64>) = (vec![], vec![]);
    for (k, (i, short, label, cx, cy)) in all.iter().enumerate() {
        let n = &nodes[*i];
        let text = match *short { "input" | "password" => ax.text(n), "spin" | "slider" | "combo" => noticed::holds(ax, n).unwrap_or_default(), _ => String::new() };
        if let Some(m) = &want { if !format!("{label} {text}").to_lowercase().contains(m) { continue } }
        if shown == max { more += 1; continue }
        let mut line = format!("{short} {:?} {cx},{cy}", brief::name(label, 50));
        let whole = text.replace('\u{fffc}', "");
        let value = brief::text(whole.trim(), 60, want.as_deref());
        if !value.is_empty() { line += &format!(" ={value:?}") }
        if ax.has_state(n.obj, a11y::CHECKED) { line += " on" }
        if ax.has_state(n.obj, a11y::FOCUSED) { line += " focus" }
        line += &format!(" #{}", k + 1);
        // kept with the whole text, so that a change in the part that is not shown is noticed too
        let mut all = std::collections::hash_map::DefaultHasher::new(); std::hash::Hash::hash(&(label, &whole), &mut all);
        prints.push(std::hash::Hasher::finish(&all));
        lines.push(line);
        shown += 1;
    }
    let _ = std::fs::create_dir_all(glow::dir());
    let _ = std::fs::write(glow::dir().join(format!("idx-{w}")), all.iter().map(|c| format!("{}\t{}", c.1, c.2)).collect::<Vec<_>>().join("\n"));
    let cache = glow::dir().join(format!("tree-{w}"));
    let before = std::fs::read_to_string(&cache).ok();
    if want.is_none() {
        let _ = std::fs::create_dir_all(glow::dir()); let _ = std::fs::write(&cache, lines.iter().zip(&prints).map(|(l, p)| format!("{l}\t{p:x}")).collect::<Vec<_>>().join("\n"));
        // forget windows that have closed
        let open = s.windows();
        for f in std::fs::read_dir(glow::dir()).into_iter().flatten().flatten() {
            let id = f.file_name().to_str().and_then(|n| n.strip_prefix("tree-").or_else(|| n.strip_prefix("idx-")).or_else(|| n.strip_prefix("lasting-"))).and_then(|n| n.parse::<u32>().ok());
            if id.map(|id| !open.contains(&id) && !s.is_popup(id)).unwrap_or(false) { let _ = std::fs::remove_file(f.path()); }
        }
    }
    if let (true, Some(before)) = (a.get("changes").is_some(), before) {
        // numbers shift when a control appears: compare without them
        let bare = |l: &str, print: &str| format!("{}\t{print}", l.rsplit_once(" #").map_or(l, |p| p.0));
        let was: Vec<(&str, &str)> = before.lines().map(|l| l.rsplit_once('\t').unwrap_or((l, ""))).collect();
        let is: Vec<(&str, String)> = lines.iter().zip(&prints).map(|(l, p)| (l.as_str(), format!("{p:x}"))).collect();
        let old: std::collections::HashSet<String> = was.iter().map(|(l, p)| bare(l, p)).collect();
        let new: std::collections::HashSet<String> = is.iter().map(|(l, p)| bare(l, p)).collect();
        for (l, _) in was.iter().filter(|(l, p)| !new.contains(&bare(l, p))) { println!("- {l}") }
        for (l, _) in is.iter().filter(|(l, p)| !old.contains(&bare(l, p))) { println!("+ {l}") }
        tell_cut();
        if old == new { println!("NO_CHANGES in controls since the last --compact (plain text is not listed: use --match or shot)") }
        return Ok(());
    }
    for l in &lines { println!("{l}") }
    if more > 0 { println!("+{more} more (narrow with --match or raise --max)") }
    if outside > 0 { println!("+{outside} scrolled out of view") }
    tell_cut();
    if let (0, 0, Some(m)) = (shown, more, &want) { println!("NO_MATCH for {m:?} among the {} controls in sight. Next: `hand look --id {w} --match '{}'` finds it on the picture; or scroll, and try again.", all.len(), m.replace('\'', "'\\''")) }
    else if shown == 0 && more == 0 { println!("NO_CONTROLS shown. Next: tree without --compact, or shot.") }
    if want.is_none() {
        let of = |kinds: &[&str]| all.iter().filter(|c| kinds.contains(&c.1) && !c.2.trim().is_empty() && !c.2.to_lowercase().contains("search")).map(|c| c.2.trim().to_string()).collect::<Vec<_>>();
        let (written, ticked) = (of(&["input"]), of(&["check", "radio"]));
        // the ribbon of an office app has fields too, among its many buttons
        let buttons = all.iter().filter(|c| matches!(c.1, "btn" | "toggle")).count();
        if buttons > 24 { return Ok(()) }
        if written.len() >= 2 || !written.is_empty() && ticked.len() >= 2 {
            let ours: Vec<String> = [written, ticked].concat().into_iter().filter(|n| fill::refuse_secret(n).is_ok()).collect();
            if !ours.is_empty() { hint_fill(w, &ours) }
        }
    }
    Ok(())
}

/// By its name, as nothing in a window tells that its buttons give an agent permissions.
fn refuse_claude(s: &X, w: u32) -> R<()> {
    if s.class(w).contains("claude") {
        return Err(Fail::new("REFUSED", "this is Claude's own window; its permission prompts and settings are the owner's to answer").next("ask the user to make that choice"));
    }
    Ok(())
}

fn no_modal(s: &X, w: u32) -> R<()> {
    match s.modal_over(w) {
        None => Ok(()),
        Some(d) => Err(Fail::new("DIALOG_IN_FRONT", format!("a dialog is open in front of window {w}; nothing was sent"))
            .found(format!("in front: {d} ({:?})", s.title(d))).next(format!("answer or close it first: tree --id {d} --compact"))),
    }
}

/// The control `tree --compact` numbered, provided that number still means the same control.
fn by_index(s: &X, w: u32, ax: &A11y, mut nodes: Vec<a11y::Node>, a: &Args) -> R<a11y::Node> {
    let k = a.num("index")?.max(1) as usize;
    let listed = std::fs::read_to_string(glow::dir().join(format!("idx-{w}"))).unwrap_or_default();
    let then = listed.lines().nth(k - 1).map(String::from);
    let (all, _) = controls(ax, &nodes, s.geometry(w)?);
    let now = all.get(k - 1).map(|c| (c.0, format!("{}\t{}", c.1, c.2)));
    match (then, now) {
        (Some(then), Some((i, now))) if then == now => Ok(nodes.swap_remove(i)),
        _ => Err(Fail::new("STALE_INDEX", format!("#{k} is not the control it was when listed; nothing was sent"))
            .next(format!("list again with `tree --id {w} --compact` and use the new number"))),
    }
}

/// A label inside a control of the same name: GTK4 reports a button's or check box's caption so. It is one control.
fn is_caption(n: &a11y::Node, among: &[a11y::Node]) -> bool {
    n.role == "label" && among.iter().any(|c| c.role != "label" && c.name.trim() == n.name.trim() && is_within(n.rect, c.rect))
}

/// Exactly one showing control with this name, looked up now so its position and state are current.
fn find(s: &X, w: u32, ax: &A11y, nodes: Vec<a11y::Node>, a: &Args, usable: &dyn Fn(&a11y::Node) -> bool) -> R<a11y::Node> {
    let way = if nodes.iter().any(|n| n.role == "dialog" || n.role == "alert") { aim::in_the_way(ax, &nodes) } else { None };
    // a name and a number: the control of that number when it has the name, else the one of that place among those with the name. Never one without it
    let (mut place, mut other) = (None, String::new());
    if let (true, Some(m)) = (a.get("index").is_some(), a.get("match")) {
        let k = a.num("index")?.max(1) as usize;
        let numbered = controls(ax, &nodes, s.geometry(w)?).0.get(k - 1).map(|c| nodes[c.0].name.clone());
        let named = |n: &String| short_name(n) == short_name(m) || n.to_lowercase().contains(&m.trim().to_lowercase()) || brief::means(m, n);
        if !numbered.as_ref().is_some_and(named) { place = Some(k); other = numbered.map_or("not there".into(), |n| format!("{:?}", brief::name(&n, 60))); }
    }
    if a.get("index").is_some() && place.is_none() {
        let n = by_index(s, w, ax, nodes, a)?;
        if !usable(&n) { return Err(Fail::new("CONTROL_NOT_USABLE", format!("{:?} cannot be used that way", n.name)).next("pick another command, or `click --x --y`")) }
        if !ax.has_state(n.obj, a11y::SENSITIVE) { return Err(Fail::new("CONTROL_DISABLED", format!("{:?} is greyed out; acting on it would do nothing", n.name)).next("fill in or select whatever it depends on, then try again")) }
        return Ok(n);
    }
    let role = a.get("role");
    let name = match (a.get("match"), role) { (None, Some(_)) => None, _ => Some(a.need("match")?.trim().to_lowercase()) };
    let nth = if a.get("nth").is_some() { Some(a.num("nth")?.max(1) as usize) } else { place };
    let unfit = nodes.iter().find(|n| !usable(n) && n.rect.2 > 1 && kind_of(&n.role).is_some() && role.is_none_or(|r| r == n.role) && name.as_ref().is_some_and(|m| short_name(&n.name) == short_name(m))).map(|n| format!("a {} at {},{}", n.role, n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2));
    let all: Vec<a11y::Node> = nodes.into_iter().filter(|n| usable(n)).collect();
    let captions: Vec<_> = if role.is_some() { vec![] } else { all.iter().filter(|n| name.as_ref().is_some_and(|m| n.name.to_lowercase().contains(m)) && is_caption(n, &all)).map(|n| n.obj).collect() };
    let near: Vec<String> = all.iter().filter(|n| !n.name.is_empty() && name.as_ref().is_some_and(|m| n.name.to_lowercase().contains(m)) && !captions.contains(&n.obj))
        .map(|n| format!("{} {:?}", n.role, brief::name(&n.name, 80))).collect();
    // a long name may be given as it was shown, unless something is really called that
    let in_part = name.as_ref().is_some_and(|m| all.iter().any(|n| brief::means(m, &n.name)) && !all.iter().any(|n| short_name(&n.name) == short_name(m)));
    let fits = |n: &a11y::Node, exact: bool| !captions.contains(&n.obj) && role.map(|r| r == n.role).unwrap_or(true) && name.as_ref().is_none_or(|m| if in_part { brief::means(m, &n.name) } else if exact { n.name.trim().to_lowercase() == *m } else { short_name(&n.name) == short_name(m) });
    // the whole name first; else its first line, as a row in a list may have a second one below it
    let exact = all.iter().any(|n| fits(n, true));
    let (mut hits, others): (Vec<a11y::Node>, Vec<a11y::Node>) = all.into_iter().partition(|n| fits(n, exact));
    // a list may also be meant by what is chosen in it
    if let (true, Some(m)) = (hits.is_empty(), &name) { hits = others.into_iter().filter(|n| n.role == "combo box" && role.is_none_or(|r| r == n.role) && ax.text(n).trim().to_lowercase() == *m).collect() }
    // the button inside a list, which opens it, is no other control than the list
    if role.is_none() {
        let lists: Vec<_> = hits.iter().filter(|n| n.role == "combo box").map(|n| (n.obj, n.rect)).collect();
        hits.retain(|n| !lists.iter().any(|l| l.0 != n.obj && n.role != "combo box" && is_within(n.rect, l.1)));
    }
    // a control and the label it goes by have one name: the control is meant
    if role.is_none() && hits.iter().filter(|n| kind_of(&n.role).is_some()).count() == 1 { hits.retain(|n| kind_of(&n.role).is_some()) }
    let name = name.unwrap_or_else(|| format!("(any {})", role.unwrap_or_default()));
    if let Some(k) = place.filter(|&k| k > hits.len() && !hits.is_empty()) {
        return Err(Fail::new("NUMBER_AND_NAME", format!("#{k} is {other}, not {name:?}, and there {} with that name; nothing was sent", if hits.len() == 1 { "is only 1 control".to_string() } else { format!("are only {} controls", hits.len()) }))
            .next("give the name alone, or the number alone as `tree --compact` lists it now"))
    }
    if let Some(k) = nth.filter(|&k| k <= hits.len()) { hits = vec![hits.swap_remove(k - 1)]; }
    if hits.len() > 1 {
        let each: Vec<String> = hits.iter().enumerate().map(|(i, n)| format!("--nth {}: {} at {},{}", i + 1, n.role, n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2)).collect();
        let each = brief::list(&each, 8, "; ");
        return Err(Fail::new("AMBIGUOUS_CONTROL", format!("{} controls are named {name:?}", hits.len())).found(each).next("add --nth N or --role"));
    }
    if hits.is_empty() {
        let f = Fail::new("CONTROL_NOT_FOUND", format!("no usable control is named exactly {name:?}"));
        if let Some(what) = unfit { return Err(f.found(format!("{what} has that name, but `{}` cannot act on it", a.cmd)).next(if a.cmd == "set" { "click it, then `key --keys ctrl+a` and `type`, or use `fill`" } else { "`click` it instead" })) }
        if let Some(d) = way { return Err(f.found(d).next("deal with that dialog first, then try again")) }
        let f = if near.is_empty() { f.found("nothing similar is showing") } else { f.found(format!("candidates: {}", brief::list(&near, 10, "; "))) };
        return Err(f.next("use an exact name from `tree --compact`; or `scroll` to bring it into view, or open the menu it is in"));
    }
    let n = hits.remove(0);
    if !ax.has_state(n.obj, a11y::SENSITIVE) {
        if let Some(d) = way { return Err(Fail::new("CONTROL_DISABLED", format!("{:?} cannot be used at the moment", n.name)).found(d).next("deal with that dialog first, then try again")) }
        return Err(Fail::new("CONTROL_DISABLED", format!("{:?} is greyed out; acting on it would do nothing", n.name))
            .next("fill in or select whatever it depends on, check with `tree`, then try again"));
    }
    Ok(n)
}

/// Keeps the button down for `longest` seconds or until these words are in the window, for what wants to be held.
fn hold_down(s: &X, w: u32, b: u8, at: (i32, i32), longest: u64, until: Option<&str>) -> R<()> {
    s.button(b, true)?;
    let start = std::time::Instant::now();
    let there = |t: &str| access(s, w).is_ok_and(|(ax, nodes)| nodes.iter().any(|n| n.name.to_lowercase().contains(t) || ax.text(n).to_lowercase().contains(t)));
    let (want, mut came, mut moved) = (until.map(str::to_lowercase), false, false);
    while start.elapsed().as_secs() < longest && !came && !moved {
        sleep(60);
        came = want.as_deref().is_some_and(there);
        moved = s.pointer_at().is_some_and(|p| (p.0 - at.0).abs() > 3 || (p.1 - at.1).abs() > 3);
    }
    s.button(b, false)?;
    let held = start.elapsed().as_secs_f64();
    if moved { return Err(Fail::new("POINTER_MOVED", format!("the mouse was moved after {held:.1} s, so the button was let go")).next("the person is probably using the mouse: wait, or ask them")) }
    if let (Some(t), false) = (until, came) { return Err(Fail::new("NOT_SEEN", format!("the button was held for {held:.1} s and {t:?} did not come; it is let go")).next("look with `tree` or `shot` for what holding it did")) }
    println!("HELD {held:.1} s");
    Ok(())
}

/// The control that is meant, also when it is scrolled out of view: GTK 3 tells of those only when asked for them.
fn find_anywhere(s: &X, w: u32, ax: &A11y, nodes: Vec<a11y::Node>, a: &Args, usable: &dyn Fn(&a11y::Node) -> bool) -> R<a11y::Node> {
    match find(s, w, ax, nodes, a, usable) {
        Err(e) if e.code == "CONTROL_NOT_FOUND" && a.get("index").is_none() => find(s, w, ax, hidden_too(s, w, ax), a, usable).map_err(|hidden| if hidden.code == "CONTROL_NOT_FOUND" { e } else { hidden }),
        other => other,
    }
}

fn press(s: &X, w: u32, a: &Args) -> R<()> {
    refuse_claude(s, w)?;
    let (ax, nodes) = access_drawn(s, w)?;
    let mut n = find_anywhere(s, w, &ax, nodes, a, &|n| ax.actionable(n))?;
    let actions = ax.actions(&n);
    let index = match a.get("action") {
        None if matches!(n.role.as_str(), "text" | "entry") => actions.iter().position(|x| !x.eq_ignore_ascii_case("activate")).ok_or_else(||
            Fail::new("WOULD_PRESS_ENTER", format!("the only action of the text field {:?} is Enter, which could submit it", n.name))
                .next(format!("to type in it use `set` or `click --id {w} --match ...`; to really send Enter add --action activate")))?,
        None => 0,
        Some(want) => actions.iter().position(|x| x.eq_ignore_ascii_case(want)).ok_or_else(|| Fail::new("NO_SUCH_ACTION", format!("{:?} has no action {want:?}", n.name))
            .found(format!("its actions: {}", actions.join(", "))).next("use one of those, or leave out --action"))?,
    };
    glow::acquire()?;
    follow::show(s, w, &ax, &n)?;
    glow::unframe();
    if !ax.do_action(&n, index) {
        // it may have been scrolled into view, and is somewhere else now
        if let Some(now) = access_drawn(s, w).ok().and_then(|(_, all)| all.into_iter().find(|m| m.obj == n.obj)) { n = now }
        let (x, y, wd, h) = n.rect;
        return Err(Fail::new("PRESS_UNCONFIRMED", "the app did not confirm the press; it may have declined it, or still be acting on it")
            .next(format!("look first (tree or shot): only if nothing happened, click --id {w} --x {} --y {}", x + wd / 2, y + h / 2)));
    }
    println!("PRESSED {} {:?}{}", n.role, n.name, actions.get(index).map(|x| format!(" ({x})")).unwrap_or_default());
    Ok(())
}

/// A named control's own "click" does the job without touching the pointer or the focus.
/// False when it has none, or has to be scrolled to first: the pointer path then handles it.
fn click_action(s: &X, w: u32, a: &Args) -> R<bool> {
    refuse_claude(s, w)?;
    no_modal(s, w)?;
    let Ok((ax, nodes)) = access(s, w) else { return Ok(false) };
    let n = match find(s, w, &ax, nodes, a, &|n| n.rect.2 > 1 && n.rect.3 > 1) {
        Ok(n) => n,
        Err(e) if e.code == "CONTROL_NOT_FOUND" => return Ok(false),
        Err(e) => return Err(e),
    };
    let area = s.geometry(w)?;
    if matches!(n.role.as_str(), "text" | "entry" | "password text") || !area.has(n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2) { return Ok(false) }
    let Some(i) = ax.actions(&n).iter().position(|x| x.eq_ignore_ascii_case("click") || x.eq_ignore_ascii_case("press")) else { return Ok(false) };
    if !ax.do_action(&n, i) {
        return Err(Fail::new("PRESS_UNCONFIRMED", "the app did not confirm the click; it may have declined it, or still be acting on it")
            .next("look first (tree or shot): only if nothing happened, repeat without --direct"));
    }
    println!("CLICKED {} {:?} directly (pointer not moved)", n.role, n.name);
    Ok(true)
}

fn in_closed_menu(w: u32, name: &str, menus: &[String]) -> Fail {
    let f = Fail::new("IN_CLOSED_MENU", format!("{:?} is in {}, which is closed", brief::name(name.trim(), 80), if menus.is_empty() { "a menu".into() } else { format!("the menu {}", menus.iter().map(|m| format!("{m:?}")).collect::<Vec<_>>().join(" > ")) }));
    match menus.first() {
        Some(m) => f.next(format!("open it: `click --id {w} --match '{}'`, then the same command again", m.replace('\'', "'\\''"))),
        None => f.next("open that menu, as a rule with the right mouse button (`click --button right`), then the same command again"),
    }
}

/// Where on this control to press. `free` keeps off other controls that lie in or over it.
fn spot_on(ax: &A11y, n: &a11y::Node, free: impl Fn(i32, i32) -> bool) -> (i32, i32) {
    let area = Rect { x: n.rect.0, y: n.rect.1, w: n.rect.2, h: n.rect.3 };
    if follow::part() == follow::Part::Somewhere && matches!(n.role.as_str(), "slider" | "scroll bar") { return (area.x + area.w / 2, area.y + area.h / 2) } // where it is pressed is its value
    let lean = match kind_of(&n.role) {
        // behind what stands in it, not between its letters
        Some("input") if ax.length(n).is_some_and(|l| l > 0) => (1, i32::from(ax.has_state(n.obj, a11y::MULTI_LINE))),
        // its arrows are at the right end, and an app may not report them
        Some("spin" | "combo") => (-1, 0),
        // the box and its words stand at the left
        Some("check" | "radio") => (-1, 0),
        _ => (0, 0),
    };
    // an app that adds up its places may be off by the margin of a box, and here the picture did not settle it: well away from the rim then
    let inner = if ax.added_up.get() && !places::sure(n.rect) && follow::part() == follow::Part::Somewhere {
        let (x, y) = (14.min(area.w / 2 - 1).max(0), 14.min(area.h / 2 - 1).max(0));
        Rect { x: area.x + x, y: area.y + y, w: area.w - 2 * x, h: area.h - 2 * y }
    } else { area };
    follow::spot_in(&inner, lean, free)
}

/// Where a named control is right now; waits for it to stop moving.
fn locate(s: &X, w: u32, a: &Args) -> R<(i32, i32)> {
    refuse_claude(s, w)?;
    let mut revealed = false;
    // what covers it for a moment, such as the sign that a page is loading, is waited out
    let (mut over, start) = (None, std::time::Instant::now());
    for tries in 0.. {
        if tries >= 8 && over.is_none() || start.elapsed().as_secs() >= 12 { break }
        let view = s.content(w)?;
        // an open menu belongs to the window too, and may reach beyond it
        let menus: Vec<Rect> = s.menus_of(w).into_iter().filter_map(|m| s.geometry(m).ok()).collect();
        let (ax, nodes) = access_drawn(s, w)?;
        let usable = |n: &a11y::Node| n.rect.2 > 1 && n.rect.3 > 1;
        let inside_at = |x: i32, y: i32| std::iter::once(&view).chain(&menus).any(|v| v.has(x, y));
        let inside = |n: &a11y::Node| inside_at(n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2);
        let controls: Vec<Rect> = nodes.iter().filter(|n| kind_of(&n.role).is_some() && usable(n)).map(|n| Rect { x: n.rect.0, y: n.rect.1, w: n.rect.2, h: n.rect.3 }).collect();
        let (root, drawn) = (nodes.first().map(|n| n.obj), aim::drawn(&ax, &nodes));
        let n = match find(s, w, &ax, nodes, a, &usable) {
            Ok(n) if inside(&n) => n,
            first => {
                // not on screen: look among the controls scrolled out of view and bring it in
                let all = hidden_too(s, w, &ax);
                match find(s, w, &ax, all, a, &|_| true) {
                    Ok(n) if !revealed => {
                        if let Some(menus) = ax.closed_menu(&n) { return Err(in_closed_menu(w, &n.name, &menus)) }
                        follow::bring(s, w, &ax, &n)?;
                        revealed = true;
                        continue;
                    }
                    Ok(n) if first.is_err() => return Err(Fail::new("OUT_OF_SIGHT", format!("{:?} is in the window, but not on the screen, and asking the app to bring it into view did not help", brief::name(n.name.trim(), 80)))
                        .next(format!("it may be on another tab or in a part that is folded away: `shot --id {w}`, open that, then try again"))),
                    other => first.and(other)?,
                }
            }
        };
        // standing still? Asking the one control is much quicker than reading the window again
        let before = ax.place(&n);
        sleep(80);
        if ax.place(&n) == before && s.content(w).is_ok_and(|v| (v.x, v.y) == (view.x, view.y)) { 
            let area = Rect { x: n.rect.0, y: n.rect.1, w: n.rect.2, h: n.rect.3 };
            follow::point_out(&area);
            let to = spot_on(&ax, &n, |x, y| inside_at(x, y) && !controls.iter().any(|o| *o != area && o.has(x, y) && is_within((o.x, o.y, o.w, o.h), n.rect)));
            let Some(root) = root else { return Ok(to) };
            // a part that was asked for is that part and no other
            let asked = matches!(follow::part(), follow::Part::At(..));
            let free = !asked && matches!(kind_of(&n.role), Some("btn" | "toggle" | "item" | "menu" | "input"));
            let middle = if asked { to } else { (area.x + area.w / 2, area.y + area.h / 2) };
            match quietly(|| aim::at(ax, root, n, to, middle, free, &drawn)) {
                Ok(to) => return Ok(to),
                Err(by) => {
                    let since = *over.get_or_insert_with(std::time::Instant::now);
                    if since.elapsed().as_millis() > 1500 { return Err(covered(s, w, &by)) }
                    sleep(200);
                    continue
                }
            }
        }
    }
    Err(Fail::new("CONTROL_MOVING", "the control keeps moving; nothing was clicked").next(format!("wait --id {w}, then try again")))
}

/// Where a click, hover or drag is to start, from whichever way it was given.
fn spot(s: &X, w: u32, a: &Args) -> R<(i32, i32)> { spot_part(s, w, a, follow::Part::Somewhere) }
/// `usual`: the part that is meant when nothing is said about it.
fn spot_part(s: &X, w: u32, a: &Args, usual: follow::Part) -> R<(i32, i32)> {
    follow::mean(a.get("spot").map_or(Ok(usual), follow::part_named)?);
    let r = spot_soon(s, w, a);
    follow::mean(follow::Part::Somewhere);
    r
}
fn spot_soon(s: &X, w: u32, a: &Args) -> R<(i32, i32)> {
    let limit = if a.get("timeout").is_some() { a.num("timeout")?.clamp(1, 300) as u64 } else { 0 };
    let start = std::time::Instant::now();
    loop {
        match spot_now(s, w, a) {
            Err(e) if matches!(e.code, "CONTROL_NOT_FOUND" | "IN_CLOSED_MENU" | "OUT_OF_SIGHT" | "CONTROL_DISABLED" | "CONTROL_MOVING" | "NO_ACCESSIBILITY" | "WORDS_NOT_SEEN") && start.elapsed().as_secs() < limit => sleep(150),
            other => return other,
        }
    }
}
fn spot_now(s: &X, w: u32, a: &Args) -> R<(i32, i32)> {
    if let Some(at) = a.get("at") {
        let (x, y) = pair(at)?;
        let g = s.content(w)?;
        follow::point_at(s, g.x + x, g.y + y);
        return Ok((g.x + x, g.y + y));
    }
    if let Some(p) = a.get("pic") { let p = on_picture(s, w, p)?; follow::point_at(s, p.0, p.1); return Ok(p) }
    if let Some(looks) = a.get("like") { return like(s, w, looks, a) }
    if a.get("seen").is_some() { return seen(s, w, a) }
    if let Some(words) = a.get("ocr") { return written(s, w, words) }
    if !named(a) { let p = (a.num("x")?, a.num("y")?); if a.get("framed").is_none() { follow::point_at(s, p.0, p.1) } return Ok(p) }
    match locate(s, w, a) {
        Err(e) if matches!(e.code, "CONTROL_NOT_FOUND" | "IN_CLOSED_MENU" | "OUT_OF_SIGHT" | "NO_ACCESSIBILITY") => {
            // a context menu is a window of its own, with its own controls
            for m in s.menus_of(w) { if let Ok(p) = locate(s, m, a) { return Ok(p) } }
            Err(e)
        }
        other => other,
    }
}
/// Whether it is said what is meant, in any of the ways there are but plain coordinates.
fn aimed(a: &Args) -> bool { named(a) || ["at", "pic", "seen", "ocr", "like"].iter().any(|k| a.get(k).is_some()) }
fn named(a: &Args) -> bool { ["match", "index", "role"].iter().any(|k| a.get(k).is_some()) }
fn pair(v: &str) -> R<(i32, i32)> {
    v.split_once(',').and_then(|(x, y)| Some((x.trim().parse().ok()?, y.trim().parse().ok()?)))
        .ok_or_else(|| Fail::new("NOT_A_POINT", format!("{v:?} is not a pair of whole numbers like 120,40")))
}

/// Something found on a picture taken at `at`: framed on the screen, and a spot on it to press.
fn found_at(at: &Rect, r: &Rect) -> (i32, i32) { found_among(at, r, &[], "") }
/// The same where other things were found as well: a spot that lies on none of those inside it.
fn found_among(at: &Rect, r: &Rect, others: &[look::Thing], kind: &str) -> (i32, i32) {
    let on = Rect { x: at.x + r.x, y: at.y + r.y, w: r.w, h: r.h };
    follow::point_out(&on);
    if kind == "slider" && follow::part() == follow::Part::Somewhere { return (on.x + on.w / 2, on.y + on.h / 2) }
    let lean = match kind { "input" => (1, 0), "spin" | "combo" | "check" | "radio" => (-1, 0), _ => (0, 0) };
    let within = |o: &Rect| o.w * o.h < r.w * r.h && o.x >= r.x && o.y >= r.y && o.x + o.w <= r.x + r.w && o.y + o.h <= r.y + r.h;
    follow::spot_in(&on, lean, |x, y| !others.iter().any(|t| t.kind != "words" && t.kind != "label" && within(&t.area) && t.area.has(x - at.x, y - at.y)))
}

/// Where these words are written in the window: they must be there once.
fn written(s: &X, w: u32, words: &str) -> R<(i32, i32)> {
    let (at, pic) = s.picture(s.content(w)?, None)?;
    let look = |lines: Vec<Vec<ocr::Word>>| {
        let whole: Vec<_> = lines.iter().filter(|l| ocr::joined(l).to_lowercase() == words.to_lowercase()).map(|l| ocr::around(l)).collect();
        if whole.is_empty() { lines.iter().filter_map(|l| ocr::matching(l, words)).map(ocr::around).collect() } else { whole }
    };
    let mut hits = look(ocr::read(&pic, "eng")?);
    if hits.is_empty() { hits = look(ocr::read_closely(&pic, "eng")?); }
    match hits[..] {
        [r] => Ok(found_at(&at, &r)),
        [] => Err(Fail::new("WORDS_NOT_SEEN", format!("{words:?} could not be read anywhere in the window")).next("see what is read with `text --id`")),
        _ => Err(Fail::new("AMBIGUOUS_WORDS", format!("{words:?} is written in {} places", hits.len())).next("use more of the line, or a point from `text --match`")),
    }
}

/// `click --seen N`: the thing `look` listed under that number, if it is still there and looks the same.
/// `click --seen NAME` looks now: a control, words, or an icon named earlier.
fn seen(s: &X, w: u32, a: &Args) -> R<(i32, i32)> {
    refuse_claude(s, w)?;
    let asked = a.need("seen")?;
    if asked.trim().is_empty() { return Err(Fail::new("MISSING_VALUE", "--seen needs a number from `look`, or a name")) }
    let list = glow::dir().join(format!("seen-{w}"));
    // "=7" is always a name and "#7" always a number; a bare 7 is the number, unless something is called 7
    let mut number = if asked.starts_with('=') { None } else { asked.trim_start_matches('#').parse::<usize>().ok() };
    let listed = if number.is_some() && !asked.starts_with('#') { look::all(&list).unwrap_or_default() } else { vec![] };
    if listed.iter().enumerate().any(|(i, t)| t.name.trim() == asked.trim() && Some(i + 1) != number) {
        if number > Some(listed.len()) { number = None } else { return Err(Fail::new("AMBIGUOUS_CONTROL", format!("{asked} is a number in the list and the name of something else")).next(format!("--seen \"#{asked}\" for the number, --seen \"={asked}\" for the name"))) }
    }
    // without a list a bare number can only be a name
    let unlisted = number.is_some() && !asked.starts_with('#') && !list.exists();
    if unlisted { number = None }
    let Some(n) = number else {
        let asked = asked.strip_prefix('=').unwrap_or(asked);
        // reading is the slow part, and an icon with a name does not need it
        for read in [false, true] {
            let v = view_of(s, w, read)?;
            let same = |t: &look::Thing| t.name.trim().to_lowercase() == asked.trim().to_lowercase();
            let in_part = asked.contains('…') && !v.things.iter().any(same);
            let whole = |t: &&look::Thing| if in_part { brief::means(asked, &t.name) } else { same(t) };
            // a control and the label right beside it may have one name; the same words elsewhere are something else
            let mut hits: Vec<_> = v.things.iter().filter(whole).collect();
            let plain = |t: &look::Thing| t.kind == "label" || t.kind == "words";
            // a label the app reports is nothing to click; words read off the picture may be a tab
            if hits.iter().any(|t| !plain(t)) { hits.retain(|t| t.kind != "label") }
            let own: Vec<Rect> = hits.iter().filter(|t| !plain(t)).map(|t| { let r = t.area; Rect { x: r.x - 3 * r.h, y: r.y - r.h, w: r.w + 6 * r.h, h: 3 * r.h } }).collect();
            hits.retain(|t| !plain(t) || !own.iter().any(|o| o.has(t.area.x + t.area.w / 2, t.area.y + t.area.h / 2)));
            match hits[..] {
                // a button of that name may have a tab of the same name beside it that is only found by reading
                [t] if !read && !matches!(t.kind.as_str(), "icon" | "box") && ocr::installed() => continue,
                [t] => return Ok(found_among(&v.at, &t.area, &v.things, &t.kind)),
                [] if !read && ocr::installed() => continue,
                [] if unlisted => return Err(Fail::new("NOT_LISTED", format!("nothing has been listed for this window, and nothing seen in it is called {asked:?}")).next(format!("run `look --id {w}`, and use a number from it"))),
                [] => return Err(Fail::new("CONTROL_NOT_FOUND", format!("nothing seen in the window is called {asked:?}")).next(format!("`look --id {w}` lists what is; give an icon a name with `look --id {w} --name N={asked}`"))),
                _ => {
                    // listed at once, so that the answer can be a number
                    let _ = std::fs::create_dir_all(glow::dir());
                    look::save(&list, &v.things, &v.pic, s.content(w).map(|c| (v.at.x - c.x, v.at.y - c.y)).unwrap_or((0, 0)));
                    let number = |t: &look::Thing| v.things.iter().position(|o| std::ptr::eq(o, t)).map_or(0, |i| i + 1);
                    return Err(Fail::new("AMBIGUOUS_CONTROL", format!("{} things are called {asked:?}", hits.len()))
                        .found(hits.iter().map(|t| format!("#{}: {} at {},{}", number(t), t.kind, v.at.x + t.area.x + t.area.w / 2, v.at.y + t.area.y + t.area.h / 2)).collect::<Vec<_>>().join("; ")).next("take the number of the right one: --seen \"#N\""));
                }
            }
        }
        return Err(Fail::new("CONTROL_NOT_FOUND", format!("nothing seen in the window is called {asked:?}")));
    };
    let (thing, print, _) = look::recall(&list, n)?;
    let c = s.content(w)?;
    // on the screen or in the window's own picture: a panel or another window may lie over it, and one just brought up is
    // not drawn yet. What still covers the spot when it is to be pressed is found and named by the click itself
    let own = || s.own_pixmap(w, c).and_then(|p| s.picture(c, Some(p)).ok());
    let same = |(at, pic): &(Rect, image::RgbImage)| {
        // the list counts from the window's corner, and a window partly off the screen has less of a picture
        let there = Rect { x: thing.area.x + c.x - at.x, y: thing.area.y + c.y - at.y, w: thing.area.w, h: thing.area.h };
        spots::alike(&print, &spots::print_of(pic, &there))
    };
    if !same(&s.picture(c, None)?) && !own().is_some_and(|p| same(&p)) {
        return Err(Fail::new("LOOKS_DIFFERENT", format!("#{n} ({} {:?}) no longer looks as it did when listed, so nothing was sent", thing.kind, thing.name))
            .next(format!("list again with `look --id {w}` and use the new number")));
    }
    if let Some(which) = a.get("cell") {
        let (col, row) = pair(which)?;
        let (x, y) = look::cell(&thing, col, row).ok_or_else(|| Fail::new("NO_SUCH_CELL", if thing.kind == "grid" { format!("the grid is {}: there is no column {col}, row {row}", thing.name) } else { format!("#{n} is no grid") }).next("columns and rows count from 1"))?;
        let (w, h) = look::cell_size(&thing);
        return Ok(found_at(&c, &Rect { x: x - w / 2, y: y - h / 2, w, h }));
    }
    Ok(found_among(&c, &thing.area, &look::all(&list).unwrap_or_default(), &thing.kind))
}

/// What an app is called, to remember its icons by: the class of its window, which stays the same from run to run, or
/// its program. Tk, for one, does not say which process a window belongs to.
/// `--like LOOKS [--beside WORDS] [--near X,Y]`: an icon by what it looks like, as recordings note it, wherever it is now.
/// Of several alike it is the one in the row with those words, else the one nearest to where it was.
fn like(s: &X, w: u32, looks: &str, a: &Args) -> R<(i32, i32)> {
    let c = s.content(w)?;
    let (at, pic) = s.picture(c, s.covered_by(w).and_then(|_| s.own_pixmap(w, c)))?;
    let all = look::like(&pic, looks).ok_or_else(|| Fail::new("BAD_VALUE", "--like takes what a recording noted: a size, a colon and 128 hexadecimal digits"))?;
    let middle = |r: &Rect| (at.x + r.x + r.w / 2, at.y + r.y + r.h / 2);
    if all.is_empty() { return Err(Fail::new("CONTROL_NOT_FOUND", "nothing in the window looks like that icon now").next(format!("look with `shot --id {w}`: the app or its theme may have changed; `look --id {w}` lists what is there"))) }
    // the words count even when only one is in sight: it may belong to another row
    if let Some(words) = a.get("beside") {
        let lines = ocr::read(&pic, "eng")?;
        let rows: Vec<Rect> = lines.iter().filter_map(|l| ocr::matching(l, words).map(ocr::around)).collect();
        let hits: Vec<&Rect> = all.iter().filter(|r| rows.iter().any(|l| { let y = l.y + l.h / 2; y >= r.y - 4 && y <= r.y + r.h + 4 })).collect();
        return match hits[..] {
            [one] => Ok(found_at(&at, one)),
            [] => Err(Fail::new("CONTROL_NOT_FOUND", format!("{} in sight that look{} like that, and none is in a row with {words:?}", if all.len() == 1 { "one icon".into() } else { format!("{} icons", all.len()) }, if all.len() == 1 { "s" } else { "" })).next(format!("`scroll --id {w} --to {words:?}` may bring it up"))),
            _ => Err(Fail::new("AMBIGUOUS_CONTROL", format!("{} icons look like that in rows with {words:?}", hits.len())).next(format!("take the right one from `look --id {w}`"))),
        };
    }
    if let [one] = &all[..] { return Ok(found_at(&at, one)) }
    let near = pair(a.need("near").map_err(|_| Fail::new("AMBIGUOUS_CONTROL", format!("{} icons look like that, where there was one", all.len())).next("add --beside WORDS, what is written in its row"))?)?;
    all.iter().min_by_key(|r| { let m = middle(r); (m.0 - c.x - near.0).pow(2) + (m.1 - c.y - near.1).pow(2) }).map(|r| found_at(&at, r)).ok_or_else(|| Fail::new("CONTROL_NOT_FOUND", "nothing in the window looks like that icon now"))
}

/// Where a drag ends when that is named: a control or something seen, in this window or in another one that is in sight.
fn drop_on(s: &X, w: u32, a: &Args) -> R<Option<(i32, i32)>> {
    let Some(name) = a.get("onto") else { return Ok(None) };
    let to = if a.get("onto-id").is_some() { a.num("onto-id")? as u32 } else { w };
    s.geometry(to)?;
    let part = a.get("onto-spot").map(|p| ("spot", p));
    let by = |k| fill::command("hover", to, &std::iter::once((k, name)).chain(part).collect::<Vec<_>>());
    // "#7" is a number of `look`
    let r = if name.starts_with('#') { spot(s, to, &by("seen")) } else {
        match spot(s, to, &by("match")) { Err(e) if matches!(e.code, "CONTROL_NOT_FOUND" | "NO_ACCESSIBILITY") => spot(s, to, &by("seen")), r => r }
    };
    let (x, y) = r?;
    on_target(s, to, x, y)?;
    Ok(Some((x, y)))
}

/// Where the last pictures were taken, so that a point read off one needs no arithmetic: one note for each window, and
/// one for the whole screen, 0. The corner is counted from the window's, which may have moved since.
fn note_picture(s: &X, w: u32, at: &Rect, k: f64, kept: &spot::Kept) {
    let c = if w == 0 { Rect { x: 0, y: 0, w: 0, h: 0 } } else { match s.content(w) { Ok(c) => c, Err(_) => return } };
    let _ = std::fs::create_dir_all(glow::dir());
    let _ = std::fs::write(glow::dir().join(format!("pic-{w}")), format!("{} {} {k} {} {}", at.x - c.x, at.y - c.y, at.w, at.h));
    let open = s.windows();
    spot::save(w, kept, &|o| open.contains(&o) || s.is_popup(o));
}
/// The note on the newer of the window's own picture and the screen's: (window it counts from, corner, scale, size).
fn noted_picture(w: u32) -> Option<(u32, i32, i32, f64, i32, i32)> {
    let when = |w: u32| std::fs::metadata(glow::dir().join(format!("pic-{w}"))).and_then(|m| m.modified()).ok();
    let which = if when(w) >= when(0) { w } else { 0 };
    let t = std::fs::read_to_string(glow::dir().join(format!("pic-{which}"))).ok()?;
    let v: Vec<f64> = t.split_whitespace().filter_map(|n| n.parse().ok()).collect();
    let [x, y, k, pw, ph] = v[..] else { return None };
    Some((which, x as i32, y as i32, k, pw as i32, ph as i32))
}
fn picture_scale(w: u32) -> f64 { noted_picture(w).map_or(1.0, |p| p.3) }
/// `--pic X,Y`: a point as it is on the last picture of the window, or of the screen.
fn on_picture(s: &X, w: u32, point: &str) -> R<(i32, i32)> {
    let (x, y) = pair(point)?;
    let (which, cx, cy, k, pw, ph) = noted_picture(w).ok_or_else(|| Fail::new("NO_PICTURE", "no picture of this window has been taken").next(format!("`shot --id {w}` first; --pic counts on it")))?;
    let (dx, dy) = ((x as f64 / k) as i32, (y as f64 / k) as i32);
    if dx < 0 || dy < 0 || dx >= pw || dy >= ph { return Err(Fail::new("NOT_ON_PICTURE", format!("{x},{y} is not on the last picture, which is {}x{}", (pw as f64 * k) as i32, (ph as f64 * k) as i32)).next(format!("take a new one with `shot --id {w}`"))) }
    let c = if which == 0 { Rect { x: 0, y: 0, w: 0, h: 0 } } else { s.content(which)? };
    let corner = (c.x + cx, c.y + cy);
    if let Some(was) = spot::load(which) { still_there(s, w, point, &was, corner, spot::around(dx, dy, pw, ph), (dx, dy))? }
    Ok((corner.0 + dx, corner.1 + dy))
}

/// The picture is from before: refuse when that spot shows something else now. What moves by itself, a film or a clock, never
/// looks the same twice, and is let through with a note.
fn still_there(s: &X, w: u32, asked: &str, was: &spot::Kept, corner: (i32, i32), part: Rect, (dx, dy): (i32, i32)) -> R<()> {
    let there = Rect { x: corner.0 + part.x, y: corner.1 + part.y, ..part };
    let cut = |own: bool| -> Option<spot::Kept> {
        let from = if own { Some(s.own_pixmap(w, there)?) } else { None };
        // partly off the screen: what is left is not laid out as it was, so it cannot be compared
        quietly(|| s.picture(there, from)).ok().filter(|(at, _)| (at.x, at.y) == (there.x, there.y)).map(|(_, p)| spot::keep(&p))
    };
    let Some(mut last) = cut(false) else { return Ok(()) };
    // something of the app's own that has opened over it since would take the click
    let (px, py) = (corner.0 + dx, corner.1 + dy);
    let over = || s.popups().into_iter().any(|p| !s.is_tooltip(p) && !s.is_notification(p) && !s.title(p).ends_with(glow::TITLE) && s.geometry(p).is_ok_and(|g| g.has(px, py)));
    let same = |now: &spot::Kept| !was.changed(&part, now) || !over() && cut(true).is_some_and(|o| !was.changed(&part, &o));
    if same(&last) { return Ok(()) }
    let start = std::time::Instant::now();
    let mut moved = None;
    while start.elapsed().as_millis() < 1200 {
        sleep(120);
        let Some(now) = cut(false) else { return Ok(()) };
        if same(&now) { return Ok(()) }
        if !now.same_as(&last) { moved = Some(std::time::Instant::now()) }
        last = now;
        // it stands still, and shows something else
        if start.elapsed().as_millis() > 450 && moved.is_none_or(|m| m.elapsed().as_millis() > 450) { break }
    }
    if moved.is_some_and(|m| m.elapsed().as_millis() <= 450) { println!("NOTE this spot keeps moving, so it could not be compared with the picture"); return Ok(()) }
    Err(Fail::new("PICTURE_OUTDATED", format!("the window shows something else at {asked} now than on the last picture; nothing was pressed"))
        .next(format!("look again with `shot --id {w}` and take the point from that picture"))
        .next("a control that has a name is found wherever it is: `click --match NAME`"))
}

/// Boxes for passwords and card numbers on this part of the screen, and whether all windows could be gone through. `only`: the
/// picture is this window's own, whatever covers it. An empty box hides nothing.
/// An app may take its time over each single question, such as a browser that is asked for the first time: so they are looked for beside the picture, which waits
/// 2.5 s for it at most and takes what has been found by then.
fn secrets(area: &Rect, only: Option<u32>) -> (Vec<Rect>, bool) {
    let found = std::sync::Arc::new(std::sync::Mutex::new(vec![]));
    let (done, hear) = std::sync::mpsc::channel();
    let (into, area) = (found.clone(), Rect { x: area.x, y: area.y, w: area.w, h: area.h });
    std::thread::spawn(move || { let whole = X::open().is_ok_and(|s| look_for_secrets(&s, &area, only, &into)); let _ = done.send(whole); });
    let whole = hear.recv_timeout(std::time::Duration::from_millis(2500)).unwrap_or(false);
    let all = std::mem::take(&mut *found.lock().unwrap_or_else(|e| e.into_inner()));
    (all, whole)
}
fn look_for_secrets(s: &X, area: &Rect, only: Option<u32>, out: &std::sync::Mutex<Vec<Rect>>) -> bool {
    let start = std::time::Instant::now();
    let shown = |w: u32| -> bool {
        let Ok(g) = s.content(w) else { return false };
        let (l, t, r, b) = (g.x.max(area.x), g.y.max(area.y), (g.x + g.w).min(area.x + area.w), (g.y + g.h).min(area.y + area.h));
        if r <= l || b <= t || s.minimized(w) { return false }
        // somewhere it has to be on top
        only == Some(w) || (0..5).any(|i| (0..5).any(|j| s.window_at(l + (r - l) * (2 * i + 1) / 10, t + (b - t) * (2 * j + 1) / 10) == Some(w)))
    };
    let all: Vec<u32> = match only { Some(w) => vec![frame_of(s, w)], None => s.stacked().into_iter().rev().filter(|&w| !s.is_backdrop(w)).collect() };
    let mut whole = true;
    for w in all {
        if !shown(w) { continue }
        let left = 2500u64.saturating_sub(start.elapsed().as_millis() as u64);
        if left == 0 { whole = false; break }
        let state = std::fs::read_to_string(format!("/proc/{}/stat", s.pid(w))).ok().and_then(|t| t.rsplit(')').next().and_then(|r| r.trim().chars().next()));
        if matches!(state, Some('T' | 't')) { continue }
        let Ok((ax, root)) = quietly(|| root_of(s, w)) else { continue };
        let Ok(c) = s.content(w) else { continue };
        let (mut nodes, all) = quietly(|| ax.nodes_within(root, (c.x, c.y, c.w), left));
        whole &= all;
        if !nodes.iter().any(|n| matches!(n.role.as_str(), "password text" | "text" | "entry" | "spin button")) { continue }
        quietly(|| borrow_names(&ax, &mut nodes));
        for n in &nodes {
            if n.role != "password text" && !ax.secret(n) && !(matches!(n.role.as_str(), "text" | "entry") && ax.length(n).is_some_and(|l| (1..100).contains(&l)) && ax.field_text(n.obj).is_some_and(|t| fill::hides(&t))) { continue }
            if ax.length(n) == Some(0) { continue }
            let r = Rect { x: n.rect.0, y: n.rect.1, w: n.rect.2, h: n.rect.3 };
            if r.w <= 0 || r.h <= 0 { continue }
            let on_top = || [(1, 1), (1, 5), (1, 9), (5, 5), (9, 1), (9, 9)].iter().any(|(i, j)| s.window_at(r.x + r.w * i / 10, r.y + r.h * j / 10) == Some(w));
            if only.is_some() || on_top() { out.lock().unwrap_or_else(|e| e.into_inner()).push(r) }
        }
    }
    whole
}

/// Takes the picture as `s.picture` does, with those boxes blacked out: (where, the picture, what to say of it). The caller says it, after what
/// a script reads line by line.
fn safe_picture(s: &X, area: Rect, own: Option<(u32, i32, i32)>, w: u32) -> R<(Rect, image::RgbImage, String)> {
    let only = own.filter(|_| w != 0).map(|_| w);
    let (boxes, whole) = secrets(&area, only);
    let mut vaults = vault::places(s, &area, only);
    let (at, mut pic) = s.picture(area, own)?;
    // one may have come up or moved meanwhile: where it was and where it is
    vaults.extend(vault::places(s, &area, only));
    let hidden = !vaults.is_empty();
    for r in vaults {
        let (l, t, r, b) = ((r.x - at.x).max(0), (r.y - at.y).max(0), (r.x + r.w - at.x).min(pic.width() as i32), (r.y + r.h - at.y).min(pic.height() as i32));
        for y in t..b { for x in l..r { pic.put_pixel(x as u32, y as u32, image::Rgb(spot::COVERED)) } }
    }
    let mut n = 0;
    for r in boxes {
        // a little more than the box: where an app only adds up where things are, it is a few pixels off
        let (l, t, r, b) = ((r.x - 3 - at.x).max(0), (r.y - 3 - at.y).max(0), (r.x + r.w + 3 - at.x).min(pic.width() as i32), (r.y + r.h + 3 - at.y).min(pic.height() as i32));
        if l >= r || t >= b { continue }
        n += 1;
        for y in t..b { for x in l..r { pic.put_pixel(x as u32, y as u32, image::Rgb(spot::COVERED)) } }
    }
    let mut say = String::new();
    if n > 0 { say += &format!("NOTE {n} password or card box{} blacked out in the picture\n", if n == 1 { " is" } else { "es are" }) }
    if hidden { say += "NOTE a password manager's window is black in the picture; what is in it is the person's to look at\n" }
    if !whole { say += "NOTE not every window could be gone through in time, so a password box may still be in the picture\n" }
    Ok((at, pic, say))
}

/// Something with a name, and the point in its middle.
type Named = (String, i32, i32);

/// How well a name answers to the words asked for: 0 the whole name, 1 whole words of it, 2 only a part of a word, as
/// "Part 11" is of "Part 117".
fn answers(name: &str, want: &str) -> Option<u8> {
    if short_name(name) == short_name(want) { return Some(0) }
    let name = name.to_lowercase();
    let edge = |c: Option<char>| c.is_none_or(|c| !c.is_alphanumeric());
    let mut best = None;
    for (i, m) in name.match_indices(want) {
        if edge(name[..i].chars().next_back()) && edge(name[i + m.len()..].chars().next()) { return Some(1) }
        best = Some(2);
    }
    best
}
fn meant(found: &[Named], want: &str) -> Option<(u8, Named)> {
    found.iter().filter_map(|f| Some((answers(&f.0, want)?, f))).min_by_key(|f| f.0).map(|(r, f)| (r, f.clone()))
}

/// `scroll --to WORDS`. An app that reports its rows knows where they are, and brings one into view itself. Otherwise the
/// window is read, turned a little less than a page, and read again: down to the end, then up to the top.
fn scroll_to(s: &X, w: u32, px: i32, py: i32, words: &str) -> R<()> {
    let start = std::time::Instant::now();
    // a window too big to read whole is what this is for: no need to say so
    a11y::CUT_SAID.store(true, std::sync::atomic::Ordering::Relaxed);
    let want = words.trim().to_lowercase();
    if !want.chars().any(char::is_alphanumeric) { return Err(Fail::new("MISSING_VALUE", "scroll --to needs the words to look for")) }
    let c = s.content(w)?;
    let said = |p: Named, how: String| { follow::point_at(s, p.1, p.2); println!("FOUND {:?} at {},{} {how}", p.0, p.1, p.2); Ok(()) };
    let named = |nodes: &[a11y::Node]| -> Vec<Named> { nodes.iter().filter(|n| n.rect.2 > 1 && n.rect.3 > 1 && answers(&n.name, &want).is_some()).map(|n| (n.name.replace('\n', " "), n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2)).filter(|f| c.has(f.1, f.2)).collect() };
    if let Ok((ax, nodes)) = access(s, w) {
        let here = meant(&named(&nodes), &want);
        if let Some((0, p)) = here { return said(p, "without scrolling".into()) }
        ax.include_hidden.set(true);
        let all = quietly(|| ax.root(&s.title(w), s.pid(w), (c.x, c.y, c.w, c.h)).ok().flatten().map(|r| ax.nodes(r, (c.x, c.y, c.w)))).unwrap_or_default();
        ax.include_hidden.set(false);
        // what is out of sight only when it answers better than what is in sight
        let hidden = all.iter().filter_map(|n| Some((answers(&n.name, &want)?, n))).min_by_key(|h| h.0).filter(|h| here.as_ref().is_none_or(|p| h.0 < p.0));
        if let Some((_, n)) = hidden {
            quietly(|| ax.reveal(n, (c.x, c.y, c.w, c.h)));
            // read again the ordinary way: apps count positions differently
            for _ in 0..3 {
                sleep(150);
                let name = n.name.replace('\n', " ");
                if let Some(p) = access(s, w).ok().and_then(|(_, now)| named(&now).into_iter().find(|f| f.0 == name)) { return said(p, "after the app brought it into view".into()) }
            }
        }
        if let Some((_, p)) = here.filter(|h| h.0 < 2) { return said(p, "without scrolling".into()) }
    }
    if !ocr::installed() { return Err(Fail::new("NO_ACCESSIBILITY", format!("{words:?} is not among the controls the app reports, and Tesseract, which reads pictures, is not installed")).next("scroll with --amount and look with `shot`")) }
    let photo = || s.picture(c, None);
    let reading = |(at, pic): (x::Rect, image::RgbImage)| -> R<Vec<Named>> {
        Ok(ocr::read(&pic, "eng")?.iter().map(|l| { let r = ocr::around(ocr::matching(l, &want).unwrap_or(l)); (ocr::joined(l), at.x + r.x + r.w / 2, at.y + r.y + r.h / 2) }).collect())
    };
    let read = || photo().and_then(&reading);
    // a part of a word is not what was asked for, and is only told of when nothing better came
    let part = std::cell::RefCell::new(None);
    let hits = |lines: &[Named]| match meant(lines, &want) {
        Some((2, p)) => { part.borrow_mut().get_or_insert(p.0); None }
        other => other.map(|h| h.1),
    };
    let mut lines = read()?;
    if let Some(p) = hits(&lines) { return said(p, "without scrolling".into()) }
    let (mut turns, mut notches, mut steps, mut each) = (0, 2, 0, 1);
    let turn = |up: bool, n: i32| -> R<()> {
        for i in 0..n { if i % 20 == 0 { on_target(s, w, px, py)?; } s.wheel(if up { 4 } else { 5 })?; sleep(if n > 12 { 6 } else { 12 }); }
        Ok(())
    };
    // some apps glide on for a while: go on when it stands still
    let settled = || { let mut last = look(s, w); for _ in 0..12 { sleep(60); let now = look(s, w); let same = matches!((&last, &now), (Some(a), Some(b)) if difference(a, b).is_empty()); last = now; if same { break } } last };
    let differs = |a: &Option<Look>, b: &Option<Look>| match (a, b) { (Some(a), Some(b)) => difference(a, b).iter().any(|r| !is_caret(r)), _ => true };
    // a sorted list need not be read page by page: far ahead, back again when that was too far, and nearer each time
    {
        let before = look(s, w);
        turn(false, notches)?;
        let after = settled();
        let now = read()?;
        turns -= notches;
        if let Some(p) = hits(&now) { return said(p, format!("after scrolling {turns}")) }
        let fixed: Vec<Named> = lines.iter().filter(|l| now.iter().any(|n| n.0 == l.0 && (n.1 - l.1).abs() < 4 && (n.2 - l.2).abs() < 4)).cloned().collect();
        notches = page(&lines, &now, notches, c.h, &mut each);
        // the list is what moved: a side bar may be sorted too, and is not read the same way each time
        let moved = match (&before, &after) { (Some(a), Some(b)) => pane(&difference(a, b)), _ => None };
        let side = |lines: &[Named]| side(lines, &fixed, moved.as_ref(), &want);
        lines = now;
        let mut way = side(&lines);
        if fixed.len() < lines.len() && way.is_some() {
            use std::cmp::Ordering::*;
            let (mut stride, mut back) = (notches * 4, false);
            let mut down = way != Some(Less);
            let mut unread = 0;
            // far from its place only the name itself counts, not one that has it somewhere inside
            let itself = |lines: &[Named]| meant(lines, &want).filter(|h| h.0 == 0 || h.0 == 1 && h.1.0.to_lowercase().starts_with(&want)).map(|h| h.1)
                // among its neighbours a name that only looks the same is it
                .or_else(|| lines.iter().find(|l| look_alike(l.0.trim()) == look_alike(words.trim())).cloned());
            for _ in 0..24 {
                if way == Some(Equal) || stride < notches { break }
                turn(!down, stride)?;
                settled();
                lines = read()?;
                if let Some(p) = itself(&lines) { return said(p, "after jumping through the sorted list".into()) }
                way = side(&lines);
                // one page that cannot be made out is passed by
                if way.is_none() && unread < 3 { unread += 1; turn(!down, notches)?; settled(); lines = read()?; if let Some(p) = itself(&lines) { return said(p, "after jumping through the sorted list".into()) } way = side(&lines); }
                let on = match way { Some(Greater) => true, Some(Less) => false, None if unread < 3 => down, _ => break };
                if on != down { back = true; down = on; }
                stride = if back { stride / 2 } else { (stride * 2).min(400) };
            }
            // it must be near: a little up, and from there down in half steps, so that a name that could not be made out in one
            // picture gets another chance in the next
            if way.is_some() {
                turn(true, notches * 4)?;
                for _ in 0..16 {
                    settled();
                    lines = read()?;
                    if let Some(p) = itself(&lines) { return said(p, "after jumping through the sorted list".into()) }
                    turn(false, (notches / 2).max(1))?;
                }
            }
            // not sorted after all, or misread: from here on every page, down to the end and up to the top
            settled();
            lines = read()?;
            if let Some(p) = hits(&lines) { return said(p, "after jumping through the list".into()) }
            turns = 0;
        }
    }
    for down in [true, false] {
        let mut still = 0;
        if !down && turns < 0 {
            // back to where it began in one go: what is below has been read
            on_target(s, w, px, py)?;
            for i in 0..-turns { if i % 20 == 19 { on_target(s, w, px, py)?; } s.wheel(4)?; sleep(6); }
            turns = 0;
            sleep(400);
            lines = read()?;
            if let Some(p) = hits(&lines) { return said(p, "where it began, after a look further down".into()) }
        }
        // reading takes longer than scrolling: up to three pictures are read side by side while it goes on
        let found = std::thread::scope(|scope| -> R<Option<i32>> {
            let mut reads = std::collections::VecDeque::new();
            let mut ended = false;
            loop {
                if start.elapsed().as_secs() > 75 { return Err(Fail::new("NOT_FOUND_YET", format!("{words:?} did not show in 75 s of scrolling")).next("run it again to go on, or use the app's own search")) }
                if !ended {
                    let before = look(s, w);
                    turn(!down, notches)?;
                    let mut last = settled();
                    if !differs(&before, &last) {
                        still += 1;
                        // at the end a list may be loading more
                        for _ in 0..if down && still == 1 { 12 } else { 0 } { sleep(100); last = look(s, w); if differs(&before, &last) { break } }
                        ended = still >= 2;
                    } else {
                        still = 0;
                        turns += if down { -notches } else { notches };
                        let shot = photo()?;
                        reads.push_back((turns, notches, scope.spawn(|| reading(shot))));
                    }
                }
                // the first ones tell how far a notch goes, so they are waited for
                while let Some(true) = reads.front().map(|r: &(i32, i32, std::thread::ScopedJoinHandle<_>)| ended || steps < 2 || reads.len() >= 3 || r.2.is_finished()) {
                    let Some((at, by, job)) = reads.pop_front() else { break };
                    let now: Vec<Named> = job.join().unwrap_or_else(|_| Err(Fail::new("OCR_FAILED", "reading the picture failed")))?;
                    if hits(&now).is_some() { return Ok(Some(at)) }
                    notches = page(&lines, &now, by, c.h, &mut each);
                    lines = now;
                    steps += 1;
                }
                if ended && reads.is_empty() { return Ok(None) }
            }
        })?;
        if let Some(at) = found {
            // back to where it was seen. At the end of a list the last notches moved it only a little, so as many back go
            // too far: from there on, step by step, until it is in sight again
            turn(at > turns, (at - turns).abs())?;
            turns = at;
            for _ in 0..8 {
                settled();
                lines = read()?;
                if let Some(p) = hits(&lines) { return said(p, format!("after scrolling {turns}")) }
                turn(!down, notches)?;
                turns += if down { -notches } else { notches };
            }
            return Err(Fail::new("LOST_AGAIN", format!("{words:?} was in sight while scrolling, and then not found again: the list may have changed")).next("look with `shot`, or run it again"));
        }
    }
    let f = Fail::new("WORDS_NOT_SEEN", format!("{words:?} did not show anywhere from the top to the end"));
    let f = match part.into_inner() { Some(p) => f.found(format!("only as a part of a word: {p:?}")), None => f };
    Err(f.next("check the spelling, or point at the part that scrolls with --x and --y: a window can have several"))
}

/// Names as a list sorts them: letter case and marks aside, numbers by their size or (`plain`) letter by letter.
fn sort_key(name: &str, plain: bool) -> Vec<(u64, String)> {
    let mut out: Vec<(u64, String)> = vec![];
    let mut digits = false;
    for c in name.chars().filter(|c| c.is_alphanumeric()).flat_map(char::to_lowercase) {
        let d = c.is_ascii_digit() && !plain;
        if out.is_empty() || d != digits || !d && out.last().is_some_and(|l| l.0 > 0) { out.push((0, String::new())) }
        digits = d;
        if let Some(l) = out.last_mut() { l.1.push(c); if d { l.0 = l.1.parse().unwrap_or(u64::MAX) } }
    }
    // a number comes before a letter; its size decides, not how it is written
    out.into_iter().map(|(n, t)| if t.starts_with(|c: char| c.is_ascii_digit()) && !plain { (n, String::new()) } else { (u64::MAX, t) }).collect()
}

/// Letters that look the same in most typefaces, made the same: a small L is read as a capital i, a zero as an O.
fn look_alike(t: &str) -> String { t.chars().map(|c| match c { 'I' | '1' | '|' => 'l', 'O' | '0' => 'o', c => c }).collect::<String>().to_lowercase() }

/// Whether the names in sight are sorted, and if so on which side of them the wanted one lies: Greater further down.
/// `moved` is the part of the window that scrolls, and `fixed` what stays where it is all the same, such as a header.
fn side(lines: &[Named], fixed: &[Named], moved: Option<&x::Rect>, want: &str) -> Option<std::cmp::Ordering> {
    use std::cmp::Ordering::*;
    let mut list: Vec<&Named> = lines.iter().filter(|l| l.0.chars().filter(|c| c.is_alphanumeric()).count() > 1 && moved.is_none_or(|m| m.has(l.1, l.2)) && !fixed.iter().any(|f| f.0 == l.0 && (f.1 - l.1).abs() < 4 && (f.2 - l.2).abs() < 4)).collect();
    list.sort_by_key(|l| (l.2, l.1));
    // rows from left to right, as icons are sorted; what is written in one row may lie a little higher or lower
    let mut rows: Vec<Vec<&Named>> = vec![];
    for l in &list { match rows.last_mut().filter(|r| l.2 - r[0].2 < 12) { Some(r) => r.push(l), None => rows.push(vec![l]) } }
    for r in &mut rows { r.sort_by_key(|l| l.1) }
    // or only what stands first in each row
    let ways: [Vec<&Named>; 2] = [rows.concat(), rows.iter().map(|r| r[0]).collect()];
    let mut best: Option<(usize, std::cmp::Ordering)> = None;
    for names in ways.iter().filter(|w| w.len() >= 5) {
        // as read, or with every capital i in front taken for the small L it often is
        for (plain, small_l) in [(false, false), (true, false), (false, true), (true, true)] {
            let keys: Vec<_> = names.iter().map(|n| match n.0.strip_prefix('I') { Some(r) if small_l => sort_key(&format!("l{r}"), plain), _ => sort_key(&n.0, plain) }).collect();
            // what is read off icons and buttons stands in between: the longest chain that is in order tells, not each pair
            let mut chain: Vec<(usize, Option<usize>)> = vec![];
            for k in 0..keys.len() {
                let before = (0..k).filter(|&o| keys[o] < keys[k]).max_by_key(|&o| chain[o].0);
                chain.push((before.map_or(1, |o| chain[o].0 + 1), before));
            }
            let Some(end) = (0..chain.len()).max_by_key(|&k| chain[k].0) else { continue };
            let long = chain[end].0;
            // words in no order make a chain of about twice the root of their number
            if long < 5 || (long as f32) < 2.0 * (keys.len() as f32).sqrt() + 1.0 && long * 100 < 80 * keys.len() || best.is_some_and(|b| b.0 >= long) { continue }
            let (mut at, mut kept) = (Some(end), vec![]);
            while let Some(k) = at { kept.push(&keys[k]); at = chain[k].1; }
            let w = sort_key(want, plain);
            let (less, more) = (kept.iter().filter(|k| ***k < w).count(), kept.iter().filter(|k| ***k > w).count());
            best = Some((long, if less * 100 >= 85 * kept.len() { Greater } else if more * 100 >= 85 * kept.len() { Less } else { Equal }));
        }
    }
    best.map(|b| b.1)
}

/// The part of a window that scrolled: the box around all that changed, carets left out.
fn pane(changed: &[x::Rect]) -> Option<x::Rect> {
    let of: Vec<_> = changed.iter().filter(|r| !is_caret(r)).collect();
    let (l, t) = (of.iter().map(|r| r.x).min()?, of.iter().map(|r| r.y).min()?);
    Some(x::Rect { x: l, y: t, w: of.iter().map(|r| r.x + r.w).max()? - l, h: of.iter().map(|r| r.y + r.h).max()? - t })
}

/// How many notches of the wheel turn most of a page, from how far lines that stayed on the picture have moved. When
/// none stayed it was too many: nothing may be passed over unread. `most` keeps the farthest a notch has gone: at the end of
/// a list the wheel turns further than the list, which says nothing about how far it goes when more has loaded.
fn page(before: &[Named], now: &[Named], notches: i32, height: i32, most: &mut i32) -> i32 {
    let mut by: Vec<i32> = now.iter().filter(|n| n.0.chars().count() > 3).filter_map(|n| {
        let mut same = before.iter().filter(|b| b.0 == n.0);
        let one = same.next()?;
        (same.next().is_none() && one.2 != n.2).then_some((one.2 - n.2).abs())
    }).collect();
    if by.is_empty() { return (notches / 2).max(1) }
    by.sort_unstable();
    *most = (by[by.len() / 2] / notches).max(*most);
    // the part that scrolls is smaller than the window, by how much is not known
    (height / 2 / *most).clamp(1, 12)
}

fn app_of(s: &X, w: u32) -> String {
    // "instance class": the instance is counted up when an app runs twice
    let class = s.class(w);
    if let Some(c) = class.split_whitespace().last() { return c.into() }
    std::fs::read_to_string(format!("/proc/{}/comm", s.pid(w))).ok().map(|c| c.trim().to_string()).filter(|c| !c.is_empty()).unwrap_or_else(|| "unknown".into())
}

/// A window as `look` sees it. Places in `things` count from the corner of the picture, which is at `at` on the screen.
struct View { at: Rect, pic: image::RgbImage, things: Vec<look::Thing>, exposed: usize }

fn view_of(s: &X, w: u32, read: bool) -> R<View> {
    let area = s.content(w)?;
    let own = s.covered_by(w).and_then(|_| s.own_pixmap(w, area));
    let (at, pic, _) = safe_picture(s, area, own, w)?;
    let unit = spots::unit(&pic);
    // the slow part, reading, goes on beside the other two
    let (reported, plain, spots, lines) = std::thread::scope(|t| {
        let lines = t.spawn(|| if read { ocr::read(&pic, "eng").unwrap_or_default() } else { vec![] });
        let spots = t.spawn(|| spots::find(&pic, unit));
        let (reported, plain) = reported(s, w, &area, &at);
        (reported, plain, spots.join().unwrap_or_default(), lines.join().unwrap_or_default())
    });
    let exposed = reported.iter().filter(|t| t.kind != "label").count();
    let mut things = look::merge(reported, &plain, &spots, &lines);
    // of what is partly off the screen, the part that shows is the part to click
    let (pw, ph) = (pic.width() as i32, pic.height() as i32);
    for t in things.iter_mut() { let r = t.area; let (x, y) = (r.x.max(0), r.y.max(0)); t.area = Rect { x, y, w: (r.x + r.w).min(pw) - x, h: (r.y + r.h).min(ph) - y }; }
    things.retain(|t| t.area.w > 2 && t.area.h > 2);
    look::fold_grids(&pic, &mut things);
    look::Memory::of(&app_of(s, w)).recognise(&pic, &mut things);
    if read { look::name_the_rest(&pic, &mut things, unit); look::drop_read_twice(&mut things) }
    for t in things.iter_mut().filter(|t| t.name.is_empty() && matches!(t.kind.as_str(), "box" | "icon")) {
        if let Some(c) = spots::colour_of(&pic, &t.area) { t.note = format!(" {c}") }
    }
    Ok(View { at, pic, things, exposed })
}

/// What the app itself reports: its controls and labels, and the labels' places again, which are nothing to click.
fn reported(s: &X, w: u32, area: &Rect, at: &Rect) -> (Vec<look::Thing>, Vec<Rect>) {
    let (mut out, mut plain): (Vec<look::Thing>, _) = (vec![], vec![]);
    let Ok((ax, nodes)) = access_drawn(s, w) else { return (out, plain) };
    let within = |r: (i32, i32, i32, i32)| Rect { x: r.0 - at.x, y: r.1 - at.y, w: r.2, h: r.3 };
    let leaves: Vec<_> = nodes.iter().filter(|n| kind_of(&n.role).is_some()).map(|n| n.rect).collect();
    for n in &nodes {
        let (x, y, wd, h) = n.rect;
        if wd <= 1 || h <= 1 || !(area.has(x + wd / 2, y + h / 2) || at.x > area.x && area.has(at.x + 1, y + h / 2) && x < at.x && at.x < x + wd) { continue }
        let place = within(n.rect);
        let Some(kind) = kind_of(&n.role) else {
            if n.role == "label" && !n.name.is_empty() && !leaves.iter().any(|c| is_within(n.rect, *c)) {
                plain.push(place);
                out.push(look::Thing { kind: "label".into(), name: n.name.replace('\n', " "), area: place, note: String::new(), holds: String::new() });
            }
            continue
        };
        let mut name = n.name.replace(['\u{fffc}', '\n'], " ").trim().to_string();
        if name.is_empty() { name = ax.description(n) }
        let value = if matches!(kind, "input" | "password") { ax.text(n).replace('\u{fffc}', "").trim().to_string() } else { String::new() };
        let mut note = String::new();
        for (word, state, is) in [(" on", a11y::CHECKED, true), (" focus", a11y::FOCUSED, true), (" greyed", a11y::SENSITIVE, false)] { if ax.has_state(n.obj, state) == is { note += word } }
        if !out.iter().any(|o| o.kind == kind && o.name == name && o.area == place) { out.push(look::Thing { kind: kind.into(), name, area: place, note, holds: value }) }
    }
    (out, plain)
}

/// `look`: the controls the app reports, what the picture shows and the words on it, as one numbered list.
fn look_at(s: &X, w: u32, a: &Args) -> R<()> {
    if vault::is(s, w) { return Err(Fail::new("PRIVATE_WINDOW", "this is a password manager's window, and nothing is read off the picture of it").next(format!("what is in it is the person's to look at; its buttons, where the app names them: `hand tree --id {w} --compact`"))) }
    let list = glow::dir().join(format!("seen-{w}"));
    if let Some(names) = a.get("name") {
        let mut memory = look::Memory::of(&app_of(s, w));
        for one in names.split('\u{1f}') {
            let (n, name) = one.split_once('=').and_then(|(n, t)| Some((n.trim().trim_start_matches('#').parse::<usize>().ok()?, t.trim()))).filter(|p| !p.1.is_empty())
                .ok_or_else(|| Fail::new("BAD_NAME", format!("cannot read the name {one:?}")).next("use --name N=NAME, with N from the last `look`"))?;
            let (_, _, (wd, h, print)) = look::recall(&list, n)?;
            memory.learn(name, (wd, h, &print)).map_err(|e| Fail::new("NAME_NOT_KEPT", e.to_string()))?;
            println!("NAMED #{n} {name:?}: `click --seen {name:?}` finds it from now on");
        }
        return Ok(());
    }
    let before = look::all(&list);
    let want = a.get("match").map(|m| m.to_lowercase());
    // what a field holds, and the marks behind it
    let held = |t: &look::Thing| format!("{}{}", if t.holds.is_empty() { String::new() } else { format!(" ={:?}", brief::text(&t.holds, 60, want.as_deref())) }, t.note);
    let v = view_of(s, w, a.get("plain").is_none() && ocr::installed())?;
    let _ = std::fs::create_dir_all(glow::dir());
    // counted from the window's corner, which is not the picture's where the window is partly off the screen
    let c = s.content(w)?;
    look::save(&list, &v.things, &v.pic, (v.at.x - c.x, v.at.y - c.y));
    if let (true, Some(before)) = (a.get("changes").is_some(), before) {
        let (gone, new) = look::changes(&before, &v.things);
        for t in &gone { println!("- {} {}", t.kind, if t.name.is_empty() { "?".into() } else { format!("{:?}", brief::name(&t.name, 80)) }) }
        for &i in &new {
            let t = &v.things[i];
            println!("+ {} {} {},{}{} #{}", t.kind, if t.name.is_empty() { "?".into() } else { format!("{:?}", brief::name(&t.name, 80)) }, v.at.x + t.area.x + t.area.w / 2, v.at.y + t.area.y + t.area.h / 2, held(t), i + 1)
        }
        tell_cut();
        if gone.is_empty() && new.is_empty() { println!("NO_CHANGES since the last `look`") }
        return Ok(());
    }
    let max = if a.get("max").is_some() { a.num("max")?.max(1) as usize } else { 150 };
    let fit: Vec<usize> = (0..v.things.len()).filter(|&i| want.as_ref().is_none_or(|m| format!("{} {} {}", v.things[i].name, v.things[i].holds, v.things[i].note).to_lowercase().contains(m))).collect();
    for &i in fit.iter().take(max) {
        let t = &v.things[i];
        let name = if t.name.is_empty() { "?".into() } else { format!("{:?}", brief::name(&t.name, 80)) };
        if t.kind == "grid" {
            let first = look::cell(t, 1, 1).unwrap_or((0, 0));
            println!("grid {name} of empty cells, the first at {},{}: `click --id {w} --seen {} --cell 1,1` (column,row) #{}", v.at.x + first.0, v.at.y + first.1, i + 1, i + 1);
            continue;
        }
        println!("{} {name} {},{}{} #{}", t.kind, v.at.x + t.area.x + t.area.w / 2, v.at.y + t.area.y + t.area.h / 2, held(t), i + 1);
    }
    tell_cut();
    if fit.len() > max { println!("+{} more (narrow with --match or raise --max)", fit.len() - max) }
    if fit.is_empty() { println!("NO_MATCH among {} things seen. Look with `shot`.", v.things.len()) }
    if v.exposed == 0 && want.is_none() { let seen = fill::fields_seen(&v.things); if seen.len() > 1 { hint_fill(w, &seen) } }
    if v.exposed == 0 && want.is_none() { println!("NOTE this app reports no controls: this was read off the picture. See the numbers on it with --marks; keep an icon's name with --name N=NAME") }
    if a.get("marks").is_some() {
        let out = a.get("out").map(String::from).unwrap_or_else(new_shot);
        let marks: Vec<_> = fit.iter().filter(|&&i| v.things[i].kind != "label").map(|&i| { let r = v.things[i].area; mark::Mark { area: Rect { x: r.x + v.at.x, y: r.y + v.at.y, ..r }, label: (i + 1).to_string() } }).collect();
        let kept = spot::keep(&v.pic);
        let (r, k) = s.save_picture(v.at, v.pic, &out, 1600, &marks, false)?;
        note_picture(s, w, &r, k, &kept);
        if let Some(list) = std::env::var_os("HAND_SHOTS_FILE") {
            let _ = std::fs::OpenOptions::new().create(true).append(true).open(list).and_then(|mut f| std::io::Write::write_all(&mut f, format!("{out}\n").as_bytes()));
        }
        println!("SHOT {out}");
    }
    Ok(())
}

/// `--timeout` on a command that acts on a control: wait until it is there and can be used.
fn await_control(s: &X, w: u32, a: &Args) -> R<()> {
    if a.get("timeout").is_none() || a.cmd == "wait" || a.cmd == "find" || matches!(a.cmd.as_str(), "click" | "hover" | "drag") && a.get("want").is_none() && a.get("direct").is_none() || !(named(a) || a.get("ocr").is_some()) { return Ok(()) }
    let (limit, start) = (a.num("timeout")?.clamp(1, 300) as u64, std::time::Instant::now());
    let there = || -> R<()> {
        if let Some(words) = a.get("ocr") { return written(s, w, words).map(|_| ()) }
        let mut last = Ok(());
        for (i, m) in std::iter::once(w).chain(s.menus_of(w)).enumerate() {
            let tried = access(s, m).and_then(|(ax, nodes)| find(s, m, &ax, nodes, a, &|n| n.rect.2 > 1 && n.rect.3 > 1).map(|_| ()));
            if tried.is_ok() { return Ok(()) }
            if i == 0 { last = tried }
        }
        last
    };
    loop {
        match there() {
            // one scrolled out of view is found later, by the command itself
            Err(e) if matches!(e.code, "CONTROL_NOT_FOUND" | "CONTROL_DISABLED" | "NO_ACCESSIBILITY" | "WORDS_NOT_SEEN") && start.elapsed().as_secs() < limit.min(if e.code == "CONTROL_NOT_FOUND" { 300 } else { limit }) => sleep(150),
            Err(e) if e.code == "CONTROL_NOT_FOUND" => return Ok(()),
            other => return other,
        }
    }
}

/// `--want on|off`: whether the control is so already.
fn already(s: &X, w: u32, a: &Args) -> R<bool> {
    let Some(want) = a.get("want") else { return Ok(false) };
    let on = match want { "on" => true, "off" => false, o => return Err(Fail::new("BAD_WANT", format!("--want takes on or off, not {o:?}"))) };
    for m in std::iter::once(w).chain(s.menus_of(w)) {
        let Ok((ax, nodes)) = access(s, m) else { continue };
        if let Ok(n) = find(s, m, &ax, nodes, a, &|n| n.rect.2 > 1 && n.rect.3 > 1) { return Ok(ax.has_state(n.obj, a11y::CHECKED) == on) }
    }
    Ok(false)
}

/// `find`: one window, by app and title, as soon as it is open.
fn find_window(s: &X, a: &Args) -> R<u32> {
    let (app, title) = (a.get("app").map(str::to_lowercase), a.get("title").map(str::to_lowercase));
    if app.is_none() && title.is_none() { return Err(Fail::new("MISSING_OPTION", "find needs --app or --title")) }
    let limit = if a.get("timeout").is_some() { a.num("timeout")?.clamp(1, 300) as u64 } else { 0 };
    let start = std::time::Instant::now();
    loop {
        let all: Vec<_> = listing(s).into_iter().filter(|l| !s.is_popup(l.0)).filter(|l| !a.get("not").is_some_and(|n| n.split(',').any(|i| i == l.0.to_string()))).collect();
        let of_app = |w: u32| app.as_ref().is_none_or(|want| {
            let comm = std::fs::read_to_string(format!("/proc/{}/comm", s.pid(w))).unwrap_or_default();
            s.class(w).contains(want) || comm.trim().eq_ignore_ascii_case(&want.chars().take(15).collect::<String>())
        });
        let mut hit: Vec<_> = all.iter().filter(|l| of_app(l.0)).cloned().collect();
        if a.get("dialog").is_some() { hit.retain(|l| s.is_dialog(l.0)); }
        match &title {
            Some(t) => {
                let exact: Vec<_> = hit.iter().filter(|l| l.2.to_lowercase() == *t).cloned().collect();
                hit = if exact.is_empty() { hit.into_iter().filter(|l| l.2.to_lowercase().contains(t)).collect() } else { exact };
            }
            // an app is meant by its main window
            None => if a.get("dialog").is_none() && hit.iter().any(|l| !s.is_dialog(l.0)) { hit.retain(|l| !s.is_dialog(l.0)) },
        }
        if hit.len() > 1 { let active = s.active(); if let Some(one) = hit.iter().find(|l| l.0 == active).cloned() { hit = vec![one] } }
        match hit.len() {
            1 => return Ok(hit[0].0),
            0 if start.elapsed().as_secs() < limit => sleep(100),
            0 => return Err(Fail::new("WINDOW_NOT_FOUND", format!("no window fits after {limit} s")).found(format!("open now:\n      {}", lines(&all)))),
            n => return Err(Fail::new("AMBIGUOUS_TITLE", format!("{n} windows fit; guessing could act on the wrong one")).found(format!("matches:\n      {}", lines(&hit))).next("add --title")),
        }
    }
}

fn set(s: &X, w: u32, a: &Args) -> R<()> {
    refuse_claude(s, w)?;
    let value = a.need("value")?;
    let (ax, nodes) = access_drawn(s, w)?;
    let n = if named(a) {
        find_anywhere(s, w, &ax, nodes, a, &|n| ax.settable(n).is_some())?
    } else {
        nodes.into_iter().find(|n| ax.has_state(n.obj, a11y::FOCUSED) && ax.settable(n).is_some()).ok_or_else(|| Fail::new("NO_FOCUSED_FIELD", "no settable field has the focus")
            .next("click the field first, or name it with --match (see `tree --compact`)"))?
    };
    let text_field = ax.settable(&n) == Some(true) && !matches!(n.role.as_str(), "spin button" | "slider");
    if text_field { fill::refuse_box(&ax, &n)? }
    if text_field && !ax.has_state(n.obj, a11y::EDITABLE) {
        return Err(Fail::new("READ_ONLY", format!("the {} {:?} is read-only; nothing was written", n.role, n.name)).next("check with `tree` which field takes input"));
    }
    glow::acquire()?;
    follow::show(s, w, &ax, &n)?;
    if let Some(t) = noticed::theirs(&n.name).filter(|t| t != value) {
        noticed::kept(&[&n.name]);
        return Err(Fail::new(fill::THEIRS, format!("the person has just set {:?} to {:?} themselves; {:?} was not written", brief::name(&n.name, 60), brief::text(&t, 40, None), brief::text(value, 40, None)))
            .next("go on with theirs, and mention it at the end; the same command once more writes over it"))
    }
    let done = if text_field { ax.set_text(&n, value) } else {
        let v: f64 = value.parse::<f64>().ok().filter(|v| v.is_finite()).ok_or(()).map_err(|_| Fail::new("NOT_A_NUMBER", format!("{:?} takes a number, got {value:?}", n.name)))?;
        ax.set_number(&n, v)
    };
    glow::unframe();
    // some toolkits apply the value a moment later
    let (mut got, mut same) = (String::new(), false);
    for pause in [5, 25, 70, 150, 150, 200] {
        sleep(pause);
        got = if text_field { ax.field_text(n.obj).unwrap_or_default() } else { ax.number(&n).to_string() };
        same = if text_field { got == value } else { got.parse::<f64>().ok() == value.parse::<f64>().ok() };
        if same { break }
    }
    // only now it shows that it hides what is written: what went in is taken out again
    if text_field && !same && fill::hides(&got) && !fill::hides(value) { ax.set_text(&n, ""); return Err(fill::hidden_box().found("it was found out by writing in it, and is empty again")) }
    if !done || !same {
        return Err(Fail::new("VALUE_NOT_SET", format!("the {} did not take the value", n.role))
            .found(format!("it now reads {:?}", brief::text(&got, 80, None)))
            .next("click the field, press ctrl+a, then `type` instead"));
    }
    println!("SET {} {:?} (read back and matches)", n.role, n.name);
    Ok(())
}

/// The focused text field, for checking that typed or pasted text really arrived.
/// Refuses when a password box has the focus: passwords are for the person to type.
/// Typing where nothing says what has arrived. The first letter often opens an editor, as in the cell of a spreadsheet, and
/// a slow app drops what comes before that is there: "Rain" became "Rin". So the rest waits until the app has reacted.
fn type_patiently(s: &X, w: u32, text: &str) -> R<usize> {
    let opens: Vec<bool> = { let c: Vec<char> = text.chars().collect(); (0..c.len()).map(|i| i + 1 < c.len() && (i == 0 || c[i] == '\t' || c[i - 1] == '\t')).collect() };
    let before = std::cell::RefCell::new(look(s, w));
    s.type_text(w, text, &|n| {
        if turn::theirs() { resume(s, w, None, n + 1, text)?; *before.borrow_mut() = look(s, w); }
        if !opens[n] { if opens.get(n + 1) == Some(&true) { *before.borrow_mut() = look(s, w) } return Ok(()) }
        let start = std::time::Instant::now();
        let mut last = None;
        // an app that shows nothing, such as a terminal without echo, costs half a second
        while start.elapsed().as_millis() < 500 {
            sleep(15);
            let now = look(s, w);
            let reacted = matches!((&*before.borrow(), &now), (Some(a), Some(b)) if difference(a, b).iter().any(|r| !is_caret(r)));
            let still = matches!((&last, &now), (Some(a), Some(b)) if difference(a, b).is_empty());
            if reacted && still { break }
            last = now;
        }
        *before.borrow_mut() = last;
        Ok(())
    })
}

/// The most digits in one part of a date or a time.
const PART: usize = 4;

/// The person took the computer in the middle of a text. When they are done it goes on at the very letter it had reached, in the same field
/// and at the same place in it. If they changed the field meanwhile, or that cannot be told, it is theirs, and the rest is not typed.
fn resume(s: &X, w: u32, field: Option<(&A11y, &a11y::Node)>, done: usize, text: &str) -> R<()> {
    let (since, total) = (std::time::SystemTime::now(), text.chars().count());
    // the last letters may still be on their way
    sleep(80);
    let read = || field.and_then(|(ax, n)| quietly(|| ax.field_text(n.obj)));
    let (held, caret) = (read(), field.and_then(|(ax, n)| quietly(|| ax.caret(n))));
    turn::give_way()?;
    let stop = |why: String| Err(Fail::new("INTERRUPTED_MIDSEND", format!("after {done} of {total} characters the person took the computer, and {why}; the rest was not typed"))
        .next(format!("read the field with `tree --id {w} --compact`, and type only what is missing, if it is still wanted")));
    if done == total { return Ok(()) }
    if !s.windows().contains(&w) { return stop("the window is closed".into()) }
    let used = turn::used_since(w, since - std::time::Duration::from_millis(300));
    s.focus(w)?;
    s.unseized(w)?;
    if let Some((ax, n)) = field {
        if !quietly(|| ax.has_state_now(n.obj, a11y::FOCUSED)) { quietly(|| ax.focus(n)); sleep(150); }
        if !quietly(|| ax.has_state_now(n.obj, a11y::FOCUSED)) && used { return stop("the text cursor is not in the field any more".into()) }
        let now = read();
        if held.is_some() && now != held {
            // two write in one document, as in a shared one: theirs stays where it is, and the agent's goes on after its own last letter
            let (now, sent): (Vec<char>, Vec<char>) = (now.unwrap_or_default().chars().collect(), text.chars().take(done).collect());
            if quietly(|| ax.has_state(n.obj, a11y::MULTI_LINE)) && done >= 8 {
                for got in (done - 3..=done).rev() {
                    let near = &sent[got.saturating_sub(24)..got];
                    let Some(at) = place::after(&now, near.len(), caret.map_or(now.len(), |c| c as usize), |t| t == near) else { continue };
                    if !quietly(|| ax.stand_at(n, at as i32)) { break }
                    println!("NOTE the person wrote in the same text meanwhile. Theirs is untouched, and this goes on after your own last letter");
                    point_out_field(n);
                    if got < done { s.type_text(w, &sent[got..].iter().collect::<String>(), &|_| Ok(()))?; }
                    return Ok(())
                }
            }
            return stop("the field was changed".into())
        }
        // what was typed stands before the cursor, wherever they pressed in it
        if let Some(c) = caret { if used || quietly(|| ax.caret(n)) != Some(c) { if !quietly(|| ax.stand_at(n, c)) { return stop("the text cursor is somewhere else in the field".into()) } } }
        point_out_field(n);
        // a letter that was on its way when they pressed elsewhere may have gone nowhere: the field tells how far it really got
        if let Some(t) = &held {
            // a field that has just lost the cursor may not say where it was: then all of it counts
            let (before, sent): (String, Vec<char>) = (t.chars().take(caret.map_or(usize::MAX, |c| c as usize)).collect(), text.chars().take(done).collect());
            let Some(got) = arrived(&before, &sent) else { return stop("the field does not hold what was typed".into()) };
            if got < done { s.type_text(w, &sent[got..].iter().collect::<String>(), &|_| Ok(()))?; }
        }
    }
    if used && held.is_none() { return stop("used this window, and this app does not tell where the text cursor is".into()) }
    Ok(())
}
/// How many of the characters sent stand before the cursor. No more than three can have been on their way; else it is not known.
fn arrived(before: &str, sent: &[char]) -> Option<usize> {
    let least = sent.len().saturating_sub(3);
    (least..=sent.len()).rev().find(|&k| (k > 0 || before.is_empty()) && before.ends_with(&sent[..k].iter().collect::<String>()))
}
fn point_out_field(n: &a11y::Node) { follow::point_out(&Rect { x: n.rect.0, y: n.rect.1, w: n.rect.2, h: n.rect.3 }) }

/// So long, in milliseconds, letters may be on their way to a field on a busy computer before what comes after them is sent.
const LATE: u128 = 5000;

/// Types into this field for as long as it keeps the cursor: a press of the person's or the app itself can take it to another
/// one, which may be for a password. An app that does not say where the cursor is now gets all of it, as before.
/// The answer holds the last field when the cursor went on by itself, as it does between the parts of a date.
fn type_into(s: &X, w: u32, ax: &A11y, n: &a11y::Node, text: &str) -> R<(usize, Option<a11y::Node>)> {
    let digits = |t: &str| t.chars().filter(char::is_ascii_digit).collect::<String>();
    let (all, total) = (digits(text), text.chars().count());
    // only digits, and what stands between them, are typed into fields that follow on each other
    let parts = !all.is_empty() && text.chars().all(|c| c.is_ascii_digit() || " -/.:".contains(c));
    // the field in use, how many digits the ones before it took, and when to ask next
    let moved_to: std::cell::RefCell<Option<(A11y, a11y::Node)>> = Default::default();
    let taken = std::cell::Cell::new(0);
    let next = std::cell::Cell::new(std::time::Instant::now());
    let left = |done: usize, o: &a11y::Node, secret: bool| {
        let name = if o.name.trim().is_empty() { String::new() } else { format!(" {:?}", brief::name(&o.name, 60)) };
        let there = format!("it is now on another control: {}{name}{}", kind_of(&o.role).unwrap_or(&o.role), if secret { ", which is for a password or a card number" } else { "" });
        if done == 0 {
            return Fail::new("FIELD_CHANGED", "the cursor left the field before the first character; nothing was sent").found(there)
                .next("the person is probably using the computer: look with `tree --compact`, then click the field and type again")
        }
        Fail::new("FIELD_CHANGED_MIDSEND", format!("the cursor left the field after about {} of {total} characters; typing stopped", done)).found(there)
            .found("the person is probably using the computer, or the app moved it; the last few characters may have gone there")
            .next("read both with `tree --compact`, put right what went wrong, and type only what is missing")
    };
    // what presses a button when it does not land in the field: a space, and the end of a line
    let presses = |i: usize| text.chars().nth(i).is_some_and(|c| c == ' ' || c == '\n' || c == '\t');
    // some fields write it in their own way, or tell nothing: they are not waited for a second time
    let echoes = std::cell::Cell::new(true);
    // what stood before the cursor when that was last known. While it stands there unchanged nothing has arrived since, and the letters are late or went elsewhere
    let stood = std::cell::RefCell::new(quietly(|| ax.before_caret(n, 40)));
    let first = stood.borrow().clone();
    let check = |done: usize| -> R<()> {
        if done > 0 && done < total && echoes.get() && presses(done) && !presses(done - 1) && moved_to.borrow().is_none() && !turn::theirs() {
            // the last letters have to stand in the field before that is sent. Asked where the cursor is, a browser may still give the old answer when a window
            // in the page has taken it already; a letter that has arrived is certain
            let tail = |till: usize| text.chars().take(till).skip(till.saturating_sub(3)).filter(|c| !c.is_whitespace()).collect::<String>().to_lowercase();
            let last = tail(done);
            let start = std::time::Instant::now();
            let ends = |t: &str| t.to_lowercase().split_whitespace().last().is_some_and(|t| t.ends_with(&last) || last.ends_with(t));
            // a field behind a window of the page is not a part of the page any more, and still says that it has the cursor
            let covered = || -> R<()> {
                if let Ok((other, nodes)) = access(s, w) {
                    if let Some(d) = aim::in_the_way(&other, &nodes) {
                        if let Some(o) = nodes.iter().rfind(|o| other.has_state(o.obj, a11y::FOCUSED)) { if (o.rect, &o.role) != (n.rect, &n.role) { return Err(left(done, o, false).found(d)) } }
                    }
                }
                Ok(())
            };
            let mut looks = [500, 1200, 2500, LATE].into_iter().peekable();
            let mut ping = None;
            // the first letters only, as they are
            let part_of_it = |t: &str| first.as_ref().is_some_and(|f| (0..done).any(|k| {
                let whole: Vec<char> = f.chars().chain(text.chars().take(k)).collect();
                t.chars().eq(whole[whole.len().saturating_sub(40)..].iter().copied())
            }));
            loop {
                let now = quietly(|| ax.before_caret(n, 40));
                if now.as_deref().is_some_and(ends) { break *stood.borrow_mut() = now }
                if start.elapsed().as_millis() >= *looks.peek().unwrap_or(&LATE) {
                    let ping = ping.get_or_insert_with(|| s.ping(w));
                    covered()?;
                    looks.next();
                    // nothing at all has arrived in a field that can be read, or not all of it: a page that is busy may be about to open a window over it, and
                    // the next key is a space
                    let late = ping.as_mut().is_some_and(|p| p.silent()) || now.as_ref().is_some_and(|t| Some(t) == stood.borrow().as_ref() || part_of_it(t) || (1..done.min(40)).any(|k| { let part = tail(done - k); part.chars().count() == 3 && t.to_lowercase().ends_with(&part) }));
                    if !late { (next.set(start), echoes.set(false)); break }
                    // where the letters went is not known, and the next key presses whatever has the focus when the app wakes up
                    if looks.peek().is_none() {
                        return Err(Fail::new("TEXT_NOT_ARRIVED", format!("the letters did not all arrive within {} s, so typing stopped before the next space", LATE / 1000))
                            .found(format!("{} {:?} does not show them: the app hangs, or something else takes the keys", kind_of(&n.role).unwrap_or(&n.role), brief::name(&n.name, 60)))
                            .next(format!("`wait --id {w}` until the app answers, look with `shot --id {w}`, then write the field once more")))
                    }
                }
                sleep(15);
            }
        }
        if done > 0 && turn::theirs() { return match &*moved_to.borrow() { Some((ax, n)) => resume(s, w, Some((ax, n)), done, text), None => resume(s, w, Some((ax, n)), done, text) } }
        let start = std::time::Instant::now();
        if start < next.get() { return Ok(()) }
        // an app that is slow to answer is asked less often, so that typing keeps its pace
        let rest = |times: u32| next.set(std::time::Instant::now() + start.elapsed() * times);
        let here = quietly(|| match &*moved_to.borrow() { Some((ax, n)) => ax.has_state_now(n.obj, a11y::FOCUSED), None => ax.has_state_now(n.obj, a11y::FOCUSED) });
        if here {
            // no part of a date is longer than a year: a field that takes more is another one, and the cursor did not go on by itself
            if let Some((ax, n)) = &*moved_to.borrow() {
                if quietly(|| ax.field_text(n.obj)).is_some_and(|t| digits(&t).len() > PART) { return Err(left(done, n, false)) }
            }
            rest(3);
            return Ok(())
        }
        // a list of proposals, say, may have it for the moment: only a control that takes keys for itself counts
        let takes = |r: &str| matches!(r, "text" | "entry" | "password text" | "spin button" | "button" | "push button" | "toggle button" | "check box" | "radio button" | "link" | "slider" | "page tab");
        let Ok((other, nodes)) = access_drawn(s, w) else { rest(5); return Ok(()) };
        let old = moved_to.borrow().as_ref().map_or((n.rect, n.role.clone()), |(_, n)| (n.rect, n.role.clone()));
        let was = nodes.iter().position(|o| (o.rect, &o.role) == (old.0, &old.1));
        let Some(now) = nodes.iter().rposition(|o| takes(&o.role) && other.has_state(o.obj, a11y::FOCUSED)).filter(|now| Some(*now) != was) else { rest(5); return Ok(()) };
        let holds = was.and_then(|i| quietly(|| other.field_text(nodes[i].obj))).map(|t| digits(&t)).unwrap_or_default();
        let way = aim::in_the_way(&other, &nodes);
        let Some(o) = nodes.into_iter().nth(now) else { return Ok(()) };
        let field = matches!(o.role.as_str(), "text" | "entry" | "spin button");
        let secret = o.role == "password text" || field && fill::refuse_box(&other, &o).is_err();
        // The parts of a date go on to the next by themselves. That is only believed of a field that is full of just the digits that
        // were typed into it, when the next one follows it and is not where the person has the pointer.
        let typed = digits(&text.chars().take(done).collect::<String>());
        let pressed = s.pointer_at().is_none_or(|(px, py)| Rect { x: o.rect.0, y: o.rect.1, w: o.rect.2, h: o.rect.3 }.has(px, py));
        if parts && field && !secret && !pressed && was.is_some_and(|i| i < now) && (1..=PART).contains(&holds.len()) && typed[taken.get().min(typed.len())..].starts_with(&holds) {
            taken.set(taken.get() + holds.len());
            *moved_to.borrow_mut() = Some((other, o));
            return Ok(())
        }
        Err(match way { Some(d) => left(done, &o, secret).found(d), None => left(done, &o, secret) })
    };
    check(0)?;
    // a field that takes no spaces is not waited for each time
    let missed = std::cell::Cell::new(0);
    let landed = |waited: u128| -> Option<bool> {
        if !echoes.get() || missed.get() > 1 || moved_to.borrow().is_some() || turn::theirs() { return None }
        let stood = stood.borrow();
        let now = quietly(|| ax.before_caret(n, 40));
        let there = now.is_some() && now != Some(stood.clone()?);
        if !there && waited >= X::HELD { missed.set(missed.get() + 1) }
        Some(there)
    };
    let count = s.type_seen(w, text, &|i| check(i + 1), &landed)?;
    // a jump at the last characters is seen as well
    next.set(std::time::Instant::now());
    check(total)?;
    Ok((count, moved_to.into_inner().map(|(_, n)| n)))
}

/// Whether a line begins with spaces, as in a program or a list: an editor may put some there by itself.
fn moved_in(text: &str) -> bool { text.lines().skip(1).any(|l| l.starts_with([' ', '\t'])) }

/// Line by line, and at the begin of each one only what the editor has not put there by itself.
fn type_lines(s: &X, w: u32, ax: &A11y, n: &a11y::Node, text: &str) -> R<usize> {
    follow::WHOLE.store(text.chars().count(), std::sync::atomic::Ordering::Relaxed);
    let before = || quietly(|| ax.before_caret(n, 300));
    let space = |t: &str| t.chars().take_while(|c| matches!(c, ' ' | '\t')).collect::<String>();
    // what stands before the cursor in its line, when that is nothing but spaces
    let begun = |t: &Option<String>| t.as_ref().and_then(|t| t.rsplit('\n').next()).filter(|l| space(l) == **l).map(String::from).unwrap_or_default();
    for (i, line) in text.split('\n').enumerate() {
        let mut rest = line;
        if i > 0 {
            let was = before();
            type_into(s, w, ax, n, "\n")?;
            let start = std::time::Instant::now();
            while was.is_some() && before() == was && start.elapsed().as_millis() < 1500 { sleep(10) }
            let want = space(line);
            // too much, or something else: taken away again
            for _ in 0..100 {
                let has = begun(&before());
                if has.is_empty() || want.starts_with(&has) { rest = &line[has.len()..]; break }
                let now = before();
                s.chord(&[0xff08])?;
                let start = std::time::Instant::now();
                while before() == now && start.elapsed().as_millis() < 500 { sleep(10) }
            }
        }
        if !rest.is_empty() { type_into(s, w, ax, n, rest)?; }
    }
    Ok(text.chars().count())
}

/// What the fields hold that one text went through, from the first to the last of them.
fn read_parts(s: &X, w: u32, first: &a11y::Node, last: &a11y::Node, sent: &str) -> String {
    let digits = |t: &str| t.chars().filter(char::is_ascii_digit).collect::<String>();
    let mut said = String::new();
    for pause in [20, 120, 250] {
        sleep(pause);
        let Ok((ax, nodes)) = access_drawn(s, w) else { continue };
        let at = |f: &a11y::Node| nodes.iter().position(|o| (o.rect, &o.role) == (f.rect, &f.role));
        let (Some(from), Some(to)) = (at(first), at(last)) else { continue };
        let held: Vec<(String, String)> = nodes.iter().take(to + 1).skip(from).filter(|o| matches!(o.role.as_str(), "text" | "entry" | "spin button"))
            .map(|o| (o.name.trim().to_string(), quietly(|| ax.field_text(o.obj)).unwrap_or_default())).collect();
        let list = held.iter().map(|(n, t)| format!("{:?} = {:?}", brief::name(n, 60), brief::name(t, 20))).collect::<Vec<_>>().join(", ");
        if digits(&held.iter().map(|h| h.1.as_str()).collect::<String>()) == digits(sent) { return format!("verified: the cursor went on by itself, read back from {} fields: {list}", held.len()) }
        said = format!("not verified: the cursor went on by itself to other fields, which now hold: {list}");
    }
    if said.is_empty() { "not verified: the cursor went on by itself to another field; read them with `tree --compact`".into() } else { said }
}

fn focused_field(s: &X, w: u32) -> R<Option<(A11y, a11y::Node, String)>> {
    // An app may not say for a moment what has the focus, or not answer at all. A box for passwords would then not be
    // noticed: one look is not enough to go ahead on.
    let mut seen = access_drawn(s, w);
    for _ in 0..2 {
        if seen.as_ref().is_ok_and(|(ax, nodes)| nodes.iter().any(|n| ax.has_state(n.obj, a11y::FOCUSED) && !matches!(n.role.as_str(), "frame" | "window" | "dialog" | "application"))) { break }
        let answered = seen.is_ok();
        sleep(150);
        seen = access_drawn(s, w);
        // an app that reports nothing is asked once more only: most of them never will
        if !answered && seen.is_err() { break }
    }
    let menu = s.open_menu(w);
    let Ok((ax, nodes)) = seen else {
        if let Some(m) = menu { return Err(menu_open(w, m)) }
        // only an agent on MCP is warned: it can look first, a saved script cannot
        if std::env::var_os("HAND_MCP").is_some() {
            println!("WARNING this app's controls cannot be read, so a password box would not be noticed. Look with `shot`; if the text is going into one, stop and ask the user to type it.");
        }
        return Ok(None)
    };
    let mut found = None;
    for n in nodes.into_iter().rev() {
        if !matches!(n.role.as_str(), "password text" | "text" | "entry") || !ax.has_state(n.obj, a11y::FOCUSED) { continue }
        fill::refuse_box(&ax, &n)?;
        found = Some(n);
        break;
    }
    if let Some(m) = menu.filter(|&m| !found.as_ref().is_some_and(|n| stands_in(s, m, n))) { return Err(menu_open(w, m)) }
    Ok(found.and_then(|n| quietly(|| ax.field_text(n.obj)).map(|before| (ax, n, before))))
}

/// Whether a field stands in a menu itself, as a box to search in does.
fn stands_in(s: &X, menu: u32, n: &a11y::Node) -> bool {
    s.geometry(menu).is_ok_and(|m| n.rect.2 <= m.w && n.rect.3 <= m.h && m.has(n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2))
}
fn menu_open(w: u32, menu: u32) -> Fail {
    Fail::new("MENU_OPEN", "a menu is open and has the keyboard, so letters would choose something in it and not go into a field; nothing was typed")
        .next(format!("to write in a field: `key --id {w} --keys escape` closes the menu; then send this command again"))
        .next(format!("to choose in the menu: `tree --id {menu} --compact`, then `click --id {w} --match NAME`"))
}

/// Letters that go to a button press it as soon as there is a space or the end of a line among them. It has the cursor when a window in the page
/// has come in since the field was clicked, say. `field`: a field was clicked just now, and anything else is wrong.
fn no_button(s: &X, w: u32, text: &str, field: bool) -> R<()> {
    if !field && !text.contains([' ', '\n']) { return Ok(()) }
    let Ok((ax, nodes)) = access_drawn(s, w) else { return Ok(()) };
    let Some(n) = nodes.iter().rfind(|n| ax.has_state_now(n.obj, a11y::FOCUSED)) else { return Ok(()) };
    if !matches!(n.role.as_str(), "button" | "push button" | "toggle button" | "check box" | "radio button" | "switch" | "link") { return Ok(()) }
    let f = Fail::new("NOT_A_FIELD", format!("the cursor is on the {} {:?}, and typing would press it; nothing was typed", n.role.trim_start_matches("push "), brief::name(n.name.trim(), 60)));
    Err(match quietly(|| aim::in_the_way(&ax, &nodes)) {
        Some(d) => f.found(d).next("deal with that dialog first, then send this command again"),
        None => f.next(format!("click the field first, or see where the cursor is with `tree --id {w} --compact`")),
    })
}

/// Asks the person before this point is pressed, and tells them what is there. What they agreed to is what they saw: when it looks
/// different after their answer, it is not pressed.
fn agreed(s: &X, w: u32, (px, py): (i32, i32), question: &str) -> R<()> {
    let at = quietly(|| access_drawn(s, w).ok()).and_then(|(_, nodes)| nodes.into_iter().filter(|n| kind_of(&n.role).is_some() && Rect { x: n.rect.0, y: n.rect.1, w: n.rect.2, h: n.rect.3 }.has(px, py))
        .min_by_key(|n| i64::from(n.rect.2) * i64::from(n.rect.3)).map(|n| (n.name.trim().to_string(), Rect { x: n.rect.0, y: n.rect.1, w: n.rect.2, h: n.rect.3 })));
    let what = match &at { Some((name, _)) if !name.is_empty() => format!("{:?}", brief::name(name, 60)), _ => "the framed place".into() };
    let near = at.map(|a| a.1).filter(|r| r.h < s.screen_size().1 / 5).unwrap_or(Rect { x: px - 40, y: py - 24, w: 80, h: 48 });
    let part = Rect { x: px - 40, y: py - 24, w: 80, h: 48 };
    let photo = || quietly(|| s.picture(part, None)).ok().map(|(r, p)| (r, spot::keep(&p)));
    let before = photo();
    let seconds = ask::patience(s);
    let framed = glow::frame_for(&near, u128::from(seconds) * 1000 + 2000);
    let what = if framed { what } else { what.replace("the framed place", &format!("a place at {px},{py}")) };
    let r = ask::question(s, &format!("The agent wants to press {what} in {:?}", brief::name(&s.title(w), 60)), question, Some(near), seconds);
    glow::unframe();
    r?;
    println!("YES the person agreed");
    sleep(120);
    if let (Some((a, was)), Some((b, now))) = (before, photo()) {
        if (a.x, a.y, a.w, a.h) != (b.x, b.y, b.w, b.h) || !was.same_as(&now) {
            return Err(Fail::new("CHANGED_MEANWHILE", "what is to be pressed looks different than when the person was asked; nothing was sent").next(format!("look with `shot --id {w}`, and ask again")));
        }
    }
    Ok(())
}

/// Frames the control that a plain key, such as space, enter or an arrow, acts on. A shortcut acts on the app, and the caption names
/// it. What cannot be told is left out: the key is sent all the same.
fn acts_on(s: &X, w: u32, keys: &str) {
    let plain = keys.split_whitespace().next().is_some_and(|k| !["ctrl", "control", "alt", "super", "meta", "win"].iter().any(|m| k.to_lowercase().split('+').any(|p| p == *m)));
    if !plain || !follow::calm() || screen::private() { return }
    let Some((ax, nodes)) = quietly(|| access_drawn(s, w).ok()) else { return };
    // the innermost one comes last; a whole window that has the focus tells nothing
    let held = |n: &&a11y::Node| ax.has_state(n.obj, a11y::FOCUSED) && n.rect.2 > 1 && n.rect.3 > 1 && !matches!(n.role.as_str(), "frame" | "window" | "dialog" | "application" | "document web");
    let Some(n) = nodes.iter().rev().find(held) else { return };
    let c = match s.content(w) { Ok(c) => c, Err(_) => return };
    if c.has(n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2) { glow::frame_for(&Rect { x: n.rect.0, y: n.rect.1, w: n.rect.2, h: n.rect.3 }, 700); }
}

/// Straight into the field where that is safe: faster, and no layout, held key or clipboard can garble it.
/// True when the field took it, or changed at all: sending keys after that could put the text in twice.
fn put_directly(s: &X, w: u32, field: &Option<(A11y, a11y::Node, String)>, text: &str) -> bool {
    let Some((ax, n, before)) = field else { return false };
    if is_chromium(s.pid(w)) || (n.role == "entry" && text.contains('\n')) { return false }
    ax.insert_at_caret(n, text) || quietly(|| ax.field_text(n.obj)).as_ref() != Some(before)
}

/// Browsers and Electron apps run their page scripts on key events, which a direct insert does not send.
fn is_chromium(pid: u32) -> bool {
    std::fs::read_link(format!("/proc/{pid}/exe")).ok().and_then(|e| e.parent().map(|d| d.join("chrome_100_percent.pak").exists())).unwrap_or(false)
}

fn read_back(s: &X, w: u32, field: Option<(A11y, a11y::Node, String)>, sent: &str) -> R<String> {
    let r = read_field(&field, sent);
    if let (Ok(_), Some((ax, n, _))) = (&r, &field) { place::note(s, w, ax, n) }
    r
}
fn read_field(field: &Option<(A11y, a11y::Node, String)>, sent: &str) -> R<String> {
    let Some((ax, n, before)) = field else { return Ok("not verified: no readable text field has the focus, check with shot".into()) };
    // which field it was: the cursor may have been in another one than the agent thinks
    let name = if n.name.trim().is_empty() { String::new() } else { format!(" {:?}", brief::name(&n.name, 60)) };
    let squash = |t: &str| t.chars().filter(|c| !c.is_whitespace()).collect::<String>();
    let (want, before) = (squash(sent), squash(&before));
    let mut now = before.clone();
    for pause in [5, 20, 50].into_iter().chain([120; 12]) {
        sleep(pause);
        now = squash(&quietly(|| ax.field_text(n.obj)).unwrap_or_default());
        if now != before && fill::hides(&now) && !fill::hides(&want) { ax.set_text(&n, ""); return Err(fill::hidden_box().found("it was found out by writing in it, and is empty again")) }
        if now.matches(&want).count() > before.matches(&want).count() || (now != before && now.contains(&want)) { return Ok(format!("verified: read back from the field{name}")) }
    }
    if now == before {
        return Err(Fail::new("TEXT_NOT_ARRIVED", "the keys were sent but the focused field did not change")
            .found(format!("focused {} {:?} still holds the same text", n.role, n.name))
            .next("`shot` the window: the focus may be somewhere else, or the field is read-only or full"));
    }
    Ok(format!("not verified: the field{name} changed, but reads differently; the app may write it in its own way. `tree --match` or `shot` shows what it holds"))
}

/// A window as it looks, coarsely: every 4th pixel each way as grey, and where the glow was (never a change).
struct Look { area: x::Rect, glow: Vec<x::Rect>, grey: Vec<u8> }
const STEP: i32 = 4;

fn look(s: &X, w: u32) -> Option<Look> {
    let (area, image, signs) = s.image(w).ok()??;
    let glow = if signs { s.windows_titled(glow::TITLE) } else { vec![] };
    let row = area.w as usize * 4;
    let grey = (0..area.h).step_by(STEP as usize).flat_map(|y| {
        let line = &image[y as usize * row..][..row];
        (0..area.w).step_by(STEP as usize).map(move |x| { let p = &line[x as usize * 4..]; ((u16::from(p[0]) + u16::from(p[1]) * 2 + u16::from(p[2])) / 4) as u8 })
    }).collect();
    Some(Look { area, glow, grey })
}

/// Boxes around what differs, top to bottom, in screen pixels: separate places stay separate, four at most.
/// Empty when nothing differs or the window moved or resized.
fn difference(before: &Look, after: &Look) -> Vec<x::Rect> {
    if before.area.text() != after.area.text() || before.grey.len() != after.grey.len() { return vec![] }
    let across = (before.area.w + STEP - 1) / STEP;
    // (left, top, right, bottom); rows are visited in order, so a box only ever grows downwards
    let mut boxes: Vec<(i32, i32, i32, i32)> = vec![];
    for (i, (a, b)) in before.grey.iter().zip(&after.grey).enumerate() {
        if a.abs_diff(*b) < 8 { continue }
        let (px, py) = (before.area.x + (i as i32 % across) * STEP, before.area.y + (i as i32 / across) * STEP);
        if before.glow.iter().chain(&after.glow).any(|g| g.has(px, py)) { continue }
        match boxes.last_mut() {
            Some(f) if py - f.3 <= 6 * STEP => *f = (f.0.min(px), f.1, f.2.max(px), py),
            _ => boxes.push((px, py, px, py)),
        }
    }
    while boxes.len() > 4 { // join the two with the least between them
        let i = (1..boxes.len()).min_by_key(|&i| boxes[i].1 - boxes[i - 1].3).unwrap_or(1);
        let next = boxes.remove(i);
        let f = &mut boxes[i - 1];
        *f = (f.0.min(next.0), f.1, f.2.max(next.2), next.3);
    }
    let (right, bottom) = (before.area.x + before.area.w, before.area.y + before.area.h);
    boxes.into_iter().map(|(l, t, r, b)| x::Rect { x: l, y: t, w: (r - l + STEP).min(right - l), h: (b - t + STEP).min(bottom - t) }).collect()
}

/// Kept just before input is sent, so that the next `wait` can say what it changed.
fn keep_look(s: &X, w: u32) { keep_look_as(s, w, "look") }
fn keep_look_as(s: &X, w: u32, name: &str) {
    let Some(l) = look(s, w) else { return };
    let rects = std::iter::once(&l.area).chain(&l.glow).map(|r| format!("{} {} {} {}", r.x, r.y, r.w, r.h)).collect::<Vec<_>>().join(";");
    let mut out = format!("{rects}\n").into_bytes();
    out.extend(&l.grey);
    let _ = std::fs::create_dir_all(glow::dir());
    let _ = std::fs::write(glow::dir().join(format!("{name}-{w}")), out);
}

/// The look kept for this window in the last minute. `wait` uses it up.
fn kept_look(w: u32, use_up: bool) -> Option<Look> { kept_look_as(w, use_up, "look", 60) }
fn kept_look_as(w: u32, use_up: bool, name: &str, seconds: u64) -> Option<Look> {
    let path = glow::dir().join(format!("{name}-{w}"));
    let fresh = std::fs::metadata(&path).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|d| d.as_secs() < seconds);
    let data = std::fs::read(&path).ok();
    if use_up { let _ = std::fs::remove_file(&path); }
    let data = data.filter(|_| fresh)?;
    let end = data.iter().position(|&b| b == b'\n')?;
    let mut rects = std::str::from_utf8(&data[..end]).ok()?.split(';').filter_map(|r| {
        let v: Vec<i32> = r.split(' ').filter_map(|n| n.parse().ok()).collect();
        (v.len() == 4).then(|| x::Rect { x: v[0], y: v[1], w: v[2], h: v[3] })
    });
    Some(Look { area: rects.next()?, glow: rects.collect(), grey: data[end + 1..].to_vec() })
}

/// The line `wait` adds about where the window changed.
fn say_changed(s: &X, w: u32, before: Option<Look>) {
    let (Some(before), Some(after)) = (before, look(s, w)) else { return };
    say_boxes(&difference(&before, &after).into_iter().filter(|r| !is_caret(r)).collect::<Vec<_>>(), &after);
}
fn say_boxes(boxes: &[x::Rect], after: &Look) {
    if boxes.is_empty() { return }
    if boxes.iter().map(|c| i64::from(c.w) * i64::from(c.h)).sum::<i64>() * 5 > i64::from(after.area.w) * i64::from(after.area.h) * 3 { println!("CHANGED most of the window"); return }
    let each = boxes.iter().map(|c| format!("{},{},{},{}", c.x, c.y, c.w, c.h)).collect::<Vec<_>>().join("  ");
    println!("CHANGED {each} (screen x,y,width,height; to see one: shot --region x,y,w,h)");
}

/// Whether someone will read what is printed: not a script that throws it away, nor a recorded run.
fn is_read() -> bool {
    use std::os::unix::fs::MetadataExt;
    if std::env::var_os("HAND_RUN").is_some() { return false }
    let null = std::fs::metadata("/dev/null").map(|m| m.rdev()).ok();
    std::fs::metadata("/proc/self/fd/1").map(|m| Some(m.rdev()) != null).unwrap_or(true)
}

/// The box round all that differs between two pictures of a window; None when nothing does.
fn differs(a: &Option<(Rect, Vec<u8>, bool)>, b: &Option<(Rect, Vec<u8>, bool)>) -> Option<Rect> {
    let (Some((at, a, _)), Some((to, b, _))) = (a, b) else { return a.as_ref().or(b.as_ref()).map(|p| p.0) };
    if at.text() != to.text() || a.len() != b.len() { return Some(*to) }
    let row = at.w as usize * 4;
    let mut found: Option<(usize, usize, usize, usize)> = None;
    for (y, (p, q)) in a.chunks_exact(row).zip(b.chunks_exact(row)).enumerate().filter(|(_, (p, q))| p != q) {
        let other = |x: &usize| p[x * 4..x * 4 + 3] != q[x * 4..x * 4 + 3];
        let (Some(l), Some(r)) = ((0..at.w as usize).find(other), (0..at.w as usize).rev().find(other)) else { continue };
        found = Some(found.map_or((l, y, r, y), |f| (f.0.min(l), f.1, f.2.max(r), y)));
    }
    found.map(|(l, t, r, b)| Rect { x: at.x + l as i32, y: at.y + t as i32, w: (r - l + 1) as i32, h: (b - t + 1) as i32 })
}
/// A text cursor blinking, rather than the effect of anything.
fn is_caret(r: &x::Rect) -> bool { r.w <= 2 * STEP && r.h <= 100 && r.h >= 2 * r.w }

/// Several fields in sight: said where it is needed, as few read a guide to its end.
fn hint_fill(w: u32, fields: &[String]) {
    if std::env::var_os("HAND_NO_HINT").is_some() || std::env::var_os("HAND_RUN").is_some() { return }
    let two: Vec<String> = fields.iter().take(2).map(|f| format!("--field \"{}=VALUE\"", brief::name(f, 50))).collect();
    println!("NOTE a form: one command writes all its fields, lists and check boxes, and says what each holds: fill --id {w} {} …", two.join(" "));
}

/// What is on the screen, for whoever has just taken control: every window, and the front one's controls.
fn orient(s: &X) {
    let all = listing(s);
    let app = |w: u32| std::fs::read_to_string(format!("/proc/{}/comm", s.pid(w))).map(|c| c.trim().to_string()).unwrap_or_default();
    for (w, g, t) in &all { if !matches!(app(*w).as_str(), "xfdesktop" | "xfce4-panel") { println!("{w}\t{}\t{t}\t{}", g.text(), app(*w)) } }
    let front = s.active();
    if !all.iter().any(|o| o.0 == front) { return }
    println!("In front: {front}. Its controls:");
    if let Ok((ax, nodes)) = access(s, front) {
        let a = Args { cmd: "tree".into(), opt: HashMap::from([("max".to_string(), "40".to_string())]) };
        let _ = compact(s, front, &a, &ax, &nodes, None);
    } else { println!("it reports none: `look --id {front} --marks` shows and lists what can be clicked") }
}

/// How long after an input its effect is looked for, and how long at most when the app is too busy to take it.
const QUICK_MS: u64 = 400;
const BUSY_MS: u64 = 5000;
/// How long an app that shows something but is still busy is waited for.
const SHOWN_MS: u64 = 2500;

/// What the input just sent did, as far as it shows within 0.4 s, so that a click that did nothing is noticed at once.
/// Whether anything was seen to happen.
/// Whether the last action showed something in the window.
pub static SHOWED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
fn say_effect(s: &X, w: u32, open_before: &[u32], tells: bool) -> bool {
    let Some(before) = kept_look(w, false) else { return true };
    let opened = || listing(s).into_iter().filter(|o| !open_before.contains(&o.0)).collect::<Vec<_>>();
    let gone = || !s.windows().contains(&w) && !s.is_popup(w);
    let moved = |after: &Look| after.area != before.area;
    let changes = |l: &Look| difference(&before, l).into_iter().filter(|r| !is_caret(r)).collect::<Vec<_>>();
    let (mut ping, start) = (s.ping(w), std::time::Instant::now());
    // the window answers for itself; the page in it is asked only when it matters, as that takes a little longer
    let mut page: Option<Option<page::Question>> = None;
    // An app that does not answer is given longer; one that does shows what it did within 0.4 s. A change does
    // not end this while the app is still busy: a browser moves something in its own bar long before the page is done.
    // It is asked twice then: an app may show something first and begin its work a moment later.
    let (mut until, mut shown, mut again) = (QUICK_MS, None, false);
    let still_busy = loop {
        sleep(50);
        if gone() || !opened().is_empty() { break false }
        let Some(now) = look(s, w) else { break false };
        let ms = start.elapsed().as_millis() as u64;
        if shown.is_none() && (moved(&now) || !changes(&now).is_empty()) { shown = Some(ms) }
        let mut busy = ping.as_mut().is_some_and(|p| p.silent());
        if !busy && (shown.is_some() || ms >= QUICK_MS / 2) { busy = page.get_or_insert_with(|| page::Question::ask(s.pid(w), &s.title(w))).as_ref().is_some_and(|q| q.silent()) }
        if !busy && shown.is_some() {
            if again { break false }
            again = true;
            sleep(100); // let it finish drawing, too
            ping = s.ping(w);
            if page.as_ref().is_some_and(|p| p.is_some()) { page = None }
            continue
        }
        if busy && (ms >= BUSY_MS || shown.is_some_and(|at| ms >= at + SHOWN_MS)) { break true }
        if busy { until = ms + QUICK_MS }
        if ms >= until { break false }
    };
    if !again { sleep(100) } // let it finish drawing
    // a dialog that closes takes its lists along
    if s.is_dialog(w) && opened().iter().any(|o| s.is_popup(o.0)) { sleep(200) }
    let new = opened();
    for (id, g, t) in &new { println!("OPENED {id}  {}  {t:?}", g.text()) }
    if gone() { println!("CLOSED window {w}"); return true }
    let Some(after) = look(s, w) else { return true };
    let boxes = changes(&after);
    if moved(&after) { println!("CHANGED the window is now at {}", after.area.text()) }
    else if !boxes.is_empty() { SHOWED.store(true, std::sync::atomic::Ordering::Relaxed); say_boxes(&boxes, &after) }
    else if new.is_empty() && still_busy { println!("BUSY {} not answered for {} s since this input, so what it did is not known yet: do not send it again; `hand wait --id {w}`, then look", if ping.is_some_and(|mut p| p.silent()) { "the app has" } else { "the page in this window has" }, start.elapsed().as_secs()); return true }
    // a copy or a save shows nothing as a rule, and what it did is said next
    else if new.is_empty() && tells { return true }
    else if new.is_empty() { println!("NO_CHANGE seen so far: a slow app may need `wait`, else look before trying again"); return false }
    if still_busy { println!("BUSY it does not answer yet, so more may change: `hand wait --id {w}`") }
    true
}

/// The same thing done again and again to no effect is how an agent gets stuck: from the second time on, say so.
fn count_repeats(a: &Args, w: u32, worked: bool) {
    let path = glow::dir().join(format!("stuck-{w}"));
    if worked { let _ = std::fs::remove_file(path); return }
    let mut what: Vec<String> = a.opt.iter().map(|(k, v)| format!("{k}={v:?}")).collect();
    what.sort();
    // the text itself is not written down
    let what = { use std::hash::{Hash, Hasher}; let mut h = std::collections::hash_map::DefaultHasher::new(); (&a.cmd, what).hash(&mut h); h.finish().to_string() };
    let before = std::fs::read_to_string(&path).ok().and_then(|t| t.split_once(' ').filter(|p| p.0 == what).and_then(|p| p.1.parse::<u32>().ok())).unwrap_or(0);
    let _ = std::fs::write(&path, format!("{what} {}", before + 1));
    if before >= 1 {
        println!("STUCK this exact {} has now done nothing {} times. Do not repeat it. See what is there with `look --id {w} --marks`; then use another way: a shortcut (`shortcuts --id {w}`), another control, or ask the user", a.cmd, before + 1);
    }
}

/// What a window at rest shows of work that goes on, in whatever language: a part that calls itself busy, a bar that is neither
/// empty nor full, or one short text that ends in dots and is nothing to press. The sign, and what to wait for.
fn at_work(s: &X, w: u32) -> Option<(String, Option<String>)> {
    let (ax, nodes) = access(s, w).ok()?;
    let shown = |n: &&a11y::Node| n.rect.2 > 1 && n.rect.3 > 1 && ax.has_state(n.obj, a11y::SHOWING);
    let at = |n: &a11y::Node| format!("{},{}", n.rect.0 + n.rect.2 / 2, n.rect.1 + n.rect.3 / 2);
    if let Some((n, p)) = nodes.iter().filter(|n| n.role == "progress bar").filter(shown).find_map(|n| ax.part(n).filter(|p| (0.001..0.999).contains(p)).map(|p| (n, p))) {
        return Some((format!("a bar at {} stands at {:.0} %", at(n), p * 100.0), None));
    }
    if let Some(n) = nodes.iter().filter(shown).find(|n| ax.has_state(n.obj, a11y::BUSY)) {
        return Some((format!("{} at {} says that it is busy", if n.name.trim().is_empty() { format!("a {}", n.role) } else { format!("{:?}", brief::name(&n.name, 40)) }, at(n)), None));
    }
    let mut dots: Vec<&a11y::Node> = nodes.iter().filter(|n| { let t = n.name.trim(); (t.ends_with('…') || t.ends_with("...")) && (4..=40).contains(&t.chars().count()) }).filter(shown).collect();
    if dots.iter().any(|n| kind_of(&n.role).is_some()) { return None }
    dots.dedup_by(|a, b| a.name.trim() == b.name.trim());
    if let [n] = dots[..] { return Some((format!("{:?} stands at {}", n.name.trim(), at(n)), Some(n.name.trim().to_string()))) }
    None
}

fn wait(s: &X, w: u32, a: &Args) -> R<()> {
    let limit = if a.get("timeout").is_some() { a.num("timeout")?.clamp(1, 300) as u64 } else { 10 };
    let start = std::time::Instant::now();
    if a.get("closed").is_some() {
        while s.windows().contains(&w) {
            if start.elapsed().as_secs() >= limit {
                return Err(Fail::new("WAIT_TIMEOUT", format!("the window {:?} is still open after {limit} s", s.title(w))).next("it may be asking something: look with `windows` and `shot`"));
            }
            sleep(50);
        }
        println!("CLOSED after {} ms", start.elapsed().as_millis());
        return Ok(());
    }
    let (text, gone) = (a.get("text").map(|t| t.to_lowercase()), a.get("gone").map(|t| t.to_lowercase()));
    // the agent is still in control: keep the glow solid, or its blinking looks like the window changing
    glow::stamp("until", limit as f64 + glow::LINGER)?;
    sleep(120);
    let mut still = s.image(w)?;
    // against the window as it was before the last input, if there was one: the change may already be there
    let before = kept_look(w, true).or_else(|| if text.is_none() && gone.is_none() { look(s, w) } else { None });
    let watcher = quietly(|| A11y::load().ok());
    if let Some(ax) = &watcher { quietly(|| ax.watch(s.pid(w))); }
    let mut seen = 0;
    let (mut same, mut changed, mut asks) = (0, false, true);
    // where it moved lately; and a sign of work that outlived a wait is part of this window, and not waited for again
    let (mut moved, lasting) = (Vec::<(std::time::Instant, Rect)>::new(), glow::dir().join(format!("lasting-{w}")));
    while start.elapsed().as_secs() < limit {
        if let Some(t) = text.as_ref().or(gone.as_ref()) {
            let here = match access(s, w) {
                Ok((ax, nodes)) => quietly(|| nodes.iter().any(|n| n.name.to_lowercase().contains(t) || ax.text(n).to_lowercase().contains(t))),
                // an app that reports nothing: read its picture
                Err(e) if e.code == "NO_ACCESSIBILITY" && ocr::installed() => { let (_, pic) = s.picture(s.content(w)?, None)?; ocr::read(&pic, "eng")?.iter().any(|l| ocr::joined(l).to_lowercase().contains(t)) }
                Err(e) => return Err(e),
            };
            if here == text.is_some() {
                // what was left out of a very large window may still have the words
                let part = !here && a11y::CUT_SAID.load(std::sync::atomic::Ordering::Relaxed);
                println!("{} after {} ms{}", if here { "APPEARED" } else { "GONE" }, start.elapsed().as_millis(), if part { " from the part of the window that could be read: not verified for the rest, look with `shot`" } else { "" }); say_changed(s, w, before); return Ok(()) }
            sleep(250);
        } else {
            sleep(90);
            let now = s.image(w)?;
            let events = watcher.as_ref().map(|ax| quietly(|| ax.events())).unwrap_or(0);
            // A text cursor that blinks is a window at rest, also one that fades in and out: compared with the last picture that
            // was really another one, dot by dot, as a cursor is thin and a faint change is one as well.
            let other = differs(&still, &now);
            if let Some(r) = other { moved.push((std::time::Instant::now(), r)) }
            if events == seen && other.is_none_or(|r| is_caret(&r)) { same += 1 } else { same = 0; changed = true; still = now; seen = events }
            // a frozen window does not move either: at rest is only one that answers
            if same >= 4 {
                let (mut ping, page, asked) = (s.ping(w), page::Question::ask(s.pid(w), &s.title(w)), std::time::Instant::now());
                asks = ping.is_some();
                let mut busy = || (ping.as_mut().is_some_and(|p| p.silent()), page.as_ref().is_some_and(|q| q.silent()));
                while busy() != (false, false) && asked.elapsed().as_millis() < 100 { sleep(5) }
                if busy() != (false, false) {
                    // a page may also be held by a message box, for as long as nobody answers that: this is not waited out
                    while (busy().0 || busy().1 && (asked.elapsed().as_millis() as u64) < BUSY_MS) && start.elapsed().as_secs() < limit { sleep(50) }
                    if busy().0 {
                        return Err(Fail::new("WAIT_TIMEOUT", format!("the app still does not answer after {limit} s")).next("it is busy or hangs: wait longer with --timeout, or tell the user"));
                    }
                    if !busy().1 { same = 0; continue }
                    println!("BUSY nothing moves, but the page in this window has not answered for {} s: it is at work, or a message box in it waits for an answer. Look with `hand shot --id {w}`", asked.elapsed().as_secs());
                    return Ok(());
                }
            }
            if same >= 4 {
                if let Some((sign, words)) = at_work(s, w) {
                    let what = words.as_deref().unwrap_or("bar or busy");
                    let longest = if words.is_some() { limit.min(5) } else { limit } * 1000;
                    if std::fs::read_to_string(&lasting).is_ok_and(|t| t == what) || start.elapsed().as_millis() as u64 + 700 >= longest {
                        let _ = std::fs::write(&lasting, what);
                        println!("SETTLED so far, after {} ms: nothing moves, but {sign}, so it may still be at work", start.elapsed().as_millis());
                        println!("NOTE if you expect more here: {}", words.map_or(format!("`hand wait --id {w} --text WORDS` with words that will show, or look with `hand shot --id {w}`"), |t| format!("`hand wait --id {w} --gone {t:?} --timeout 60`")));
                        say_changed(s, w, before); return Ok(())
                    }
                    same = 0; changed = true; sleep(150); continue
                }
                let _ = std::fs::remove_file(&lasting);
            }
            if same >= 4 { println!("SETTLED after {} ms ({})", start.elapsed().as_millis(), if changed { "it changed, then stopped" } else { "nothing moved" });
                // toolkits such as Tk take no questions, and a frozen window looks the same as one at rest
                if !asks { println!("NOTE this app cannot be asked whether it is still at work: if you expect more, wait again with --text and words that will show") }
                say_changed(s, w, before); return Ok(()) }
        }
    }
    // all that moved in the last seconds, when it is only a small place: a wheel, or a picture that moves
    let small = (text.is_none() && gone.is_none()).then(|| {
        let g = s.geometry(w).ok()?; let mut last = moved.iter().filter(|m| m.0.elapsed().as_millis() < 2500).map(|m| m.1);
        let one = last.next()?;
        let all = last.fold(one, |a, b| { let (x, y) = (a.x.min(b.x), a.y.min(b.y)); Rect { x, y, w: (a.x + a.w).max(b.x + b.w) - x, h: (a.y + a.h).max(b.y + b.h) - y } });
        (all.w as i64 * all.h as i64 * 20 < g.w as i64 * g.h as i64).then_some((all.x, all.y, all.w, all.h))
    }).flatten();
    if let Some((x, y, wide, high)) = small {
        return Err(Fail::new("WAIT_TIMEOUT", format!("something small at {x},{y},{wide},{high} still moves after {limit} s; the rest of the window stands still"))
            .next(format!("see what it is: `hand shot --region {x},{y},{wide},{high}`. A wheel that turns: it is still at work, wait again. Anything else, such as a moving picture: go on")))
    }
    let what = match (&text, &gone) { (Some(t), _) => format!("{t:?} did not appear"), (_, Some(t)) => format!("{t:?} did not go away"), _ => "the window never stopped changing".into() };
    Err(Fail::new("WAIT_TIMEOUT", format!("{what} within {limit} s"))
        .next(if text.is_some() || gone.is_some() { "`shot` the window to see where it got to; raise --timeout if it is still working" } else { "something animates (video, spinner, cursor): wait with --text instead" }))
}

fn doctor(json: bool) -> R<()> {
    let mut report: Vec<(&str, String)> = vec![];
    let mut say = |status: &'static str, what: String| { if !json { println!("{status:<9}{what}") } report.push((status, what)) };
    let s = X::open()?;
    let (w, h) = s.screen_size();
    say("ok", format!("glowhand {}", env!("CARGO_PKG_VERSION")));
    say("ok", format!("X11 display {w}x{h}"));
    if let Some(i) = ask::idle(&s) { say("ok", format!("the person's own mouse and keyboard were last used {} s ago; a question waits {} s", i.as_secs(), ask::patience(&s))) }
    say("ok", format!("on {}{}{}", std::env::var("DISPLAY").unwrap_or_default(), if screen::private() { ", the second screen" } else { "" },
        if std::env::var_os("HAND_SESSION_FOUND").is_some() { ", taken from the running Xfce session as none was given" } else { "" }));
    use x11rb::connection::RequestConnection;
    for (name, ext) in [("input (XTEST is there; nothing was sent to try it)", "XTEST"), ("click-through glow (SHAPE is there; not shown)", "SHAPE")] {
        let have = s.c.extension_information(ext).ok().flatten().is_some();
        if !have { return Err(Fail::new("X_EXTENSION_MISSING", format!("the X server lacks {ext}")).next("this is unusual on Xorg; check that you are not on a remote or nested display")) }
        say("untested", name.to_string());
    }
    if s.windows().is_empty() {
        say("warn", "the window manager lists no windows: open one, or check an EWMH window manager (xfwm4) is running".into());
    } else {
        say("ok", format!("{} windows listed", listing(&s).len()));
    }
    let cm = s.atom(&format!("_NET_WM_CM_S{}", s.screen))?;
    let comp = s.owner(cm) != 0;
    if comp { say("ok", "compositing (soft glow)".into()) } else { say("warn", "compositing is off: the glow is a solid bar. Optional: Window Manager Tweaks > Compositor".into()) }
    match A11y::load() {
        Ok(a) => say("ok", format!("accessibility library, {} apps exposed{}", a.apps().len(), if a11y::setting_on() == Some(false) { " (system setting off: tree/press see less; shot/click unaffected)" } else { "" })),
        Err(e) => say("warn", format!("no accessibility (optional): {}", e.found.join("; "))),
    }
    if glow::locked_screen() { say("warn", "screen is locked: input is refused until unlocked".into()) } else { say("ok", "screen unlocked".into()) }
    // tried for real where trying changes nothing
    use x11rb::protocol::xproto::ConnectionExt as _;
    let picture = s.c.get_image(x11rb::protocol::xproto::ImageFormat::Z_PIXMAP, s.root, 0, 0, 8, 8, !0).ok().and_then(|c| c.reply().ok());
    if picture.is_some() { say("ok", "screenshots (read a few pixels)".into()) } else { say("warn", "the screen cannot be read: shot will not work".into()) }
    match mark::pill("ok", 400, mark::RED) { Ok(_) => say("ok", "marks and captions (drew a test label)".into()), Err(e) => say("warn", format!("no marks or captions: {}", e.found.join("; "))) }
    say("untested", "clipboard (paste borrows it; not touched here)".into());
    if ocr::installed() { say("untested", "reading text off the screen (tesseract is installed)".into()) } else { say("warn", "no tesseract: `text` cannot read the screen. Optional: sudo apt install tesseract-ocr".into()) }
    let tmux = std::env::var("PATH").unwrap_or_default().split(':').any(|d| std::path::Path::new(d).join("tmux").is_file());
    if tmux { say("untested", "terminal typing (tmux is installed)".into()) } else { say("warn", "no tmux: `send` cannot reach terminals".into()) }
    let browser = std::net::TcpStream::connect_timeout(&([127, 0, 0, 1], 9222).into(), std::time::Duration::from_millis(300)).is_ok();
    say("untested", if browser { "page reading (something listens on port 9222)".into() } else { "page reading (no browser has port 9222 open)".into() });
    if json {
        let items = report.iter().map(|(st, what)| format!("{{\"status\":{},\"check\":{}}}", json::quote(st), json::quote(what))).collect::<Vec<_>>();
        println!("{{\"ok\":true,\"checks\":[{}]}}", items.join(","));
    } else { println!("DOCTOR_OK"); }
    Ok(())
}

/// The warning comes first: nothing appears on screen until the glow has had its lead time.
fn launch(args: &[String]) -> R<()> {
    let args = if args.first().map(|a| a == "--").unwrap_or(false) { &args[1..] } else { args };
    let Some(asked) = args.first() else {
        return Err(Fail::new("MISSING_PROGRAM", "launch needs a program to start").next("use: launch -- mousepad notes.txt"));
    };
    let mut args = args.to_vec();
    if !(asked.contains('/') && std::path::Path::new(asked).exists() || on_path(asked)) {
        // not a command: perhaps the name it has in the application menu
        let meant = if asked.contains('/') { vec![] } else { menu::meant(&menu::apps(), asked) };
        let [app] = &meant[..] else {
            let f = Fail::new(if meant.is_empty() { "PROGRAM_NOT_FOUND" } else { "AMBIGUOUS_APP" }, if meant.is_empty() { format!("there is no program {asked:?} on PATH and no app of that name in the menu; nothing was started") } else { format!("{} apps match {asked:?}; nothing was started", meant.len()) });
            return Err(if meant.is_empty() { f.next(format!("`hand apps` lists what the menu has; or check `command -v {asked}`, or give the full path")) }
                else { f.found(brief::list(&meant.iter().map(|a| format!("{} ({})", a.name, a.id)).collect::<Vec<_>>(), 10, "; ")).next("use one of the ids in brackets") });
        };
        println!("NOTE {:?} in the menu is: {}", app.name, app.command.join(" "));
        args.splice(0..1, app.command.iter().cloned());
    }
    let (args, program) = (&args[..], &args[0]);
    let s = X::open()?;
    let before = s.windows();
    let titles: Vec<(u32, String)> = before.iter().map(|&w| (w, s.title(w))).collect();
    let own = film::worked();
    let theirs = |w: &u32| !own.contains(w) && !s.is_dialog(*w) && !s.is_backdrop(*w) && ownwin::is_of(&s, *w, program);
    // a document would come into the window of the person's that is there, as one more tab
    let apart = if !screen::private() && before.iter().any(theirs) { ownwin::way(program, &args[1..]) } else { None };
    glow::acquire()?;
    use std::os::unix::process::CommandExt;
    let mut c = Command::new(program);
    let extra = menu::extra(program);
    let flags: Vec<&String> = extra.flags.iter().filter(|f| !args[1..].iter().any(|a| a.split('=').next() == f.split('=').next())).collect();
    let added: Vec<String> = extra.env.iter().map(|(k, v)| format!("{k}={v}")).chain(flags.iter().map(|f| f.to_string())).collect();
    c.envs(extra.env.iter().map(|(k, v)| (k, v))).args(&flags).args(&apart);
    c.args(&args[1..]).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
    unsafe { c.pre_exec(|| { libc::setsid(); Ok(()) }); }
    let _starting = turn::Launching::new();
    let mut child = c.spawn().map_err(|e| Fail::new("LAUNCH_FAILED", format!("could not start {program:?}")).found(e.to_string()));
    let (mut new, mut into) = (None, None);
    if child.is_ok() {
        let mine = child.as_ref().map(|c| c.id()).unwrap_or(0);
        turn::started(mine);
        let mut waited_for_own = 0;
        for i in 0..100 {
            sleep(100);
            let fresh: Vec<_> = listing(&s).into_iter().filter(|w| !before.contains(&w.0)).collect();
            if let Some(own) = fresh.iter().find(|w| s.pid(w.0) == mine) { new = Some(own.clone()); break }
            // another process may have opened it (launchers, single-instance apps): give our own 2 s first
            if !fresh.is_empty() { waited_for_own += 1; if waited_for_own > 20 { new = Some(fresh[0].clone()); break } }
            // the program has handed it over to the one that runs already, and a window of that shows something else now
            if i >= 15 && i % 5 == 0 && fresh.is_empty() && child.as_mut().is_ok_and(|c| matches!(c.try_wait(), Ok(Some(st)) if st.success())) {
                into = titles.iter().find(|(w, was)| ownwin::is_of(&s, *w, program) && { let t = s.title(*w); !t.is_empty() && t != *was }).cloned();
                if into.is_some() { break }
            }
        }
    }
    // splash screens come and go, and dialogs arrive late: settle before reporting
    let mut also = vec![];
    if new.is_some() {
        sleep(900);
        let fresh: Vec<_> = listing(&s).into_iter().filter(|w| !before.contains(&w.0)).collect();
        if !fresh.iter().any(|w| Some(w.0) == new.as_ref().map(|n| n.0)) { new = fresh.first().cloned(); }
        also = fresh.into_iter().filter(|w| Some(w.0) != new.as_ref().map(|n| n.0)).collect();
    }
    let _ = glow::stamp("until", glow::LINGER);
    let mut child = child?;
    if !added.is_empty() { println!("NOTE started as the application menu does, with {}", added.join(" ")); }
    if let (Some(o), Some(_)) = (&apart, &new) { println!("NOTE started with {o}, so that it has a window of its own: the one that was there is the person's"); }
    if let (None, Some((w, was))) = (&new, &into) {
        println!("OPENED IN window {w}  {}  {:?}", s.geometry(*w).map(|g| g.text()).unwrap_or_default(), s.title(*w));
        if own.contains(w) { film::worked_in(*w); return Ok(()) }
        println!("NOTE it was there before and showed {was:?}: it is the person's, and they may go on writing in it. Better have a window of your own before you write anything: `shortcuts --id {w} --match window` tells what the app offers");
        return Ok(());
    }
    match new {
        Some((w, g, t)) => {
            film::worked_in(w);
            println!("LAUNCHED window {w}  {}  {t:?}", g.text());
            notes::show(&app_of(&s, w));
            for (w, g, t) in also { println!("ALSO OPENED {w}  {}  {t:?} (a dialog may need attention first)", g.text()) }
        }
        None => match child.try_wait() {
            Ok(Some(st)) if !st.success() => return Err(Fail::new("PROGRAM_EXITED", format!("{program:?} stopped without opening a window"))
                .found(format!("exit status: {st}")).next("if it is a terminal program, start it inside a terminal: launch -- kitty PROGRAM").next("otherwise run the same command in a shell to read its error output")),
            _ => println!("STARTED, but no new window within 10 s (it may have reused an open one). Next: run `windows`."),
        },
    }
    Ok(())
}

/// The windows open before a command whose effect is reported; None for any other command.
fn watched(s: &X, cmd: &str) -> Option<Vec<u32>> {
    (matches!(cmd, "click" | "press" | "key" | "type") && is_read()).then(|| listing(s).into_iter().map(|l| l.0).collect())
}

fn dispatch(a: &Args) -> R<()> {
    let cmd = a.cmd.as_str();
    if cmd == "doctor" { return doctor(a.get("json").is_some()) }
    if cmd == "demo" { return demo::run() }
    if cmd == "end" {
        said::heard(false)?;
        said::forget();
        noticed::forget();
        diary::ended();
        diary::keep(&sign::Work { now: String::new(), ..sign::Work::read() }, "");
        film::last_look();
        glow::drop_hold(); glow::stamp("until", glow::LINGER)?;
        let _ = std::fs::write(glow::dir().join("ended"), "");
        // the desk as it was: what they worked in themselves meanwhile is in front again
        if !screen::private() { if let Ok(s) = X::open() { if let Some(w) = turn::own(&s) { if s.focus(w).is_ok() { println!("FRONT {w} {:?}, which the person used meanwhile", brief::name(&s.title(w), 60)) } } } }
        println!("RELEASED (glow off in 5s)");
        if !screen::private() { if let Ok(s) = X::open() { farewell::tell(&s) } }
        return Ok(());
    }
    if cmd == "begin" {
        X::open()?;
        let mut work = if std::env::var_os("HAND_MCP").is_some() { sign::Work::read() } else { Default::default() };
        glow::after_stop()?;
        // a job right behind another, or in the place of one that was never ended, has a list of its own; the step that is being done now is of this one
        let (over, named) = (glow::dir().join("ended").exists(), a.get("job").map(sign::line));
        let other = over || !work.job.is_empty() && named.as_ref().is_some_and(|j| *j != work.job);
        if other && !over && (glow::held() || glow::running("until")) { diary::keep(&sign::Work { now: String::new(), ..work.clone() }, diary::LEFT) }
        if other { work.done.clear() }
        if other || !glow::held() { diary::begin() }
        turn::begin(); if !glow::held() { film::begin() } glow::acquire()?; glow::stamp("hold", glow::HOLD)?;
        println!("IN_CONTROL (call end when finished)");
        // agents have a form of their own in the chat, which the person beside the screen does not see
        if !screen::private() { println!("NOTE a question to the person goes on their screen while you are in control: `hand ask --text \"...\" --choice \"A (Recommended)=why\" --choice \"B=why\"`, or `--write` for what they have to write themselves, and not into the chat or a question tool of yours. Several at once: give --text again, each with its own") }
        // the card for the person: `exec` writes the steps on it
        match named { Some(j) => work.job = j, None if !screen::private() => println!("NOTE the person beside you reads along: `hand begin \"What the job is, in a few words\"` puts it on their screen"), None => {} }
        if !screen::private() && (!work.job.is_empty() || std::env::var_os("HAND_MCP").is_some()) { work.write() } else { sign::Work::forget() }
        if let Ok(s) = X::open() { orient(&s) }
        return Ok(());
    }
    match cmd {
        "apps" => {
            let want = a.get("match").unwrap_or("").to_lowercase();
            let apps = menu::apps();
            let fit: Vec<_> = apps.iter().filter(|p| format!("{} {} {}", p.name, p.id, p.command.join(" ")).to_lowercase().contains(&want)).collect();
            for p in &fit { println!("{}\t{}\t{}", p.name, p.id, p.command.join(" ")) }
            if fit.is_empty() { println!("NO_MATCH among the {} apps in the menu", apps.len()) }
            return Ok(());
        }
        "ask" => {
            let _turn = glow::input_lock()?;
            let s = X::open()?;
            let seconds = if a.get("timeout").is_some() { a.num("timeout")?.clamp(5, ask::LONGEST_WAIT as i32) as u64 } else { ask::patience(&s) };
            if a.get("write").is_some() && a.get("choice").is_some() { return Err(Fail::new("OPTIONS_CONFLICT", "--write is a question without choices; nothing was asked").next("leave out one of them: under choices there is a field for words of their own anyway")) }
            let lone = |p: &Args| if p.get("many").is_some() && p.get("choice").is_none() { Err(Fail::new("MISSING_OPTION", "--many goes with --choice; nothing was asked").next("give two to four of --choice \"Label=what it means\"")) } else { Ok(()) };
            lone(a)?;
            if let Some(more) = a.get("more") {
                let mut them = vec![];
                let (mut part, mut more) = (Args { cmd: "ask".into(), opt: a.opt.clone() }, Some(more.to_string()));
                loop {
                    lone(&part)?;
                    let all = match part.get("choice") {
                        Some(given) if part.get("write").is_none() => ask::choices(given)?,
                        None if part.get("write").is_some() => vec![],
                        _ => return Err(Fail::new("MISSING_OPTION", "of several questions each needs either its --choice, two to four times, or --write; nothing was asked").next("put them right behind the --text of that question; a yes or no is asked by itself")),
                    };
                    them.push(ask::Asked { text: part.need("text")?.into(), all, many: part.get("many").is_some() });
                    let Some(m) = more.take() else { break };
                    part = Args::parse(std::iter::once("ask").chain(m.split('\u{1e}')).map(String::from).collect())?;
                    more = part.get("more").map(String::from);
                }
                if them.len() > ask::SEVERAL { return Err(Fail::new("TOO_MANY_QUESTIONS", format!("{} at once; it takes up to {}, and nothing was asked", them.len(), ask::SEVERAL)).next("ask those that decide what you do next, and the others later or in the chat")) }
                return ask::several(&s, &them, || if a.get("timeout").is_some() { seconds } else { ask::patience(&s) });
            }
            if a.get("choice").is_some() || a.get("write").is_some() {
                let all = a.get("choice").map_or(Ok(vec![]), ask::choices)?;
                println!("{}", ask::choose(&s, "", a.need("text")?, &all, a.get("many").is_some(), seconds)?);
                return Ok(());
            }
            ask::question(&s, "The agent asks:", a.need("text")?, None, seconds)?;
            println!("YES the person agreed, to this one thing");
            return Ok(());
        }
        "draw" => return drawing(a),
        "film" => return film::save(a.get("out"), a.get("wide").is_none()),
        "sound" => {
            if a.get("record").is_none() {
                if let Some(o) = ["app", "id", "title", "timeout", "out"].iter().find(|o| a.get(o).is_some()) { return Err(Fail::new("MISSING_OPTION", format!("--{o} goes with --record; nothing was recorded")).next("`hand sound` alone lists what plays; `hand sound --record 30 --app NAME` records")) }
                return sound::list();
            }
            let seconds = a.num("record")?;
            if !(1..=3600).contains(&seconds) { return Err(Fail::new("BAD_LENGTH", format!("--record takes 1 to 3600 seconds, not {seconds}; nothing was recorded")).next("for longer, record in parts")) }
            let whose = if let Some(app) = a.get("app") { sound::Whose::App(app.into()) }
                else if a.get("id").is_some() || a.get("title").is_some() { let s = X::open()?; let w = target(&s, a)?; sound::Whose::Window { pid: s.pid(w), app: app_of(&s, w) } }
                else { sound::Whose::All };
            return sound::record(&whose, seconds as u64, if a.get("timeout").is_some() { a.num("timeout")?.clamp(1, 3600) as u64 } else { 0 }, a.get("out"));
        }
        "panes" => return term::panes(a.get("pane"), if a.get("lines").is_some() { a.num("lines")? } else { 0 }, a.get("new").is_some(), if a.get("timeout").is_some() { Some(a.num("timeout")?.clamp(1, 3600) as u64) } else { None }),
        "page" => {
            let port = if a.get("port").is_some() { u16::try_from(a.num("port")?).unwrap_or(0) } else { page::default_port() };
            let tab = if a.get("tab").is_some() { Some(a.num("tab")?.max(0) as usize) } else { None };
            if let (Some(_), Some(o)) = (a.get("open"), ["tab", "check", "into", "nth", "type", "keys"].iter().find(|o| a.get(o).is_some())) {
                return Err(Fail::new("OPTIONS_CLASH", format!("an address is only read, out of sight, so --{o} does not go with it; nothing was opened")).next("to use the page, open it: `hand browser ADDRESS`"));
            }
            if a.get("check").is_some() { return page::check(port, tab) }
            if a.get("into").is_some() || a.get("type").is_some() || a.get("keys").is_some() || a.get("words").is_some() {
                // the tab may be the one the person is typing in: the glow tells them to wait
                X::open()?; glow::acquire()?;
                let nth = if a.get("nth").is_some() { a.num("nth")?.max(0) as usize } else { 0 };
                let r = page::act(port, tab, a.get("into"), nth, a.get("type"), a.get("keys"), a.get("words"));
                let _ = glow::stamp("until", glow::LINGER);
                return r;
            }
            if a.get("changes").is_none() && (a.get("timeout").is_some() || a.get("every").is_some()) || a.get("every").is_some() && a.get("timeout").is_none() {
                return Err(Fail::new("OPTIONS_CLASH", "a page is waited for only when its changes are asked for").next("`page ADDRESS --changes --timeout 3600 --every 300` waits for something new, an hour at most, and looks every five minutes"));
            }
            let wait = if a.get("timeout").is_some() {
                // a site is not to be asked all the time; what is open already, or on this computer, costs nobody anything
                let near = a.get("open").is_none_or(|o| ["file:", "/", "./", "~", "localhost", "127.", "http://localhost", "http://127."].iter().any(|n| o.starts_with(n)));
                let every = if a.get("every").is_some() { a.num("every")?.max(1) as u64 } else { 300 };
                if !near && every < 60 { println!("NOTE a site is asked once a minute at most") }
                Some((a.num("timeout")?.clamp(1, 86_400) as u64, if near { every } else { every.max(60) }))
            } else { None };
            return page::run(port, tab, a.get("open"), &page::Reading { max: if a.get("max").is_some() { a.num("max")?.max(0) as usize } else if std::env::var_os("HAND_MCP").is_some() { usize::MAX /* it comes in pages there */ } else { 8000 },
                main: a.get("full").is_none(), numbered: a.get("numbered").is_some(), changes: a.get("changes").is_some(),
                want: a.get("match").map(|w| w.trim().to_lowercase()).filter(|w| !w.is_empty()), wait });
        }
        // the person's keyboard is not used, but what they see changes, and typing of theirs could mix with it
        "send" => {
            let pane = a.need("pane")?;
            X::open()?; glow::acquire()?;
            let r = term::send(pane, a.get("text"), a.get("keys"), if a.get("timeout").is_some() { Some(a.num("timeout")?.clamp(1, 3600) as u64) } else { None });
            let _ = glow::stamp("until", glow::LINGER);
            return r;
        }
        "wait" if a.get("notification").is_some() => {
            return notices::wait(a.need("notification")?, a.get("app").unwrap_or(""), if a.get("timeout").is_some() { a.num("timeout")?.clamp(1, 3600) as u64 } else { 60 });
        }
        _ => {}
    }
    let s = X::open()?;
    match cmd {
        "windows" => {
            for (w, g, t) in listing(&s) {
                let pid = s.pid(w);
                let app = std::fs::read_to_string(format!("/proc/{pid}/comm")).map(|c| c.trim().to_string()).unwrap_or_default();
                println!("{w}\t{}\t{t}\t{app}{}", g.text(), s.elsewhere(w).map(|n| format!("\tworkspace {n}")).unwrap_or_default());
            }
            Ok(())
        }
        "find" => { println!("{}", find_window(&s, a)?); Ok(()) }
        // closed before anyone could wait for it is closed too
        "wait" if a.get("closed").is_some() && a.get("id").is_some_and(|i| i.parse::<u32>().is_ok_and(|w| !s.windows().contains(&w))) => { println!("CLOSED already"); Ok(()) }
        "tree" | "look" if a.get("full").is_some() && !brief::whole_wanted() => { brief::full(true); let r = dispatch(a); brief::full(false); r }
        "tree" => tree(&s, target(&s, a)?, a),
        "look" => look_at(&s, target(&s, a)?, a),
        "fill" => { said::heard(false)?; let w = target(&s, a)?; noticed::begin(&s, w); place::busy(true); let r = fill::run(&s, w, a.need("field")?, a.get("press")); place::busy(false); if r.is_ok() { place::keep(w) } r }
        "notes" => {
            let app = match a.get("app") { Some(p) => p.to_string(), None => app_of(&s, target(&s, a)?) };
            notes::run(&app, a.get("add"), if a.get("forget").is_some() { Some(a.num("forget")?.max(0) as usize) } else { None })
        }
        "wait" => { let r = wait(&s, target(&s, a)?, a); let _ = glow::stamp("until", glow::LINGER); r }
        "shortcuts" => {
            let w = if a.get("id").is_some() || a.get("title").is_some() { Some(target(&s, a)?) } else { None };
            let max = if a.get("max").is_some() { a.num("max")? as usize } else { 120 };
            shortcuts::run(w, &s, a.get("match").map(|m| m.to_lowercase()), max)
        }
        "press" | "set" => { said::heard(false)?; let _turn = glow::input_lock()?; let w = target(&s, a)?; no_modal(&s, w)?; await_control(&s, w, a)?; keep_look(&s, w); let open = watched(&s, cmd); let unseen = open.as_ref().map(|_| unseen::before(&s, w, a)); let r = if cmd == "press" { press(&s, w, a) } else { set(&s, w, a) }; if let (Ok(()), Some(o)) = (&r, open) { let worked = say_effect(&s, w, &o, unseen.as_ref().is_some_and(|u| u.tells())); count_repeats(a, w, worked) } if let (Ok(()), Some(u)) = (&r, unseen) { unseen::say(&s, w, &u) } let _ = glow::stamp("until", glow::LINGER); r }
        _ => {
            // check arguments before showing the glow
            let w = if cmd == "workspace" || (cmd == "shot" || cmd == "text") && a.get("id").is_none() && a.get("title").is_none() { 0 } else { target(&s, a)? };
            match cmd {
                "click" => { button(a)?; if !named(a) && a.get("at").is_none() && a.get("ocr").is_none() && a.get("seen").is_none() && a.get("pic").is_none() && a.get("like").is_none() { a.num("x")?; a.num("y")?; } },
                "drag" => {
                    button(a)?;
                    if let Some(at) = a.get("at") { pair(at)?; }
                    if !aimed(a) { a.num("x")?; a.num("y")?; }
                    if let Some(by) = a.get("by") { pair(by)?; } else if a.get("onto").is_none() && a.get("x2").is_none() && aimed(a) { return Err(Fail::new("MISSING_OPTION", "drag needs to know where to").next("--by DX,DY, --onto NAME, or --x2 N --y2 N").next("nothing was sent")) }
                    else if a.get("onto").is_none() { a.num("x2")?; a.num("y2")?; }
                }
                "scroll" => if a.get("to").is_none() { a.num("amount")?; }
                "move" => for (one, two) in [("x", "y"), ("width", "height")] { if a.get(one).is_some() || a.get(two).is_some() || one == "x" && a.get("width").is_none() { a.num(one)?; a.num(two)?; } },
                "type" => { a.need("text")?; }
                "key" => for k in a.need("keys")?.split_whitespace() { for p in parts(k) { keysym(p)?; } },
                _ => {}
            }
            // the pane of Right Hand looks at the screen as the person writes to it: that takes nothing out of their hands, so there is no warning and no waiting
            if cmd == "shot" && w == 0 && a.get("without").is_some() { return act(&s, w, a) }
            let _turn = glow::input_lock()?;
            glow::acquire()?;
            // before anything else is done the agent hears what they said
            if cmd != "shot" && cmd != "text" { said::heard(false)? }
            if w != 0 && cmd != "shot" && cmd != "text" { noticed::begin(&s, w); keep_look(&s, w) }
            if w != 0 { await_control(&s, w, a)?; }
            if matches!(cmd, "type" | "paste" | "key" | "click" | "drag" | "scroll" | "hover" | "select" | "edit") { s.unseized(w)? }
            let mut open = watched(&s, cmd);
            let mut unseen = open.as_ref().map(|_| unseen::before(&s, w, a));
            let mut r = act(&s, w, a);
            // the person took the mouse before anything was pressed: when they are done it begins again
            while matches!(&r, Err(e) if e.code == turn::CODE) {
                let was = as_planned(&s, w, a);
                turn::give_way()?;
                if w != 0 && !s.windows().contains(&w) && !s.is_popup(w) { return Err(Fail::new("WINDOW_GONE", format!("window {w} was closed while the person used the computer; nothing was pressed")).next("see what is open with `windows`, and ask them if you still need it")) }
                still_as_planned(&s, w, was)?;
                if w != 0 { await_control(&s, w, a)?; s.unseized(w)?; keep_look(&s, w); }
                open = watched(&s, cmd);
                unseen = open.as_ref().map(|_| unseen::before(&s, w, a));
                r = act(&s, w, a);
            }
            if r.is_ok() && matches!(cmd, "type" | "paste" | "key" | "click") { place::keep(w) }
            if let (Ok(()), Some(o)) = (&r, open) { let worked = say_effect(&s, w, &o, unseen.as_ref().is_some_and(|u| u.tells())); count_repeats(a, w, worked) }
            if let (Ok(()), Some(u)) = (&r, unseen) { unseen::say(&s, w, &u) }
            let _ = glow::stamp("until", glow::LINGER);
            r
        }
    }
}

/// A place and what it showed.
type Spot = (Rect, spot::Kept);
/// Something in the window itself has come over what was to be pressed.
fn covered(s: &X, w: u32, by: &str) -> Fail {
    let f = Fail::new("COVERED", "something in the window lies over it; nothing was clicked").found(format!("in its place now: {by}"));
    let there = access(s, w).ok().and_then(|(ax, nodes)| quietly(|| aim::in_the_way(&ax, &nodes)));
    match there { Some(d) => f.found(d), None => f }.next(format!("look with `tree --id {w} --compact` or `shot --id {w}`, deal with that first, then try again. Is it to be seen in the picture all the same: `click --id {w} --pic X,Y`"))
}
/// A point that was given by its place, and not by the name of a control, means what is there now: when the person moves the window or the
/// page meanwhile, something else may be at it.
fn as_planned(s: &X, w: u32, a: &Args) -> Option<(Rect, Option<Spot>)> {
    if w == 0 || !["x", "pic", "seen", "at", "cell"].iter().any(|k| a.get(k).is_some()) { return None }
    let part = follow::aim().map(|(px, py)| Rect { x: px - 40, y: py - 24, w: 80, h: 48 });
    Some((s.geometry(w).ok()?, part.and_then(|p| quietly(|| s.picture(p, None)).ok()).map(|(r, p)| (r, spot::keep(&p)))))
}
fn still_as_planned(s: &X, w: u32, was: Option<(Rect, Option<Spot>)>) -> R<()> {
    let Some((place, spot)) = was else { return Ok(()) };
    s.focus(w)?;
    sleep(120);
    let same = s.geometry(w)? == place && spot.is_none_or(|(r, kept)| quietly(|| s.picture(r, None)).is_ok_and(|(now, p)| now == r && kept.same_as(&spot::keep(&p))));
    if same { return Ok(()) }
    Err(Fail::new("CHANGED_MEANWHILE", "the person used the computer, and that place looks different now; nothing was pressed").next(format!("look again with `look --id {w}` or `shot --id {w}`, and go on from there")))
}

/// A name of its own for every picture, so that one never replaces another still to be looked at.
/// Those older than the longest MCP command are removed.
fn new_shot() -> String {
    let dir = glow::dir();
    for f in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
        let old = f.metadata().and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).is_some_and(|age| age.as_secs() > 900);
        if old && f.file_name().to_string_lossy().starts_with("shot-") { let _ = std::fs::remove_file(f.path()); }
    }
    dir.join(format!("shot-{}.png", std::process::id())).display().to_string()
}

/// `draw`: shapes on the live screen, for the person to follow.
fn drawing(a: &Args) -> R<()> {
    if a.get("clear").is_some() {
        println!("{}", if draw::clear() { "CLEARED the drawing is gone" } else { "NOTHING_DRAWN there was no drawing" });
        return Ok(());
    }
    let s = X::open()?;
    let shape = a.get("shape").map(draw::Shape::read).transpose()?;
    let seconds = if a.get("timeout").is_some() { a.num("timeout")?.clamp(3, draw::LONGEST as i32) as u64 } else { draw::STAYS };
    let w = if a.get("id").is_some() || a.get("title").is_some() { target(&s, a)? } else { 0 };
    let mut items = vec![];
    for spec in a.get("mark").unwrap_or_default().split('\u{1f}').filter(|m| !m.is_empty()) {
        items.push(match mark::parse(if spec.contains('=') { spec.into() } else { format!("{spec}=") }.as_str()) {
            Ok(mark::Asked::At(m)) => { let at = (m.area.x + m.area.w / 2, m.area.y + m.area.h / 2); draw::Item::new(if w != 0 { w } else { s.window_at(at.0, at.1).unwrap_or(0) }, m.area, "", &m.label, shape) }
            Ok(mark::Asked::Control(name, note)) => {
                if w == 0 { return Err(Fail::new("NO_TARGET", "a control is found by its name in one window; nothing was drawn").next("add --id or --title")) }
                let found = draw::whereabouts(&s, w, &name, None)?;
                let [r] = found[..] else {
                    return Err(Fail::new("CONTROL_NOT_FOUND", format!("{} controls in sight are named {name:?}; nothing was drawn", found.len())).next(format!("take the name from `hand tree --id {w} --compact`, or give the place as x,y,width,height; what is further down comes into sight with `hand scroll --id {w} --to`")));
                };
                draw::Item::new(w, r, &name, &note, shape)
            }
            Err(e) => return Err(e.next("use --mark \"Control name=note\" with --id, --mark x,y,width,height=note, or --mark x,y=note")),
        });
    }
    let clear_of = (w, if w != 0 { draw::others(&s, w) } else { vec![] });
    if shape.is_none() { if let Ok(g) = s.geometry(w) { items = items.into_iter().map(|i| i.among(&clear_of.1, (g.x, g.y))).collect() } }
    println!("{}", draw::show(&s, &items, &clear_of, seconds, a.get("wait").is_some())?);
    Ok(())
}

/// The marks asked for, with controls looked up by name.
fn marks(s: &X, w: u32, a: &Args) -> R<Vec<mark::Mark>> {
    let Some(all) = a.get("mark") else { return Ok(vec![]) };
    let mut out = vec![];
    for spec in all.split('\u{1f}') {
        match mark::parse(spec)? {
            mark::Asked::At(m) => out.push(m),
            mark::Asked::Control(name, label) => {
                if w == 0 { return Err(Fail::new("NO_TARGET", "marking a control by name needs --id or --title")) }
                let (ax, nodes) = access_drawn(s, w)?;
                let (found, _) = controls(&ax, &nodes, s.geometry(w)?);
                let wanted = name.to_lowercase();
                let rects: Vec<_> = found.iter().filter(|c| c.2.to_lowercase() == wanted).map(|c| nodes[c.0].rect).collect();
                let [r] = rects[..] else {
                    return Err(Fail::new("CONTROL_NOT_FOUND", format!("{} controls are named {name:?}", rects.len())).next("give the box as x,y,width,height; `tree` shows sizes"));
                };
                out.push(mark::Mark { area: Rect { x: r.0, y: r.1, w: r.2, h: r.3 }, label });
            }
        }
    }
    Ok(out)
}

/// `text`: what is written on this part of the screen, a line each, with the point to click.
fn text(s: &X, w: u32, area: Rect, own: Option<(u32, i32, i32)>, a: &Args) -> R<()> {
    let (at, pic, say) = safe_picture(s, area, own, w)?;
    let mut lines = ocr::read(&pic, a.get("lang").unwrap_or("eng"))?;
    // small print is found by a second, closer look
    if a.get("match").is_some_and(|m| !lines.iter().any(|l| ocr::matching(l, m).is_some())) { lines = ocr::read_closely(&pic, a.get("lang").unwrap_or("eng"))?; }
    let max = if a.get("max").is_some() { a.num("max")?.max(1) as usize } else { 120 };
    let found: Vec<&[ocr::Word]> = lines.iter().filter_map(|l| match a.get("match") { Some(m) => ocr::matching(l, m), None => Some(&l[..]) }).collect();
    for words in found.iter().take(max) {
        let r = ocr::around(words);
        let sure = words.iter().map(|w| w.sure).sum::<f32>() / words.len() as f32;
        println!("{:?} {},{} {}x{}{}", ocr::joined(words), at.x + r.x + r.w / 2, at.y + r.y + r.h / 2, r.w, r.h, if sure < 70.0 { " unsure" } else { "" });
    }
    if found.len() > max { println!("+{} more (narrow with --match or --region, or raise --max)", found.len() - max) }
    match (found.is_empty(), a.get("match")) {
        (true, Some(m)) => println!("NO_MATCH for {m:?} among {} lines read. Letters can be misread: try a shorter part, or look with `shot`.", lines.len()),
        (true, None) => println!("NO_TEXT was recognised here. Look with `shot`."),
        _ => {}
    }
    print!("{say}");
    Ok(())
}

fn act(s: &X, w: u32, a: &Args) -> R<()> {
    // letters and keys go where the cursor is, and the person may have taken it elsewhere since the last step
    if matches!(a.cmd.as_str(), "type" | "paste" | "key") { s.focus(w)?; place::back(s, w)? }
    // a field of a form was clicked, and the person had the computer since: the cursor may be in another one
    if a.get("waited").is_some_and(|t| t != turn::waited().as_millis().to_string()) { return Err(Fail::new(fill::ELSEWHERE, "the person used the computer after the field was clicked; nothing was sent").next("click the field again, then the same")) }
    if !matches!(a.cmd.as_str(), "shot" | "text" | "hover" | "scroll") { place::forget() }
    match a.cmd.as_str() {
        "shot" | "text" => {
            let area = if w == 0 { let (wd, h) = s.screen_size(); Rect { x: 0, y: 0, w: wd, h } } else {
                let c = s.content(w)?;
                // its own dialog keeps the front: the window can still be seen as it is under it
                if let Err(e) = s.focus(w) {
                    let front = s.active();
                    if front == 0 || s.covered_by(w).or(s.modal_over(w)).is_none() || s.own_pixmap(w, c).is_none() { return Err(e) }
                    println!("NOTE window {front} ({:?}) stays in front of it: deal with that first", s.title(front));
                }
                c
            };
            sleep(40);
            let out = a.get("out").map(String::from).unwrap_or_else(new_shot);
            let without = if a.get("without").is_some() { a.num("without")? as u32 } else { 0 };
            // one that is there but hidden is well left out; for one that is not, the picture would show what it was to leave out
            if without != 0 && s.content(without).is_err() { return Err(Fail::new("NO_SUCH_WINDOW", format!("there is no window {without} that could be left out; no picture was taken")).next("run `windows` for current ids")) }
            x::WITHOUT.store(without, std::sync::atomic::Ordering::Relaxed);
            // a picture for the person to look at keeps its full size
            let max = if a.get("max-width").is_some() { a.num("max-width")?.max(100) as u32 } else if a.get("show").is_some() { u32::MAX } else { 1280 };
            let marks = marks(s, w, a)?;
            let (area, max) = match a.get("region") {
                None => (area, max),
                Some(r) => {
                    let v: Vec<i32> = r.split(',').filter_map(|n| n.trim().parse().ok()).collect();
                    let (sw, sh) = s.screen_size();
                    let ok = r.split(',').count() == 4 && v.len() == 4 && v[2] > 0 && v[3] > 0 && v[0] < sw && v[1] < sh
                        && v[0].saturating_add(v[2]) > 0 && v[1].saturating_add(v[3]) > 0;
                    if !ok {
                        return Err(Fail::new("BAD_REGION", "--region takes x,y,width,height in screen pixels, overlapping the screen")
                            .found(format!("got {r:?}; the screen is {sw}x{sh}")));
                    }
                    // keep only what is on screen, so nothing can overflow
                    let (x, y) = (v[0].max(0), v[1].max(0));
                    let area = Rect { x, y, w: v[0].saturating_add(v[2]).min(sw) - x, h: v[1].saturating_add(v[3]).min(sh) - y };
                    (area, if a.get("max-width").is_some() { max } else { u32::MAX })
                }
            };
            let mut own = None;
            if w != 0 { if let Some(other) = s.covered_by(w) {
                own = s.own_pixmap(w, area);
                if own.is_none() { println!("NOTE {:?} covers part of this window and is in the picture", s.title(other)); }
            } }
            if a.cmd == "text" { return text(s, w, area, own, a) }
            let (at, pic, say) = safe_picture(s, area, own, w)?;
            print!("{say}");
            let kept = spot::keep(&pic);
            let (r, k) = s.save_picture(at, pic, &out, max, &marks, a.get("pointer").is_some())?;
            if without == 0 { note_picture(s, w, &r, k, &kept); }
            else if let Some(f) = s.stacked().into_iter().rev().find(|&f| f != without && !s.minimized(f) && !s.is_backdrop(f)) { println!("FRONT {:?}", brief::name(&s.title(f), 90)) }
            if let Some(list) = std::env::var_os("HAND_SHOTS_FILE") {
                let _ = std::fs::OpenOptions::new().create(true).append(true).open(list).and_then(|mut f| std::io::Write::write_all(&mut f, format!("{out}\n").as_bytes()));
            }
            if a.get("show").is_some() {
                let _ = Command::new("xdg-open").arg(&out).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).spawn();
                println!("OPENED for the user");
            }
            println!("SHOT {out}\nto click a point of this picture: click{} --pic X,Y\nscreen_x = {} + image_x / {k:.4}\nscreen_y = {} + image_y / {k:.4}", if w == 0 { " --id ID".into() } else { format!(" --id {w}") }, r.x, r.y);
        }
        "focus" => { s.focus(w)?; println!("FOCUS_OK {}", s.title(w)) }
        "type" => {
            s.focus(w)?;
            let (field, text) = (focused_field(s, w)?, a.need("text")?);
            if field.as_ref().is_some_and(|(ax, n, _)| quietly(|| ax.is_browsers_own(n))) { film::set_apart() }
            // line breaks are typed only into a field for long texts, and never with Enter alone, which sends a message in many a chat. In a page, a tab goes to the next field
            let lines = field.as_ref().is_some_and(|(ax, n, _)| quietly(|| ax.has_state(n.obj, a11y::MULTI_LINE) && !(text.contains('\t') && ax.in_page(n.obj))));
            if text.contains('\n') && !lines {
                println!("NOTE pasted, as a line break might send it: nothing says that this field takes several lines");
                let mut b = fill::command("paste", w, &[("text", text), ("whole", "yes")]);
                if let Some(v) = a.get("into") { b.opt.insert("into".into(), v.to_string()); }
                return act(s, w, &b)
            }
            if let Some((ax, n, _)) = &field { glow::field(n.name.trim()); follow::show(s, w, ax, n)? } else { no_button(s, w, text, a.get("into").is_some())? }
            // all of it is marked, to be written over with much the same: only what differs is, as a person would do it
            if let (Some((ax, n, held)), true) = (&field, a.get("into").is_none() && a.get("direct").is_none()) {
                if quietly(|| ax.selection(n)).is_some_and(|r| r == (0, held.chars().count() as i32)) && ax.own_text(n).as_ref() == Some(held) { if let Some(all) = edit::worth(held, text) {
                    match edit::make(s, w, A11y::load()?, n.clone(), n.clone(), held, &all) {
                        Ok(()) => { glow::unframe(); println!("TYPED only what differs: {}; the rest was the same, read back: verified (no Enter sent)", edit::said(held, &all)); return Ok(()) }
                        // nothing was sent yet: all of it, as asked. What is marked now is a part of it
                        Err(e) if e.code == "NOT_SELECTED" && ax.own_text(n).as_ref() == Some(held) => { s.chord(&[0xffe3, 0x61])?; sleep(60); }
                        Err(e) => return Err(e),
                    }
                } }
            }
            // straight into the field where that is safe: faster, and no keyboard layout or held key can garble it
            let direct = a.get("direct").is_some() && !text.contains('\t') && put_directly(s, w, &field, text);
            let (n, last) = if direct { (text.chars().count(), None) } else if let Some((ax, n, _)) = &field { if lines && moved_in(text) { (type_lines(s, w, ax, n, text)?, None) } else { type_into(s, w, ax, n, text)? } } else { (type_patiently(s, w, text)?, None) };
            let check = match (&field, &last) { (Some((_, first, _)), Some(last)) => read_parts(s, w, first, last, text), _ => read_back(s, w, field, text)? };
            glow::unframe();
            println!("TYPED {n} chars{}, {check} (no Enter sent)", if direct { " directly" } else { "" })
        }
        "select" => return edit::select(s, w, a),
        "edit" => return edit::edit(s, w, a),
        "paste" => {
            let text = words(a)?;
            // words are written, as a person writes them; a table goes into its cells only when it is pasted
            let table = text.lines().any(|l| l.trim_start().contains('\t'));
            if a.get("direct").is_none() && a.get("keys").is_none() && a.get("whole").is_none() && !table && text.chars().count() <= follow::TYPED {
                println!("NOTE words are typed, not pasted: use `type`, which takes --file as well");
                let mut b = fill::command("type", w, &[("text", if a.get("file").is_some() { whole_file(&text) } else { &text })]);
                if let Some(v) = a.get("into") { b.opt.insert("into".into(), v.to_string()); }
                return act(s, w, &b)
            }
            s.focus(w)?;
            let field = focused_field(s, w)?;
            if field.as_ref().is_some_and(|(ax, n, _)| quietly(|| ax.is_browsers_own(n))) { film::set_apart() }
            if let Some((ax, n, _)) = &field { glow::field(n.name.trim()); follow::show(s, w, ax, n)? } else if a.get("into").is_some() { no_button(s, w, &text, true)? }
            let direct = a.get("direct").is_some() && put_directly(s, w, &field, &text);
            if !direct { paste(s, w, &text, a.get("keys"))?; }
            let check = read_back(s, w, field, &text)?;
            glow::unframe();
            if direct { println!("PASTED {} chars directly, {check} (no Enter sent)", text.chars().count()) } else { println!("{check}") }
        }
        "key" => {
            s.focus(w)?;
            if let Some(q) = a.get("ask").filter(|_| !turn::agreed()) {
                let keys = a.need("keys")?.split_whitespace().map(masked).collect::<Vec<_>>().join(" ");
                ask::question(s, &format!("The agent wants to press {keys} in {:?}", brief::name(&s.title(w), 60)), q, None, ask::patience(s))?;
                println!("YES the person agreed");
                turn::agree();
                turn::give_way()?;
                s.focus(w)?;
            }
            acts_on(s, w, a.need("keys")?);
            for (i, combo) in a.need("keys")?.split_whitespace().enumerate() {
                if i > 0 && turn::theirs() {
                    let since = std::time::SystemTime::now();
                    turn::give_way()?;
                    if turn::used_since(w, since) || !s.windows().contains(&w) {
                        return Err(Fail::new("KEYS_INTERRUPTED", format!("after {i} of {} keys the person used this window; the others were not sent", a.need("keys")?.split_whitespace().count()))
                            .next(format!("look what they did, with `tree --id {w} --compact`, before you send the rest")));
                    }
                }
                s.focus(w).ok();
                let syms = parts(combo).into_iter().map(keysym).collect::<R<Vec<_>>>()?;
                if s.taken_by_desktop(&syms) { println!("NOTE {combo} is a shortcut of the desktop: it acts on that, and the app does not see it") }
                match a.get("hold") {
                    None => s.chord(&syms)?,
                    Some(_) => {
                        let secs = a.num("hold")?;
                        if !(1..=10).contains(&secs) { return Err(Fail::new("BAD_HOLD", format!("--hold takes 1 to 10 seconds, got {secs}")).next("use a number in that range")) }
                        s.hold(&syms, true)?; sleep(secs as u64 * 1000); s.hold(&syms, false)?; }
                }
                sleep(60);
            }
            println!("SENT {}", a.need("keys")?);
        }
        "click" => {
            let named = named(a);
            let extras = a.get("mod").is_some() || a.get("triple").is_some();
            if a.get("direct").is_some() && (extras || a.get("double").is_some() || a.get("button").is_some()) {
                return Err(Fail::new("OPTIONS_CONFLICT", "--direct asks the control to act by itself: it cannot hold keys, pick a button or click twice").next("leave out --direct"));
            }
            if a.get("double").is_some() && a.get("triple").is_some() {
                return Err(Fail::new("OPTIONS_CONFLICT", "--double and --triple cannot both be given").next("pick one"));
            }
            if a.get("direct").is_some() && a.get("ask").is_some() { return Err(Fail::new("OPTIONS_CONFLICT", "--ask is about a click with the pointer, which the person can see").next("leave out --direct")) }
            if a.get("direct").is_some() && named && a.get("button").is_none() && a.get("double").is_none() && click_action(s, w, a)? { return Ok(()) }
            if already(s, w, a)? { println!("ALREADY {} (not clicked)", a.get("want").unwrap_or_default()); return Ok(()) }
            s.focus(w)?;
            if a.get("x").is_none() { aim::forget() }
            let (mut px, mut py) = spot(s, w, a)?;
            on_target(s, w, px, py)?;
            if let Some(q) = a.get("ask").filter(|_| !turn::agreed()) { agreed(s, w, (px, py), q)?; turn::agree(); turn::give_way()?; s.focus(w)?; on_target(s, w, px, py)?; }
            let b = button(a)?;
            let mods = modifiers(a)?;
            let hold = if a.get("hold").is_some() { Some(a.num("hold")?.clamp(1, 60) as u64) } else { None };
            // GTK takes a click within half a second of a menu opening for the second half of a double-click, and
            // drops it without a word
            let last = glow::dir().join("clicked");
            if s.is_popup(w) || !s.menus_of(w).is_empty() {
                let ago = std::fs::metadata(&last).and_then(|m| m.modified()).ok().and_then(|t| t.elapsed().ok()).map_or(MENU_REST_MS, |d| d.as_millis() as u64);
                sleep(MENU_REST_MS.saturating_sub(ago));
            }
            // the way there takes a moment, in which the page may have moved it or laid something over it
            for tries in 0.. {
                follow::glide(s, w, px, py)?; sleep(40); follow::rest(140); s.still_over(w, px, py)?;
                match quietly(aim::now) {
                    aim::Now::Same => break,
                    aim::Now::Moved if named && tries < 3 => { sleep(150); (px, py) = spot(s, w, a)?; on_target(s, w, px, py)? }
                    aim::Now::Moved => return Err(Fail::new("CONTROL_MOVING", "the control moved away before it was pressed; nothing was clicked").next(format!("wait --id {w}, then try again"))),
                    aim::Now::Covered(by) => return Err(covered(s, w, &by)),
                }
            }
            s.hold(&mods, true)?;
            let done: R<()> = (|| { s.still_over(w, px, py)?; glow::unframe();
            if let Some(longest) = hold { return hold_down(s, w, b, (px, py), longest, a.get("until")) }
            let times = if a.get("triple").is_some() { 3 } else if a.get("double").is_some() { 2 } else { 1 };
            for i in 0..times { if i > 0 { sleep(follow::between_ms()) } s.click(b, follow::press_ms(times > 1))?; }
            Ok(()) })();
            s.hold(&mods, false)?; done?;
            let _ = std::fs::write(&last, "");
            glow::ripple(px, py);
            println!("CLICKED {px} {py}");
        }
        "hover" => {
            s.focus(w)?;
            let (px, py) = spot(s, w, a)?;
            on_target(s, w, px, py)?; follow::glide(s, w, px, py)?; glow::unframe(); sleep(600);   // long enough for a tooltip
            println!("HOVERING {px} {py} (shot to read a tooltip)");
        }
        "scroll" => {
            s.focus(w)?;
            let g = s.geometry(w)?;
            // over the part that is named, else where the window has its middle
            let (px, py) = if aimed(a) { spot(s, w, a)? } else { (if a.get("x").is_some() { a.num("x")? } else { g.x + g.w / 2 }, if a.get("y").is_some() { a.num("y")? } else { g.y + g.h / 2 }) };
            on_target(s, w, px, py)?; follow::glide(s, w, px, py)?;
            if let Some(words) = a.get("to") { return scroll_to(s, w, px, py, words) }
            let n = a.num("amount")?;
            let mods = modifiers(a)?;
            let steps = n.abs().min(100);
            let button = match (a.get("sideways").is_some(), n > 0) { (false, true) => 4, (false, false) => 5, (true, true) => 7, (true, false) => 6 };
            s.hold(&mods, true)?;
            let done: R<()> = (0..steps).try_for_each(|i| {
                if turn::give_way()? { s.focus(w)?; on_target(s, w, px, py)?; follow::glide(s, w, px, py)?; }
                if i > 0 && i % 5 == 0 { on_target(s, w, px, py)?; } // a popup may have opened under the pointer
                s.wheel(button)?; sleep(if follow::calm() { (1500 / steps.max(1) as u64).clamp(20, 70) } else { 20 }); Ok(())
            });
            s.hold(&mods, false)?; done?;
            println!("SCROLLED {}{}", steps * n.signum(), if steps < n.abs() { " (capped at 100 per command)" } else { "" });
        }
        "drag" => {
            s.focus(w)?;
            let onto = drop_on(s, w, a)?;
            // it is held in its middle, so that it lies where it is dropped; by the place itself when that was named
            let (x1, y1) = if aimed(a) { spot_part(s, w, a, follow::Part::Middle)? } else { (a.num("x")?, a.num("y")?) };
            aim::forget();
            let (x2, y2) = if let Some(p) = onto { p }
                else if let Some(by) = a.get("by") { let ((dx, dy), k) = (pair(by)?, if a.get("pic").is_some() { picture_scale(w) } else { 1.0 }); (x1 + (dx as f64 / k) as i32, y1 + (dy as f64 / k) as i32) }
                else { (a.num("x2")?, a.num("y2")?) }; on_target(s, w, x1, y1)?; // the drop point may be elsewhere
            let b = button(a)?;
            follow::glide(s, w, x1, y1)?; sleep(40); follow::rest(140); s.still_over(w, x1, y1)?; glow::unframe(); s.button(b, true)?;
            // conux measured that GTK follows a drag of 20 moves, 30 ms apart
            held::dragging(Some((x1, y1)));
            if let Err(e) = follow::carry(s, (x1, y1), (x2, y2)) { s.put_back(b)?; return Err(e) }
            sleep(100);
            if s.atom("XdndSelection").map(|x| s.owner(x) != 0).unwrap_or(false) { sleep(450); }
            if turn::theirs() { s.put_back(b)?; return Err(turn::fail()) }
            s.button(b, false)?; held::dragging(None);
            println!("DRAGGED {x1},{y1} -> {x2},{y2}");
        }
        "tile" => {
            let v = s.workarea();
            let r = match a.need("to")? {
                "left" => Rect { w: v.w / 2, ..v }, "right" => Rect { x: v.x + v.w / 2, w: v.w - v.w / 2, ..v },
                "top" => Rect { h: v.h / 2, ..v }, "bottom" => Rect { y: v.y + v.h / 2, h: v.h - v.h / 2, ..v }, "full" => v,
                o => return Err(Fail::new("BAD_TILE", format!("--to {o:?} is not a side")).next("use left, right, top, bottom or full")),
            };
            println!("GEOMETRY {}", s.place(w, r)?.text());
        }
        "move" => {
            // only the place, or only the size: the other stays
            let now = s.outer(w)?;
            let or = |k: &str, was: i32| if a.get(k).is_some() { a.num(k) } else { Ok(was) };
            println!("GEOMETRY {}", s.place(w, Rect { x: or("x", now.x)?, y: or("y", now.y)?, w: or("width", now.w)?, h: or("height", now.h)? })?.text())
        }
        "maximize" => { s.focus(w)?; s.set_maximized(w, true)?; println!("MAXIMIZED") }
        "unmaximize" => { s.focus(w)?; s.set_maximized(w, false)?; println!("UNMAXIMIZED {}", s.geometry(w)?.text()) }
        "fullscreen" => {
            let on = a.get("off").is_none();
            s.focus(w)?; s.set_fullscreen(w, on)?;
            if s.fullscreen(w) != on { return Err(Fail::new("FULLSCREEN_IGNORED", "the window manager did not change the window").next("try the app's own key, usually f11")) }
            println!("{} {}", if on { "FULLSCREEN" } else { "FULLSCREEN_OFF" }, s.geometry(w)?.text())
        }
        "minimize" => {
            let hidden = || s.active() != w && s.minimized(w);
            s.minimize(w)?;
            for _ in 0..30 { if hidden() { break } sleep(50); }
            if !hidden() {
                return Err(Fail::new("MINIMIZE_IGNORED", "the window manager did not minimize the window")
                    .found(format!("window {w} ({:?}) is still shown", s.title(w)))
                    .next("some dialogs cannot be minimized; `move` it aside or continue with another window"));
            }
            println!("MINIMIZED")
        }
        "close" => {
            s.focus(w)?; s.close(w)?;
            sleep(700);
            if s.windows().contains(&w) { println!("CLOSE_REQUESTED but the window is still open: it may be asking about unsaved work. Next: `shot` it and ask the user.") }
            else { println!("CLOSED") }
        }
        "workspace" => {
            let n = a.num("to")?;
            if n < 1 || n as u32 > s.desktops() { return Err(Fail::new("NO_SUCH_WORKSPACE", format!("there is no workspace {n}")).found(format!("workspaces: 1 to {}", s.desktops()))) }
            s.set_desktop(n as u32 - 1)?; println!("WORKSPACE {n}")
        }
        _ => unreachable!(),
    }
    Ok(())
}

/// Actions are logged without any typed or pasted text.
/// What a step was aimed at, for the run record: control names and keys, never typed text or values.
/// The caption for a command that acts: what and where, but never the text typed or a lone key, which could
/// spell out a password.
fn caption(a: &Args) -> Option<String> {
    let name = |k: &str| a.get(k).map(|v| brief::name(v, 60));
    let target = || name("match").map(|n| format!("{n:?}")).or_else(|| name("index").map(|i| format!("control #{i}")))
        .or_else(|| Some(format!("at {},{}", a.get("x")?, a.get("y")?))).unwrap_or_default();
    let count = |k: &str| a.get(k).map_or(0, |t| t.chars().count());
    Some(match a.cmd.as_str() {
        "begin" => glow::IN_CONTROL.into(),
        "end" => "The agent has finished".into(),
        "ask" => return None,
        "click" | "hover" | "press" | "set" => format!("{} {}", a.cmd, target()),
        "type" => format!("typing {}", characters(count("text"))),
        "select" => "marking a part of the text".into(),
        "edit" => "changing a part of the text".into(),
        "paste" => if a.get("file").is_some() { "pasting a file".into() } else { format!("pasting {}", characters(count("text"))) },
        "key" => format!("press {}", a.get("keys").unwrap_or_default().split_whitespace().map(masked).collect::<Vec<_>>().join(" ")),
        "drag" | "scroll" | "focus" | "maximize" | "unmaximize" | "fullscreen" | "minimize" | "close" | "tile" | "move" => format!("{} a window or its contents", a.cmd),
        "workspace" => "switching workspace".into(),
        "send" => "typing into a terminal".into(),
        "page" if a.get("type").is_some() || a.get("keys").is_some() || a.get("into").is_some() => "typing into a browser tab".into(),
        _ => return None,
    })
}
/// What a command that only looks does, for the person: while it waits, for what.
fn looking(a: &Args) -> Option<String> {
    let name = |k: &str| a.get(k).filter(|v| !v.trim().is_empty()).map(|v| format!("“{}”", brief::name(v, 40)));
    Some(match a.cmd.as_str() {
        "wait" => match (name("text"), name("gone")) {
            (Some(t), _) => format!("waiting for {t}"), (_, Some(t)) => format!("waiting until {t} is gone"),
            _ if a.get("closed").is_some() => "waiting until the window closes".into(),
            _ if a.get("notification").is_some() => "waiting for a message".into(), _ => "waiting until it is ready".into() },
        "find" => "waiting for a window".into(),
        "fill" => "filling in a form".into(),
        "shot" | "look" | "tree" | "text" | "windows" | "page" => "looking".into(),
        _ => return None,
    })
}
fn characters(n: usize) -> String { format!("{n} character{}", if n == 1 { "" } else { "s" }) }
fn masked(chord: &str) -> String {
    let p = parts(chord);
    let tells = |k: &str| k.chars().count() == 1;
    if p.iter().any(|m| matches!(m.to_lowercase().as_str(), "ctrl" | "control" | "alt" | "super" | "win" | "meta" | "cmd")) || !p.last().is_some_and(|k| tells(k)) { chord.into() } else { "\u{2022}".into() }
}

fn described(a: &Args) -> String {
    let mut out = vec![];
    if let Some(m) = a.get("match") { out.push(format!("{m:?}")); }
    if let Some(i) = a.get("index") { out.push(format!("#{i}")); }
    if let (Some(x), Some(y)) = (a.get("x"), a.get("y")) { out.push(format!("at {x},{y}")); }
    for k in ["keys", "to", "amount", "gone"] { if let Some(v) = a.get(k) { out.push(v.to_string()); } }
    if a.cmd == "wait" { if let Some(t) = a.get("text") { out.push(format!("for {t:?}")); } }
    if a.get("compact").is_some() { out.push("compact".into()); }
    out.join(" ")
}

/// The screen as it was when a recorded run first hit trouble; readable only by its owner.
fn failure_picture(a: &Args, path: &std::path::Path) {
    use std::os::unix::fs::PermissionsExt;
    let Ok(s) = X::open() else { return };
    let window = a.get("id").and_then(|i| i.parse::<u32>().ok()).and_then(|w| s.content(w).ok());
    let (w, h) = s.screen_size();
    let taken = quietly(|| { let (at, pic, _) = safe_picture(&s, window.unwrap_or(Rect { x: 0, y: 0, w, h }), None, 0)?; s.save_picture(at, pic, &path.display().to_string(), 1280, &[], true) });
    if taken.is_ok() {
        let _ = std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600));
    }
}

fn log(a: &Args, result: &str) {
    let Ok(home) = std::env::var("HOME") else { return };
    let d = format!("{home}/.local/state/glowhand");
    let _ = std::fs::create_dir_all(&d);
    let now = format!("{d}/actions.log");
    if std::fs::metadata(&now).map(|m| m.len() > 1_000_000).unwrap_or(false) { let _ = std::fs::rename(&now, format!("{now}.1")); }
    if let Ok(mut f) = std::fs::OpenOptions::new().create(true).append(true).open(d + "/actions.log") {
        let t = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_secs()).unwrap_or(0);
        let _ = writeln!(f, "{t} {} id={} {result}", a.cmd, a.get("id").unwrap_or("-"));
    }
}

fn main() {
    // let `tree | head` end quietly instead of panicking on the closed pipe
    unsafe { libc::signal(libc::SIGPIPE, libc::SIG_DFL) };
    let v: Vec<String> = std::env::args().skip(1).collect();
    let mut acting = false;
    session::recover();
    let r = match v.first().map(|s| s.as_str()) {
        Some("run") => match run::run(&v[1..]) { Ok(code) => std::process::exit(code), Err(e) => Err(e) },
        Some("record") => record::command(&v[1..]),
        Some("__record") => record::watch(&v[1..]),
        Some("task") => match tasks::command(&v[1..]) { Ok(code) => std::process::exit(code), Err(e) => Err(e) },
        Some("pace") => follow::command(&v[1..]),
        Some("diary") => diary::command(&v[1..]),
        Some("righthand") => righthand::command(&v[1..]),
        // Right Hand's turn is over, whether or not its agent has said `end`
        Some("__let_go") => { glow::let_go(None, v.get(1).is_some_and(|h| h == "stopped")); return }
        Some("__stay") => stay::command(&v[1..]),
        Some("report") => run::report(&v[1..]),
        Some("runs") => run::list(),
        Some("__notify") => { run::notify(&v[1..]); return }
        Some("launch") => {
            let t = std::time::Instant::now();
            if let Some(p) = v.iter().skip_while(|x| *x != "--").nth(1) { glow::doing(&format!("open {}", p.rsplit('/').next().unwrap_or(p))); }
            let r = launch(&v[1..]);
            let program = v.iter().skip_while(|x| *x != "--").nth(1).map(|p| p.rsplit('/').next().unwrap_or(p).to_string()).unwrap_or_default();
            run::step("launch", &program, t.elapsed().as_millis() as u64, r.as_ref().map(|_| "ok").unwrap_or_else(|e| e.code));
            r
        }
        None | Some("help" | "--help" | "-h") => { println!("{}", mcp::help(v.get(1).map(String::as_str))); return }
        Some("mcp") => { tasks::refresh_if_used(); mcp::run(); return }
        Some("screen") => match screen::run(&v[1..]) { Ok(code) => std::process::exit(code), Err(e) => Err(e) },
        Some("firefox") => screen::firefox_command(&v[1..]).and_then(|a| match a { Some(a) => { glow::doing("open Firefox"); launch(&a) } None => Ok(()) }),
        Some("browser") => { acting = true; visit::browser(&v[1..]) }
        Some("__reap") => { mcp::reap(v.get(1).map(String::as_str)); return }
        Some("__glow") => glow::run(),
        Some("__draw") => draw::run(),
        Some("__view") => view::run(v.get(1).map_or("", String::as_str), std::path::Path::new(v.get(2).map_or("", String::as_str))),
        Some("__a11y") => a11y::keep_listening(),
        Some("__tell") => { let n: Vec<i32> = v[1..].iter().filter_map(|v| v.parse().ok()).collect(); if let [x, y, w, h] = n[..] { said::write(Rect { x, y, w, h }) } else { Ok(()) } }
        Some("__place") => { if let (Some(Ok(w)), Some(id)) = (v.get(1).map(|w| w.parse()), v.get(2)) { place::look(w, id, v.get(3).is_some_and(|n| n == "noted")) } return }
        Some("__clip") => {
            let mut t = vec![];
            let _ = std::io::stdin().read_to_end(&mut t);
            unsafe { libc::setsid() };
            X::open().and_then(|s| s.clipboard_serve(&clip::decode(&t)))
        }
        _ => Args::parse(v).and_then(|a| {
            held::watch_signals();
            unsafe { libc::alarm(time_limit(&a)) };
            acting = !matches!(a.cmd.as_str(), "doctor" | "demo" | "windows" | "tree" | "wait" | "begin" | "end" | "shortcuts" | "panes" | "page" | "apps" | "text" | "find" | "look" | "notes" | "sound" | "film" | "draw");
            let started = std::time::Instant::now();
            if let Some(c) = caption(&a) { glow::doing(&c); } else if let Some(c) = looking(&a).filter(|_| glow::held()) { glow::doing(&c); }
            // an address stays unseen on the film until something else is done; what only looks or waits leaves it there
            let stays = matches!(a.cmd.as_str(), "type" | "paste" | "key" | "shot" | "tree" | "look" | "text" | "find" | "windows" | "wait");
            if !stays { film::show_again() }
            let r = dispatch(&a);
            if a.cmd == "key" && a.get("keys").is_some_and(|k| k.split_whitespace().any(|k| matches!(k.to_lowercase().as_str(), "enter" | "return" | "escape" | "esc"))) { film::show_again() }
            if r.is_ok() && matches!(a.cmd.as_str(), "click" | "press" | "set" | "tree" | "shot" | "look" | "text" | "page" | "begin") { place::looked() }
            turn::tell();
            if r.is_err() { noticed::cut_short() }
            noticed::tell();
            // what only looked, and looked in the wrong place, is no news for the person
            let did = acting && a.cmd != "shot" || matches!(a.cmd.as_str(), "wait" | "find");
            glow::idle(r.as_ref().err().filter(|e| did && !e.is_slip()).map(|e| e.plainly()));
            if did { glow::did(r.is_ok()) }
            let code = r.as_ref().map(|_| "ok").unwrap_or_else(|e| e.code);
            log(&a, code);
            if let Some(picture) = run::step(&a.cmd, &described(&a), started.elapsed().as_millis() as u64, code) { failure_picture(&a, &picture); }
            r
        }),
    };
    if let Err(e) = r {
        eprint!("{e}");
        if acting {
            eprintln!("Effect: {}", held::effect());
        }
        std::process::exit(e.exit)
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn a_command_that_waits_for_the_person_outlives_its_wait() {
        let limit = |line: &str| u64::from(super::time_limit(&super::Args::parse(line.split(' ').map(String::from).collect()).unwrap()));
        assert!(limit("draw --mark 1,2=x --wait") > super::draw::STAYS + 60, "without --timeout as well");
        assert!(limit("draw --mark 1,2=x --wait --timeout 9999") > super::draw::LONGEST + 60);
        for line in ["ask --text a", "click --id 1 --match a --ask b", "key --id 1 --keys a --ask b"] { assert!(limit(line) > super::ask::LONGEST_WAIT + 60, "{line}") }
        assert!(limit("ask --text a --write --text b --write --text c --write") > 3 * super::ask::LONGEST_WAIT + 60);
        assert_eq!((limit("windows"), limit("wait --id 1 --timeout 20"), limit("wait --id 1 --timeout 9999")), (90, 110, 390));
    }
    #[test]
    fn a_page_is_learned_from_the_lines_that_stayed() {
        let at = |lines: &[(&str, i32)]| lines.iter().map(|l| (l.0.to_string(), 0, l.1)).collect::<Vec<Named>>();
        let before = at(&[("Amber Morning", 100), ("Basin Morning", 140), ("Cedar Morning", 180), ("Shuffle", 500)]);
        // two notches moved the list 80 points, the bar at the bottom stayed: half of 480 points is 6 notches
        assert_eq!(page(&before, &at(&[("Cedar Morning", 100), ("Delta Morning", 140), ("Shuffle", 500)]), 2, 480, &mut 1), 6);
        // the last turn of a list moves it only a little, and is no reason for a larger step
        assert_eq!(page(&before, &at(&[("Cedar Morning", 170), ("Basin Morning", 130)]), 6, 480, &mut 40), 6);
        // nothing stayed: too far, so less
        assert_eq!(page(&before, &at(&[("Umber Evening", 100)]), 6, 480, &mut 1), 3);
        assert_eq!(page(&before, &at(&[]), 1, 480, &mut 1), 1);
    }
    #[test]
    fn a_sorted_list_tells_on_which_side_a_name_lies() {
        use std::cmp::Ordering::*;
        let at = |names: &[&str], cols: usize| names.iter().enumerate().map(|(i, n)| (n.to_string(), 100 + (i % cols) as i32 * 200 + (i % 3) as i32, 100 + (i / cols) as i32 * 60 + (i % 2) as i32 * 5)).collect::<Vec<Named>>();
        let icons = at(&["gcc-nm", "gcc-nm-15", "gcore", "gcov", "gcov-15", "gcov-dump", "gdb", "gdm3", "gedit"], 3);
        assert_eq!(side(&icons, &[], None, "xfce4-terminal"), Some(Greater));
        assert_eq!(side(&icons, &[], None, "aa-enabled"), Some(Less));
        assert_eq!(side(&icons, &[], None, "gcov-tool"), Some(Equal));
        // a side bar that stays is not a part of it
        let bar: Vec<Named> = ["Videos", "Home", "Music", "Trash", "Desktop", "Recent"].iter().enumerate().map(|(i, n)| (n.to_string(), 20, 90 + i as i32 * 25)).collect();
        assert_eq!(side(&[bar.clone(), icons].concat(), &bar, None, "zip"), Some(Greater));
        assert_eq!(side(&bar, &[], None, "zip"), None);
        // a side bar in order, read a little differently than the first time, beside a list in order
        let beside: Vec<Named> = ["Desktop", "Documents", "Music", "Pictures", "Videos", "Yard"].iter().zip(["sh", "sha1sum", "sha3sum", "sha224sum", "sha256sum", "shred"]).enumerate()
            .flat_map(|(i, (bar, file))| [(bar.to_string(), 90, 100 + i as i32 * 50), (file.to_string(), 500, 100 + i as i32 * 50)]).collect();
        let boxes = [x::Rect { x: 342, y: 90, w: 700, h: 200 }, x::Rect { x: 400, y: 320, w: 800, h: 60 }];
        let moved = pane(&boxes).unwrap();
        assert_eq!((moved.x, moved.y, moved.w, moved.h), (342, 90, 858, 290));
        assert_eq!(side(&beside, &[], Some(&moved), "mousepad"), Some(Less));
        assert_ne!(side(&beside, &[], None, "mousepad"), Some(Less)); // what went wrong before
        // a small L read as a capital i
        assert_eq!(side(&at(&["Iprm", "Ipstat", "Isattr", "Ishw", "Isinitrd", "Isns", "ltrace", "luit"], 3), &[], None, "lsblk"), Some(Equal));
        assert_eq!(look_alike("Isblk"), look_alike("lsblk"));
        assert_ne!(look_alike("lsblk"), look_alike("lsusb"));
        // numbers by their size, or letter by letter
        assert_eq!(side(&at(&["Part 8", "Part 9", "Part 10", "Part 11", "Part 12", "Part 13"], 1), &[], None, "Part 117"), Some(Greater));
        assert_eq!(side(&at(&["Part 1", "Part 10", "Part 100", "Part 101", "Part 11", "Part 12"], 1), &[], None, "Part 9"), Some(Greater));
    }
    #[test]
    fn letters_that_went_nowhere_are_known() {
        let sent: Vec<char> = "Rosa Li".chars().collect();
        assert_eq!(arrived("Rosa Li", &sent), Some(7));
        assert_eq!(arrived("so Rosa L", &sent), Some(6));
        assert_eq!(arrived("Rosa", &sent), Some(4));
        assert_eq!(arrived("Ros", &sent), None);
        assert_eq!((arrived("", &sent[..1]), arrived("old text", &sent[..1])), (Some(0), None));
    }
    #[test]
    fn a_whole_name_counts_before_a_part() {
        let f: Vec<Named> = vec![("Part 117".into(), 1, 1), ("Part 11".into(), 2, 2)];
        assert_eq!(meant(&f, "part 11").unwrap().1.1, 2);
        assert_eq!(meant(&f, "117").unwrap().1.1, 1);
        assert_eq!(answers("Part 11  40 pieces", "part 11"), Some(1));
        assert_eq!(answers("Part 117", "part 11"), Some(2));
        assert_eq!(answers("Part 12", "part 11"), None);
    }
    #[test]
    fn a_caption_inside_its_control_is_not_a_second_control() {
        let n = |role: &str, name: &str, rect: (i32, i32, i32, i32)| crate::a11y::Node { obj: std::ptr::null_mut(), depth: 0, role: role.into(), name: name.into(), rect };
        let all = [n("push button", "Save draft", (10, 10, 100, 30)), n("label", "Save draft", (20, 15, 80, 20)), // GTK4: a button and its caption
            n("label", "Save draft", (10, 60, 80, 20)), n("label", "Other", (20, 15, 10, 10)), n("push button", "Save draft", (12, 12, 50, 20))];
        assert_eq!(all.iter().map(|c| super::is_caption(c, &all)).collect::<Vec<_>>(), [false, true, false, false, false]);
    }

    use super::*;
    #[test]
    fn lone_keys_are_not_shown() {
        assert_eq!(super::masked("a"), "\u{2022}");
        assert_eq!(super::masked("shift+a"), "\u{2022}");
        assert_eq!(super::masked("ctrl+s"), "ctrl+s");
        assert_eq!(super::masked("enter"), "enter");
    }
    #[test]
    fn chords_split_and_plus_is_a_key() {
        assert_eq!(parts("ctrl+shift+t"), ["ctrl", "shift", "t"]);
        assert_eq!(parts("ctrl++"), ["ctrl", "+"]);
        assert_eq!(parts("+"), ["+"]);
    }
    #[test]
    fn a_blinking_cursor_is_not_a_change() {
        let r = |w, h| crate::x::Rect { x: 0, y: 0, w, h };
        assert!(super::is_caret(&r(4, 20)) && super::is_caret(&r(8, 40)));
        assert!(!super::is_caret(&r(12, 20)) && !super::is_caret(&r(8, 8)) && !super::is_caret(&r(4, 200)));
    }
    #[test]
    fn key_names() {
        for (name, sym) in [("Enter", 0xff0d), ("cmd", 0xffe3), ("f1", 0xffbe), ("f24", 0xffd5), ("kp_7", 0xffb7), ("ArrowUp", 0xff52), ("a", 0x61)] {
            assert_eq!(keysym(name).ok(), Some(sym), "{name}");
        }
        assert!(keysym("nonsense").is_err() && keysym("f25").is_err() && keysym("kp_x").is_err());
    }
}

#[cfg(test)]
mod suggestions {
    use super::*;
    /// Every order of some words and options, for every command: what is suggested is accepted, and loses no word.
    #[test]
    fn a_suggested_line_is_always_accepted() {
        let pieces: &[&[&str]] = &[&["hello"], &["wide", "world"], &["--id", "7"], &["--direct"], &["--"], &["-x"], &["--timeout", "5"], &["--nonsense"], &["--text", "given"]];
        let mut given = 0;
        for (cmd, allowed) in COMMANDS {
            for a in pieces { for b in pieces { for c in pieces { for d in pieces {
                let v: Vec<String> = [&[*cmd], *a, *b, *c, *d].concat().iter().map(|w| w.to_string()).collect();
                let Some(line) = suggested(&v, allowed) else { continue };
                given += 1;
                assert!(Args::parse(line.clone()).is_ok(), "{v:?} gave {line:?}");
                let words = |l: &[String]| { let mut w: Vec<String> = l.join(" ").split(' ').map(String::from).collect(); w.sort(); w };
                let (mut before, after) = (words(&v), words(&line));
                before.retain(|w| !after.contains(w));
                assert!(before.is_empty(), "{v:?} gave {line:?}, without {before:?}");
            } } } }
        }
        assert!(given > 1000, "only {given} lines were suggested");
    }
    #[test]
    fn it_reads_as_meant() {
        let say = |l: &str| { let v: Vec<String> = l.split(' ').map(String::from).collect(); let allowed = COMMANDS.iter().find(|c| c.0 == v[0]).unwrap().1; suggested(&v, allowed).map(|l| l.join("|")) };
        assert_eq!(say("type hello --id 7 world").as_deref(), Some("type|--id|7|--text|hello world"));
        assert_eq!(say("key --id 7 ctrl+s enter").as_deref(), Some("key|--id|7|--keys|ctrl+s enter"));
        assert_eq!(say("type --id 7 a -- b"), None);
        assert_eq!(say("type --id 7 --text a b"), None);
    }
}
