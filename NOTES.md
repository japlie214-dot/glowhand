# glowhand: summary and to-do (at 0.28.0)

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
| 0.18.0 | Firefox through WebDriver BiDi (`hand firefox`); rich web editors and Google Docs; layouts 3 and 4; `text` reads dark themes and selections |
| 0.18.1 | Letter keys reach a page as its shortcuts (`k` plays a YouTube video); `hand firefox` warns that sites see Firefox as automated |
| 0.18.2 | A recorded click found by words read off the screen falls back to its point (icons read as made-up words) |
| 0.18.3 | A click waits up to 8 s for a notification over its spot to close; the recorder keeps every click when the computer is busy, and a late-reported click on a menu is named by that menu |
| 0.18.4 | Varied tests (GTK3, GTK4, Tk, xedit; random theme, scale, screen, keyboard, text); GTK4 buttons by name; small text on dark Tk read; recorder names menu clicks right and files closings after their click on a busy computer |
| 0.19.0 | `look`: everything clickable in any app as one numbered list, from its controls, the picture and the words; `click --seen`; icons keep the names they are given; `fill` a form in one call; `notes` on an app; `wait --text` in apps that report nothing; buttons without a name are listed; STUCK notice; `begin` lists what is on the screen; fields and switches go by the label beside them; a row by its first line; `scroll --to WORDS`; recorded icons are found by their looks (`--like`); reading no longer chokes a busy computer; typing waits for editors that open slowly; empty cells of a sheet are one `grid`; `fill` in web pages and from the picture alone, every kind of field; `scroll --to` reads while it scrolls on, also in lists that load more, and jumps through sorted ones; says what a copy copied and which file a save wrote; `--pic X,Y`, a point as it is on the last picture; windows that do not say their process are no longer taken for one app; a command read through a pipe no longer hangs |
| 0.19.1 | `scroll --to` jumps in windows with a side bar too: only the part of the window that moved counts as the list |
| 0.20.0 | BUSY instead of NO_CHANGE while an app, or the page in a browser with a DevTools port, does not answer after an input, and `wait` calls only what answers settled; `wait --notification`; `fill` without `--field` before each, and an error that names the option a bare word was meant for; a killed `page` no longer leaves Firefox held; the build keeps the home path out of the program |
| 0.21.0 | `page` reads tabs in the background and pages that are still opening; marks crossed-out prices and words that are not on the screen; keeps the columns of tables, the language of code and links that are only an icon; names error pages, empty pages and checks for robots; a page cannot pretend to be glowhand. `wait` says when an app cannot be asked |
| 0.22.0 | Work that can be followed, on every screen: what is used is scrolled into view and framed, the pointer travels, text is typed, and the person's hand on the mouse stops it (`hand pace`); saved tasks as small apps with a window, a menu entry and whole tables (`hand task`); `click --hold --until`; clicks by name land right in GTK 4 windows with padding |
| 0.22.1 | Everything that is used is framed, also what is only seen on the picture, typed into or pressed with a key; `press`, `set` and `fill` find what is scrolled out of view in GTK 3 windows |
| 0.22.2 | Password boxes and card number fields are known by what they are and refused everywhere; a list in a form is only clicked inside, tells what it offers and is closed again; `hand run --limit` says that it was the limit |
| 0.23.0 | The pointer goes in a slight bow, presses a button near its middle and holds it as a hand does, a little different each time; `hand browser ADDRESS` clicks the link on the page in front or types the address, in a tab of its own; `page --check` tells whether sites can see that a program drives the browser |
| 0.23.1 | Long names and texts are never cut without a word: a … marks it, `--full` shows them whole, searches and `wait` go through all of them, and a name can be given back as it is shown |
| 0.24.0 | `hand page ADDRESS` reads an address out of sight, `--changes` tells what is new on it, `--numbered` counts its lines; saved tasks take .xlsx and .ods tables; `wait` no longer waits for a text cursor that fades; the guide begins with what is needed most |
| 0.25.0 | Saved tasks run by themselves at set times (`hand task at`, or a button in their window), on the second screen; tasks that need no screen do several rows at a time; `page --changes` leaves out time that only passed and can wait for news (`--timeout`), `--match` counts only some lines; a control in a closed menu or out of sight is told as such |
| 0.26.0 | Esc twice stops everything; password and card boxes are black in pictures and unread in texts; a point from a picture is pressed only while that spot shows the same; `hand sound` writes what an app plays to a file, never the microphone |
| 0.27.0 | The agent can ask yes or no on the screen, beside what it wants to press (`click --ask`, `hand ask`), and only the person's own mouse can say yes; typing stops when the text cursor goes to another field on the way; paste no longer loses what was copied before on a busy computer |
| 0.27.1 | A question on the screen can have up to four answers to choose from, one or several, and a last row for a short one of the person's own (`hand ask --choice`, `--many`); its text is larger; it waits 2 minutes, or 5 when they are away |
| 0.28.0 | Working side by side: the agent gives way when the person takes the mouse or the keyboard, goes on where it was, keeps what they changed, and hears what they write on its card; the card shows the whole job, and at its end keeps a film or a picture of it, only when asked; a diary answers "what did you do yesterday?"; `hand draw` puts circles, boxes and arrows on the live screen to show where to press; `hand demo`; fewer wrong presses when a page shifts, hangs or a window jumps in; the window of a password manager is black in pictures |
| 0.29.0 | Right Hand: the person's own assistant in the notification area, with a small pane to talk in. What the person writes in the very field that the agent is about to fill in stays (0.28.0 waited, and then wrote over it). Menus that belong to no window (a right click, an icon) are read by their own items; `--button right` works, as glowhand's own advice said it would |
| 0.30.0 | Right Hand keeps up with long answers and starts with its own few tools. With each message goes a picture of the screen (can be switched off); it takes pasted pictures and replies to chosen words, shows how full the conversation is, and steps aside while its hands work. After the person's turn the agent hears what they did. What they do while the glow goes out holds nobody up |
| 0.31.0 | Agents write with real keystrokes, never by pasting, however long the text is. No word written to Right Hand is lost: Stop gives back what had not been read (until now it went on with that), and what is not sent yet outlives a restart. Earlier messages can be opened, files dropped on the pane, and a turn in which nothing is heard says so. A command sent to a terminal comes back with what it wrote |
| 0.32.0 | Precision, in every action. `edit` puts other words in the place of some and leaves the rest of the text alone, `select` marks exact words and reads back what is marked, also in a text that is only to be read; `fill`, and `type` over a text that is marked as a whole, write only what differs. Every thing is pressed at a slightly different spot each time, no longer in its very middle, or with `--spot 90%,50%` at just that part. Both ends of a drag and what is scrolled can be named |
| 0.32.1 | Nothing is typed while a menu is open. Right Hand no longer asks when it only looks. `edit` and `fill` say in words what was put in and taken out. The recorder keeps whole names on a screen at double size. |
| 0.33.0 | "Stay with me" in Right Hand: after a job the person works on what it left, and when they say go on, the agent hears in words what is different in its windows and files, and does the rest the same way. |
| 0.33.1 | What Right Hand could not compare after the person's turn is told to them in words meant for them. |
| 0.33.2 | An agent that is stopped, or goes away, gives the screen back at once: the glow does not stay for minutes. |
| 0.34.0 | Agents ask on the screen instead of in the chat, up to six questions in one go. Your own words go into a real text field, and the card can be dragged, resized and folded. The glow no longer stays blue after a drawing that was given up. |

