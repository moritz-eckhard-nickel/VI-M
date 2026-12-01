"""Bench aus einem Play-Log: FPS je Minute und weisse Texturen (Eviction-Zeile).

python scripts/moritz-playbench.py [log] [--from MIN]   (ohne log: das neueste Play-Log)
"""
import glob, os, re, sys, statistics
from datetime import datetime

args = [a for i, a in enumerate(sys.argv[1:], 1) if not a.startswith('--') and sys.argv[i - 1] != '--from']
skip = 0.0
if '--from' in sys.argv:
    skip = float(sys.argv[sys.argv.index('--from') + 1])
logs = os.path.join(os.environ['LOCALAPPDATA'], 'victory', 'logs', 'victory-nvidia-play-*.log')
path = args[0] if args else max(glob.glob(logs), key=os.path.getmtime)

ts = lambda line: datetime.fromisoformat(line[:26].rstrip('Z'))
ft = re.compile(r'frame times: (\d+) frames, median ([\d.]+) ms, p95 ([\d.]+)')
ev = re.compile(r'let go with their slots under pressure.*?since the start: (\d+) textures.*?(\d+) made again \((\d+) of them within 2 s')
mem = re.compile(r'memory now[^\n]*')

samples, evs, mems, first = [], [], [], None
with open(path, encoding='utf-8', errors='replace') as f:
    for line in f:
        if 'frame times:' in line:
            m = ft.search(line)
            if m:
                t = ts(line)
                first = first or t
                samples.append(((t - first).total_seconds(), int(m[1]), float(m[2]), float(m[3])))
        elif 'let go with their slots under pressure' in line:
            m = ev.search(line)
            if m and first:
                evs.append(((ts(line) - first).total_seconds(), int(m[1]), int(m[2]), int(m[3])))

samples = [s for s in samples if s[0] >= skip * 60]
print(os.path.basename(path))
if not samples:
    print('noch keine frame-times-Zeilen (Preload/Laden)')
    sys.exit()
print(f'{len(samples)} Sekunden-Zeilen ab Minute {skip:g}')
print('Min  fps(Bilder/s)  median_ms  p95_ms(max)  weiss_K  made_again_M  verdraengt')
by = {}
for s in samples:
    by.setdefault(int(s[0] // 60), []).append(s)
for minute, rows in sorted(by.items()):
    fps = sum(r[1] for r in rows) / max(1, len(rows))
    med = statistics.median(r[2] for r in rows)
    p95 = max(r[3] for r in rows)
    e = [x for x in evs if minute * 60 <= x[0] < (minute + 1) * 60]
    prev = [x for x in evs if x[0] < minute * 60]
    if e and prev:
        d = lambda i: e[-1][i] - prev[-1][i]
        k, mm, n = d(3), d(2), d(1)
    else:
        k = mm = n = '-'
    print(f'{minute:3d}  {fps:6.1f}       {med:7.1f}    {p95:7.1f}     {k!s:>6}  {mm!s:>8}  {n!s:>8}')
allfps = [s[1] for s in samples]
srt = sorted(allfps)
print(f'GESAMT: fps Mittel {statistics.mean(allfps):.1f}, Median {statistics.median(allfps):.1f}, '
      f'10% {srt[len(srt)//10]:.1f}, Median-Bildzeit {statistics.median(s[2] for s in samples):.1f} ms')
if len(evs) >= 2:
    a = next((x for x in evs if x[0] >= skip * 60), evs[0]); b = evs[-1]
    mins = max(1e-9, (b[0] - a[0]) / 60)
    print(f'WEISS: {b[3]-a[3]} sofort wieder gebraucht (<2 s), {b[2]-a[2]} wieder gemacht, '
          f'{b[1]-a[1]} verdraengt in {mins:.1f} min = {(b[1]-a[1])/mins:.0f}/min')
