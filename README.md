<img src="assets/logo.svg" alt="" width="96" align="right">

# glowhand

A Claude Code skill that lets an agent see and operate an Xfce/X11 desktop. A blue glow around the screen
shows when the agent is in control. One native program written in Rust; no Python or Rust needed to use it.

## Install
    claude plugin marketplace add japlie214-dot/glowhand
    claude plugin install glowhand@glowhand

Then ask your agent: *Show me what you can do.* It fills in an order in a made-up shop on your own computer (`hand demo`), and you can take the mouse,
change a number or write to it on the card while it works.

## What it does beyond clicking
- `hand shortcuts`: the desktop's or an app's keyboard shortcuts, in the form `hand key` takes. It lists what is
  published through accessibility, accelerator files and the desktop's settings; apps that publish nothing show nothing.
- You can follow it. What is used is scrolled into view and framed first, the pointer travels instead of jumping, text is
  typed where you can read it, and when you take the mouse it waits. The way, the spot on a button and the length of a press
  differ a little each time, as with a hand. The same on every screen; `hand pace quick` turns it off.
- `hand task add script.sh`: a saved task becomes a small app in the menu. Its window asks for this time's values, or takes a
  whole table (.xlsx, .ods or CSV) and does it row by row, with progress and a stop button. It goes on where it stopped, never does a row twice
  by itself, and writes what came of each row into a results table. It can run by itself at set times, on the second screen, so
  that it does not disturb you.
- `hand run --check ... -- script`: records each step, says whether the task worked, notifies (with a small chart only
  when a step failed or was unusually slow), and `hand report` builds an HTML page of the journey.
- **You can share one desk.** Take the mouse or type whenever you like: the agent waits where it is, a pointer of its own holds its place, and
  it goes on by itself once you have been still for a while, at the very letter where it stopped. Nothing of yours is typed over, not even when you write in
  the same document, and your window is in front again at the end.
- **Tell it something on the spot.** While you have the mouse, the card in the corner has a button: write "make it Thursday", and the agent stops and
  hears it before its next step. Only your own mouse and keyboard count there, not what another program types.
- **Correct it with your own hands.** Change a day or a number in the form it is filling in: it notices, leaves yours alone, and goes on with it.
- **It aims as a hand does.** A press lands somewhere on a thing, a little elsewhere each time, and never on what lies beside it. Where the spot
  matters it takes just that part: three quarters along a slider, the right end of a bar. It drags one thing onto another by their names, also
  into another window, and scrolls the list you mean.
- **It changes a word, not the whole text.** In a letter, a form or an editor it marks just the words that are to be other ones, looks at what is
  marked, and writes only those. The same way it copies a sentence out of a page or makes two words bold.
- **Ask it the day after.** "What did you do on my computer yesterday?" `hand diary` keeps every job on this computer only: when, the steps, the files
  and what became of them, and nothing that was typed. `hand diary off` ends it, `hand diary forget` empties it.
- **You see what it does**: a tag beside the pointer says it in words, and a card in the corner shows the job, the steps done, the one now and the
  next. When something did not work, it says why. The blue glow is on whenever the agent changes something on your screen, typing into a browser tab or a
  tmux pane included; a fast blink warns you first.
- **A film of the job**: at the end a card says what was done and how long it took, and one click keeps a film to send to somebody. It
  is tall, for a phone: above it goes near to where something happens, below stand the steps, and it hurries through the waits (`hand film --wide` for a
  large screen). Nothing is saved unless you ask; your own turns are not on it, password
  boxes are black, and windows that were not used are out of focus. Needs ffmpeg or GStreamer with x264; one picture with a panel for each step
  (`hand film --out job.png`) needs neither.
- **Esc twice stops everything**: the command, the script it belongs to and what that has started. Keys that were held are let go,
  and nothing is pressed again until the agent has asked for control anew, which a script cannot do by itself right away.
- **It can ask you on the screen**, so that you need not go back to the chat: a small form with up to four answers to choose from,
  one or several, and a field for your own words that works as in any app (`hand ask --text "Where?" --choice "The harbour=Quiet"
  --choice "The hill"`, with `--many` for boxes to tick, or `--write` for the field alone). Up to six come one after the other.
  Drag it where you like, pull it larger at its edges, or fold it to a bar while you look at something: the next one comes where you put this one. Before it presses something, a smaller one beside the button says what
  that is, in its own words and in the agent's, with Yes and No (`hand click ... --ask "Send this to Ann?"`); if the button
  looks different after your answer, it is not pressed.
  Only your own mouse and keyboard can answer, not a program. It waits 2 minutes, or 5 when you have not touched them for a while.
  Esc closes it, and no answer means no. What comes through a remote
  desktop counts as a program's, so answer in the chat then.
- **It can show you where**: circles, boxes and arrows on your live screen, with a few words and a number for each step (`hand draw --id ID --mark
  "Export=First this" --mark "Send=Then this"`). You click right through them, they move along with the window and the page, and each goes when you
  have pressed it; Esc takes all away.
- Typing stops when the text cursor goes to another field on the way, because you clicked or the app moved it, so that nothing
  ends up in the wrong place. The parts of a date, which go on by themselves, are filled as usual.
