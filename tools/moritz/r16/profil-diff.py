"""Profil eines Zeitfensters: Differenz zweier kumulativer folded-Dateien (B - A) des Sampling-Profilers.

python profil-diff.py A.folded B.folded [N]

Gibt die N Funktionen mit den meisten eigenen Samples (innerster Rahmen) und die N mit den meisten Samples
irgendwo auf dem Stack aus, in Prozent der Samples des Fensters. Zeilenformat der Dateien:
"thread;aussen;...;innen anzahl".
"""
import sys
from collections import Counter


def load(path):
    stacks = Counter()
    with open(path, encoding="utf-8", errors="replace") as f:
        for line in f:
            line = line.rstrip("\n")
            if not line:
                continue
            stack, _, n = line.rpartition(" ")
            try:
                stacks[stack] += int(n)
            except ValueError:
                pass
    return stacks


def short(name):
    for cut in ("  [", "<"):
        i = name.find(cut)
        if i > 0:
            name = name[:i]
    return name[:110]


a, b = load(sys.argv[1]), load(sys.argv[2])
top = int(sys.argv[3]) if len(sys.argv) > 3 else 45
own, inside, total = Counter(), Counter(), 0
for stack, n in b.items():
    d = n - a.get(stack, 0)
    if d <= 0:
        continue
    total += d
    frames = stack.split(";")[1:]  # ohne den Thread-Namen
    if not frames:
        continue
    own[short(frames[-1])] += d
    for fn in set(short(f) for f in frames):
        inside[fn] += d
print(f"Samples im Fenster: {total}")
print("-- eigene Samples (innerster Rahmen)")
for fn, n in own.most_common(top):
    print(f"{100 * n / total:6.2f}%  {n:7d}  {fn}")
print("-- Samples irgendwo auf dem Stack")
for fn, n in inside.most_common(top + 25):
    print(f"{100 * n / total:6.2f}%  {n:7d}  {fn}")
