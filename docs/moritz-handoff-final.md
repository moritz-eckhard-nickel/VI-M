# Handoff: VIctory-NVIDIA auf 8 GB, Stand nach Runde 18b (2026-12-01)

> **Neuer Chat? Hier anfangen.** Lies dieses Dokument ganz, dann `E:\gta6\moritz-build\BUILD-INFO.md`
> (oberster Eintrag). Arbeits-Worktree: `E:\gta6\r18` (Branch `r18`; für die nächste Runde einen neuen
> Worktree von `moritz-low-vram` anlegen). Der erste Schritt ist Abschnitt 9, Schritt 0.

Dieses Dokument ersetzt als Einstieg alle älteren Notizen. Die Runden im Detail stehen in
`docs/moritz-low-vram-handoff.md`, Build-Hashes in `E:\gta6\moritz-build\BUILD-INFO.md`.

**Die zwei Ziele, gleichzeitig, aber fps wiegen mehr:**

1. **20 fps stabil** in der offenen Welt, ohne Frame Generation. Danach FG 2x mit etwa 40 gezeigten fps.
2. **Grafikfehler weg**, parallel dazu: weiße oder graue Texturen und Gesichter, Low-Poly, spätes Laden.

**Zusammenhang:** Die Karte ist voll, also werden Texturen ständig verdrängt und neu geladen (R17: ~9.000
pro Minute). Das kostet CPU (Hashing, Kopieren, Prüfen) und Bus-Bandbreite, und genau die fehlt dem
Submit-Thread. Weniger Verdrängen bringt deshalb beides. Der größere Teil der Bildzeit liegt aber in der
Puffer-Verwaltung: R18 lief ganz ohne Eviction und kam in schweren Minuten trotzdem nur auf 10,5–12,7 fps.
20 fps brauchen also vor allem CPU-Arbeit (Abschnitt 9, Ziel B). Bevorzugt werden Fixes, die beides treffen.

**Gemessen wird nur noch mit dem Open-World-Test** (`bench-nach-prolog`, siehe Abschnitt 5). Kein
Zellen-Test, kein Prolog-Autotest, keine anderen Szenen.

---

## 1. Kurzstand

| Was | Stand |
|---|---|
| Code | Fork `moritz-eckhard-nickel/VIctory-NVIDIA`, Branches `moritz-low-vram` und `main` = R18b (Hash siehe BUILD-INFO) |
| Exe | `E:\gta6\gta6\victory.exe` = R18b, Kopie `victory-r18b.exe`; Vorgänger `victory-r18.exe` (schlecht, nicht benutzen), `victory-r17b.exe`, `victory-r16b.exe` |
| R18b | R18 **ohne** #4493, #4509, #4506 (siehe 8.1), Exit-Fix (4 s statt 15 s, Wächter schreibt ins Log), Startprofil wieder wie R17b, `pause` in den `.cmd` nur noch bei Fehler |
| Im Spiel getestet | R18 (2026-12-01, 00:45–00:57): **schlechter als R17b**: Gesichter weiß und zurück, Körper weiß, Low-Poly nah und fern, Baum 5 s bis zur Farbe, Licht im Haus kaputt, Musik ruckelte in der Verfolgungsjagd. R18b noch nicht gespielt. |
| Letzte Messung offene Welt | R18 (Spiel-Log, x16): Median 13 fps, 10 % 10 fps, Median-Bildzeit 74 ms; schwere Minuten 10,5–12,7 fps (88–107 ms). R17 (Spiel-Log, x16): Median 10 fps, 10 % 8, 96 ms. R16b (Bench, x4): 8,6–9,2. |
| Engpass | **CPU**: Der Submit-Thread braucht ~108 ms pro Bild; die GPU ist dabei nur ~82 % belegt. |
| VRAM | Voll: 6,1 von 6,9 GB Budget im Spiel; etwa 10.000 gezeigte Texturen pro Minute werden verdrängt. |

---

## 2. Rechner und Rahmen

- RTX 2080 SUPER 8 GB (Turing, **keine DLSS-FG**; FG läuft über den MFG Unlocker), i5-10400F (6 Kerne),
  32 GB RAM, Windows 11, Biostar B560M-SILVER.
