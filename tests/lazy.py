#!/usr/bin/python3
"""A feed that loads more as it is scrolled: 12 entries at first, 12 more a moment after the end comes into sight, 96 in all.
usage: lazy.py LOG
With "sorted" after it: 1200 names in order, all there from the start, beside a list that stays where it is."""
import sys, tkinter as tk
log = open(sys.argv[1], "w", buffering=1)
words = "Apple Brook Cloud Drift Eagle Field Glass Honey Ivory Jewel Knoll Lemon".split()
if sys.argv[2:] == ["sorted"]:
    import random; rnd = random.Random(5); a = "ba be bi co da de fa fi ga go ha hu ja ka le li lo ma me mi na no pa pe ra ri sa se ta te to va vo wa".split()
    names = sorted({"".join(rnd.choice(a) for _ in range(rnd.choice((3, 4)))) for _ in range(1400)})[:1200]
    if "vosata" not in names: names = sorted(names + ["vosata"])
    r = tk.Tk(); r.title("Feed"); r.geometry("560x480")
    side = tk.Canvas(r, width=140, bg="#eee", highlightthickness=0); side.pack(side="left", fill="y"); [side.create_text(12, 30 + i * 34, text=t, anchor="w", font=("DejaVu Sans", -15)) for i, t in enumerate("Videos Music Desktop Trash Recent Home".split())]
    c = tk.Canvas(r, bg="white", highlightthickness=0, yscrollincrement=20, scrollregion=(0, 0, 420, len(names) * 30 + 10)); c.pack(fill="both", expand=True)
    for i, n in enumerate(names): c.create_text(20, 18 + i * 30, text=n, anchor="w", font=("DejaVu Sans", -17))
    c.bind("<Button-4>", lambda e: c.yview_scroll(-3, "units")); c.bind("<Button-5>", lambda e: c.yview_scroll(3, "units"))
    c.bind("<Button-1>", lambda e: print("entry", names[int((c.canvasy(e.y) - 3) // 30)], file=log)); r.mainloop(); sys.exit()
r = tk.Tk(); r.title("Feed"); r.geometry("460x480"); c = tk.Canvas(r, bg="white", highlightthickness=0, yscrollincrement=20); c.pack(fill="both", expand=True)
S = dict(n=0, busy=False); H = 60
def more():
    for i in range(S["n"], min(96, S["n"] + 12)):
        c.create_text(20, 20 + i * H, text="%s %s" % (words[i % 12], ("Hill Lake Moor Nook Oaks Pond Quay Reef".split())[i // 12]), anchor="w", font=("DejaVu Sans", -17), tags="t")
        c.create_text(20, 42 + i * H, text="entry number %d" % (i + 1), anchor="w", fill="#777", font=("DejaVu Sans", -12), tags="t"); c.create_line(10, 56 + i * H, 440, 56 + i * H, fill="#ddd")
    S["n"] = min(96, S["n"] + 12); S["busy"] = False; c.delete("wait"); c.configure(scrollregion=(0, 0, 460, S["n"] * H + 30))
def scroll(k):
    c.yview_scroll(k, "units")
    if c.yview()[1] > 0.97 and S["n"] < 96 and not S["busy"]: S["busy"] = True; c.create_text(230, S["n"] * H + 14, text="Loading", tags="wait"); r.after(700, more)
c.bind("<Button-4>", lambda e: scroll(-3)); c.bind("<Button-5>", lambda e: scroll(3))
c.bind("<Button-1>", lambda e: print("entry", int(c.canvasy(e.y) // H) + 1, file=log)); more(); r.mainloop()
