# Messungen der Nacht 2026-12-07/08: 30 fps ohne Frame-Generation?

Auftrag (Moritz): über Nacht an der CPU-Übersetzung arbeiten, AMD→Intel nativ statt teuer
nachgeahmt, PRs prüfen und einbauen, testen; Ziel 30 fps stabil ohne Frame-Generation.

Messweg: das alte Autotest-Skript (Szenario offene Welt am Steg, Skript-Pad), Frame-Generation per
`LARP_FRAME_GENERATION=off`, 1920x1080 mit DLSS Qualität (720p intern), i5-10400F, RTX 2080 Super,
PCIe x16. Je Lauf ~5 min, Bilder alle 5 s. Zahlen aus den Frame-Zeilen ab 20 s nach Spielbeginn.

## Das Wichtigste

- Die Draw-Zahl schwankt bei gleicher Route stark (5.700 bis 9.400). Über ~270 Frame-Zeilen
  passt: **Bildzeit ≈ 34 ms + 2 ms je 1000 Draws**. Vergleiche daher mit dem Rest gegen diese
  Gerade („Rest“), nicht mit den rohen fps.
- Selbst ohne Draws blieben ~34 ms: 30 fps (33 ms) ist mit Schaltern nicht zu erreichen. Im Club
  (wenig Draws) sind 30 fps möglich, draußen nicht.
- Karte: `LARP_CARD_TIMES` zeigt ~51 ms Arbeit je Bild auf der Grafik-Queue, verteilt über ~1.500
  Shader-Arten, die Compute-Queue leer. nvidia-smi: voller Takt (1965 MHz), SM 75-99 %, nur
  ~130-150 W, Speicher 7-9 %, PCIe-Empfang 2-8 GB/s. Larps eigene Arbeit darin ~5 ms.
- CPU: ~8,2 von 12 logischen Kernen belegt, Spiel-Hauptthread ~0,6 Kern.

## Ergebnisse (Rest in ms je Bild; kleiner ist besser)