- **PCIe:** Seit 2026-11-30 abends Gen3 x16, vorher x4. Alle FPS-Zahlen davor sind nicht vergleichbar.
- Spiel: `E:\gta6\gta6\game_scarlett_master.exe`. Profil: Series S, DLSS Performance (Szene 540p,
  Ausgabe 1080p), Maus und Tastatur.
- Saves, Cache, Logs: `%LOCALAPPDATA%\victory` (Logs in `logs\`, Shader-Cache in `cache\`).
- Spielstand-Schnappschüsse: `E:\gta6\moritz-local\saves` (`bench-nach-prolog` = offene Welt).

---

## 3. Repos, Ordner, Werkzeuge

| Pfad | Was |
|---|---|
| `E:\gta6\VIctory-NVIDIA` | Haupt-Checkout. Remotes: `origin` = Fork, `upstream` = trustno1-coder (**Push gesperrt**: `DISABLED_NO_PUSH`) |
| `E:\gta6\r18` | Worktree, Branch `r18` = aktueller Stand (vorher `E:\gta6\r17-prs`) |
| `E:\gta6\moritz-local\target` | Cargo-Target für Release und Tests |
| `E:\gta6\moritz-local\target-check` | Cargo-Target für clippy, damit es die Release-Builds nicht blockiert |
| `E:\gta6\moritz-build` | `BUILD-INFO.md`, `MERGED-PRS.md`, `pr-scan.ps1` (+ `pr-scan-state.txt`), Skript-Originale |
| `E:\gta6\gta6` | Spielordner: `victory.exe`, Startskripte, Bench (`moritz-bench.ps1`), `inputs\` (Ergebnisse) |
| `E:\gta6\moritz-local\r16\` | Testlogs (`test-r18.log`), Notizen |

Hilfsagent: Der MCP-Server `moritz-opencode` ist global eingerichtet (DeepSeek `deepseek-flash`, Variante
`max`, über OpenCode auf `192.168.1.187`). Er ist für kleine, abgeschlossene Aufgaben gedacht, z. B.
Log-Parser, Regex, Tests und Zweitmeinungen. Regeln stehen in `%USERPROFILE%\.claude\CLAUDE.md`. Fällt er
aus, macht Claude die Aufgabe selbst.

---

## 4. Regeln (gelten immer)

1. **Nichts aus dem Spiel committen**: keine Bilder, Logs oder Bytes des Titels. Game-Maschinencode (z. B. der
   LOD-Patch #3817) bleibt nur lokal und wird nie gepusht.
2. Commit-Identität per `-c user.name=moritz-eckhard-nickel -c user.email=moritz-eckhard-nickel@users.noreply.github.com`.
3. In den Fork pushen ist immer erlaubt, auch `main`. **Nie** ins Upstream-Repo pushen, dort keine PRs, kein Force-Push.
4. Vor jedem Push `cargo clippy --workspace --all-targets --locked -- -D warnings`, mit und ohne `--all-features`.
5. **Während das Spiel läuft:** nichts nach `E:\gta6\gta6` kopieren, keinen Autotest oder Bench starten, kein
   cargo build oder test. Den Prozess des Spielers nicht beenden; nur nach der Ursache schauen.
6. Jede Version durchläuft die ganze Pipeline: Tests, Release-Build, Doku, Kopie nach `E:\gta6\gta6`, Fork-Push, Bericht.
7. Upstream-PR-Auswahl: kein Linux, Proton oder Wine, kein AMD oder FSR.
8. **Nie alle Puffer aus dem VRAM nehmen.** `VICTORY_CARD_ALL=0` + `CARD_BUFFERS=0` + `CARD_WINDOWS_MB=0` +
   `WC_BAR=0` zusammen brachten 4,5 fps und froren den ganzen PC ein (Neustart nötig). VRAM-Hebel immer
   **einzeln** testen.
9. Antworten an Moritz auf Deutsch.

---

## 5. Der einzige Test: offene Welt

Schnappschuss `bench-nach-prolog`: Spielstand direkt nach dem Prolog in der offenen Welt. Der Bench legt den
Spielstand zurück, startet das Spiel, geht über das Menü auf „Fortsetzen“, wartet, bis die Szene steht
(Draws), lässt 45 s ruhen und bewegt sich dann 90 s lang: umsehen, laufen, umdrehen.

```powershell
cd E:\gta6\gta6
# 1) Einmal Cache füllen (neuer Build oder neues Profil), zählt nicht:
.\moritz-bench.ps1 -Scenes bench-nach-prolog -Warm
# 2) Messen, immer 3 Läufe:
.\moritz-bench.ps1 -Scenes bench-nach-prolog -Runs 3 -Tag 'r18'
# A/B eines Schalters:
.\moritz-bench.ps1 -Scenes bench-nach-prolog -Runs 3 -Set 'VICTORY_STORE_BESIDE=0' -Tag 'r18 ohne beside'
```

Ergebnisse stehen in `inputs\bench-<zeit>.md` (Median, 10 %, min, p95, p99, längstes Bild, Draws) und
`inputs\results.txt`. Während des Laufs Maus und Tastatur nicht anfassen; F11 bricht ab.

**Ziel „20 fps stabil“, über 3 Läufe:** Median ≥ 20 fps, 10 %-Wert ≥ 17 fps, p95 ≤ 70 ms, keine Bilder über 250 ms.
Unterschiede unter etwa 1 fps gelten als Rauschen; das zeigte auch Issue #3199.

**Grafikfehler messen, ebenfalls nur in diesem Lauf**, aus dem Play-Log (`%LOCALAPPDATA%\victory\logs\…`):

- Zeile `textures let go with their slots under pressure (VICTORY_SLOT_EVICT), since the start: N textures …,
  M made again (K of them within 2 s …)`. **K** ist die Zahl der Texturen, die verdrängt und sofort wieder
  gebraucht wurden, also sichtbar grau oder weiß. **M** pro Minute ist das Verdrängen insgesamt. Gemessen wird
  die Differenz zwischen Anfang und Ende der 90 s.
- Zeile `memory now`: Kartenbelegung gegen das Budget.
- Optional `-Bilder`: Bilder alle 0,5 s nach `E:\gta6\moritz-local\shots\…`. Nur ansehen, **nie committen**.

**Spiel-Log als Bench (Moritz' Wunsch: „ist n besseres Benchmark“).** Moritz spielt 10–20 min in der
offenen Welt und notiert Uhrzeit und Eindruck. Gemessen wird aus dem Log:

```powershell
python E:\gta6\moritz-local\r16\playbench.py --from 2      # neuestes Log, ab Minute 2 (Menü weg)
python E:\gta6\moritz-local\r16\playbench.py <log> --from 2
```

Das Skript liegt auch im Repo als `scripts/moritz-playbench.py`. Es gibt fps, Median- und p95-Bildzeit je
Minute aus, dazu K, M und die Zahl verdrängter Texturen. Log-Zeiten sind UTC, Moritz' Uhr ist UTC+1.
**Wichtig:** Steht „verdrängt“ bei 0 und die Karte voll, ist die Eviction blockiert. Genau das war der
R18-Fehler. Die Zeile `the last look: … N not to be taken (a slot shaders pick by index shows them)`
zeigt, wie viele Texturen per Index gesperrt sind.

**Zuerst:** R18b spielen (Spiel-Log) oder benchen; das ist die neue Basis bei x16.

---

### 5b. Open-World-Autotest (für Chat 2 zu bauen)

Moritz will einen Autotest, der **nur** in der offenen Welt misst und ohne ihn läuft. Prolog-, Zellen- und
`testenv`-Läufe sind abgeschafft.

- **Start:** Schnappschuss `bench-nach-prolog` zurücklegen (`moritz-save.ps1 -Restore`). Spiel starten,
  im Menü „Fortsetzen“. Der Spielstand beginnt **im Haus**.
- **Kalibrieren:** Der Weg aus dem Haus ins Freie wird **einmal automatisch** gesucht und als Aufnahme
  gespeichert (`inputsec-*.txt`, Format von `moritz-autotest.ps1 -Record`). Danach wird er bei jedem
  Lauf abgespielt.
  - Am besten mit Computer-Use (Bildschirmfotos und Tastatur/Maus über die Desktop-App; die Rechte hat
    Moritz gegeben): Bild ansehen, Taste und Richtung wählen, prüfen, ob die Tür näher kommt.
  - Grenzwert „draußen“: Draws im Fenstertitel deutlich höher als drinnen (offene Welt ~8.000–8.700,
    Haus weniger) oder ein Bildvergleich.
  - Notfalls kalibriert Moritz einmal mit: F8 als Sync-Punkt, F9 stoppt die Aufnahme.
- **Messen:** Draußen 90–120 s feste Bewegung abspielen (umsehen, laufen, umdrehen, ein Stück fahren,
  wenn es geht). Dann `playbench.py` auf das Log anwenden und eine Zeile in `inputsesults.txt`
  schreiben: fps Median, 10 %, p95, K, verdrängt pro Minute.
- **Wiederholen:** 3 Läufe pro Build bzw. Schalter, vorher ein Warm-Lauf. Ist der Weg kaputt (Draws bleiben
  niedrig, Figur steckt), den Lauf abbrechen und neu kalibrieren statt falsch zu messen.
- Bilder (`-Bilder`) bleiben nur lokal unter `E:\gta6\moritz-local\shots` und werden nie committet.

### 5c. Dauerbetrieb: immer weitermachen

- Nach jeder Runde direkt die nächste anfangen, nicht nur berichten. Ein Limit-Reset oder der stündliche
  Scan heißt: die offene Runde zu Ende bauen, dann weiter.
- **Stündlich Upstream scannen:** `E:\gta6\moritz-build\pr-scan.ps1` (nur lesen, Probe-Merge gegen HEAD).
  Übernommen wird nur, was fps oder Grafikfehler auf 8 GB verbessert. Danach Spieltest bzw. Autotest;
  was nicht besteht, fliegt wieder raus (wie #4493, #4509, #4506 in R18b).
- Eigene Fixes sind ausdrücklich erwünscht, wo Logs, Profiler oder Autotest einen Engpass zeigen. Jeweils
  mit Messung davor und danach.
- Jede Runde mit voller Pipeline: Tests, clippy, Build, Doku (dieses Dokument, BUILD-INFO, Tabelle in 10),
  Kopie nach `E:\gta6\gta6`, Fork-Push, kurzer Bericht an Moritz.
- Nichts davon, während Moritz spielt (Regel 5).

## 6. Start, Preload und Shader-Cache

- **Spielen:** `E:\gta6\gta6\moritz-start-performance.cmd`; Frame Generation: `moritz-start-framegen.cmd`.
  Weitere Schalter anhängen: `moritz-start-performance.cmd --set NAME=WERT`.
- Das Performance-Profil ist seit R18b wieder das von R17b: Series S, DLSS Performance, `VICTORY_MNK=1`,
  `VICTORY_SCREEN_WAIT_MS=0`. Den Satz aus Issue #3199 (`VICTORY_WAVE_FOLDED=1`, `VICTORY_WATER_LIGHT=0`,
  `VICTORY_TEXBACK_SAME=1`, `VICTORY_TEXTURE_TURN_SPREAD=1`, `VICTORY_CLOSE_LEAN=2`) und
  `VICTORY_STORE_BESIDE=1` (#4491) hatte R18 als `performance-r18` drin. Dabei war das Licht im Haus kaputt.
  Diese Schalter nur noch einzeln per `--set` testen.
- Die `.cmd`-Starter halten das Konsolenfenster (`pause`) nur noch bei einem Fehler-Exitcode offen.
- **Preload:** Der erste Start einer neuen Exe baut vor dem Spiel alle Shader und Pipelines. Mit
  `--preload-all` sind es alle bekannten Pipelines (~75.000; zuletzt 75.034 gebaut, 0 fehlerhaft,
  1,2 GB Bibliothek), sonst nur die zuletzt benutzten. `-Preload` erzwingt den Preload, `-NoPreload`
  verhindert ihn. Was fertig ist, bleibt erhalten; ein Abbruch macht beim nächsten Mal weiter.
- Seit Upstream #4231 und #4176 (in R18): Bei einem neuen Übersetzer bleibt das Pipeline-Buch erhalten
  (`known-pipelines.bin`, `known-shaders.bin`, `early-pipelines.txt`). Gelöscht werden nur die übersetzten
  Shader und die gebaute Bibliothek. Fehlt die Bibliothek, preloadet `play` von selbst, mit oder ohne FG.
- Der Treiber-Shader-Cache ist nach Programmpfad geschlüsselt. Deshalb immer
  `E:\gta6\gta6\victory.exe` starten und in der NVIDIA-Systemsteuerung als Cache-Größe 10 GB oder
  unbegrenzt einstellen.
- Bekannte Schwäche des Skripts: Die Marke in `%LOCALAPPDATA%\victory\moritz-preloaded` wird auch nach
  einem abgebrochenen Lauf geschrieben. Seit R18 fängt `play` das selbst ab (keine Bibliothek → Preload).
- Gespeicherte F1-Werte gewinnen gegen CLI-Flags. Die Skripte nehmen deshalb `VICTORY_MENU_CONSOLE`,
  `_DLSS`, `_S_RES` und `_FRAMEGEN` vor jedem Start aus `victory-settings.txt` (mit Sicherung).

---

## 7. Was bisher geschah (Kurzfassung R1–R18)

| Runde | Inhalt | Ergebnis |
|---|---|---|
| 1–3 | 8-GB-Upstream-PRs, volle Karte, Texturen, die nicht laden | Cutscene 2 → 10 fps; 0 fehlerhafte Pipelines |
| 4–10 | Upstream-Releases + Hunderte PRs (merge-clean), Fork-Picks, stündlicher Scan | stabil, aber nicht schneller |
| 11–14 | 180 saubere PRs, Licht-Stand-in nach Zeit (`VICTORY_AMBIENT_SETTLE`), Frame-Pacing | ~11–12 fps im Autotest, unverändert |
| 15 | **Befund PCIe x4**: GPU wartet auf den Bus (~120 von 250 W) | erklärt, warum seit R3 nichts schneller wurde |
| 16 / 16b | Bildfehler: schwarze Flächen, Schatten-Punktgitter; Hänger-Fix im #3475-Port; neuer Bench | schwarze Flecken weg; offene Welt 8,6–9,2 fps (x4) |
| — | PCIe auf x16 umgebaut (Moritz, vor Ort) | Gen3 x16 bestätigt |
| 17 | upstream/main (386 Commits) + 87 PRs; 8 Testfixes; Preload-all | im Spiel ~10–12 fps, weiße Texturen |
| 18 | R17-Fixes, upstream e1251c319, 9 PRs für Texturen und CPU; Profil aus #3199 | gespielt: deutlich mehr Weiß und Low-Poly, Licht kaputt |
| 18b | #4493, #4509, #4506 wieder raus; Profil wie R17b; Exit-Fix | gebaut, getestet, **nicht gespielt** |

R18 im Einzelnen:
- **R17-Fixes:** Slot-Eviction-Grenze wieder an der Linie der Textur-Queue (#3918; der Merge hatte fest 85 % genommen);
  der Pipelines-Ordner bleibt bei neuem Übersetzer.
- **#4441:** Render-Target-XOR-Texturen laden.
- **#4509, #4493:** weniger Textur-Hashing, ~3 ms CPU pro Bild.
- **#4506:** `VICTORY_SAMPLED_MARKS=0`, das spart 5–7 ms GPU. Damit ist auch die **Sampled-Eviction** aus, die
  der Fork auf 8-GB-Karten automatisch einschaltete. Sie ließ per Index gelesene Texturen los, die dann bis
  zum Neuladen grau zeigten: **Hauptverdacht für weiße Flächen.**
- **#4432:** Backoff der Slot-Eviction auch auf dem Aside-Pfad.
- **#4348:** Prefetch wird nicht mehr wegen wenig freiem RAM gebremst, nur noch bei knappem Commit.
- **#4339:** Der Idle-Sweep hält die VRAM-Reserve.
- **#4242:** Kartenkopien von Titel-Puffern hören an der Linie der Textur-Queue auf; in R17 belegten sie 486 MB.
- **#4319:** Speicher wird abseits der List-Threads vorbereitet.
- **Ausgelassen:** #4454 (Konflikt mit der 8-GB-Aufnahmelogik des Forks).

**R18b nahm drei davon wieder heraus**, nach dem Spieltest:
- **#4493** (Hash-Runde jedes 64. statt 8. Bild) und **#4509** (neue Texturen kalt). Bei 15 fps sind 64 Bilder
  gut 4 s: Texturen, die über eine andere Sicht geschrieben werden, kamen so spät. Die Folge waren
  wechselnde Gesichter und ein Baum, der seine Farbe erst nach 5 s bekam.
- **#4506** (Marks aus). Ohne Marks ist auch die Sampled-Eviction aus, und dann gab die Slot-Eviction
  **nichts** mehr frei: 0 Texturen in 12 min. 21.492 von 27.304 untätigen Texturen waren gesperrt, weil
  Shader sie per Index lesen. Die Karte lag bei 6.679 von 6.928 MB, alles Neue blieb weiß oder grob.
- **Lehre:** Upstream-PRs werden fast immer auf 12–16-GB-Karten bei 30+ fps gemessen. Alles, was in Bildern
  zählt (alle N Bilder) oder Eviction und Speicherplatz ändert, muss bei uns erst im Spieltest bestehen.
- Das Licht im Haus war sehr wahrscheinlich der Satz aus #3199 (`WAVE_FOLDED=1`, `WATER_LIGHT=0` u. a.). Er
  ist aus dem Profil genommen und darf nur noch einzeln per `--set` getestet werden.

---

## 8. Was wir über die Probleme wissen

### 8.1 Weiße oder graue Texturen und Gesichter

- **Mechanismus:** Der Platzhalter einer Textur ist grau (0x80) und wirkt im Licht weiß. Er erscheint,
  wenn ein Slot auf seine Textur wartet oder wenn die Slot-Eviction (`VICTORY_SLOT_EVICT=1`) eine
  **gezeigte** Textur losgelassen hat.
- **VRAM im Spiel (R17), 6,1 von 6,9 GB Budget:**
  - Texturen 2.688 MB
  - Render-Targets 1.113 MB
  - Puffer-Kopien 679 MB
  - Kartenkopien von Titelspeicher 486 MB
  - Fenster 394 MB
- **Verdrängen:** Im R17-Log von 22:44 wurden 137.054 Texturen (12,8 GB) verdrängt und 77.339 wieder
  gemacht, davon 2.962 innerhalb von 2 s (im Mittel 67 s weg); etwa 10.000 gezeigte Texturen pro Minute.
- **Frame Generation** setzt die Texturlinie auf 80 statt 86 % und verdoppelt das Verdrängen, also mehr
  weiße Flächen.
- **Was schon versucht wurde:**

| Hebel | Ergebnis |
|---|---|
| Eviction-Linie wieder Queue-Linie (R17b) | kleiner Effekt; VRAM ist wirklich voll |
| `VICTORY_SMALL_WHEN_FULL=1` | Absturz 0x80070057 „host command list did not close“ nach 2 min → im Fork aus |
| Alle Puffer im RAM | 4,5 fps, **PC eingefroren** → verboten |
| `LEVELS_ON_DEMAND=0`, `POOL_SMALL=0` (#3199: 6,6 statt 7,8–8,4 GB) | im Fork schon Standard |
| Sampled-Marks und Sampled-Eviction aus (#4506, R18) | **katastrophal**: Eviction gibt nichts frei, alles weiß/Low-Poly → in R18b zurückgenommen |
| Hash-Runde 64 / neue Texturen kalt (#4493, #4509, R18) | Texturen bis 4 s zu spät, Gesichter flackern → in R18b zurückgenommen |
| Kartenkopien unter der Queue-Linie (#4242, R18) | noch drin, Wirkung allein nicht gemessen; sollte bis ~0,5 GB für Texturen freigeben |

### 8.2 FPS: CPU-gebunden

R17-Log, schwere Stelle der offenen Welt (6–8 fps). Pro Bild:

| Posten | ms |
|---|---|
| **Submit-Thread gesamt** | **~108** |
| ├ List-Schritte | 60,6 |
| │ ├ Puffer-Refreshes (6.327 in 64 Flushes; **5.105 kopieren nichts**) | 35,0 |
| │ └ Kopien und Fills | 10,3 |
| ├ Write-Watch fragen | 14,5 |
| ├ Titel-Bytes unter Flights legen | 11,1 |
| └ Kopien im Kartenspeicher | 6,1 |
| Vorbereitungs-Thread (ASYNC_SUBMIT) | 113,7 |
| Sende-Thread | 12,3 |
| Rückkopier-Thread: Landen | 62–64 |
| Karte ohne unsere Arbeit | 29 (~82 % belegt) |

20 fps heißt 50 ms pro Bild: Der Submit- und Vorbereitungs-Pfad muss etwa **halbiert** werden. Die GPU
hat Luft.

---

## 9. Plan: was jetzt zu tun ist

Jeder Schritt wird mit dem Open-World-Bench gemessen: 3 Läufe, vorher Warm. Ein Schalter pro Lauf. Was
nicht mindestens ~1 fps oder klar weniger weiße Texturen bringt (K und M), fliegt wieder raus.

### Schritt 0: Basis (zuerst, ohne Code)
1. R18b starten (`moritz-start-performance.cmd --preload-all`), den Preload zu Ende laufen lassen, dann
   10–20 min offene Welt spielen. Mit `playbench.py` auswerten und Moritz' Notizen danebenlegen. Das Bild
   muss mindestens so gut sein wie R17b, sonst zuerst #4242 als Verdacht herausnehmen.
2. Die Werte als **neue Basis bei x16** in `BUILD-INFO.md` und die Tabelle unten eintragen.
3. Erst danach die #3199-Schalter einzeln prüfen. `VICTORY_STORE_BESIDE=1` zuerst, denn es betrifft nur
   CPU-Schreibwege. `WAVE_FOLDED` und `WATER_LIGHT` nur mit Blick auf das Licht im Haus.

### Ziel A: Grafikfehler weg (parallel zu B)
1. **R18 messen:** K und M aus der Eviction-Zeile, VRAM aus `memory now`. Erwartung durch #4506 und #4242:
   K sinkt deutlich.
2. Sind noch weiße Flächen da, die Hebel **einzeln** testen:
   - `VICTORY_CARD_ROOM_FOR_TARGETS_MB` (jetzt 1536; mit 1280 wie in #3199): mehr Platz für Texturen.
   - `VICTORY_CARD_WINDOWS_MB` **allein** verkleinern (Fenster 394 MB).
   - `VICTORY_TEXTURE_ROOM_PERCENT` 88–90 (ohne FG).
   - Der Schutz zurückgekehrter Texturen ist über Budget 30 s (`protect_ms` in `resource.rs`); länger halten
     gegen Hin-und-her-Verdrängen.
   - Upstream #3754 (`VICTORY_ROOM_BY_BLOCKS`), #3681 (Kopien behalten, die bald wieder gebraucht werden),
     #4288 (Commit-Floor).
3. Eigener Fix, falls nötig: Eine gezeigte Textur (Slot in einer Tabelle der letzten N Bilder) nie
   verdrängen, sondern lieber die niedrigste Mip-Stufe behalten statt grau. Dazu gehören
   `crate::descriptor::evictable_slots` und `resource::slot_evict`. Ziel: K ≈ 0.
4. Gesichter extra prüfen: Sie hängen an `VICTORY_RECHECK_ALIASED=1` (doppelt gemappte Seiten).

### Ziel B: 20 fps stabil (Vorrang)
1. **Profilieren statt raten:** Upstream #4341 mergen (`VICTORY_PROFILE=1`: gefaltete Stacks der benannten
   Threads neben dem Log, sauber mergebar) und #4376 (Ruckel- und Flacker-Zeile `smoothness:`, sauber).
   Einen Bench-Lauf mit Profiler machen; die FPS dieses Laufs nicht werten.
2. **Puffer-Refreshes (35 ms):** 5.100 von 6.300 Refreshes pro Bild kopieren nichts. Das Aussieben muss
   billiger werden oder ganz entfallen: Memo pro Bereich (`VICTORY_RANGE_MEMO`, `shadow.rs` um
   `range_memo`), Write-Watch-Ergebnis pro Submission wiederverwenden, Flushes zusammenlegen. Erwartung:
   −20 ms.
3. **Write-Watch (14,5 ms):** `VICTORY_STORE_BESIDE=1` einzeln messen; `VICTORY_ASK_FIRST` prüfen.
4. **Vorbereitungs-Thread (114 ms):** auf mehr Kerne verteilen; `VICTORY_JOIN_PARTS` und die Slot-Teile
   prüfen. Der i5-10400F hat 6 Kerne und 12 Threads.
5. **Rückkopieren (62 ms auf eigenem Thread):** blockiert es den Submit? Die Zahlen „settles“ ansehen.
6. Upstream-Kandidaten mit CPU-Bezug: #3858 (gebundener Sweep: Bilder über 100 ms von ~25 auf 0–2 pro
   Lauf), #4305 (8 GB / 16 GB: Sweep außerhalb des Bildes), #4206 (`VICTORY_FILL_AHEAD`), #4454 (von Hand
   einbauen), #4138 (Retirement und Sweeps im Hintergrund).
7. Erst bei ≥ 20 fps stabil: FG 2x testen (`moritz-start-framegen.cmd`) und K mit FG prüfen, weil FG die
   Texturlinie auf 80 % senkt.

### Danach
- Stündlicher PR-Scan (`E:\gta6\moritz-build\pr-scan.ps1`), nur PRs zu Texturen, VRAM oder CPU; jede neue
  Runde mit der vollen Pipeline (Regel 6).
- Die Doku-Tabelle unten pro Runde fortschreiben.

---

## 10. Messtabelle offene Welt (fortschreiben)

| Datum | Build / Schalter | PCIe | Median fps | 10 % | p95 ms | K (weiß, /90 s) | Notiz |
|---|---|---|---|---|---|---|---|
| 2026-11-30 17:51 | r16b lockfix | x4 | 9,0 / 8,6 / 9,2 | 8,2 / 7,3 / 8,3 | 164 / 183 / 165 | – | letzte Bench-Messung |
| 2026-11-30 21:44 | r17 performance (Spiel-Log, 15 min) | x16 | 10,0 | 8,0 | (Median 96 ms) | ~190/min | ~8.900 verdrängt/min |
| 2026-12-01 00:45 | r18 performance-r18 (Spiel-Log, 11 min) | x16 | 13,0 | 10,0 | (Median 74 ms) | 0 | **Eviction tot**, alles weiß/Low-Poly |
| _offen_ | r18b performance | x16 | | | | | neue Basis |

---

## 11. Offene Punkte und bekannte Probleme

- R18b ist nicht gespielt. Die Übersetzung hat sich gegenüber R18 geändert (Marks wieder an), deshalb
  baut der erste Start alle Shader neu (`--preload-all`).
- **Schließen:** Es hing bis zu ~20 s (3–4 s Anhalten plus 15 s Abbau). R18b wartet 4 s. Musste der
  Wächter hart beenden, steht `victory reap: … ended it outright` am Ende des Play-Logs. Taucht das oft auf,
  hängt der Abbau von Streamline oder dem Treiber; dann `VICTORY_EXIT_WAIT_MS` und die DLL-Reihenfolge prüfen.
- Musik-Ruckeln (YouTube Music) bei hoher Last: Das ist die CPU (6 Kerne voll). `VICTORY_HELPER_PRIORITY`
  prüfen, und ob unsere Threads über „normal“ laufen.
- DeepSeek über `moritz-opencode`: Der erste echte Auftrag lief nach 60 s ohne Fortschritt in einen
  Timeout. Den Status mit `opencode_status` prüfen, bevor wieder delegiert wird.
- `VICTORY_SMALL_WHEN_FULL=1` stürzt ab (0x80070057). Die Ursache ist nicht untersucht.
- Der LOD-Patch (#3817) ist zurückgestellt: lokal ohne FPS-Gewinn, nur zur Orientierung, nie pushen.
- Schwarzes Einblenden beim Drehen (~1 s, Video 1:53), Verdacht Ambient-Ersatz: seit R16 nicht mehr gemeldet,
  aber nicht als behoben belegt.
- Wackliger Test: `host::refresh_tests::only_what_differs_goes_up` (victory-gpu) fällt etwa jedes vierte
  Mal; die geänderten Bereiche kommen dann in drei Stücken statt in einem, die Gesamtmenge stimmt. Er wird
  einzeln wiederholt, bevor jemand ihn als echten Fehler wertet.
- Upstream-CI auf `main` ist teils rot (nicht unser Problem). Upstream-Tests, die der Fork anders hat, sind
  in R17 angepasst (Commit `952780208`).
