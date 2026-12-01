"""Bench aus einem Play-Log: FPS je Minute und weisse Texturen (Eviction-Zeile).

python scripts/moritz-playbench.py [log] [--from MIN]   (ohne log: das neueste Play-Log)
python scripts/moritz-playbench.py [log] --window START END   (UTC, ISO, z. B. 2026-12-01T01:02:03Z;
    Open-World-Autotest: nur dieses Fenster, am Ende eine Zeile "WERTE: ..." fuer results.txt)
"""
import glob, os, re, sys, statistics
from datetime import datetime

valued = {'--from': 1, '--window': 2}
args, i = [], 1
while i < len(sys.argv):
    a = sys.argv[i]
    if a in valued:
        i += 1 + valued[a]
        continue
    args.append(a)
    i += 1
skip = 0.0
if '--from' in sys.argv:
    skip = float(sys.argv[sys.argv.index('--from') + 1])
window = None
if '--window' in sys.argv:
    j = sys.argv.index('--window')
    window = [datetime.fromisoformat(x.rstrip('Z')[:26]) for x in sys.argv[j + 1:j + 3]]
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

end = float('inf')
if window and first:
    skip = (window[0] - first).total_seconds() / 60
    end = (window[1] - first).total_seconds()
samples = [s for s in samples if skip * 60 <= s[0] <= end]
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
if window:
    before = [x for x in evs if x[0] <= skip * 60]
    inside = [x for x in evs if skip * 60 < x[0] <= end]
    a = before[-1] if before else (inside[0] if inside else None)
    b = inside[-1] if inside else None
    secs = samples[-1][0] - samples[0][0] + 1
    srt = sorted(s[1] for s in samples)
    p95s = sorted(s[3] for s in samples)
    if a and b and b is not a:
        mins = max(1e-9, secs / 60)
        ev_txt = (f'K {b[3]-a[3]}, wieder gemacht {b[2]-a[2]}, verdraengt {b[1]-a[1]} '
                  f'= {(b[1]-a[1])/mins:.0f}/min')
    else:
        ev_txt = 'K -, verdraengt - (keine Eviction-Zeile im Fenster)'
    print(f'WERTE: {secs:.0f} s, fps Median {statistics.median(srt):.1f}, 10% {srt[len(srt)//10]:.1f}, '
          f'p95 {statistics.median(p95s):.1f} ms (max {p95s[-1]:.1f}), '
          f'Median-Bildzeit {statistics.median(s[2] for s in samples):.1f} ms, {ev_txt}')
    sys.exit()
if len(evs) >= 2:
    a = next((x for x in evs if x[0] >= skip * 60), evs[0]); b = evs[-1]
    mins = max(1e-9, (b[0] - a[0]) / 60)
    print(f'WEISS: {b[3]-a[3]} sofort wieder gebraucht (<2 s), {b[2]-a[2]} wieder gemacht, '
          f'{b[1]-a[1]} verdraengt in {mins:.1f} min = {(b[1]-a[1])/mins:.0f}/min')
