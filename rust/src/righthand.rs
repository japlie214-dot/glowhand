//! Right Hand: the person's own assistant in the notification area (`righthand.py`), with these hands. It is started once and stays, also when what started it ends.
use crate::error::{Fail, R};
use crate::tasks;
use std::io::Read;
use std::os::unix::process::CommandExt;
use std::process::{Command, Stdio};

const WINDOW: &str = include_str!("righthand.py");
fn entry() -> std::path::PathBuf { tasks::home().join(".local/share/applications/glowhand-righthand.desktop") }

/// Whether the person has opened it here before.
pub fn used() -> bool { entry().exists() }

/// `hand righthand [--quiet]`: opens the pane, or with --quiet only the icon.
pub fn command(args: &[String]) -> R<()> {
    let quiet = match args { [] => false, [q] if q == "--quiet" => true, _ => return Err(Fail::new("BAD_OPTION", "`hand righthand` takes only --quiet, which shows the icon without the pane")) };
    if crate::screen::private() { return Err(Fail::new("PERSON_ONLY", "Right Hand lives on the person's own screen, not on the second one").next("start it without `hand screen --`")) }
    // the copy that stays when the plugin is updated: it is what the menu and the start of the computer call as well
    let me = tasks::refresh()?;
    let menu = entry();
    let path = me.display().to_string().replace('\\', "\\\\\\\\").replace('"', "\\\\\"").replace('`', "\\\\`").replace('$', "\\\\$").replace('%', "%%");
    std::fs::create_dir_all(menu.parent().unwrap_or(std::path::Path::new("/"))).map_err(tasks::unwritten(&menu))?;
    std::fs::write(&menu, format!("[Desktop Entry]\nType=Application\nName=Right Hand\nComment=Your assistant on this computer\nExec=\"{path}\" righthand\nIcon=user-available\nCategories=Utility;\nStartupWMClass=righthand\n"))
        .map_err(tasks::unwritten(&menu))?;
    let mut c = Command::new("/usr/bin/python3");
    c.args(["-I", "-c", WINDOW]).arg(&me).env("HAND_PANE_BEHIND", crate::glow::dir().join("pane-behind")).stdin(Stdio::null()).stdout(Stdio::piped());
    // why it ended, should it: the only thing it writes there
    let _ = std::fs::create_dir_all(crate::glow::dir());
    match std::fs::File::options().create(true).append(true).open(crate::glow::dir().join("righthand.err")) { Ok(f) => c.stderr(f), Err(_) => c.stderr(Stdio::null()) };
    if quiet { c.arg("--quiet"); }
    // of its own session: the end of a shell or of an agent's command is not its end
    unsafe { c.pre_exec(|| { libc::setsid(); Ok(()) }); }
    let mut p = c.spawn().map_err(|e| Fail::new("NO_WINDOW", "Right Hand needs /usr/bin/python3").found(e.to_string()))?;
    // it says READY once its icon is offered, or ends
    let mut said = [0u8; 64];
    let n = p.stdout.take().and_then(|mut o| o.read(&mut said).ok()).unwrap_or(0);
    match String::from_utf8_lossy(&said[..n]).trim() {
        "READY" => println!("OPENED Right Hand, process {}: its icon is in the notification area", p.id()),
        "THERE" => println!("OPENED Right Hand, which was running already"),
        _ => return Err(Fail::new("NO_WINDOW", "Right Hand could not start").next("it needs GTK 3 for Python: `sudo apt install python3-gi python3-gi-cairo gir1.2-gtk-3.0`")),
    }
    Ok(())
}
