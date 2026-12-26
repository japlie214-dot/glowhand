"""The window of a saved task: asks its questions, starts it, and shows how far it is. All work is done by `hand task run`."""
import json, os, signal, subprocess, sys, threading, time
hand, slug = sys.argv[1], sys.argv[2]
try:
    import gi
    gi.require_version("Gtk", "3.0"); gi.require_version("Gdk", "3.0")
    from gi.repository import Gdk, Gio, GLib, Gtk, Pango
except (ImportError, ValueError) as e:
    why = "The window needs GTK 3 for Python (package python3-gi)"
    subprocess.run(["notify-send", "-a", "glowhand", "-i", "dialog-error", "This task cannot open", why], check=False)
    sys.exit(f"ERROR NO_WINDOW: {why}: {e}\nNext step:\n  - without a window: `hand task run {slug}`")

CSS = b"""
.task label, .task entry, .task button, .task treeview { font-size: 12pt; }
.task .title { font-size: 20pt; font-weight: bold; }
.task entry, .task button { min-height: 38px; }
.task entry { padding: 0 12px; }
.task button { padding: 0 16px; }
.task treeview { padding: 6px 10px; }
.task .wrong { color: #ff6b6b; }
"""
COLOURS = {"done": "#40c773", "done, not checked": "#40c773", "failed": "#ff6b6b", "running": "#3b9eff"}


def label(text, *classes, **more):
    w = Gtk.Label(label=text, xalign=0, wrap=True, **more)
    for c in classes: w.get_style_context().add_class(c)
    return w


class Question:
    """One question: its field, and the answer in it."""
    def __init__(self, ask, changed):
        self.ask, self.name, kind, default = ask, ask["name"], ask["kind"], ask["default"]
        if kind == "yesno":
            self.field = self.box = Gtk.Switch(halign=Gtk.Align.START, active=default == "yes")
            self.field.connect("notify::active", lambda *_: changed())
        elif kind == "choice":
            self.field = self.box = Gtk.ComboBoxText()
            for c in ([""] if ask["optional"] else []) + ask["choices"]: self.field.append(c, c)
            self.field.set_active_id(default or ("" if ask["optional"] else ask["choices"][0]))
            self.field.connect("changed", lambda *_: changed())
        else:
            self.field = Gtk.Entry(text=default, hexpand=True)
            if not default and kind in ("date", "month"): self.field.set_text(time.strftime("%Y-%m-%d" if kind == "date" else "%Y-%m"))
            self.field.set_placeholder_text({"date": "2026-12-31", "month": "2026-12", "number": "a number"}.get(kind, "may stay empty" if ask["optional"] else ""))
            self.field.connect("changed", lambda *_: changed())
            self.box = Gtk.Box(spacing=8)
            self.box.pack_start(self.field, True, True, 0)
            if kind in ("file", "folder", "date"):
                b = Gtk.Button(label="_Choose…", use_underline=True); b.connect("clicked", lambda *_: self.choose(kind)); self.box.pack_start(b, False, False, 0)
        self.label = label(ask["label"], mnemonic_widget=self.field)
        # a list goes by what is chosen in it, which nobody could read otherwise; its label is its name
        if kind != "choice": self.field.get_accessible().set_name(ask["label"])

    def choose(self, kind):
        top = self.field.get_toplevel()
        if kind == "date":
            d = Gtk.Dialog(title=self.ask["label"], transient_for=top, modal=True)
            d.add_buttons("_Cancel", Gtk.ResponseType.CANCEL, "_Take this day", Gtk.ResponseType.OK)
            c = Gtk.Calendar(); d.get_content_area().add(c); d.show_all()
            if d.run() == Gtk.ResponseType.OK:
                y, m, day = c.get_date(); self.field.set_text(f"{y:04}-{m + 1:02}-{day:02}")
        else:
            act = Gtk.FileChooserAction.SELECT_FOLDER if kind == "folder" else Gtk.FileChooserAction.OPEN
            d = Gtk.FileChooserDialog(title=self.ask["label"], transient_for=top, action=act)
            d.add_buttons("_Cancel", Gtk.ResponseType.CANCEL, "_Take it", Gtk.ResponseType.OK)
            if d.run() == Gtk.ResponseType.OK: self.field.set_text(d.get_filename())
        d.destroy()

    def get(self):
        if isinstance(self.field, Gtk.Switch): return "yes" if self.field.get_active() else "no"
        return (self.field.get_active_id() or "") if isinstance(self.field, Gtk.ComboBoxText) else self.field.get_text()

    def set(self, v):
        if isinstance(self.field, Gtk.Switch): self.field.set_active(v == "yes")
        elif isinstance(self.field, Gtk.ComboBoxText): self.field.set_active_id(v)
        else: self.field.set_text(v)