Last checks for 0.18.0: 45 unit tests and 244 suite checks passed (ten parts side by side, about 80 s). "and another by the draft"
(record3) failed once in two full runs under load and passed alone: reading the screen is two passes now, so slower.

## To do

Ideas:
- [ ] `hand draw`: a point given as x,y does not notice a page that is rolled with the keys; and it was not tried with several monitors.
- [ ] Staying with the person is for Right Hand only so far. An agent elsewhere could ask for the same (`stay.rs` knows nothing of the pane): it would need a way to be woken.
- [ ] Staying: a window that does not say which program it belongs to (Tk) shows a file that is not known, unless its title has the whole path; what is not saved and out of sight in an app that tells no words is not seen.
- [ ] `hand demo`: its step "Open the demo shop" is marked as not done, though it was.
- [ ] Recorder on a busy computer: the file manager did not say in time what was double-clicked, and the name was read off the picture ("words.tx!",
      marked weak). Asking once more after the click would have helped (`tests/record2.sh`, once in four runs, with the whole suite beside it).
- [ ] `page ADDRESS` in Firefox: it has no tabs out of sight, so it is refused there (`NO_HIDDEN_TAB`). Low priority (the user, 26 Dec 2026).
- [ ] A task by the clock that reads web pages needs the shared browser to be open: when it is closed, the run fails and says so.
- [ ] A task that starts Mousepad on the second screen and leaves text in it unsaved: Mousepad keeps it and offers it to the person at
      its next start, as both use the same home. The guide says to close what was opened.
- [ ] Once in a full run a paste went into a box named "Card number": at that moment no field had told that it has the focus. Not seen
      again in 1,300 tries on a busy computer (25 Dec 2026). `type` and `paste` look up to three times now, tested with an app that gives
      the focus 120 and 220 ms late (`hidden.sh`); whether that is what happened is not known.
- [ ] A GTK 4 window that opened right after Mousepad was asked to close reported no controls for more than 10 s, and an app without
      a name stood among those that do (seen once on the real screen on 25 Dec 2026). Not seen again in 175 tries on three test screens
      (26 Dec 2026: the slowest told its controls after 1.4 s).

- [ ] Password boxes on a picture of an app that reports no controls stay visible. They could be known by their row of dots, but not once
      the password is shown.
- [ ] The second screen has no sound of its own, so `hand sound` cannot hear what plays there.
- [ ] Esc twice does not stop what runs on the second screen: no glow is on, and nobody's hands are in the way.

Decided against:
- The busy check for a page in Firefox: it would open a remote session for each key, which sites can notice.
- Hearing apps that draw their own messages: the error of `wait --notification` says to look with `windows` and `shot`. Sandboxed apps
  are heard: a message through the desktop portal was tried on 25 Dec 2026.

Done in 0.34.0:
- [x] Questions on the screen: `ask` takes up to six in one go, each `--text` with its choices, shown one after the other. An agent had read the guide and asked in its own form in the chat all the same, the last time 27
      minutes after its only `begin`. So the rule stands in the guide, in what `begin` prints, and in the description of the tool `exec`, which it has before it at every step.
- [x] The field for their own words could only be written in at its end: no arrows, no click into the text, one line, 200 characters. `field.rs` is a field as in any app (cursor, marking, words, lines, undo, copy),
      with Pango to say where each letter stands. It takes 2,000 characters.
