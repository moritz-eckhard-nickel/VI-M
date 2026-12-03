"""Wie gleichmaessig ein Lauf ist und was in seinen schlechtesten Sekunden sonst passiert.

python ruckler.py TAG [N]

Liest das Messfenster des Laufs (letzte Zeile WERTE mit TAG in results.txt) und daraus die Sekundenzeilen
"frame times: N frames, median .., p95 .., p99 .., longest .." und "smoothness: ...". Gibt die Verteilung aus
(Median der Mediane, Anteil der Sekunden mit einem Bild ueber 120/150/200 ms, laengstes Bild) und fuer die N
schlechtesten Sekunden, welche anderen Ereignisse im Log in derselben Sekunde stehen (gezaehlt nach Zeilenanfang).
"""
import collections
import os
import re
import statistics as st
import sys

RESULTS = r"E:\gta6\gta6\inputs\results.txt"
LOGS = os.path.join(os.environ["LOCALAPPDATA"], "victory", "logs")
tag = sys.argv[1]
top = int(sys.argv[2]) if len(sys.argv) > 2 else 8
hit = [l for l in open(RESULTS, encoding="utf-8", errors="replace").read().splitlines() if "WERTE" in l and tag in l]
if not hit:
    sys.exit(f"keine Zeile WERTE fuer {tag}")
m = re.search(r"(victory-nvidia-play-\S+\.log) (\S+)\.\.(\S+)", hit[-1])
log, a, b = m.groups()
secs = {}
events = collections.defaultdict(collections.Counter)
QUIET = ("frame_times", "smoothness", "copystat", "cardmeter", "cardmem", "list::thin", "queue::behind", "streamline")
for line in open(os.path.join(LOGS, log), encoding="utf-8", errors="replace"):
    t = line[:19]
    if not (a[:19] <= t <= b[:19]):
        continue
    m = re.search(r"frame times: (\d+) frames, median ([\d.]+) ms, p95 ([\d.]+), p99 ([\d.]+), longest ([\d.]+)", line)
    if m:
        secs[t] = tuple(map(float, m.groups()))
        continue
    body = line[27:].strip()
    mod = re.match(r"(?:INFO|WARN|ERROR|DEBUG)\s+([a-z_:]+): (.{0,46})", body)
    if mod and not any(q in mod.group(1) for q in QUIET) and "fps," not in body[:60]:
        events[t][f"{mod.group(1).replace('victory_gpu::', '')}: {mod.group(2)}"] += 1
if not secs:
    sys.exit("keine Sekundenzeilen im Fenster")
med = [v[1] for v in secs.values()]
longest = [v[4] for v in secs.values()]
n = len(secs)
share = lambda x: 100 * sum(1 for v in longest if v > x) / n
print(f"{tag}: {n} Sekunden; Median der Sekundenmediane {st.median(med):.1f} ms; laengstes Bild je Sekunde: Median {st.median(longest):.1f}, "
      f"p90 {sorted(longest)[int(n * 0.9)]:.1f}, groesstes {max(longest):.1f} ms")
print(f"  Sekunden mit einem Bild ueber 120 ms: {share(120):.0f} %, ueber 150 ms: {share(150):.0f} %, ueber 200 ms: {share(200):.0f} %")
# Was steht ueberhaupt wie oft im Fenster, und wie oft in den schlechten Sekunden?
bad = sorted(secs, key=lambda t: -secs[t][4])[:max(top, n // 6)]
alle = collections.Counter()
schlecht = collections.Counter()
for t in secs:
    for e, c in events.get(t, {}).items():
        alle[e] += 1
        if t in bad:
            schlecht[e] += 1
print(f"  Ereignisse, die in den {len(bad)} schlechtesten Sekunden gehaeuft stehen (Sekunden mit / alle Sekunden mit):")
rows = []
for e, c in schlecht.items():
    lift = (c / len(bad)) / (alle[e] / n)
    if c >= 3 and lift >= 1.5:
        rows.append((lift, c, alle[e], e))
for lift, c, al, e in sorted(rows, reverse=True)[:14]:
    print(f"    {lift:4.1f}x  {c:3d} / {al:3d}  {e}")
print(f"  die {top} schlechtesten Sekunden:")
for t in sorted(secs, key=lambda t: -secs[t][4])[:top]:
    v = secs[t]
    ev = ", ".join(f"{e[:58]}" for e, _ in events.get(t, collections.Counter()).most_common(3))
    print(f"    {t[11:]} laengstes {v[4]:6.1f} ms (Median {v[1]:5.1f}, {v[0]:.0f} Bilder)  {ev}")
