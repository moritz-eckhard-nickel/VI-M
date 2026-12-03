"""Kosten je Pipeline aus einem Lauf mit VICTORY_CARD_METER_PIPELINES=1, mit Shader-Namen und nach Familien.

python zaehlung.py LOGDATEI

Braucht shader-namen.json (Hash -> Name, aus known-shaders.bin gebaut). Zaehlt die Tabellen der zweiten Haelfte des
Logs zusammen (in der Welt) und gibt Kartenzeit und Bindungen je Bild aus: je Familie und die groessten einzeln.
"""
import collections
import json
import re
import sys

names = json.load(open("shader-namen.json"))
lines = open(sys.argv[1], encoding="utf-8", errors="replace").read().splitlines()
heads = [i for i, l in enumerate(lines) if "card time by pipeline" in l]
use = heads[len(heads) // 2:]
agg = collections.defaultdict(lambda: [0.0, 0.0])
for h in use:
    for l in lines[h + 1:h + 1000]:
        m = re.search(r"pipeline +([\d.]+) ms a frame in +([\d.]+) bindings \( *[\d.]+ us each\): \[(.*)\]", l)
        if not m:
            if "  pipeline " not in l:
                break
            continue
        agg[m.group(3)][0] += float(m.group(1))
        agg[m.group(3)][1] += float(m.group(2))
k = max(len(use), 1)


def label(key):
    out = []
    for part in key.split(", "):
        _, _, h = part.partition(" ")
        out.append(names.get(h, "?"))
    return " + ".join(out)


FAMILIES = (("Shadow", "Schatten"), ("Mirror", "Spiegel"), ("MIRROR", "Spiegel"), ("Weathering", "Verwitterung"), ("PostFX", "PostFX"),
            ("ScreenProbes", "GI-Proben"), ("IrradianceCache", "GI-Cache"), ("Gather", "GI-Gather"), ("LinearDepth", "Tiefe"),
            ("Prepass", "Tiefe"), ("EntityMask", "EntityMask"), ("Decoration", "Dekoration"), ("Decal", "Decals"), ("Vfx", "Vfx"),
            ("Puddle", "Pfuetzen"), ("Trail", "Spuren"), ("Skin", "Skinning"), ("Glare", "Glare/Blur"), ("Blur", "Glare/Blur"),
            ("Water", "Wasser"), ("Volumetric", "Nebel"), ("Fog", "Nebel"), ("Cloud", "Wolken"), ("Sky", "Himmel"), ("Hair", "Haar"),
            ("Fur", "Haar"), ("Grass", "Gras"), ("Tree", "Baeume"), ("Terrain", "Gelaende"), ("Raytrac", "RT"), ("Temporal", "TAA"),
            ("Upscale", "Upscale"), ("Occlusion", "AO/Culling"), ("Cull", "Culling"), ("HiZ", "Culling"), ("Particle", "Partikel"),
            ("Ped", "Figuren"), ("Deferred", "GBuffer"), ("Textured", "GBuffer"), ("Light", "Licht"))


def fam(lbl):
    for key, f in FAMILIES:
        if key in lbl:
            return f
    if lbl.strip("? +") == "":
        return "ohne Namen"
    return "sonst"


rows = [(v[0] / k, v[1] / k, label(key), key) for key, v in agg.items()]
print(len(use), "Tabellen,", len(rows), "Pipelines; Summe Karte", round(sum(r[0] for r in rows), 1), "ms, Bindungen", round(sum(r[1] for r in rows)))
byf = collections.defaultdict(lambda: [0.0, 0.0, 0])
for ms, b, lbl, key in rows:
    f = fam(lbl)
    byf[f][0] += ms
    byf[f][1] += b
    byf[f][2] += 1
print("-- Familien (Karte ms, Bindungen je Bild, Pipelines):")
for f, (ms, b, c) in sorted(byf.items(), key=lambda kv: -kv[1][1]):
    print(f"{f:14} {ms:6.1f} ms {b:7.1f} Bindungen {c:5d}")
print("-- groesste nach Bindungen:")
for ms, b, lbl, key in sorted(rows, key=lambda r: -r[1])[:30]:
    print(f"{b:6.1f} Bind. {ms:5.2f} ms  {lbl[:120]}")
print("-- groesste nach Kartenzeit:")
for ms, b, lbl, key in sorted(rows, key=lambda r: -r[0])[:22]:
    print(f"{ms:5.2f} ms {b:6.1f} Bind.  {lbl[:120]}")
json.dump(rows, open("zaehlung-rows.json", "w"))
