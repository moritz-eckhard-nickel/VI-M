# Runde 12: Kandidaten aus den Belobug-Forks

Quellen:
- `jarvisasi/VIctory-Belobug-NVIDIA`, Branch `a-publier`, lokal `refs/belo/jar/a-publier`. Basis ist upstream vom 2026-11-25; dazu kommen 68 eigene Commits von "local".
- `n0c4p7s/belobug-victory`, lokal `refs/belo/n0c/*`. Das ist ein Snapshot ohne gemeinsame Historie, mit KI-Commits der Art "Implement X v1/v2/v3".

## Woher die "22 fps" kommen

- Gemessen auf einer RX 7900 XTX (24 GB) mit i9-12900K und 64 GB RAM, im Series-S-Profil, Strasse in der Stadt: 44,9 ms.
- Die Karte selbst braucht dort ~36 ms pro Frame. Die Ports 1/2/5/6/7 sparen CPU-Zeit (Uploads, Fills, Lock-Wartezeiten).
- Auf der 2080 SUPER ist die Karte 90–100 % ausgelastet. CPU-Einsparungen bringen dort wenig, deshalb wird alles per A/B im Autotest gemessen.

## Port-Schalter, die upstream schon hat (nur messen)

- `VICTORY_PORT_CONSTANTS=1`: laut upstream (`port.rs`) auf NVIDIA massiv schlechter, Kartenzeit 136–178 statt 18–27 ms (System-RAM ueber PCIe). Nicht einschalten.
- `VICTORY_PORT_CBV=1`: ohne Port 1 werden die meisten Puffer weiter kopiert. Messen.
- `VICTORY_PORT_DESCRIPTORS=1`: upstream (`victory-loader/descriptor_sites.rs`). Messen.
- `VICTORY_PORT_JOURNAL=1`: upstream (`heap_marks.rs`). Messen.

## Neutral portierbar (kein AMD-spezifischer Code, Regel 1 geprueft)

| Commit | Was | Nutzen fuer uns |
|---|---|---|
| b4ba4bbb3 + 9576c45f1 | Licht-Stand-in mittelt nach Zeit statt pro Frame (`VICTORY_AMBIENT_SETTLE=250,3`) | Bild: bei 10 fps braucht der alte Mittelwert 2–4 s, Raeume sind nach dem Betreten so lange zu hell oder zu dunkel |
| 773d902f1 | eine Barriere pro Kartenpuffer nach seinen Kopien | weniger Barrieren |
| 5d6bd8418 | Titeltexturen im Submission-Prelude hochladen | gegen Flackern und falsche Frame-Reihenfolge |
| 9d723e88a, 2edf84465, 65f9707d2, 00ab2acfb, 8f02bf743, 88b63a2cc | Port 6, `VICTORY_PORT_GUARD`: Guard-Lock geteilt, Refresh-Planung auf Nebenthreads | CPU (−2 ms dort) |
| 6f3ede5b4 | `VICTORY_UNDER_FUSED`: Vergleichen und Einsetzen in einem Durchgang | CPU |
| f36a0fcf1 | `VICTORY_METER_THREAD`: Frame-Meter auf eigenem Thread | CPU |
| d3a6c2c3d | `VICTORY_UP_QUEUE` / `VICTORY_JOIN_BARRIERS` (A/B, aus) | messen |

## Ausgeschlossen

**Wegen Regel 1** (Titel-Offsets bzw. Maschinencode-Bytes im Quelltext, wie #3817):
- 45cad4c52: `VICTORY_OUTPUT`, Sprung bei +0x247af25.
- e151e71fa: `VICTORY_OUTPUT` / `RENDER_SCALE` / `UPSCALER`, 41 Offsets.
- 4d7185edf: Render scale.
- 49cb83b41 und 08b88b826: `VICTORY_FRAME_INTERVAL_MS`, Patch des 30-fps-Werts und des Timers.
- 9997d2553 und 86dc10972: Port 2 und Port 1 in der Belobug-Fassung. Upstream hat eigene Fassungen.

**AMD/FSR:**
- cd8dfc06a: FSR 4.1.2.
- e9428969f: RX-9070-XT-Fixes.

**n0c4p7s:** Telemetrie, "Parallel Submission v1–v4", Descriptor-Management v1–v3. Ohne Messwerte und ohne gemeinsame Historie, daher hohes Risiko. Hoechstens spaeter `list/native_pool.rs` (lazy native lists) anschauen.

## Zusaetzlich (Moritz 2026-11-30)

Vor Runde 12 die neuesten upstream-PRs nochmal ansehen und 1-3 passende zu den Belobug-Fixes dazunehmen.


## foxhound (readmet3xt-lab) und victory-amd (eikkapine), angesehen 2026-11-30

- Beide Repos sind Snapshots ohne gemeinsame Historie. Die Patches lassen sich nicht direkt anwenden (alle Konflikte).
- foxhound `VICTORY_CARD_BATCH` (03cd74753): ist ein Port von upstream 330d1c27, haben wir schon.
- foxhound-Empfehlung fuer <10 GB: Series S, DLSS Performance, kein Frame Gen, 30 fps, Ambient 0,8. Das ist schon unser Setup; gemessen nur auf einer RTX 4070 SUPER.
- foxhound-Schalter: 34 von 43 gleich wie bei uns (upstream-Standard). Die 9 anderen laufen als A/B "Runde 12 + foxhound-Rest" (`ab-r12-fox.ps1`).
- victory-amd ecd57c1d3:
  - Commit-Notbremse nach vergeblichem Reclaim (32 GB RAM, kleine Auslagerungsdatei: 8 -> 24 fps). Den Code gibt es so bei uns nicht (upstream nutzt memguard.rs).
  - Bei uns waren waehrend des Autotests nur 0,7 GB Commit frei (Limit 49,5 GB). Empfehlung an Moritz: Auslagerungsdatei vergroessern.
  - Debug-Assertion-NOP im Titel (loader/resolution.rs) wegen Regel 1 ausgeschlossen.
- Belobug Port 6 (`PORT_GUARD`) und die anderen grossen CPU-Ports: wegen Konflikten und weil wir GPU-gebunden sind, erst nach dem A/B der vorhandenen Port-Schalter.

## Runde 12, bisher drin

- Licht-Nachziehen nach Zeit (`VICTORY_AMBIENT_SETTLE=250`).
- #3799, #3785, #3798.
- Wieder heraus:
  - #1944: alter Stand, loescht die Residency-Prioritaet; State-Tests rot.
  - #3804: macht die Prioritaet opt-in; upstream hat sie ab 24 GB RAM standardmaessig an.
  - #3808: `toggled!` waere bei ungesetztem Schalter aus und wuerde alle Standard-Optimierungen abschalten.
- #3788 nicht noetig (`VICTORY_SCREEN_WAIT_MS=0`).
