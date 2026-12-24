#!/bin/bash
# Waits up to 1.5 s for the click ripple's window (a square one among the glow's), exit 0 once it is there.
for _ in $(seq 150); do
  xwininfo -root -children | awk '/"glowhand-glow"/{split($4,g,"[x+]"); if (g[1]==g[2] && g[1]>=40 && g[1]<=200) f=1} END{exit !f}' && exit 0
  sleep 0.01
done; exit 1