| Lauf | Rest | Bemerkung |
|---|---|---|
| Basis (13.1 / rt1), 7 Läufe | -1,6 bis +1,2 | |
| `LARP_DEFER_RECORD=worker`, 4 Arbeiter | **-2,6 / -3,2** | ~4 ms Gewinn, Bilder sauber → VI-M 14 |
| dito, 6 Arbeiter | -1,6 / -1,8 | |
| dito, 2 Arbeiter | +3,4 / +0,9 | |
| CPU-PRs #2891, #2606, #2839 (Zweig `vim-14-cpu`), mit Arbeitern | -2,1 / -3,5 | gegen VI-M 14 im Wechsel -3,9 / -3,0: kein Gewinn |
| `LARP_SCRATCH_ON_CARD=1` mit Arbeitern | -2,4 / -1,9 | gegen VI-M 14 im Wechsel -0,9 / -4,9 (dazu -2,9): kein Gewinn, bleibt aus |
| `LARP_DSTORAGE_WORKERS=auto` (3 statt 12) mit Arbeitern | -2,1 / -6,8 | gegen VI-M 14 im Wechsel -4,7 / -5,1: Rauschen, bleibt aus |
| DLSS 1/3 Auflösung (640x352) | -0,6 | Pixel sind nicht die Grenze |
| Grafik alles niedrig | -1,0 | |
| `LARP_RT=off` (#676) | -1,6 | im Rauschen |
| Shader-PRs `sh1` (#2691, #1967, #2805, #2692, #1968, #1965, #2088) | +4,2 / +0,6 | kein Gewinn |
| `LARP_CARD_TIMES=1` (Messung selbst) | ~+8 | die folgenden Läufe sind damit gemessen |
| `async_compute_enabled=on` | ~0 gegen CARD_TIMES-Basis | Titel nutzt die Compute-Queue nicht |
| #772 `LARP_W32_BARRIER_OPT=1` + `LARP_MESH_LS32=auto` | +0,6 / +2,7 gegen CARD_TIMES-Basis | kein Gewinn |
| `LARP_SCRATCH_ON_CARD=1` | +5 gegen CARD_TIMES-Basis | schlechter, VI-M-7-Entscheidung bleibt |
| `card_budget` 4096 aus `menu_style.ini` weg | +3 gegen CARD_TIMES-Basis | auch ohne Grenze 0 Host-Kopien auf der Karte |
| Befehls-Queue ohne Heap-Box je Befehl (Zweig `vim-14-ops`, Bau `ops1`) | -1,7 / -1,2 | gegen VI-M 14 im Wechsel -0,1 / -1,6; CPU je Bild gleich (61-63 Kern-ms je 1000 Draws): kein Gewinn |
| `LARP_HOST_FLOAT=1` (native Float-Befehle auf NVIDIA, neuer Shader-Cache) | -0,3 / -2,5 | gegen VI-M 14 im Wechsel -3,1 / -0,3: kein Gewinn, bleibt aus |

AMD-Befehle: das Umschreiben beim Laden macht sie schon nativ
(`zero_loops=10 insertq=17 monitorx=2 mwaitx=2 clwb=6`); zur Laufzeit fing nur noch eine einzige
`clwb`-Stelle. Da ist nichts mehr zu holen (Zähler je Art jetzt im Log, `console_insn.rs`).

## Offene Spuren

- Die Karte liest im Mittel ~4,8 GB/s über PCIe (VI-M 14, ~200 MB je Bild; nvidia-smi `dmon -s put`), mit
  `LARP_SCRATCH_ON_CARD=1` ~4,2 GB/s ohne schnellere Bilder.
- Die Karte liest 2-8 GB/s über PCIe. Woher genau, ist offen: Host-Kopien auf der Karte gibt es
  nicht (0), auch ohne Karten-Budget. Ein Lauf mit `larp_gpu::shadow=debug` und den Gründen von
  `card_for` (RAM-Untergrenze `host_ram_ok`, `may_place`) wäre der nächste Schritt.
- `menu_style.ini` im Spielordner hat `card_budget = 4096` (F1-Menü, seit 7.12. 21:39). Gemessen
  ohne Gewinn beim Entfernen; bleibt, wie er es gesetzt hat.
- Zweige `vim-14-shader` und `vim-14-w32` bleiben lokal liegen (nicht in main).
- Zweig `vim-14-cpu` (#2891, #2606, #2839; #2734 ist schon als `cache_topology` drin) bleibt liegen.
- Außerhalb von larp, seine Entscheidung: RAM läuft mit 2667 MT/s (am 8.12. nachgeprüft, mehr geht mit den
  gemischten Riegeln nicht); Windows-Entwicklermodus für `LARP_D3D12_BACKGROUND=off`.

## Nachtrag 06:15: wo die Karte ihre Zeit lässt

- Profil VI-M 14 (Sampler, PDB): ~22 % der larp-CPU im Allokator (mimalloc), dazu `stage_lists`,
  `Queue::push`, `descriptor::stage::quick`. Die Queue ohne Box je Befehl (`vim-14-ops`) nimmt den
  Allokator-Anteil der Queue weg, ändert aber weder fps noch CPU je Bild: die Kerne bleiben voll.
- Debug-Lauf `n14-mem-a` (Speicherzeilen): **keine** Titel-Kopien im PC-Speicher (0 kleine, 0
  Fenster); die Titelpuffer liegen schon auf der Karte („Titel-Kopien 619 MB“ auf der Karte). Die
  Kopier-Queue schickt je Bild ~53 MB (Grafik-Heap 30 MB in ~8.500 Kopien, Pufferobjekte 17 MB).
  Der PCIe-Verkehr ist also nicht der Engpass.
- RTX 2080 SUPER hat kein Resizable BAR (BAR1 256 MiB): GPU-Upload-Heaps gibt es nicht.
- `LARP_CARD_TIMES`: 55-62 ms Grafik-Queue je Bild in ~1.500 Shader-Arten; die teuerste Art hat
  2,6 ms. Kein einzelner Ausreißer: die Zeit ist breit über die übersetzten Shader verteilt.
- Fazit: Karte (~96 % belegt) und CPU (~11,5 von 12 Kernen) sind beide bei ~46 ms je Bild. 30 fps
  ohne Frame Generation braucht beide um ~30 % schneller; das geht nicht mit einem Schalter, nur
  mit besserem Shader-Code des Übersetzers im Ganzen.

## Nachtrag 8.12. Nachmittag: Shader-Übersetzer-PRs und larp-Update (VI-M 15)

Gleicher Messweg, je Lauf ~5 min, Rest gegen die Gerade 34,2 ms + 1,96 ms je 1000 Draws.
VI-M 14 lag über die Nacht im Mittel bei etwa -2,8 (Streuung -0,1 bis -5,1).

| Lauf | fps | ms | Draws | Rest |
|---|---|---|---|---|
| 15a (VI-M 14 + #3459, #3482, #3625, #3458, #3510) | 21,1 / 20,7 / 21,5 | 47,7 / 47,5 / 45,3 | 6.836 / 7.340 / 7.006 | +0,1 / -1,1 / -2,6 |
| VI-M 15 (larp main 06c7b8573 + VI-M) | 22,7 / 20,8 / 19,5 | 42,3 / 51,3 / 53,3 | 6.386 / 8.211 / 9.165 | -4,4 / +1,0 / +1,1 |

- 15a: kein Gewinn und **schwarze Flecken auf Hemd und Armen** (Bild auf dem Steg, VI-M 14 an
  derselben Stelle sauber). Die fünf PRs bleiben im Zweig `vim-15-shader`; #3510 war von Hand auf
  unser InstSet-Value-Numbering portiert. Verdacht für die Flecken: #3510 (`arcp`/`fmad`-Formen
  bei Kehrwert und Multiply-Add), nicht einzeln geprüft (jeder Versuch braucht einen Shader-Neubau).
- #3656 (natives FP16 auf SM 6.2) liegt ungemessen im Zweig `vim-15-up-f16`.
- VI-M 15: fps wie VI-M 14 im Rauschen, Bilder sauber. Shader nur „Lade Pipeline-Cache“, kein
  Neubau.
- Beim larp-Update fiel auf: larps Rückbau von `LARP_HOST_FLOAT` (#3153) nahm auch
  `set_host_nvidia` mit, an dem unser #2811 (USER_ZERO) hängt. Wieder eingesetzt.
