"""Die Kette des Submit-Threads je Lauf: Bildzeit = Vorbereiten + Warten auf die Karte + Zurueckkopieren.

python kette.py TAG [TAG ...]

Liest je TAG die letzte Zeile WERTE aus results.txt (Log und Messfenster) und mittelt im Fenster die Bildzeile
("N fps, X ms/frame (A preparing: copies ..., textures ...; F on the GPU; G copying back ...)"), die Zeile des
Submit-Threads ("preparing per frame, the submitting thread") und die Kartenzeit (nur Diag-Exe).
"""
import os
import re
import statistics as st
import sys

RESULTS = r"E:\gta6\gta6\inputs\results.txt"
LOGS = os.path.join(os.environ["LOCALAPPDATA"], "victory", "logs")
lines = open(RESULTS, encoding="utf-8", errors="replace").read().splitlines()
head = (f"{'Lauf':30} {'Bild':>6} {'Vorb.':>6} {'Kopien':>6} {'MB':>4} {'Tex.':>5} {'MB':>4} {'Karte?':>6} {'Zurueck':>7} {'Summe':>6}"
        f" {'Karte':>6} {'leer':>5} | {'Stau':>5} {'Arbeit':>6} {'Present':>7} | {'Submit':>6} {'Wache':>5} {'Schritte':>8} {'Auffr.':>6} {'Kartenk.':>8} {'Planen':>6} | {'Uebers.':>7} {'CPU':>5}")
print(head)
for tag in sys.argv[1:]:
    hit = [l for l in lines if "WERTE" in l and tag in l]
    if not hit:
        print(f"{tag:30} (keine Zeile WERTE)")
        continue
    l = hit[-1]
    m = re.search(r"(victory-nvidia-play-\S+\.log) (\S+)\.\.(\S+)", l)
    if not m:
        print(f"{tag:30} (Zeile ohne Messfenster)")
        continue
    log, a, b = m.groups()
    path = os.path.join(LOGS, log)
    if not os.path.exists(path):
        print(f"{tag:30} (Log {log} ist rotiert)")
        continue
    rows, sub, card, tr, cpu, line, idle = [], [], [], [], [], [], []
    for text in open(path, encoding="utf-8", errors="replace"):
        if not (a[:19] <= text[:19] <= b[:19]):
            continue
        m = re.search(r"host: ([\d.]+) fps, ([\d.]+) ms/frame \(([\d.]+) preparing: copies ([\d.]+) ms ([\d.]+) MB, textures ([\d.]+) ms ([\d.]+) MB; ([\d.]+) on the GPU; ([\d.]+) copying back", text)
        if m:
            rows.append(tuple(map(float, m.groups())))
            continue
        m = re.search(r"submitting thread: ([\d.]+) ms in its submissions: ([\d.]+) asking the write watch.*?, ([\d.]+) in the lists' steps \(refreshes ([\d.]+) in.*?([\d.]+) for copies in the card's memory.*?, ([\d.]+) planning steps done on the card", text)
        if m:
            sub.append(tuple(map(float, m.groups())))
            continue
        m = re.search(r"card meter.*?\): ([\d.]+) ms in the title's .*?copies, ([\d.]+) ms in .*?date, ([\d.]+) ms in", text)
        if m:
            card.append(sum(map(float, m.groups())))
            continue
        m = re.search(r"\(VICTORY_THIN\): (\d+) in ([\d.]+) ms", text)
        if m:
            tr.append(float(m.group(2)))
            continue
        m = re.search(r"the process ran ([\d.]+) ms user \+ ([\d.]+) ms kernel", text)
        if m:
            cpu.append(float(m.group(1)) + float(m.group(2)))
            continue
        m = re.search(r"presents, ([\d.]+) in the line when one was added.*?that thread worked ([\d.]+) ms.*?([\d.]+) ms at presents", text)
        if m:
            line.append(tuple(map(float, m.groups())))
            continue
        m = re.search(r"card's clock per frame: nothing of ours queued ([\d.]+) ms", text)
        if m:
            idle.append(float(m.group(1)))
    if not rows:
        print(f"{tag:30} (keine Bildzeilen im Fenster)")
        continue
    r = lambda i: st.mean(x[i] for x in rows)
    s = (lambda i: st.mean(x[i] for x in sub)) if sub else (lambda i: float("nan"))
    mean = lambda v: st.mean(v) if v else float("nan")
    ln = (lambda i: st.mean(x[i] for x in line)) if line else (lambda i: float("nan"))
    name = re.search(r"OW (.*?)( \[|, Lauf|, Vorlauf)", l).group(1)[:30]
    print(f"{name:30} {r(1):6.1f} {r(2):6.1f} {r(3):6.1f} {r(4):4.0f} {r(5):5.1f} {r(6):4.0f} {r(7):6.1f} {r(8):7.1f} {r(2) + r(7) + r(8):6.1f}"
          f" {mean(card):6.1f} {mean(idle):5.1f} | {ln(0):5.1f} {ln(1):6.1f} {ln(2):7.1f} | {s(0):6.1f} {s(1):5.1f} {s(2):8.1f} {s(3):6.1f} {s(4):8.1f} {s(5):6.1f} | {mean(tr):7.0f} {mean(cpu):5.0f}")
