"""Kennzahlen eines Open-World-Laufs aus seinem Messfenster, eine Zeile je Lauf.

python lauf-werte.py TAG [TAG ...] [--dmon dmon-g1.txt]

Sucht je TAG die letzte Zeile "WERTE" in results.txt, liest daraus Log und Messfenster (UTC) und mittelt im Fenster:
 Bildzeit (aus WERTE), Kartenzeit pro Bild (Kartenmesser, nur Diag-Exe), Uebersetzung (ms ueber alle Threads und
 Aufrufe), Prozessorzeit des Prozesses pro Bild (Diag: "the process ran"), Submit-Thread, Bus rx/tx und Watt (dmon,
 Ortszeit = UTC + 1 h), Fenster auf der Karte / im PC-RAM (cardmem).
"""
import os
import re
import statistics as st
import sys

RESULTS = r"E:\gta6\gta6\inputs\results.txt"
LOGS = os.path.join(os.environ["LOCALAPPDATA"], "victory", "logs")
args = sys.argv[1:]
dmon = "dmon-g1.txt"
if "--dmon" in args:
    i = args.index("--dmon")
    dmon = args[i + 1]
    del args[i:i + 2]


def mean(v):
    return st.mean(v) if v else float("nan")


def dmon_rows():
    rows = []
    try:
        for line in open(dmon, errors="replace"):
            x = line.split()
            if len(x) >= 18 and not line.startswith("#"):
                rows.append(x)
    except OSError:
        pass
    return rows


DM = dmon_rows()
lines = open(RESULTS, encoding="utf-8", errors="replace").read().splitlines()
print(f"{'Lauf':34} {'Bild':>6} {'Karte':>6} {'(Titel':>7} {'unsere)':>7} {'Uebers.':>8} {'us/Ruf':>6} {'CPU/Bild':>8} {'Submit':>6} {'rx GB/s':>7} {'tx':>5} {'Watt':>5} {'sm%':>4} {'FensterKarte':>12} {'FensterRAM':>10}")
for tag in args:
    hit = [l for l in lines if "WERTE" in l and tag in l]
    if not hit:
        print(f"{tag:34} (keine Zeile WERTE)")
        continue
    l = hit[-1]
    frame = float(re.search(r"Median-Bildzeit ([\d.]+) ms", l).group(1))
    m = re.search(r"(victory-nvidia-play-\S+\.log) (\S+)\.\.(\S+)", l)
    log, a, b = m.group(1), m.group(2), m.group(3)
    card_t, card_o, tr_ms, tr_n, cpu, sub, wk, wr = [], [], [], [], [], [], [], []
    gw, gp, fn, fm = [], [], [], []
    if not os.path.exists(os.path.join(LOGS, log)):
        # Das Spiel behaelt nur die letzten 10 Logs: dann die gemerkte Zeile (lauf-werte.tsv).
        kept = [k for k in (open("lauf-werte.tsv", encoding="utf-8").read().splitlines() if os.path.exists("lauf-werte.tsv") else []) if k.startswith(log + "	")]
        print(kept[-1].split("	", 1)[1] + "   (gemerkt)" if kept else f"{tag:34} (Log {log} ist rotiert, nichts gemerkt)")
        continue
    with open(os.path.join(LOGS, log), encoding="utf-8", errors="replace") as f:
        for line in f:
            t = line[:27]
            if not (a[:19] <= t[:19] <= b[:19]):
                continue
            if "the card's time per frame by kind of list" in line:
                m = re.search(r"\): ([\d.]+) ms in the title's .*?copies, ([\d.]+) ms in .*?date, ([\d.]+) ms in", line)
                if m:
                    card_t.append(float(m.group(1)))
                    card_o.append(float(m.group(2)) + float(m.group(3)))
            elif "list calls translated by threads of ours per frame" in line:
                m = re.search(r"\(VICTORY_THIN\): (\d+) in ([\d.]+) ms", line)
                if m:
                    tr_n.append(float(m.group(1)))
                    tr_ms.append(float(m.group(2)))
            elif "frame account per frame" in line:
                m = re.search(r"the process ran ([\d.]+) ms user \+ ([\d.]+) ms kernel", line)
                if m:
                    cpu.append(float(m.group(1)) + float(m.group(2)))
            elif "preparing per frame, the submitting thread" in line:
                m = re.search(r"thread: ([\d.]+) ms in its submissions", line)
                if m:
                    sub.append(float(m.group(1)))
            elif "asking about title memory per frame, all threads" in line:
                m = re.search(r"; ([\d.]+) ms waiting for the guards, ([\d.]+) ms changing protections", line)
                if m:
                    gw.append(float(m.group(1)))
                    gp.append(float(m.group(2)))
            elif "waits for the write trackers' locks per frame" in line:
                m = re.search(r"without it (\d+) \(([\d.]+) ms\)", line)
                if m:
                    fn.append(float(m.group(1)))
                    fm.append(float(m.group(2)))
            elif "card memory by owner" in line:
                m = re.search(r"card copies of title memory (\d+), windows of title memory (\d+).*?shared with the card: \d+ MB in use, we counted \d+ MB \(windows of title memory (\d+)", line)
                if m:
                    wk.append(float(m.group(1)) + float(m.group(2)))
                    wr.append(float(m.group(3)))
    # dmon: Ortszeit = UTC + 1 h
    la = f"{int(a[11:13]) + 1:02d}{a[13:19]}"
    lb = f"{int(b[11:13]) + 1:02d}{b[13:19]}"
    d = [x for x in DM if la <= x[0] <= lb]
    num = lambda i: [float(x[i]) for x in d if x[i] != "-"]
    name = re.search(r"OW (.*?)(, Lauf|, Vorlauf)", l).group(1)[:34]
    us = 1000 * mean(tr_ms) / mean(tr_n) if tr_n else float("nan")
    out = (f"{name:34} {frame:6.1f} {mean(card_t) + mean(card_o):6.1f} {mean(card_t):7.1f} {mean(card_o):7.1f} {mean(tr_ms):8.0f} {us:6.1f} {mean(cpu):8.0f} {mean(sub):6.1f} {mean(num(16)) / 1000:7.2f} {mean(num(17)) / 1000:5.2f} {mean(num(2)):5.0f} {mean(num(5)):4.0f} {mean(wk):12.0f} {mean(wr):10.0f} | Guards warten {mean(gw):5.1f} Schutz {mean(gp):5.1f} Fehler {mean(fn):4.0f} = {mean(fm):5.1f} ms")
    print(out)
    with open("lauf-werte.tsv", "a", encoding="utf-8") as k:
        k.write(log + chr(9) + out + chr(10))
