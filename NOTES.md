# glowhand: summary and to-do (at 0.17.0)

## Summary

glowhand (`hand`) lets an agent see and operate an Xfce/X11 desktop. It ships as a Claude Code plugin.

| Version | What it added |
|---|---|
| 0.5.x | Fixes for cancel, kill and screenshots over MCP; apps open at their menu scaling; blinking warning that waits while you are busy |
| 0.7.0 | Marks and notes on screenshots, typing into tmux, reading Chromium pages, action caption, whole-clipboard paste, honest `doctor` |
| 0.8.0 | A private second screen and a browser with its own profile |
| 0.9.0 | The second screen uses your apps and settings; one shared browser profile, set up on first use |
| 0.10.0 | `page` reads as Markdown and only from the same screen's browser; browser controls visible to `tree` |
| 0.11.0 | Fix for a GTK 3 crash; `wait` says where the screen changed; a busy screen names its holder |
| 0.12.0 | `screen view` shows the second screen live; `click`, `press`, `key` and `type` say what they did; stop-and-ask rule; tests with a real browser and Mousepad; logo |
| 0.13.0 | `text` reads the screen with Tesseract; the best of ClaudeLinus and conux brought over (listed below) |
| 0.14.0 | `record`: the user does a task once, and it becomes a script; clicks by name twice as fast |
| 0.15.0 | `page --into --type --keys` types into a browser tab in the background, through DevTools (from conux `devtools.rs`) |
| 0.16.0 | A ripple where each click lands; the glow is on for anything that changes the screen; it fades out with a countdown instead of blinking |
| 0.17.0 | `type` and `key` work while the second keyboard layout is on |

Last checks for 0.17.0: 41 unit tests and 226 suite checks passed (nine parts side by side, about 70 s).

## To do

Ideas:
- [ ] Layouts 3 and 4 by their own keys. The core keyboard mapping does not say where their keys are, so `type` puts
      everything that is not the same in layouts 1 and 2 on borrowed keys there. Reading the XKB map would fix it.

Verified on the real desktop since 0.14.0:
- [x] Shutting the computer down: `launch -- xfce4-session-logout`, then `click --match "Shut Down"` (2026-12-19).
- [x] `page --into --type --keys` in the shared Helium browser, on a local test form (2026-12-24): typed, read back,
      submitted, the password box refused, the focus and pointer left alone.
- [x] The click ripple and the fading cool-down with its countdown, seen by the owner on the real desktop (2026-12-24).
      Reading the real screen gives the picture without the compositor's overlays, so only eyes can check them there.

Not verified:
- [ ] `page --type` on big web editors (Google Docs, chat boxes built on canvas). Editable text that is not a plain
      field is not read back.
- [ ] Typing in the second layout on the real desktop (only `us` is set up here; tested with `us,ru` on private screens).
- [ ] `record` on the real desktop with a real person. So far only a pretend one, on private screens.
- [ ] Snap-packaged browsers with the shared profile (none installed here; needs `sudo snap install chromium`).
- [ ] Super+. and the copy notice (set up outside this project) after a reboot. Both are in the saved settings and
      autostart, but the computer has not been restarted since.
- [ ] `text` in languages other than English, and on dark themes.
- [ ] Finding the session from a real cron job or MCP client (with an empty environment `hand doctor` does find the real one).

## How background typing works (0.15.0)

`page.rs` opens a DevTools websocket to the tab and turns on focus emulation, so the page behaves as focused while its
window is not. `--into` finds the one shown text field with that name (whole name first, then part of it, the names
`page` lists under CONTROLS) and focuses it in the page. `--type` uses `Input.insertText`, which types as an input
method does, then reads the field back for up to 1 s. A selection is replaced, counted in UTF-16 units as the page
counts. `--keys` sends `Input.dispatchKeyEvent`. Symbols that depend on the layout are refused: type those with --type.
Password, card-number and one-time-code fields are refused, judged by `type=password` and the `autocomplete` value.
The checks that the port is this user's and the browser is on this screen are the same as for reading.
It takes the glow all the same (since 0.16.0): the tab may be the one the person is typing in.

## Keyboard layouts (0.17.0)