- [x] `ask --write`: a question without choices. `ask` wanted two at least, so an agent that needed ten facts made up "I'll answer in chat" and asked for all of them in one line.
- [x] A key pressed right after ctrl+v in the field was lost: reading the clipboard threw away what else arrived. It has a connection of its own there.
- [x] The card of a question can be dragged, pulled wider and taller, and folded to a bar; place and width are kept (`question/place` in the data folder) for the next one that does not belong beside a button.
- [x] The glow stayed blue while the person moved, after a drawing they had been asked to follow. `draw --wait` without `--timeout` was killed by its own limit after 90 s, though the drawing stays 120 s, and the killed
      command left the note `asking` behind, with which their moves count as an answer. Such notes (`glow::note`) now count only while their writer is alive, and the limit is made in one place (`time_limit`).
- [x] A question for a password, card number or one-time code is refused (`SECRET_ASKED`); about one it can be asked with choices, and then without the field. What is a secret by its name is decided in one place (`fill::names_secret`), for fields, questions, saved tasks and recordings; a code is told by how it is described (sent, SMS, 2FA, login), as its names cannot be listed.
- [ ] No input method (ibus, fcitx) in this field: Japanese can be pasted, not composed.
- [ ] Not shown yet that the three places are enough after a long time: in a short trial (Sonnet 5.6, 31 Dec 2026) the guide of 0.33.2 was enough as well.

Done in 0.33.2:
- [x] An agent that is stopped gives the screen back at once. `begin` holds the glow for 180 s, and a stopped agent never says `end`. The state folder now names whose hands acted last (`by`: the number of the
      MCP server, given to commands as `HAND_BY`), and `glow::let_go` ends that hold when the call is cancelled, when the server is gone (`__reap`), and when a turn of Right Hand is over or stopped (`__let_go`).
      The real Claude Code cancels a running call when it is interrupted (tried on 31 Dec 2026).
- [ ] Another agent than Right Hand that is stopped while no command of its runs: nothing reaches glowhand then, and the glow stays for up to 180 s. Esc twice ends it.

Done in 0.33.1:
- [x] What the pane says when something could not be compared after "Your turn" is meant for the person: "it is told to look there", where the agent hears "look at it yourself". When nothing kept is left, the pane says that too.

Done in 0.33.0:
- [x] Stay with me (`stay.rs`, Right Hand): after each job of its own hands, with `begin` or without, the words of its windows, a picture of each and copies of their files are kept in `$XDG_RUNTIME_DIR/glowhand/stay`
      (24 MB a file, 64 MB in all). "Go on" compares: fields and lists in words, text files line by line, of other files the agent gets the copy to compare, of an app without words the two pictures. Who did it is
      not known, and the words do not claim it; what could not be compared is told as not known (`NOT_KNOWN`), never as unchanged. "Your turn" in the middle of a job tells the same way. A file that was changed while its window looks as before: the agent is told to open it anew first; with
      the real Claude, WordCraft wrote over such a change once before that was there (`stay.sh`, `stay_web.sh`, `stay_pane.sh`).
- [x] `MENU_OPEN` says which command to send again.

Done in 0.32.1:
- [x] `type` and `edit` with a menu open are refused (`MENU_OPEN`, `X::open_menu`): the letters chose something in the menu. A box to search in that stands in the menu itself is still written in, by its
      place (`open_menu.sh`, GTK 3 and 4; an app that tells no controls is refused as well).
- [x] Right Hand asks only before something is changed: a line for the shell that does nothing but look goes through (`only_looks` in `righthand.py`). It names what is known to look; all else is asked
      about, so a new option asks until it is put on the list. `looks.py` has the lines that must not get through; 35,000 more, made by chance, were run in bash with stand-ins, and none did more than look.
- [x] What `edit` and `fill` say of a change is in words: `"Dear" taken out`, `" and wax" put in` (it was `-"Dear"`).
- [x] The recorder on a screen at double size kept "Water" of "Water plants". It takes a larger picture round a click now and reads the middle first; all of it only when something is drawn beside the words that were found, so
      no size of screen has to be known, and a small one takes no longer (`record5.sh`).

Done in 0.32.0:
- [x] A press lands somewhere on a thing (`follow::spot_in`): spread like a hand's, up to a third of its size from the middle, on nothing else that lies in it. It holds for every way of naming one: controls, `--seen`,
      `--ocr`, `--like`, cells, links, the fields of `fill`. Before, only buttons and menu items varied, by a dot or two. Leaned to one side where the rest of a thing does something else: a field that holds text is
      pressed towards its end, a number field away from its arrows. A slider is pressed in its middle, as where it is pressed is its value. `--spot` asks for an exact part, and then no other will do.
      What is dragged is held in its middle, so that it lies where it is dropped.
      It brought an older fault to light: GTK 4 can count a margin twice (gnome-calculator: every key told 12 dots too far right and down), which the middle had hidden. `places.rs` looks the other way as well
      now, and where the picture does not settle a place, presses keep 14 dots from the rim.
- [x] Words by themselves (`edit.rs`): `select` clicks before the first letter (`atspi_text_get_character_extents`) and goes on with Shift, or drags over what is only to be read, and nothing is typed until the app says
      that just this is marked. An app that tells no text (Tk): the words are read off the picture, marked with the mouse, and compared with what the desktop holds as marked (the PRIMARY selection, not the clipboard).
      `edit`, `fill` and `type` over a whole that is marked write only the words that differ (longest common row of words), when at least half stays.
      Limits: by the picture there is no `--before`, `--after`, `--from`; words that go on in the next paragraph of a web editor cannot be marked in one go; in Google Docs it was not tried.

