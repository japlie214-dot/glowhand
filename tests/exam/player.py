#!/usr/bin/python3
"""A music player drawn by itself: icons without words, a scrolling list, a heart per song, a menu behind three dots, and
nothing for accessibility. usage: player.py LOG"""
import sys, tkinter as tk
log = open(sys.argv[1], "w", buffering=1)
bg, fg, dim, face = "#1b1d22", "#e9e9ec", "#8b8e96", "#2a2d34"
names = "Amber Basin Cedar Delta Ember Fjord Grove Harbor Island Juniper Kestrel Lagoon Meadow Nectar Orchid Pebble Quartz River Saffron Tundra Umber Violet Willow Yarrow Zephyr".split()
songs = [a + " " + b for b in ("Morning", "Evening") for a in names]
root = tk.Tk(); root.title("Player"); root.geometry("620x520"); c = tk.Canvas(root, bg=bg, highlightthickness=0); c.pack(fill="both", expand=True)
S = dict(top=0, liked=set(), song=None, playing=False, menu=None, shuffle=False)
F = ("DejaVu Sans", -14)
def heart(x, y, on): c.create_polygon(x, y+4, x+4, y, x+8, y+3, x+12, y, x+16, y+4, x+8, y+14, fill="#e0405a" if on else "", outline="#e0405a" if on else dim)
def draw():
    c.delete("all")
    for i, s in enumerate(songs[S["top"]:S["top"] + 10]):
        y = 20 + i * 40
        if s == S["song"]: c.create_rectangle(16, y - 2, 600, y + 32, fill=face, outline="")
        c.create_text(60, y + 15, text=s, fill=fg, anchor="w", font=F); heart(500, y + 8, s in S["liked"])
        for k in range(3): c.create_oval(556 + k * 7, y + 13, 560 + k * 7, y + 17, fill=dim, outline="")
        c.create_oval(26, y + 5, 46, y + 25, outline=dim); c.create_oval(33, y + 12, 39, y + 18, fill=dim, outline="")
    c.create_rectangle(0, 430, 620, 520, fill=face, outline="")
    c.create_line(200, 465, 212, 485, 224, 465, 236, 485, fill="#52c878" if S["shuffle"] else fg, width=2)
    c.create_polygon(272, 475, 286, 465, 286, 485, fill=fg); c.create_line(270, 465, 270, 485, fill=fg, width=2)
    if S["playing"]: c.create_rectangle(304, 463, 310, 487, fill=fg); c.create_rectangle(316, 463, 322, 487, fill=fg)
    else: c.create_polygon(304, 463, 304, 487, 324, 475, fill=fg)
    c.create_polygon(344, 465, 344, 485, 358, 475, fill=fg); c.create_line(360, 465, 360, 485, fill=fg, width=2)
    c.create_text(20, 475, text=S["song"] or "Nothing chosen", fill=dim, anchor="w", font=F)
    if S["menu"]:
        s, y = S["menu"]; c.create_rectangle(420, y, 600, y + 96, fill="#3a3e47", outline=dim)
        for k, t in enumerate(("Play next", "Add to queue", "Remove")): c.create_text(436, y + 18 + k * 30, text=t, fill=fg, anchor="w", font=F)
def say(*a): print(*a, file=log)
def click(e):
    x, y = e.x, e.y
    if S["menu"]:
        s, my = S["menu"]; S["menu"] = None
        if 420 <= x <= 600 and my <= y <= my + 96: say(("next", "queue", "remove")[min(2, max(0, int((y - my - 3) // 30)))], s)
    elif y < 420:
        i = S["top"] + (y - 18) // 40
        if 0 <= (y - 18) // 40 < 10 and i < len(songs):
            s = songs[i]
            if 494 <= x <= 522: S["liked"] ^= {s}; say("like" if s in S["liked"] else "unlike", s)
            elif 550 <= x <= 582: S["menu"] = (s, min(y, 320)); say("menu", s)
            else: S["song"] = s; say("choose", s)
    elif 455 <= y <= 495:
        if 194 <= x <= 242: S["shuffle"] = not S["shuffle"]; say("shuffle", int(S["shuffle"]))
        elif 298 <= x <= 330: S["playing"] = not S["playing"]; say("play" if S["playing"] else "pause", S["song"])
    draw()
def scroll(n): S["top"] = max(0, min(len(songs) - 10, S["top"] + n)); S["menu"] = None; draw()
c.bind("<Button-1>", click); c.bind("<Button-4>", lambda e: scroll(-3)); c.bind("<Button-5>", lambda e: scroll(3)); draw(); root.mainloop()