The core keyboard mapping lists layout 1 in columns 0 and 1 and layout 2 in columns 2 and 3, and repeats there a key
that is the same in both (Return, Shift, digits). `x.rs` reads the layout in use from the state mask and looks each
character up in its columns. A character the layout lacks goes on a borrowed spare key, as before, and a borrowed key
types the same in every layout. Shortcuts (`key` with Ctrl, Alt or Super) take the key in the layout in use, or else
its place on layout 1, as a person presses ctrl+c on a Cyrillic layout. A lone key that is only on layout 1 is
refused: pressed, it would type that layout's character instead. The layout is never switched. If it changes while
typing, typing stops, as for a key pressed midway. Tests switch layouts with `XkbLockGroup` (tests/layout.py), as a
layout switcher does: `xdotool key ISO_Next_Group` did not switch it on the private screen.

## The glow (0.16.0)

Blue means "hands off": it is on whenever an agent changes something on the person's screen, by keyboard, pointer,
DevTools or tmux. Reading and the second screen leave it off. Three looks, so each says something different:
- **Warm-up**: a fast blink (400 ms) with "An agent is about to use this computer", 2 s or up to 15 s while someone
  is using the computer.
- **In control**: solid, the caption saying what is being done.
- **Cool-down**: the 5 s after the last action. Solid, fading from full to a fifth through `_NET_WM_WINDOW_OPACITY`,
  with "Done: yours again in N s". xfwm4's compositor honours that property on the glow's override-redirect windows.
- **Ripple**: a ring grows and fades for 450 ms where a click landed. The glow process draws it: `click` leaves the
  point in `ripple`. Without a compositor there is none, as it would be a solid square. Screenshots and the change
  check leave it out, as they do the glow, being titled the same.

## How the recorder works (0.14.0)

`record.rs` watches, `draft.rs` writes the script. From conux come the goal, notes, cancelling, the time limit, windows
left out, and the warning that captured text is data. conux itself took snapshots and left the steps to a model; here
each click and key is seen (X RECORD) and given the name of the control under it.

- **Looks before the press.** A button can close its own window, and a file manager highlights what is pressed. So the
  control tree and a small picture around the pointer are kept fresh while the pointer rests.
- **Typed text is never stored**, nor its length. A run of typing is one step and becomes an argument. Password fields
  and private windows (password managers, sign-in prompts) are handed to the person. Claude's windows are skipped.
- **Order of handles:** name with kind of control, kind alone, words read by Tesseract, a bare point (marked weak).
- **Panel and menus of the desktop** are not replayed: the app they led to is opened directly.
- **GTK drops a click on a menu item within 500 ms of the menu opening.** `click` now waits that out. Found because
  silenced replays failed and loud ones did not.

Limits: English only for words read off pictures; apps without accessibility fall back to words or points; a drag is
replayed by distance; text typed with an input method (Chinese, Japanese) is seen as plain typing; a file opened from the
app's command line is not part of the draft; 30 minutes at most (`--minutes` up to 120).
Names of windows and controls are kept in the recording, and a window title can hold a file name or a page title.

Tests switch off network browsing on their private screens. Otherwise file windows start `wsdd`, which AppArmor lets only
root stop, so it outlives the test.

## What came from the older projects

glowhand succeeds ClaudeLinus (Python) and conux (Rust). Ten Haiku agents compared them with it. Both are the owner's
own, so code may be copied. Brought over in 0.13.0:

| What | From |
|---|---|
| `text`: grouping Tesseract's words into lines | conux `ocr.rs` |
| The desktop is found when started without DISPLAY | ClaudeLinus `session_env.py` |
| `launch` by menu name, and `apps` | ClaudeLinus `apps.py` |
| The pointer is checked once more just before a press; a click stops if the mouse was moved or a window came up | conux `agent_seat.rs` |
| A note when a shortcut belongs to the desktop, so the app never sees it | conux `agent_seat.rs` |
| Typing stops when a key is held or the layout changes midway | conux `x11_display.rs` |
| Drag steps 30 ms apart, as measured there with GTK | conux `pointer_path.rs` |
| Cut text in `tree --compact` ends in an ellipsis | conux `tree_encoding.rs` |
| Frozen apps hold up reading another window for 5 s at most | conux `atspi_tree.rs` |
| `shot --pointer` | conux `screenshot.rs` |
| `unmaximize`, `fullscreen`, back and forward buttons, drag with another button, `--title` by app, workspace in `windows` | ClaudeLinus `windows.py`, `input.py` |
| `help` marked as only reading over MCP | ClaudeLinus `mcp_server.py` |

Left out on purpose:
- **A second pointer on the same screen** (conux). Its own notes say window managers then move the person's focus, so it
  refuses clicks while one runs. The second screen does this job.
- **Chains of screenshot and input programs** for other desktops, root installers, and settings changed for good.
- **RapidOCR** (conux's other text engine): needs Python and onnxruntime.