class Window(Gtk.ApplicationWindow):
    def __init__(self, app, task):
        super().__init__(application=app, title=task["title"], icon_name=task["icon"])
        self.task, self.child, self.table, self.again, self.stops, self.asked, self.look = task, None, None, None, 0, 0, 0
        room = (Gdk.Display.get_default().get_primary_monitor() or Gdk.Display.get_default().get_monitor(0)).get_workarea()
        self.set_default_size(min(860, room.width - 80), min(620, room.height - 80))
        self.set_position(Gtk.WindowPosition.CENTER)
        self.get_style_context().add_class("task")
        self.connect("delete-event", self.closing)
        main = Gtk.Box(orientation=Gtk.Orientation.VERTICAL, spacing=14, border_width=22); self.add(main)
        main.pack_start(label(task["title"], "title"), False, False, 0)
        if task["about"]: main.pack_start(label(task["about"], "dim-label"), False, False, 0)

        self.questions = [Question(a, self.changed) for a in task["asks"]]
        self.kept = {}
        try: self.kept = json.load(open(task["answers"], encoding="utf-8"))
        except (OSError, ValueError): pass
        for q in self.questions:
            if q.name in self.kept: q.set(self.kept[q.name])
        self.form = Gtk.Grid(column_spacing=16, row_spacing=12)
        for i, q in enumerate(self.questions):
            self.form.attach(q.label, 0, i, 1, 1); self.form.attach(q.box, 1, i, 1, 1)
        main.pack_start(self.form, False, False, 0)

        if self.questions:
            self.keep = Gtk.CheckButton(label="_Remember these answers", use_underline=True, active=bool(self.kept))
            self.many = Gtk.Button(label="Do it for a whole _table…", use_underline=True); self.many.connect("clicked", self.pick)
            self.blank = Gtk.Button(label="Make an _empty table…", use_underline=True); self.blank.connect("clicked", self.make)
            self.one = Gtk.Button(label="_Without the table", use_underline=True, no_show_all=True); self.one.connect("clicked", lambda *_: self.use(None))
            row = Gtk.Box(spacing=10)
            row.pack_start(self.keep, False, False, 0)
            for b in (self.blank, self.many, self.one): row.pack_end(b, False, False, 0)
            main.pack_start(row, False, False, 0)

        self.clock = Gtk.Button(label="Let it run by _itself…", use_underline=True, halign=Gtk.Align.START); self.clock.connect("clicked", self.set_clock)
        self.when = label("", "dim-label")
        row = Gtk.Box(spacing=12); row.pack_start(self.clock, False, False, 0); row.pack_start(self.when, True, True, 0)
        main.pack_start(row, False, False, 0); self.timed(task)

        self.rows = Gtk.ListStore(str, str, str, str)
        self.view = Gtk.TreeView(model=self.rows)
        for i, (t, wide) in enumerate([("Row", False), ("Result", False), ("What it said", True)]):
            c = Gtk.CellRendererText(ellipsize=Pango.EllipsizeMode.END if wide else Pango.EllipsizeMode.NONE)
            col = Gtk.TreeViewColumn(t, c, text=i, **({"foreground": 3} if i == 1 else {})); col.set_expand(wide); self.view.append_column(col)
        self.scroll = Gtk.ScrolledWindow(vexpand=True, no_show_all=True, shadow_type=Gtk.ShadowType.IN); self.scroll.add(self.view); self.view.show()
        main.pack_start(self.scroll, True, True, 0)

        self.bar = Gtk.ProgressBar(no_show_all=True); main.pack_end(self.bar, False, False, 0)
        end = Gtk.Box(spacing=10); main.pack_end(end, False, False, 0)
        self.start = Gtk.Button(label="_Start", use_underline=True); self.start.get_style_context().add_class("suggested-action"); self.start.connect("clicked", lambda *_: self.run())
        self.redo = Gtk.Button(no_show_all=True, use_underline=True); self.redo.connect("clicked", self.repeat)
        self.stop = Gtk.Button(label="S_top after this one", use_underline=True, no_show_all=True); self.stop.connect("clicked", self.halt)
        self.result = Gtk.Button(label="_Open the results", use_underline=True, no_show_all=True); self.result.connect("clicked", self.open_result)
        for b in (self.start, self.stop, self.redo, self.result): end.pack_end(b, False, False, 0)
        self.says = label("", selectable=True); main.pack_end(self.says, False, False, 0)
        self.show_all(); self.changed()

    def tell(self, text, wrong=False):
        self.says.set_text(text)
        (self.says.get_style_context().add_class if wrong else self.says.get_style_context().remove_class)("wrong")

    def command(self, *more):
        c = [hand, "task", "run", slug, "--json", *[f"{q.name}={q.get()}" for q in self.questions]]
        return c + (["--table", self.table] if self.table else []) + list(more)

    # what is wrong is told while the person writes, all of it at once
    def changed(self):
        if self.look: GLib.source_remove(self.look)
        self.look = GLib.timeout_add(250, self.check)
    def check(self):
        self.look = 0; self.asked += 1
        if self.child: return False
        me, command = self.asked, self.command("--plan")
        def ask():
            r = subprocess.run(command, capture_output=True, text=True)
            try: GLib.idle_add(self.planned, me, json.loads(r.stdout.strip().split("\n")[-1]))
            except ValueError: GLib.idle_add(self.planned, me, {"event": "error", "what": r.stderr or "the task could not be checked", "found": []})
        threading.Thread(target=ask, daemon=True).start()
        return False
    def planned(self, me, e):
        if me != self.asked or self.child: return
        good = e["event"] == "plan"
        self.start.set_sensitive(good); self.redo.hide(); self.start.set_label("_Start"); self.start.show()
        if not good: return self.tell("\n".join([e["what"] if self.table else "Still to answer:"] + ["•  " + f for f in e["found"]]) if e["found"] else e["what"], bool(self.table))
        for q in self.questions: q.box.set_sensitive(not self.table or q.name in e["asked"])
        if not self.table: return self.tell("")
        done, failed, unsure, left = e["done"], e["failed"], e["unsure"], e["open"]
        text = f"{e['rows']} rows."
        if done + failed + unsure:
            text = f"{done} of {e['rows']} rows are done" + (f", {failed} failed" if failed else "") + (f", {unsure} cut off in the middle" if unsure else "") + (f", {left} to go." if left else ".")
            self.start.set_label("_Go on" if left else "_Start"); self.start.set_visible(bool(left))
            if failed + unsure: text += " Look at the ones that failed first: a part of them may have happened."
            self.again = "failed" if failed + unsure else "all"
            self.redo.set_label("Try the _failed ones again" if failed + unsure else "Do _all again"); self.redo.show()
        if e["sheet"]: text += f" They are in the sheet “{e['sheet']}”."
        if e["hidden"]: text += f" {e['hidden']} of them " + ("is" if e["hidden"] == 1 else "are") + " hidden in the table, and will be done as well."
        self.tell(text)

    def pick(self, *_):
        d = Gtk.FileChooserDialog(title="A table, a row for each time", transient_for=self, action=Gtk.FileChooserAction.OPEN)
        d.add_buttons("_Cancel", Gtk.ResponseType.CANCEL, "_Use it", Gtk.ResponseType.OK)
        f = Gtk.FileFilter(); f.set_name("Tables")
        for p in ("csv", "tsv", "txt", "xlsx", "xlsm", "ods"): f.add_pattern("*." + p); f.add_pattern("*." + p.upper())
        d.add_filter(f)
        path = d.get_filename() if d.run() == Gtk.ResponseType.OK else None
        d.destroy()
        if path: self.use(path)
    def use(self, path):
        self.table = path; self.rows.clear(); self.scroll.hide(); self.result.hide(); self.bar.hide()
        self.many.set_label("Table: " + os.path.basename(path) if path else "Do it for a whole _table…")
        self.many.set_use_underline(not path); self.blank.set_visible(not path); self.one.set_visible(bool(path))
        for q in self.questions: q.box.set_sensitive(True)
        self.changed()
    def make(self, *_):
        d = Gtk.FileChooserDialog(title="Where to put the empty table", transient_for=self, action=Gtk.FileChooserAction.SAVE, do_overwrite_confirmation=True)
        d.add_buttons("_Cancel", Gtk.ResponseType.CANCEL, "_Make it", Gtk.ResponseType.OK); d.set_current_name(self.task["title"].replace("/", "-") + ".csv")
        path = d.get_filename() if d.run() == Gtk.ResponseType.OK else None
        d.destroy()
        if not path: return
        import csv
        try:
            with open(path, "w", newline="", encoding="utf-8-sig") as f: csv.writer(f).writerow([q.ask["label"] for q in self.questions])
        except OSError as e: return self.tell(str(e), True)
        self.tell("Fill in a row for each time and save it. Then choose it here."); Gio.AppInfo.launch_default_for_uri(GLib.filename_to_uri(path), None)

    # by itself: the words are the same as those of `hand task at`, which does all of it
    def timed(self, t):
        self.when_now = t["when"]
        self.when.set_text("\n".join(p for p in ((f"Runs {t['when']}." + (f" Next: {t['next']}." if t["next"] else "")) if t["when"] else "", f"Last by itself: {t['last']}" if t["last"] else "") if p))
    def set_clock(self, *_):
        d = Gtk.Dialog(title="Let it run by itself", transient_for=self, modal=True, resizable=False); d.get_style_context().add_class("task")
        if self.when_now: d.add_button("_Never again", Gtk.ResponseType.REJECT)
        d.add_buttons("_Cancel", Gtk.ResponseType.CANCEL, "_Set it", Gtk.ResponseType.OK); d.set_default_response(Gtk.ResponseType.OK)
        box = d.get_content_area(); box.set_spacing(14); box.set_border_width(18)
        often, day, at = Gtk.ComboBoxText(), Gtk.ComboBoxText(), Gtk.Entry(text="08:00", activates_default=True, width_chars=6)
        for k, t in (("every day", "Every day"), ("weekdays", "On weekdays"), ("week", "Every week"), ("month", "Every month"), ("every hour", "Every hour"), ("every 30 minutes", "Every half hour")): often.append(k, t)
        at.get_accessible().set_name("Time")
        at_label, day_label = label("Time", mnemonic_widget=at), label("On", mnemonic_widget=day)
        def shown(*_):
            k = often.get_active_id(); day.remove_all()
            if k == "week":
                for n in ("Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"): day.append(n, n)
            if k == "month":
                for n in range(1, 29): day.append(f"monthly {n}", f"day {n}")
                day.append("monthly last", "the last day")
            day.set_active(0)
            for w in (day, day_label): w.set_visible(k in ("week", "month"))
            for w in (at, at_label): w.set_visible(k not in ("every hour", "every 30 minutes"))
        grid = Gtk.Grid(column_spacing=16, row_spacing=12)
        for i, (l, w) in enumerate(((label("How often", mnemonic_widget=often), often), (day_label, day), (at_label, at))): grid.attach(l, 0, i, 1, 1); grid.attach(w, 1, i, 1, 1)
        box.add(grid)
        # a day that is today's is meant as the day it runs: fixed, it would be the same for ever
        now = {"date": (time.strftime("%Y-%m-%d"), "today"), "month": (time.strftime("%Y-%m"), "this month")}
        moving = [q for q in self.questions if q.ask["kind"] in now and q.get() in now[q.ask["kind"]]]
        words = ("It does every row of the table once for each new day or month." if moving else "It takes the rows of the table that are not done yet, each time.") if self.table else "It takes the answers as they stand now." if self.questions else ""
        for q in moving: words += f"\n“{q.ask['label']}” is always {'the day it runs' if q.ask['kind'] == 'date' else 'the month it runs in'}."
        words += {"none": "\nIt runs beside your work.", "mine": "\nIt needs your screen: it must not be locked then, and the edge glows blue while it works."}.get(self.task["screen"], "\nIt works on a screen of its own, so it does not disturb you.")
        said = label(words.strip(), "dim-label"); said.set_width_chars(52); said.set_max_width_chars(52); box.add(said)
        wrong = label("", "wrong"); wrong.set_max_width_chars(52); box.add(wrong)
        d.show_all(); often.connect("changed", shown); often.set_active(0); at.grab_focus()
        while True:
            r = d.run()
            if r not in (Gtk.ResponseType.OK, Gtk.ResponseType.REJECT): break
            k = often.get_active_id()
            when = "off" if r == Gtk.ResponseType.REJECT else k if k.startswith("every ") and k != "every day" else f"{day.get_active_id() if k in ('week', 'month') else k} {at.get_text().strip()}"
            given = [] if when == "off" else [f"{q.name}={now[q.ask['kind']][1] if q in moving else q.get()}" for q in self.questions] + (["--table", self.table] if self.table else [])
            p = subprocess.run([hand, "task", "at", slug, when, "--json", *given], capture_output=True, text=True)
            try: e = json.loads(p.stdout.strip().split("\n")[-1])
            except ValueError: e = {"event": "error", "what": p.stderr or "it could not be set", "found": []}
            if e["event"] == "timer": self.timed(e); break
            wrong.set_text("A time is written like 08:30." if e.get("code") == "NOT_A_TIME" else "\n".join([e["what"]] + ["•  " + f for f in e["found"]]))
        d.destroy()

    def repeat(self, *_):
        d = Gtk.MessageDialog(transient_for=self, modal=True, message_type=Gtk.MessageType.QUESTION, text="Do all rows once more?" if self.again == "all" else "Try the failed rows again?",
            secondary_text="What they did before stays done, so some things may happen twice.")
        d.add_buttons("_Cancel", Gtk.ResponseType.CANCEL, "_Do it", Gtk.ResponseType.OK)
        yes = d.run() == Gtk.ResponseType.OK; d.destroy()
        if yes: self.run("--again", self.again)

    def run(self, *more):
        if self.questions:
            path = self.task["answers"]
            try:
                if self.keep.get_active():
                    with os.fdopen(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_TRUNC, 0o600), "w", encoding="utf-8") as f: json.dump({q.name: q.get() for q in self.questions}, f)
                elif os.path.exists(path): os.remove(path)
            except OSError: pass
        self.asked += 1; self.stops = 0; self.began = time.time(); self.count = 0; self.last = None
        self.rows.clear(); self.result.hide(); self.redo.hide(); self.start.hide()
        self.stop.set_label("S_top after this one" if self.table else "S_top"); self.stop.set_sensitive(True); self.stop.show()
        self.form.set_sensitive(False)
        if self.questions: self.many.set_sensitive(False); self.one.set_sensitive(False); self.blank.set_sensitive(False)
        self.bar.set_fraction(0); self.bar.show(); self.scroll.set_visible(bool(self.table))
        self.hands = " You can go on with your work." if self.task["screen"] == "none" else " Hands off while the edge of the screen glows blue."
        self.tell("It is working." + self.hands); self.at = {}
        self.child = subprocess.Popen(self.command(*more), stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, text=True)
        self.pulse = GLib.timeout_add(120, self.beat)
        def read(child):
            for l in child.stdout:
                try: GLib.idle_add(self.event, json.loads(l))
                except ValueError: pass
            child.wait(); GLib.idle_add(self.over)
        threading.Thread(target=read, args=(self.child,), daemon=True).start()
    def beat(self):
        if self.child and not self.table: self.bar.pulse()
        return bool(self.child)
    def event(self, e):
        kind = e["event"]
        if kind == "row" and self.table:
            self.at[e["n"]] = self.rows.append([str(e["n"]), "running", "", COLOURS["running"]]); self.of = e["of"]
            self.view.scroll_to_cell(self.rows.get_path(self.at[e["n"]]))
            left = (e["of"] - e["n"] + 1) * (time.time() - self.began) / self.count if self.count else 0
            self.bar.set_fraction((e["n"] - 1) / e["of"])
            if not self.stops: self.tell(f"Row {e['n']} of {e['of']}" + (f", about {left / 60:.0f} minutes left" if left > 90 else ", nearly there" if self.count else "") + "." + self.hands)
        elif kind == "end":
            self.count += 1
            if self.table: self.rows.set(self.at[e["n"]], {1: e["status"], 2: e["said"], 3: COLOURS.get(e["status"], "#f5a623")})
            else: self.last = e
        elif kind in ("over", "error"): self.last = e
    def over(self):
        self.child = None; e = self.last or {"event": "error", "what": "it ended without saying why", "found": []}
        self.stop.hide(); self.form.set_sensitive(True); self.bar.hide(); self.start.show()
        if self.questions: self.many.set_sensitive(True); self.one.set_sensitive(True); self.blank.set_sensitive(True)
        if e["event"] == "end":
            good = e["status"].startswith("done")
            self.tell({"done": "Done ✓", "done, not checked": "It ran to its end. Nothing checked the result."}.get(e["status"], e["status"].capitalize()) + (f"\n{e['said']}" if e["said"] else ""), not good)
            if e["picture"]: self.file = e["picture"]; self.result.set_label("_See the screen then"); self.result.show()
        elif e["event"] == "over":
            self.file = e["result"]; self.result.set_label("_Open the results"); self.result.show()
            text = f"{e['done']} of {e['rows']} rows done" + (f", {e['failed']} failed" if e["failed"] else "") + (f", {e['left']} not begun" if e["left"] else "") + "."
            if e["why"] == "failing": text += " Stopped, as three failed one after the other."
            self.tell(text, bool(e["failed"]))
            if e["left"]: self.start.set_label("_Go on")
            else: self.start.hide(); self.again = "failed" if e["done"] < e["rows"] else "all"; self.redo.set_label("Try the _failed ones again" if self.again == "failed" else "Do _all again"); self.redo.show()
        else: self.tell("\n".join([e["what"]] + ["•  " + f for f in e["found"]]), True)
        self.urgent()
    def urgent(self):
        if not self.is_active(): self.set_urgency_hint(True); self.connect("focus-in-event", lambda *_: self.set_urgency_hint(False) or False)
    def halt(self, *_):
        if not self.child: return
        self.stops += 1; now = self.stops > 1 or not self.table
        self.child.send_signal(signal.SIGTERM)
        if now and self.stops == 1: self.child.send_signal(signal.SIGTERM); GLib.timeout_add(150, lambda: self.child and self.child.send_signal(signal.SIGTERM) and False)
        self.stop.set_label("Stop _now"); self.stop.set_sensitive(not now)
        self.tell("Stopping…" if now else "It stops when this row is finished.")
    def open_result(self, *_):
        try: Gio.AppInfo.launch_default_for_uri(GLib.filename_to_uri(self.file), None)
        except GLib.Error as e: self.tell(e.message, True)
    def closing(self, *_):
        if not self.child: return False
        d = Gtk.MessageDialog(transient_for=self, modal=True, message_type=Gtk.MessageType.QUESTION, text="It is still working", secondary_text="This window can wait in the panel until it is done.")
        d.add_buttons("_Stop it", Gtk.ResponseType.CLOSE, "_Let it work", Gtk.ResponseType.OK); d.set_default_response(Gtk.ResponseType.OK)
        r = d.run(); d.destroy()
        if r == Gtk.ResponseType.CLOSE: self.halt()
        elif r == Gtk.ResponseType.OK: self.iconify()
        return True


def start(app):
    if app.get_active_window(): return app.get_active_window().present()
    r = subprocess.run([hand, "task", "show", slug], capture_output=True, text=True)
    if r.returncode: subprocess.run(["notify-send", "-a", "glowhand", "-i", "dialog-error", "This task cannot open", r.stderr.split("\n")[0]], check=False); sys.exit(r.stderr)
    css = Gtk.CssProvider(); css.load_from_data(CSS)
    Gtk.StyleContext.add_provider_for_screen(Gdk.Screen.get_default(), css, Gtk.STYLE_PROVIDER_PRIORITY_APPLICATION)
    Gtk.Settings.get_default().set_property("gtk-application-prefer-dark-theme", True)
    Window(app, json.loads(r.stdout)).present()

GLib.set_prgname("glowhand-task")
app = Gtk.Application(application_id="org.glowhand.task." + "".join(c if c.isascii() and c.isalnum() else f"_{ord(c):x}" for c in slug))
app.connect("activate", start)
signal.signal(signal.SIGINT, signal.SIG_DFL)
sys.exit(app.run([]))