- Screenshots have the boxes for passwords and card numbers blacked out, also when a password is shown, wherever the app
  reports its controls. The window of a password manager is black as a whole. A window that reports none (some Electron apps, Firefox as a Snap) is in the picture as you see it.
- A point the agent read off a screenshot is pressed only while that spot still shows the same: if the page has scrolled or a
  dialog has come meanwhile, it has to look again.
- `hand sound` lists which apps play sound, and `hand sound --record 30 --app firefox` writes just that app's sound to a file, for
  a program that can hear. It never records the microphone, not even when the app stops halfway.
- `hand page`: a tab as Markdown, also one in the background. Crossed-out prices are marked, and so are words in the page that
  you cannot see, so a page cannot whisper to the agent.
- `hand page https://example.org`: reads an address in the shared browser, but in no tab: nothing on your screen changes, no
  sound, and a file is told of, not saved. `--changes` tells only what is new on it since the last time, or
  waits until something is. Time that has only passed ("3 minutes ago") is no change, in any language.
- `hand page --into Search --type "words" --keys enter`: types into a tab of the shared browser through DevTools,
  or of Firefox through WebDriver BiDi, without the pointer or keyboard. It types first, then presses the keys. It
  reads each field back, rich editors too (ProseMirror, CodeMirror, Quill, Lexical, Monaco); Google Docs takes the text
  but draws it itself, so check it with `shot`. `--into editor` finds an editor by its placeholder, and `--nth N`
  picks one of several. It refuses password, card-number and one-time-code fields.
- Typing and shortcuts work in every keyboard layout you have set up, up to four, Japanese or Russian included.
- `hand text` reads light and dark themes alike, greyed-out labels and selected file names included.
- `hand look` lists everything that can be clicked in any window, also in apps that report nothing, from the picture alone:
  icons get a number, can be given a name, and are found again by their look.
- `hand fill "Name=Ann" "Subscribe=on"` fills a whole form in one command, web pages and apps that report
  nothing included, and says what each field holds afterwards.
- When an app is too busy to answer after a key or a click, it says so instead of "nothing happened", and `hand wait` waits until it answers.
- `hand wait --notification "finished"` waits until an app tells the desktop something with that word.
- `hand scroll --to "Part 117"` goes to a line of a long list, also one that loads more as it is scrolled.
- After ctrl+c it says what was copied, and after ctrl+s which file was written. So the agent sees the beginning of what it
  copies; what a password manager marks as secret is left out.

## Right Hand: your assistant in the notification area
`hand righthand` opens it, and from then on it is there when the computer starts, as an icon only (its menu switches that off, and your choice stays).

- **The icon** shows by its shape and colour whether it rests, works, waits for you, is done or got stuck. A click opens or closes a small pane to talk in.
- **It asks before it changes something.** Looking changes nothing, so for that it does not ask. Only your own mouse can answer: a click that comes from a program, this one included, does nothing. The menu has two
  freer ways, which only your own mouse can choose too.
- **Your turn** makes it stop where it is, and **Go on** has it look first at what you did. **Stop** ends the job; what you sent meanwhile and it had not read yet is back in the box. With the pane closed it works on.
- **Stay with me** is there after a job. Work on what it left, as long as you like, with a thin green line round the screen: nothing is watched and nothing is spent meanwhile. Press **Go on**, or write what
  should happen next, and it hears what is different ("the title: 'Sunday' -> 'Friday'; the page about honey is gone; talk.pptx was saved again") and does the rest the same way. You see what it hears. For that glowhand
  keeps how the job's windows and files stood, in the memory of this computer, never a password; **Let go** forgets it.
- **It sees what you see.** With each message goes a picture of your screen, without the pane, and passwords painted over ("Send my screen" switches that off). Ctrl+V or Alt+V adds a picture
  from the clipboard. Choose words in the conversation with the mouse, and **Reply** answers just those.
- **It keeps out of the way.** While its hands are on your screen the pane is gone, and it is back when they let go or when it has a question. It opens where you dragged it, and its edges make
  it larger or smaller.
- **How full the conversation is** stands above the box to write in; a click on it tells what fills it, and **Compact** makes it shorter (`/compact the budget above all` says what matters most).
- **Nothing you write is lost**: what is not sent yet is still there after a restart, files dropped on the pane are named in your message, and **Earlier messages** shows what was said long ago.
- It is Claude Code, signed in as you are, with these hands and little else: no skills, no planning, no plugins, so that it starts quickly and stays light. The menu lets in those of your
  plugins that you want (a memory, say). It needs the command `claude`. It begins with Sonnet 5.6 at low effort. Another model takes the same conversation over; a long one (more than 100,000
  tokens) is made shorter first. After 15 quiet minutes it leaves the memory, and comes back when you write. It works in your home folder.
- What it should know about you and your computer is in `~/.config/glowhand/righthand.md`, yours to edit (menu: Its instructions).

It needs GTK 3 for Python, which Ubuntu's Xfce has (`python3-gi`, `python3-gi-cairo`). Other agents use glowhand as before, by the two ways below.

