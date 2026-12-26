# A window with secret boxes and with places that change. usage: guarded.py gtk3|qt    USR1: another button is there; USR2: a place starts moving
import signal, sys, time
BOXES = [("Name", "Ann Example", False), ("Password", "hunter2x", True), ("Card number", "4111 1111 1111 1111", False), ("Pin", "", False)]
log = open("guarded.log", "a", buffering=1)
if sys.argv[1] == "gtk3":
    import gi; gi.require_version("Gtk", "3.0")
    from gi.repository import Gtk, GLib
    w = Gtk.Window(title="guarded-gtk3", default_width=700, default_height=620); box = Gtk.Box(orientation=1, spacing=14, margin=20); w.add(box); fields = {}
    for name, text, hidden in BOXES:
        row = Gtk.Box(spacing=8); l = Gtk.Label(label=name); e = Gtk.Entry(text=text, visibility=not hidden); l.set_mnemonic_widget(e); e.get_accessible().set_name(name)
        row.pack_start(l, False, False, 0); row.pack_start(e, True, True, 0); box.pack_start(row, False, False, 0); fields[name] = e
    c = Gtk.CheckButton(label="Reveal"); c.connect("toggled", lambda b: fields["Password"].set_visibility(b.get_active())); box.pack_start(c, False, False, 0)
    b = Gtk.Button(label="Save draft"); b.connect("clicked", lambda b: print("pressed", b.get_label(), file=log)); box.pack_start(b, False, False, 0)
    m = Gtk.DrawingArea(); m.set_size_request(-1, 120); m.add_events(256); m.connect("button-press-event", lambda *a: print("pressed moving", file=log)); box.pack_start(m, True, True, 0)
    go = [False]
    def draw(a, cr):
        t = int(time.time() * 9) if go[0] else 0
        for i in range(40): cr.set_source_rgb(*((0, 0, 0) if (i + t) % 3 else (1, .8, .2))); cr.rectangle(i * 30, 0, 30, 300); cr.fill()
    m.connect("draw", draw); GLib.timeout_add(90, lambda: (go[0] and m.queue_draw(), True)[1])
    GLib.unix_signal_add(0, signal.SIGUSR1, lambda: (b.set_label("Erase everything"), True)[1]); GLib.unix_signal_add(0, signal.SIGUSR2, lambda: (go.__setitem__(0, True), True)[1])
    w.connect("destroy", Gtk.main_quit); w.show_all(); Gtk.main()
else:
    try: from PyQt6 import QtWidgets as W, QtCore as C, QtGui as G
    except ImportError: from PyQt5 import QtWidgets as W, QtCore as C, QtGui as G
    a = W.QApplication(sys.argv); w = W.QWidget(windowTitle="guarded-qt"); w.resize(700, 620); f = W.QFormLayout(w); fields = {}
    for name, text, hidden in BOXES:
        e = W.QLineEdit(text); e.setAccessibleName(name); f.addRow(name, e); fields[name] = e
        if hidden: e.setEchoMode(W.QLineEdit.EchoMode.Password)
    c = W.QCheckBox("Reveal"); c.toggled.connect(lambda on: fields["Password"].setEchoMode(W.QLineEdit.EchoMode.Normal if on else W.QLineEdit.EchoMode.Password)); f.addRow(c)
    b = W.QPushButton("Save draft"); b.clicked.connect(lambda: print("pressed", b.text(), file=log)); f.addRow(b)
    flags = {"go": False}
    class Moving(W.QWidget):
        def paintEvent(self, _):
            p = G.QPainter(self); t = int(time.time() * 9) if flags["go"] else 0
            for i in range(40): p.fillRect(i * 30, 0, 30, 300, G.QColor("black") if (i + t) % 3 else G.QColor("orange"))
        def mousePressEvent(self, _): print("pressed moving", file=log)
    m = Moving(); m.setMinimumHeight(120); f.addRow(m)
    signal.signal(signal.SIGUSR1, lambda *_: b.setText("Erase everything")); signal.signal(signal.SIGUSR2, lambda *_: flags.__setitem__("go", True))
    t = C.QTimer(); t.timeout.connect(lambda: flags["go"] and m.update()); t.start(90); w.show(); a.exec()
