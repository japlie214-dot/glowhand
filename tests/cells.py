#!/usr/bin/python3
"""A small spreadsheet drawn by itself: 12 by 14 cells, a tab and a button that are both called Insert. usage: cells.py LOG"""
import sys, time, tkinter as tk
log = open(sys.argv[1], "w", buffering=1)
r = tk.Tk(); r.title("Cells"); r.geometry("900x520"); c = tk.Canvas(r, bg="#f2f2f2", highlightthickness=0); c.pack(fill="both", expand=True)
F = ("DejaVu Sans", -15); full = {(1, 1): "Item", (2, 1): "Cost", (1, 2): "Rent", (2, 2): "1450", (1, 3): "Food", (2, 3): "612"}
c.create_text(60, 20, text="Insert", font=F); c.create_text(160, 20, text="Review", font=F)
c.create_rectangle(760, 6, 860, 36, fill="#dddddd", outline="#999999"); c.create_text(810, 21, text="Insert", font=F)
for x in range(12):
    for y in range(14):
        c.create_rectangle(30 + x * 70, 60 + y * 32, 100 + x * 70, 92 + y * 32, fill="white", outline="#c8c8c8")
        if (x + 1, y + 1) in full: c.create_text(36 + x * 70, 76 + y * 32, text=full[x + 1, y + 1], anchor="w", font=F)
def click(e):
    if e.y > 60: print("cell", (e.x - 30) // 70 + 1, (e.y - 60) // 32 + 1, file=log)
    else: print("tab" if e.x < 100 else "button" if e.x > 760 else "other", file=log)
# the first key opens an editor that takes 0.15 s to appear; what is typed before that is lost, as in some real apps
E = dict(text="", ready=0.0, open=False)
def key(e):
    if e.keysym == "Return": print("typed", E["text"], file=log); E.update(text="", open=False); c.delete("edit"); return
    if not e.char: return
    if not E["open"]: E.update(open=True, text=e.char, ready=time.time() + 0.15); r.after(150, show); return
    if time.time() >= E["ready"]: E["text"] += e.char; show()
def show(): c.delete("edit"); c.create_rectangle(30, 420, 240, 452, fill="#ffffcc", tags="edit"); c.create_text(36, 436, text=E["text"], anchor="w", font=F, tags="edit")
r.bind("<Key>", key); c.bind("<Button-1>", click); r.mainloop()
