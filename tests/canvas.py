#!/usr/bin/python3
"""A drawing app that tells accessibility nothing: four tools as bare icons, three colours, a button drawn the other way
round (dark words on a light face in a dark window), and a log of what was clicked. usage: canvas.py TITLE LOG [--light] [--scale N]"""
import sys, tkinter as tk
log = open(sys.argv[2], "w", buffering=1)
k = int(sys.argv[sys.argv.index("--scale") + 1]) if "--scale" in sys.argv else 1
light = "--light" in sys.argv
bg, fg, face = ("#f4f4f4", "#202020", "#303030") if light else ("#202020", "#e8e8e8", "#ececec")
root = tk.Tk(); root.title(sys.argv[1]); root.geometry("%dx%d" % (560 * k, 320 * k))
c = tk.Canvas(root, bg=bg, highlightthickness=0); c.pack(fill="both", expand=True)
chosen = "pen"
def draw():
    c.delete("all")
    def s(*v): return [n * k for n in v]
    for i, tool in enumerate(("pen", "fill", "crop", "wave")):
        x = 30 + i * 50
        if tool == chosen: c.create_rectangle(*s(x - 6, 14, x + 30, 50), fill="#3a5f8a" if not light else "#b8d4f0", outline="#6aa0e0")
        if tool == "pen": c.create_line(*s(x, 44, x + 20, 20), fill=fg, width=3 * k); c.create_polygon(*s(x, 44, x + 2, 36, x + 8, 42), fill=fg)
        if tool == "fill": c.create_polygon(*s(x + 2, 32, x + 12, 20, x + 22, 32, x + 12, 44), fill=fg)
        if tool == "crop": c.create_rectangle(*s(x + 2, 22, x + 20, 42), outline=fg, width=2 * k); c.create_oval(*s(x + 8, 28, x + 14, 36), fill=fg)
        if tool == "wave": c.create_line(*s(x, 32, x + 6, 22, x + 12, 42, x + 20, 26), fill=fg, width=2 * k)
    for i, colour in enumerate(("#d02020", "#20a040", "#2050d0")): c.create_oval(*s(260 + i * 34, 18, 286 + i * 34, 44), fill=colour, outline=colour)
    c.create_rectangle(*s(30, 230, 210, 262), fill=face, outline=face)
    c.create_text(*s(120, 246), text="Reset for free", fill=bg, font=("DejaVu Sans", -14 * k))
    c.create_text(*s(30, 130), text="Nothing drawn yet", fill=fg, anchor="w", font=("DejaVu Sans", -14 * k))
def click(e):
    global chosen
    x, y = e.x / k, e.y / k
    what = "nothing"
    if 14 <= y <= 50 and 24 <= x < 224: chosen = what = ("pen", "fill", "crop", "wave")[int((x - 24) // 50)]; draw()
    elif 18 <= y <= 44 and 260 <= x <= 354: what = ("red", "green", "blue")[min(2, int((x - 260) // 34))]
    elif 230 <= y <= 262 and 30 <= x <= 210: what = "reset"
    print(what, file=log)
c.bind("<Button-1>", click); draw(); root.mainloop()
