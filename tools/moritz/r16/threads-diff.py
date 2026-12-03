"""Prozessorzeit je Thread-Gruppe in einem Zeitfenster: Differenz zweier Schnappschuesse von threads-cpu.ps1.

python threads-diff.py A.txt B.txt [Sekunden] [Bildzeit_ms]

Die Sekunden zwischen den Schnappschuessen werden aus den Dateinamen (HHMMSS-...) gelesen, wenn nicht angegeben.
Gruppe = Thread-Name ohne Nummer am Ende; Threads ohne Namen heissen "(ohne Namen)".
"""
import os
import re
import sys
from collections import defaultdict


def load(path):
    out = {}
    with open(path, encoding="utf-8-sig", errors="replace") as f:
        for line in f:
            parts = line.rstrip("\n").split("|")
            if len(parts) == 3:
                try:
                    out[int(parts[0])] = (parts[1], float(parts[2]))
                except ValueError:
                    pass
    return out


def secs(path):
    s = os.path.basename(path)[:6]
    return int(s[:2]) * 3600 + int(s[2:4]) * 60 + int(s[4:6])


a, b = load(sys.argv[1]), load(sys.argv[2])
window = float(sys.argv[3]) if len(sys.argv) > 3 else float(secs(sys.argv[2]) - secs(sys.argv[1]))
frame = float(sys.argv[4]) if len(sys.argv) > 4 else None
groups = defaultdict(lambda: [0.0, 0, 0.0])
total = 0.0
for tid, (name, ms) in b.items():
    d = ms - a.get(tid, ("", 0.0))[1]
    if d < 0:
        continue
    g = re.sub(r"[-_ #]?\d+$", "", name) or "(ohne Namen)"
    groups[g][0] += d
    groups[g][1] += 1
    groups[g][2] = max(groups[g][2], d)
    total += d
print(f"Fenster {window:.0f} s; alle Threads zusammen {total / 1000 / window:.2f} Kerne" + (f" = {total / 1000 / window * frame:.0f} ms Prozessorzeit pro Bild von {frame:.0f} ms" if frame else ""))
print(f"{'Gruppe':42} {'Threads':>7} {'Kerne':>7} {'Anteil':>7} {'vollster':>9}" + ("  ms/Bild" if frame else ""))
for g, (ms, n, top) in sorted(groups.items(), key=lambda kv: -kv[1][0]):
    cores = ms / 1000 / window
    if cores < 0.005:
        continue
    print(f"{g[:42]:42} {n:7d} {cores:7.2f} {100 * ms / total:6.1f}% {100 * top / 1000 / window:8.0f}%" + (f" {cores * frame:8.0f}" if frame else ""))