Done in 0.31.0:
- [x] What the person sends while the agent works waits in Claude Code until it comes to that, also after an interruption: so Stop did not stop, it went on with the next message.
      `cancel_async_message` (Claude Code's own, by the `uuid` a message was sent under; tried with 2.1.358) takes it back first, and it stands in the text box again (`Agent.stop`, `give_back`).
      What Claude Code answers is recorded (`tests/real_claude.py`, `real_claude.jsonl`), and the fake one of the tests answers from that: record it anew for a new version.
- [x] What is written and not sent outlives a restart (`righthand.unsent`, for the person's eyes only, removed when the box is empty).
- [x] A turn in which nothing is heard for 90 s, and no tool runs, says so; one that does not answer Stop within 6 s is ended, and the next message goes on with the same conversation.
- [x] A screen that could not be looked through for passwords in time went along with a message all the same, with a note that only the agent saw. Now the message goes without it, and the pane says so.
      `shot --without` refuses a window that is not there.
- [x] Terminals in tmux (`term.rs`): `send` waits for the prompt of a shell that is still starting, and after Enter says what the command wrote and whether it is over. Whether a shell is at its
      prompt is read from `/proc` (its process group is in front of the terminal), not guessed by time. How far a pane was read is kept as numbers, never its text. When tmux has dropped lines and
      they repeat, some are shown twice rather than new ones not at all. A line that just fills the width runs into the next one, as tmux takes it for wrapped.
- [x] `tests/virtual.sh --changed`: only the parts that try what differs, by the table in `tests/parts`. A part that fails is tried again by itself. The whole suite is for a release.
- [x] Words are typed, never pasted (`tests/keys.sh` counts both): `type` took 900 characters and no indented lines, `fill` 200, and only `paste` took a file, so agents pasted. Now `type` takes any length and `--file`,
      and `paste` types what is no table and has at most 10,000 characters (`--keys ctrl+v` pastes all the same). In a page in the background each letter is a key as well. Still pasted, and said so: several
      lines into something that is not known to take them, such as a terminal, where a line break would send.
- [x] A space is held down until it stands in the field (150 ms at most). A button takes a space when it is let go; one that has opened under it meanwhile gets no release, and stays unpressed.
      A GTK button takes it when it goes down already: there the check of the window before each letter has to do.
- [x] A message to Right Hand says "with your screen" when a picture of it went along, and shows that picture under the pointer. The switch is called "Send my screen".
- [x] Opus 4.6 and Haiku 4.5 can be chosen in Right Hand. Both are older: Anthropic keeps them until 5 February 2027 and 15 October 2026 at least, so Haiku 4.5 can go any day. Their window is 200k in
      Claude Code 2.1.358, and Haiku 4.5 knows no effort.
- [x] A message written while Right Hand works is begun with right after the answer before it. The pane said "Ready" then, and had no Stop, until the first word came.

Done in 0.30.0:
- [x] The pane was slow with long answers: each few letters laid out all of it anew, at 98 % of a processor, and 7,000 letters that came in 7 s were shown after 35 s. `piece` gathers them now (20 %,
      in time). The rest of the weight was Claude Code with all plugins of the person: 4.1 s of processor time and 320 MB at each start; with its own few tools 0.4 s and 79 MB (`Agent.command`).
- [x] GPUI, asked for by the person, would not have helped with either: GTK was not the cause. It would bring some hundred crates, a renderer that needs Vulkan, and a window that no `tree` can read.
- [x] What was said to an agent that has been sent away still arrived, so a new conversation got the end of the old one (`Agent.heard` looks whose line it is).
- [x] After the person's turn the agent heard only that there was one, and guessed what had become of its window. `turn::settle` names the windows from before and now. The windows are noted
      when the mouse first moves: at the first press a browser has changed its title already.
- [x] `PLACE_LOST` stopped one command, and the next one of the same script typed all the same (an address went into a page that the person had just opened). `place.lost` holds for the script.
- [x] `shot` announces itself with the glow and waits for the person to pause, up to 15 s; so did each message to Right Hand, with its picture of the screen (19 s on a real screen, nothing in
      the tests, where nobody else is at the mouse). `shot --without` only looks, and asks for neither. Boxes for passwords are looked for beside it, 2.5 s at most.

Done in 0.29.0:
- [x] Right Hand (`righthand.py`, started by `righthand.rs`): a GTK 3 window drawn from Python, as the window of a saved task is, and an icon as a StatusNotifierItem.
      Behind it runs `claude -p` with JSON in both directions; what it wants to do comes as `can_use_tool` and is answered from the pane. Yes, and how
      freely it acts, take only presses whose source device is not XTEST. Model, effort, freedom and the size of the conversation go by Claude Code's own commands
      (`set_model`, `apply_flag_settings`, `set_permission_mode`, `get_context_usage`), tried with 2.1.358: nothing of that is kept or counted here.
      It starts with the computer from the first opening on (`~/.config/autostart`), and the choice in its menu is kept in `righthand.json`.
- [x] The field that the agent is at (`Look` in `noticed.rs`): it was left out of the look at what the person changed, as if it looked after itself. In 12 of 12 tries
      their words were lost in 0.28.0; in 30 of 30, in a GTK window and a web page, they stay now. `set` asks as well before it writes.
- [x] Free menus (`free_menu` in `a11y.rs` and `main.rs`): GTK 3 tells of a menu without a window as a nameless top-level "window" in its very place.
- [x] The pane of Right Hand opens where the person left it, as large as they made it. It lies over everything, so it was in the way of glowhand's own clicks: `on_target` lets it go
      behind (`let_behind`, and a mark for it, as GTK 3 does not hear of that), and it comes up again when it has something to say or its icon is pressed. The card at the end
      and the one of the job stand beside it. GTK's own check of markup refuses links, so an answer with a link was shown raw. An update restarts it when nobody is looking.
- [ ] Not tried: Right Hand with several monitors, and in a desktop whose panel does not show StatusNotifierItems (Xfce's does).

Done in 0.28.0:
- [x] Turns (`turn.rs`, `noticed.rs`, `said.rs`): the person's own devices are told from the XTEST ones, as for `ask`. At their first touch the command
      waits in the middle of what it does; 8 s after they pressed something, 2.5 s after they only moved the pointer, it goes on, with a countdown.
      Of a field that they changed only a number is kept, to know that it was changed.
- [x] The card, the end card, the diary and the film (`sign.rs`, `farewell.rs`, `diary.rs`, `film.rs`): the pictures of a job are kept in memory only (`$XDG_RUNTIME_DIR`), until
      the next one. The person's own turns are not in it; windows that were not used, and addresses while they are typed, are out of focus. A
      browser proposes pages visited before: the first film on the real screen showed that (27 Dec 2026).
- [x] `hand draw` (`draw.rs`): a process of its own, as a drawing outlives the glow. It lets every click through and is left out of pictures. A control
      is found again by its name every few seconds and at each turn of the wheel; until then nothing is shown. Tried with a small
      model that had never seen glowhand: "show me where to press" took it 7 turns.
- [x] A space presses whatever button has the focus: before it, the letters have to have arrived in the field. When they have not after 5 s, typing stops
      (`type_into`, `hangs.sh`). Until 27 Dec it went on then, and pressed "Subscribe" in a window that had opened on a page that hung.
- [x] What a step changed is read from the windows' own pictures (`without_glow`), so glowhand's signs are no change of the app.
- [x] `vault.rs`: password managers by the name of their program. A title does not count.

Done in 0.27.1:
- [x] `hand ask --choice`, `--many` (`ask.rs`, `typed.rs`): a form with up to four answers and a last row for one of their own. The window takes the
      keyboard only when that row is clicked, and gives it back. libxkbcommon reads the keys in the layout in use, with AltGr and dead keys;
      without that library there is no such row. How long it waits goes by the idle time of the person's own devices (`idle`, from the X server's
      DEVICEIDLETIME counters, without the XTEST ones), which `doctor` shows; `exec` stops its clock meanwhile (`waiting_in`). An input method (Japanese, say) does not work in it: paste, or answer in the chat.

Done in 0.27.0:
- [x] `hand ask`, `click --ask`, `key --ask` (`ask.rs`): the window takes no focus and hears Esc through raw events. A yes counts only from a
      device that is not an XTEST one, so neither `hand click` nor xdotool can give it; the tests press with the test screen's own mouse
      (`mouse.py`). Not in the way of `begin`: the caption says that the agent waits.
- [x] `FIELD_CHANGED_MIDSEND` (`type_into`): the field is asked for its focus while typing. Only another control that takes keys counts, as a list
      of proposals may have the focus for a while. The parts of a date may go on by themselves: digits only, and the field that was left has to
      hold just what was typed into it, and no field takes more than four (`read_parts` reads them all back).
- [x] Paste waits until the previous clipboard is back, and ends a helper that comes too late (`late_helper.py` holds it still in the tests).

Done in 0.26.0:
- [x] `hand sound` (`sound.rs`): PipeWire's own `pw-record`. Left to itself it goes over to the microphone when the app it records ends (seen
      on 26 Dec 2026): `node.dont-fallback` and `node.dont-reconnect` stop it instead, and `sound.sh` holds it to that with a pretend microphone.
- [x] `PICTURE_OUTDATED` (`spot.rs`): 80 by 48 dots round the point are compared with the picture; an even change (a highlight), thin
      lines (a focus ring, the text cursor) and what keeps moving do not count.
- [x] Esc twice (`glow.rs`, `held.rs`): the glow listens through the RECORD extension. The agent's own keys must not count: each is noted
      before it is pressed. The first try missed the person's two presses while the agent was typing, as its letters came between them.
- [x] Password and card boxes are black in `shot`, `look --marks` and the pictures of failed steps, and unread by `text` and `look`. `tree` hides
      a password that is shown.

Done in 0.25.0:
- [x] `task at` (`timer.rs`): a systemd timer for the user, and a `.when` file with the answers beside the script, for the user only. `task due`,
      which it starts, runs the task on the second screen (`# screen: mine` for the person's), stops that screen if it started it, and
      tells the person. Tried with a real timer on 26 Dec 2026. The first try there failed: `$HAND` was not set, for tasks from the menu
      neither; the tests had it from `lib.sh`. `hand run` sets it now.
- [x] `# screen: none`, `# at once: N`: rows side by side. It is held to that (`HAND_NO_SCREEN`), or two rows would share one pointer.
- [x] `page --changes` (`news.rs`): an age is reckoned back to the moment it stands for, read off with the browser's own words for the
      language of the page (`Intl.RelativeTimeFormat`); a clock has to have gone on by as much as time did. What does not add up is
      told: "3 days ago" that became "2 minutes ago" is news. A date is always told, as nobody can know whether it is today's
      or that of something new. Tried on eight real sites: on Hacker News 28 lines in which only the age had changed were left out.
- [x] `click --match "Preferences…"` in Mousepad: the name was there, in the closed menu Edit (`IN_CLOSED_MENU`), and asking the app to
      show it counted as input. To bring something into view is told apart from input now. Qt apps do not tell of closed menus.
- [x] A newcomer's try of the new guide (the smallest model, five jobs, only the two guides, 26 Dec 2026): all five done in three minutes with
      32 commands. Put right from it: at double size an open menu read by its own number listed nothing (its places were
      reckoned with the menu's size instead of the window's: `frame_of`); `task at` from the second screen reaches the person's timers;
      `# ask day ... date = today`; `hand` inside `hand screen --` is the program that was called, not another that is installed.
- [x] Parts of the suite at double size: a web field typed into from the background had no frame when a panel touched the window anywhere
      (`covered_at`), and one in the wrong place while the page was still gliding (`settled`, before that a fixed 0.9 s). `double.sh`.
- [x] The copy notice and Super+. are there after the computer was started again (24 Dec 2026).

Done in 0.24.0:
- [x] Tables from .xlsx, .xlsm and .ods (`sheets.rs`, no new library: the unpacking was in the program for pictures). Checked with files
      made up the way an office program, a small library and LibreOffice write them, and with a real one saved by GridCraft. The sheet and the line with the names are found by the questions;
      hidden rows count and are told. What a file unfolds into is counted before it is written out (`Room`: 500 bytes can say
      three billion cells); a formula without its result, or one that went wrong, is asked for and never made up.
- [x] `page ADDRESS`: read in a tab out of sight (DevTools `hidden`), which the browser closes when the connection ends, also after a
      kill. It has the size of a window, as without one a page shows its form for a phone or nothing. Downloads are stopped inside that
      tab: the browser's own switch for it stopped the person's downloads too, for as long as it was set.
- [x] `page --changes`, `page --numbered`; collecting from many pages is a saved task with a table of addresses.
- [x] Firefox names only the restored tabs that were clicked since, and gives no number of the others: the list says so.
- [x] A text cursor that fades is a window at rest: compared with the last picture that was really another one, dot by dot.
- [x] The guide begins with the commands needed most and the rules. A PDF in a window: `pdftotext` on its file, said in the guide.
- [x] The older remarks of the audits were gone through (25 Dec 2026): all but small ones had been put right already.

Done in 0.23.1:
- [x] Text that is too long is never cut without a word (`brief.rs`). `tree`, `look` and `fill` cut names after 50 or 80 characters and gave
      no sign, and a name given back as it was shown was not found. `tree --match`, `wait --text`, `wait --gone` and `click --until` only
      knew the first 200 characters of a text, so words on the screen "did not appear" or were "gone". Now a … stands where something
      is left out, in the middle of a name, as the ends differ; the name can be given back just so, letter for letter (a … by hand is no pattern:
      "Preferences…" may be a button that is not there); searches go through all of it;
      `tree|look --full` shows it whole. `--changes` notices a change in the part that is not shown.
- [x] The same for a note over 300 characters (refused), controls of a web page after the 80th, a tmux pane that has scrolled, lists in
      errors, `runs` after 20, files after the third. Checked and in order: pages over MCP, the guides and descriptions against the
      limits Claude Code documents (4,096 characters for a description, 1,536 for a skill), and pasting 300,000 characters.
- [x] From the audit of 0.23.0: `page --check` says unknown where the browser does not name its graphics card; the help tells of
      `--check` and of what `browser ADDRESS` does; a button whose middle another control covers is pressed beside it; a link is
      pressed in the middle of its line; `fill` writes in a box for a long text whatever its name, as `set` did.

Done in 0.23.0:
- [x] The pointer goes in a slight bow with a changing pace (`way` in `follow.rs`: a curve through one to three knots, five ways of
      easing, more steps for a longer way). Straight over an open menu, between monitors and in a drag, where the way itself counts.
- [x] A button or menu item is pressed near its middle, seldom exactly there, and never where another control lies in it. Everything
      else is pressed in the middle, as the spot means something there: sliders, texts, rows, links over two lines, and the words
      beside a check box, which some toolkits do not take. What is only seen on the picture as well: its edges are a guess.
- [x] `hand browser ADDRESS` (`visit.rs`): the link on the page in front, else the address bar. The page is asked whether the pointer is
      on the link before it is pressed, as the place is worked out from the window's edges. No origin is ever made up: a site is
      told where the visit came from only when a link was clicked. Not for `hand firefox`: its controls cannot be read as a Snap.
- [x] `page --check`: five signs by which sites take a browser for a robot, read in the browser itself.

Done in 0.22.2:
- [x] Boxes that are not ours to write in are known by what they are, not only by their name: `fill`, `set`, `type`, `paste` and
      `page --into` refuse a password box, a field named after a card number or the like, and one that shows dots for what is written
      (found out by writing; it is emptied again).
- [x] A list is only clicked inside the list, read off the picture where it reports nothing, and closed again when it does not have
      what is asked for (`NO_SUCH_CHOICE`, with what it offers). It keeps its name after a choice, and is read back; one that does not report
      what it holds is seen on the picture, and stays `NOT_VERIFIED`.
- [x] `hand run --limit` says that it was the limit (`TIME_LIMIT`), and 0 is refused. `hand help operate` prints the guide.

Done in 0.22.1:
- [x] Everything that is used is framed, not only what is found by name: words, icons and numbers from `look`, a bare point (a small
      frame round it), the field that is typed or pasted into, what a plain key acts on, what `scroll --to` found, and the field of a
      web page that is typed into from the background. A shortcut acts on the app and has no frame; the caption names it.
- [x] `press`, `set` and `fill` find what is scrolled out of view in GTK 3 windows as well, as `click` did (`find_anywhere`).

Done in 0.22.0:
- [x] Follow the work: `follow.rs`. The pointer goes
      round the corner over an open menu, as the straight way opens other menus. No wheel to bring a field into view: lists
      and number fields that pass under the pointer would take it. Scroll bars, in steps, and else the focus.
- [x] Small apps: `tasks.rs` and `task_window.py`. A row is written down before it begins, so one that was cut off is known, and is
      never done again by itself. One run at a time for the whole computer (`run.lock`), a run inside a run belongs to it.
- [x] GTK 4 adds up where a control is without the padding of the boxes round it (seen with 4.22: up to 33 dots off in a zenity form,
      so a click by name hit the field above). `places.rs` finds the frame of just that size in the picture; children of one box
      move together, no further than the boxes have room for. `fill` sets such lists too, and a list keeps the name of its label.
- [x] A newcomer's try (another model, six jobs, no help): all done, 8 of 10. Put right from it: a name `tree` does not find leads to
      `look`; a save outside the home folder is told; leaving a dialog says nothing of a save; `type` with line breaks names `paste`;
      `fill` stands near the top of the guide; `doctor` says the version.
- [x] Long output over MCP comes in pages, with `more` for the others. Claude Code moves a result of more than 25,000 tokens to a file
      and cuts the middle out of an error of more than about 11,000 characters. So a page is counted in bytes (a token is never less
      than one), smaller for errors and beside pictures, and a lower `MAX_MCP_OUTPUT_TOKENS` is kept to. `page` has no cut there.
- [x] A table that was moved or copied shares its progress with the first one, known by its rows (`same_work` in `tasks.rs`). A table
      with other rows is other work, even when some are the same: next month's may well hold the same client.
- `wait` says so when an app takes no questions (Tk, old X apps), so that nobody knows whether it is still at work.
- `hand page`. Ten real sites in ten
  tabs: 0.20.0 failed on five after 10 s each, as it waited with the page's own clock, which browsers slow down in a tab that is not
  in front. Now glowhand waits itself: all ten in 0.5 to 2.5 s. Also: cells over several columns, the language of code,
  crossed-out prices, raised figures, formulas once, links that are only an icon, frames of the same site, pictures without
  words, the site's error number, checks for robots (left to the user), a page that is just opening.
- Words in a page that are not on the screen are marked `⟦unseen: …⟧`, and the page's text ends at a word it cannot know, so that a page
  can neither whisper to the agent nor pretend to be glowhand. Colour counts only when nothing may lie behind the words.

Done in 0.21.0:

Verified on the real desktop since 0.14.0:
- [x] Shutting the computer down: `launch -- xfce4-session-logout`, then `click --match "Shut Down"` (2026-12-19).
- [x] `page --into --type --keys` in the shared Helium browser, on a local test form (2026-12-24): typed, read back,
      submitted, the password box refused, the focus and pointer left alone.
- [x] The click ripple and the fading cool-down with its countdown, seen by the owner on the real desktop (2026-12-24).
      Reading the real screen gives the picture without the compositor's overlays, so only eyes can check them there.

- [x] Typing in the second layout on the real desktop: the owner added Japanese for good (`us,jp`, 2026-12-24). A line of
      symbols that sit elsewhere on it (@ " [ ] { } ~ ^ _ \\ |) was typed into Mousepad and read back; ctrl+a worked.
- [x] `page --into "Document content" --type` in a new Google Doc in the shared Helium (2026-12-24): the text shows in
      the document (seen in a screenshot). It is "not verified", as Docs draws its text itself.

- [x] `text --lang` in other languages (2026-12-24, after the owner installed `ind` and `rus`): an Indonesian and a
      Russian paragraph read 37 of 37 words each, light and dark themes. Russian needs `--lang rus` or `eng+rus`;
      plain `eng` reads none of it. The suite checks Russian where it is installed.

- [x] `record` with the owner on the real desktop (2026-12-24): they drew a robot face in Paintbox (an app that shows
      no controls to accessibility) and saved it, 23 steps. The draft, run on a private screen with another file
      name, made the same picture: all 13,219 red pixels of theirs, 99% overlap. It first stopped at a tool icon that
      screen reading had turned into made-up words ("OU", "O/O", "OWL" for one rectangle icon), so drafted clicks
      found by words now fall back to the recorded point, with the window sized as it was.

Not verified:
- [x] `hand firefox` on the owner's own Firefox (a Snap): opened, pages read, closed again, its tabs kept (2026-12-25).
- [ ] Snap Chromium with the shared profile (not installed; the owner chose not to: Helium and Firefox are enough).
- [ ] Finding the session from a real cron job or MCP client (with an empty environment `hand doctor` does find the real one).

## Busy, notifications and a held Firefox (0.20.0)

**Busy.** A ping (`_NET_WM_PING`) goes behind each input. Only its silence counts: measured on 2026-12-25, frozen GTK3 and GTK4
windows stay silent until they are done, but Helium and kitty answered within 2 ms while the page or the program inside was
busy for 1.5 s. So an answer is never taken for "done". Tk, xedit and xcalc take no pings and keep the old way. When nothing
shows after 0.2 s, the page is asked too (`Runtime.evaluate` of `1`), if the window's own process was started with a DevTools port.
Only tabs whose title is in the window's title are asked. Waiting ends 5 s after the input.
Silence says that the app does not answer, not whether it has the input already. `wait` asks as well before it says SETTLED, as a frozen
window does not move either (found by the audit of the first version).
A change does not end the wait while the app is busy, and after a change it is asked once more: on the real screen Helium moved
something in its own bar while the page was still working, and that was reported as the result. At most 2.5 s are spent on this. Test: `tests/slow.sh`.

**Notifications.** `busctl --user monitor` hands over the `Notify` calls as JSON. It never says when it begins to listen, so a call to
an interface that nobody has is sent until it shows up. Test: `tests/notices.sh`.

**Firefox.** Before `session.new` a small process is forked that holds the same connection. When `hand` is gone without a word, it
sends `session.end`. It makes only system calls and has a session of its own, so killing the whole group leaves it alive.
The test kills `page` three times in the middle of its work; 0.19.1 leaves Firefox held.

## Seeing without being told (0.19.0)

`spots.rs` finds controls in the picture alone, in about 20 ms, without a model or library: words and icons are strong
colour steps joined over small gaps, after long straight lines (frames, rules) are taken out and stacked rows are cut
apart; buttons, fields and swatches are areas of one colour. The size of the text is measured first, so nothing depends
on the screen's scale. Measured on 33 windows of 16 real apps (three themes, two scales) against the controls those apps
report: 93% have a spot in their middle. The rivals, on the same windows: joined edges alone 74%, with faces 80%, with
lines taken out 83%, and with rows cut apart 90% and more. `SPOTS=folder cargo test --release scoreboard -- --nocapture`
scores a folder of NAME.png with NAME.boxes.
`look.rs` joins three sources: reported controls win, then spots, then words read off the picture. A spot with no words is
cut out, turned dark on light by its own commonest colour, and read again with the others on one sheet: that finds a light
button's words in a dark window. Icons are remembered by the shape of the drawing without its button (8 by 8 greys,
compared by correlation, 0.9), so a highlighted button is the same icon.
`click --seen N` refuses when the place no longer looks as it did.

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

## Firefox (0.18.0)

Firefox 129 dropped its Chromium DevTools protocol; it speaks WebDriver BiDi on `--remote-debugging-port`, at
`ws://127.0.0.1:PORT/session`. The message shape is the same as DevTools (`id`, `method`, `params`), so `page.rs` keeps
one websocket client. `page` tells Firefox by the process holding the port. It opens a session (`session.new`), lists
tabs with `browsingContext.getTree`, runs the same page scripts with `script.evaluate`, and types with
`input.performActions` (one keyDown and keyUp per character, WebDriver key codes for named keys). Typing in Firefox
works while its window is in the background, without focus emulation. Found on the way:
- Firefox allows one session and keeps it when the connection drops, and refuses `/session/ID` to rejoin it. So the
  session is always ended (`Drop`), with SIGINT, SIGTERM and SIGHUP held back meanwhile. Marionette does the same.
- Firefox drops websocket frames masked with zeros, which Chromium takes. Frames now have a real mask.
- With the port open, Firefox sets `navigator.webdriver` true on every page, for as long as it runs, and shows a
  striped address bar with a robot icon; Helium with glowhand's options reports false (both checked 2026-12-24). So
  Firefox gets the port only when asked (`hand firefox`), never from its menu icon. An always-ready version was built
  and taken out again the same day, before release, for this reason: sites could block the owner as a bot.
- Snap Firefox will not start from a process in another app's cgroup ("not a snap cgroup"): `hand firefox` starts it
  with `systemd-run --user --scope`. It needs the real home and session bus, so on private screens the suite runs it
  headless, with those passed in. A Snap process cannot be killed from outside (AppArmor): stop its systemd scope.

## Web editors (0.18.0)

`--into` finds `contenteditable`, `role=textbox` and EditContext (Monaco) elements, named by aria-label,
aria-labelledby, aria-placeholder or data-placeholder; `--into editor` takes any editor, page ones before those in
frames. `--nth N` picks one of several of a name. An editor is read back by its text with spaces taken out. Tested on
the public demos of ProseMirror, CodeMirror, Quill, Lexical and Monaco (all verified), and Google Docs, which takes
typing in a same-site frame it keeps off the screen: frames of the same site are searched, where a field needs only
a size of its own.

## Reading text (0.18.0)

`ocr.rs` sends Tesseract the picture in grey. A dark picture (mean below 128) is turned light and read once with the
usual threshold. A light one is read twice at once: the usual threshold on a smoothly enlarged picture (Triangle),
which keeps light text on a coloured selection, and Sauvola on a sharply enlarged one (CatmullRom), which keeps small
and greyed-out buttons. Where lines overlap, the surer reading stays. Measured on the test app (7 of 7 labels in both
themes; before, 3 in the light one), a paragraph (65 of 65 words) and a selected file in Thunar.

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
