"""Uebersichtsbild eines Testlaufs: 8 Bilder (4 x 2), gleichmaessig aus den Bildern des Ordners gewaehlt.

python kontakt.py ORDNER   -> ORDNER/kontakt.jpg ; gibt ausserdem je Bild die mittlere Helligkeit und den Anteil
fast weisser und fast schwarzer Pixel aus (ein komplett weisses oder schwarzes Bild faellt so auch ohne Hinsehen auf).
"""
import glob
import os
import sys

from PIL import Image, ImageDraw, ImageStat

d = sys.argv[1]
files = sorted(f for f in glob.glob(os.path.join(d, "*.png")))
if not files:
    print("keine Bilder")
    sys.exit(1)
n = 8
pick = [files[round(i * (len(files) - 1) / (n - 1))] for i in range(n)] if len(files) >= n else files
w, h = 480, 270
sheet = Image.new("RGB", (w * 4, h * 2), (20, 20, 20))
warn = []
for i, f in enumerate(pick):
    im = Image.open(f).convert("RGB")
    g = im.convert("L")
    hist = g.histogram()
    total = sum(hist)
    white = sum(hist[245:]) / total
    black = sum(hist[:10]) / total
    mean = ImageStat.Stat(g).mean[0]
    name = os.path.basename(f)
    print(f"{name}: Helligkeit {mean:5.1f}, weiss {100 * white:4.1f} %, schwarz {100 * black:4.1f} %")
    # (Die ersten Bilder sind das leere Fenster beim Start und der Ladebildschirm: nicht gemeldet.)
    if (white > 0.85 or black > 0.85) and files.index(f) >= min(9, len(files) // 3):
        warn.append(name)
    t = im.resize((w, h))
    ImageDraw.Draw(t).text((6, 4), name, fill=(255, 255, 0))
    sheet.paste(t, ((i % 4) * w, (i // 4) * h))
out = os.path.join(d, "kontakt.jpg")
sheet.save(out, quality=85)
print(f"{len(files)} Bilder, Uebersicht: {out}")
if warn:
    print("AUFFAELLIG (fast ganz weiss oder schwarz): " + ", ".join(warn))
