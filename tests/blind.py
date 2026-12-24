#!/usr/bin/python3
"""A form that reports nothing to accessibility: a field, notes of several lines, a list, check boxes and radio buttons.
What each holds is written to LOG whenever it changes. usage: blind.py LOG [--dark] [--font N]"""
import sys, tkinter as tk
from tkinter import ttk
log = sys.argv[1]; dark = "--dark" in sys.argv; size = int(sys.argv[sys.argv.index("--font") + 1]) if "--font" in sys.argv else 12
bg, fg, face, line = ("#202226", "#e6e6e6", "#2c2f35", "#70747c") if dark else ("#ffffff", "#202020", "#ffffff", "#9a9a9a")
r = tk.Tk(); r.title("Blind"); r.configure(bg=bg); F = ("DejaVu Sans", size); o = dict(bg=bg, fg=fg, font=F)
s = ttk.Style(); s.theme_use("clam"); s.configure("TCombobox", fieldbackground=face, foreground=fg, background=bg, bordercolor=line, arrowcolor=fg, lightcolor=face, darkcolor=face)
s.map("TCombobox", fieldbackground=[("readonly", face)], foreground=[("readonly", fg)], selectbackground=[("readonly", face)], selectforeground=[("readonly", fg)])
r.option_add("*TCombobox*Listbox*Font", F); r.option_add("*TCombobox*Listbox*Background", face); r.option_add("*TCombobox*Listbox*Foreground", fg)
def label(t): tk.Label(r, text=t, anchor="w", **o).pack(fill="x", padx=20, pady=(10, 2))
edge = dict(relief="flat", highlightthickness=1, highlightbackground=line, highlightcolor="#4a90d9", insertbackground=fg)
label("Full name"); name = tk.Entry(r, bg=face, fg=fg, font=F, **edge); name.pack(fill="x", padx=20, ipady=4)
label("Remarks"); notes = tk.Text(r, height=5, width=40, bg=face, fg=fg, font=F, **edge); notes.pack(fill="x", padx=20)
label("Country"); country = ttk.Combobox(r, values=["Japan", "Kenya", "Norway", "Peru"], state="readonly", font=F); country.set("Japan"); country.pack(fill="x", padx=20, ipady=4)
mark = dict(bg=bg, fg=fg, font=F, anchor="w", activebackground=bg, activeforeground=fg, selectcolor=face, highlightthickness=0, bd=1)
news, terms, size_ = tk.IntVar(value=1), tk.IntVar(), tk.StringVar(value="Small")
tk.Checkbutton(r, text="Send me news", variable=news, **mark).pack(fill="x", padx=16, pady=(12, 0)); tk.Checkbutton(r, text="Keep a copy", variable=terms, **mark).pack(fill="x", padx=16)
for t in "Small", "Large": tk.Radiobutton(r, text=t, value=t, variable=size_, **mark).pack(fill="x", padx=16)
last = None
def watch():
    global last
    now = "|".join((name.get(), notes.get("1.0", "end").strip().replace("\n", "/"), country.get(), str(news.get()), str(terms.get()), size_.get()))
    if now != last: open(log, "w").write(now + "\n"); last = now
    r.after(60, watch)
watch(); r.mainloop()