## Two skills
- **glowhand**: the agent operates the desktop itself, look-act-check, through the MCP `exec` tool by default.
- **glowhand-automate**: the agent writes and tests a script that does a repeated task without it
  (`skills/glowhand-automate/example.sh`).

## Two ways to use it
Both are the same program with the same guards.

- **Command line** (the skill): lightest on context, and easy to script.
- **MCP server** (`glowhand mcp`, stdio): for any MCP client, and screenshots come back as pictures. It has three
  tools: `help`, `more` for the next page of a long output, which is never cut, and `exec`, which works like a coding agent's shell: a bash command with `hand` on its PATH, a timeout,
  background runs, a working directory that carries over. The model writes its own loops and filters, so only the
  result it prints costs tokens. The plugin registers it; by hand:

      claude mcp add hand -- /path/to/skills/glowhand/bin/hand mcp

  Cancelling a call, or stopping the server, stops its commands, background ones included. Apps opened with
  `hand launch` stay open.

  **`exec` runs any command your user can**, not only `hand`. A client that may call it has a shell on your
  machine, and rules written for that client's own shell tool do not apply to it: allow it as you would a shell.

## Working in parallel
`hand screen -- COMMAND` runs on a second, invisible screen with the same programs, files and settings as yours, so
you and the agent can both type and click. A program already open on one screen may refuse to open on the other.
Needs `xvfb dbus-x11`. `hand screen view` opens a window on your screen that shows it live (view only).

## A shared browser
`hand browser` opens a Chromium-based browser (the first of Helium, Chromium, Chrome, Brave, Edge or Vivaldi, or what
`~/.config/glowhand/browser` names) with a profile that you and the agent share. On first use it copies your existing
profile of that browser and adds a menu entry of your own, so that its icon opens the shared profile too.

`hand browser ADDRESS` opens an address as you would: it clicks the link to it when the page in front has one, else it types it
into the address bar, always in a tab of its own. `hand page --check` tells whether sites can see that a program drives the
browser; it reads that in the browser itself and asks no site.

**It listens on DevTools port 9222**, so any program of your user can control it and everything it is signed in to,
and its cookies use Chromium's basic password store. Use another browser for accounts that must be kept apart.
`hand browser --unshare` puts the menu back.

**Firefox** can be read and typed in too: `hand firefox URL` opens your own Firefox with WebDriver BiDi on port 9223
(close Firefox first; it works as a Snap). While it runs that way, any program of your user can control it, and **every site
it opens is told it is automated** (`navigator.webdriver` is true, even while you browse yourself), so some sites may
block or challenge it. Restarting Firefox normally ends both. The shared Chromium browser does not do this: started
with glowhand's options, it reports `navigator.webdriver` false, so it is the one to browse in day to day. `hand page` uses port 9223 when the shared Chromium is not open. Firefox's own controls (menus,
tabs) stay out of reach of `tree` when it is a Snap, as AppArmor blocks accessibility there.

## Requirements
- Xfce on X11 (not Wayland)
- x86_64, glibc 2.39 or newer (Ubuntu 24.04 and later)

## Show it once, get a script
Say "watch me do this" and do the task once. A red label shows what was understood; click it when you are done.

![Recording a task, then the drafted script doing it with other text](assets/record.gif)

You get a script that finds controls by name and waits for each window, not a replay of mouse positions. What you type is
never kept: it becomes the script's arguments. Passwords stay with you, and anything that sends, deletes or buys
asks first. Recordings stay on this computer (`hand record forget all` deletes them).

## Optional: reading text off the screen
`hand text` reads canvases, pictures and apps without accessibility, on your machine only, with
`sudo apt install tesseract-ocr` (add `tesseract-ocr-ind`, `-deu` and so on for other languages, then `--lang ind`).
Everything else works without it.

## Recommended: turn accessibility on
glowhand works without it, using screenshots and clicks. With it on, the agent can read a window's
buttons and text directly, which is faster and more accurate.

1. Settings > Accessibility > **Enable assistive technologies**
2. `gsettings set org.gnome.desktop.interface toolkit-accessibility true`
3. Log out and back in (apps that are already open do not pick it up)

## Build
    RUSTFLAGS="--remap-path-prefix=$HOME=/build" cargo build --release --manifest-path rust/Cargo.toml   # keeps your home path out of it
    cp rust/target/release/hand skills/glowhand/bin/hand-$(uname -m)

## Test
    tests/virtual.sh
    cargo test --release --manifest-path rust/Cargo.toml
Runs on a private invisible screen with its own D-Bus session, so your screen, pointer and clipboard are not
touched. Needs `xvfb dbus-x11 xfwm4 xfce4-panel xdotool xclip`. The parts of the suite run several at a
time and take about 100 s; those for apps you do not have (Mousepad, Thunar, Firefox, a Chromium browser) are skipped.
`run.sh`, `more.sh` and `runs.sh` can also run alone on your real screen: leave the keyboard and mouse alone while they do.

## Safety
This gives an agent control of your real desktop. The glow is a notice, not a lock: your keyboard and
mouse still work. Actions are logged, without typed text, to `~/.local/state/glowhand/actions.log`.
