# glowhand

A Claude Code skill that lets an agent see and operate an Xfce/X11 desktop. A blue glow around the screen
shows when the agent is in control. One native program written in Rust; no Python or Rust needed to use it.

## Install
    claude plugin marketplace add <your-github-user>/glowhand
    claude plugin install glowhand@glowhand

## What it does beyond clicking
- `hand shortcuts`: the desktop's or an app's keyboard shortcuts, in the form `hand key` takes. It lists what is
  published through accessibility, accelerator files and the desktop's settings; apps that publish nothing show nothing.
- `hand run --check ... -- script`: records each step, says whether the task worked, notifies (with a small chart only
  when a step failed or was unusually slow), and `hand report` builds an HTML page of the journey.

## Two skills
- **glowhand**: the agent operates the desktop itself, look-act-check, through the MCP `exec` tool by default.
- **glowhand-automate**: the agent writes and tests a script that does a repeated task without it
  (`skills/glowhand-automate/example.sh`).

## Two ways to use it
Both are the same program with the same guards.

- **Command line** (the skill): lightest on context, and easy to script.
- **MCP server** (`glowhand mcp`, stdio): for any MCP client, and screenshots come back as pictures. It has two
  tools: `help`, and `exec`, which works like a coding agent's shell: a bash command with `hand` on its PATH, a timeout,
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
Needs `xvfb dbus-x11`.

## A shared browser
`hand browser` opens a Chromium-based browser (the first of Helium, Chromium, Chrome, Brave, Edge or Vivaldi, or what
`~/.config/glowhand/browser` names) with a profile that you and the agent share. On first use it copies your existing
profile of that browser and adds a menu entry of your own, so that its icon opens the shared profile too.

**It listens on DevTools port 9222**, so any program of your user can control it and everything it is signed in to,
and its cookies use Chromium's basic password store. Use another browser for accounts that must be kept apart.
`hand browser --unshare` puts the menu back.

## Requirements
- Xfce on X11 (not Wayland)
- x86_64, glibc 2.39 or newer (Ubuntu 24.04 and later)

## Recommended: turn accessibility on
glowhand works without it, using screenshots and clicks. With it on, the agent can read a window's
buttons and text directly, which is faster and more accurate.

1. Settings > Accessibility > **Enable assistive technologies**
2. `gsettings set org.gnome.desktop.interface toolkit-accessibility true`
3. Log out and back in (apps that are already open do not pick it up)

## Build
    cargo build --release --manifest-path rust/Cargo.toml
    cp rust/target/release/hand skills/glowhand/bin/hand-$(uname -m)

## Test
    tests/virtual.sh
    cargo test --release --manifest-path rust/Cargo.toml
Runs on a private invisible screen with its own D-Bus session, so your screen, pointer and clipboard are not
touched. Needs `xvfb dbus-x11 xfwm4 xfce4-panel xdotool xclip`. The suite is in two halves, `run.sh` and `more.sh`, which run side by side.
Either one can run alone on your real screen: leave the keyboard and mouse alone while it does.

## Safety
This gives an agent control of your real desktop. The glow is a notice, not a lock: your keyboard and
mouse still work. Actions are logged, without typed text, to `~/.local/state/glowhand/actions.log`.
