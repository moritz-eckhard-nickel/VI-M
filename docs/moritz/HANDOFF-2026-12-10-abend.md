# VI-M Übergabe (Stand 2026-12-10, ~19:30)

Für den nächsten Agenten. Lies erst diese Datei ganz. Danach liest du die Gedächtnis-Dateien unter
`C:\Users\wcpbr\.claude\projects\E--gta6\memory\` (Index `MEMORY.md`).

- Die Übergaben `HANDOFF-2026-12-10.md` (vormittags), `HANDOFF-2026-12-08.md` und `HANDOFF-2026-12-07.md` gelten weiter, wo hier nichts anderes steht.
- Dort stehen PC, Bau, das Holen von larp-PRs, Log-Auswertung, Q/E-Steuerung und Mip-Stufen im Detail.
- Den neuen Prompt findest du in `NAECHSTER-PROMPT.txt`.

**Stand jetzt:**
- Moritz spielt **VI-M 32**. Es ist der Standard im Spielordner: `bin\larp.exe`, Starter `VI-M-32-starten.cmd`.
- **Fork:** `main` in `E:\gta6\VI-M` steht auf `8fc9f3d8f`. Das ist VI-M 32 (Tag `vim-32` = `a0ac18627`) plus README und vodka-Doku.
- **GitHub:** `https://github.com/moritz-eckhard-nickel/VI-M` hat denselben `main` und alle 53 `vim-*`-Tags.
- **Drei Exp-Builds** auf Basis VI-M 29 warten auf sein Urteil (Abschnitt 5).
- Die **Nachtschleife ist gestoppt**: beide Cron-Jobs am 10.12. ~19:30 gelöscht, auf seinen Wunsch („neue KI“).

---

## 1. Wer und wie

- Moritz ist Deutscher und programmiert nicht. Antworte in einfachem Deutsch, kurz, ohne Fachwörter.
- **Nicht fragen, machen** (CLAUDE.md: „mach was du nicht lassen kannst … teste, merge, baue um. es sollte nur nichts massiv kaputt machen“).
- **PC:** i5-10400F mit 6 Kernen (die CPU ist die Wand), RTX 3060 12 GB, Spiel auf E: (NVMe).
- **Er spielt nur Maus und Tastatur.**
- **Er beurteilt fps von Hand.**
  - Der Autotest ist nur eine Sicherheitsprüfung auf Bildfehler, Abstürze und massive Einbrüche.
  - Behaupte nie kleine Gewinne.
  - Der Teststartort ist eine schwere Stelle mit dichtem Grün: alle Versionen seit VI-M 20exp1 liegen dort bei **16,6 bis 17,2 fps**.
  - Er hat mal gefragt, warum es „nur 16“ sind. Antwort: Das ist die harte Teststelle, im Spiel hat er mehr.
- **Frame-Generation ist in Bewegung hässlich.** FSR sieht für ihn am besten aus.
- **6 Record-Worker bleiben Standard** (`launch.ps1`: `LARP_DEFER_RECORD=worker`, `LARP_DEFER_WORKERS=6`).
- **Q/E-Steuerung ist seit VI-M 27 Standard** (`launch.ps1`: `LARP_QE_STICKS=1`). Abschalten im Starter mit `set VIM_LARP_QE_STICKS=0`.

## 2. Harte Regeln

- **Einstellungen und Spielstände:** „Fass meine Einstellungen (settings.ini, menu_style.ini, options.ini, controls.ini) und meine Spielstaende nicht an und verschieb nichts im Spielordner; teste nur ueber LARP_-Umgebungsvariablen und nie, waehrend ich spiele.“
- **Trainer und Mods:** „Keine fertigen Trainer/Mods aus dem Netz ausfuehren, nur aus Quellcode selbst bauen.“
- **Stable-Ordner:** `VI-M-4-Stable`, `VI-M-Stable` und `VI-M-Stable-spiel` nie anfassen.
- **Pushen (NEU seit 10.12. abends):** Jede fertige VI-M-Version kommt **auch nach GitHub**, lokal läuft alles weiter wie bisher.
  - Seine Worte: „ab jetzt auch immr mit allen sachen und sowas auf rein da in github!“ und „und lokal ofc weiterhin.“
  - Push nur per URL aus `E:\gta6\VI-M`:
    `git push https://github.com/moritz-eckhard-nickel/VI-M.git refs/heads/main:refs/heads/main` plus jede `refs/tags/vim*:refs/tags/vim*`.
    Tags explizit als Ref angeben, weil `vim-10`/`vim-15` auch Zweignamen sind.
  - Vorher die README im Wurzelordner nachziehen: Zeile „Current version“ und die Versionstabelle, auf Englisch.
  - Danach mit `git ls-remote` prüfen, dass der Remote-`main` gleich dem lokalen ist und die Tag-Anzahl stimmt.
  - **Nie nach larp (upstream) pushen.** Die Remotes `larp` und `victory-m` behalten `DISABLED_NO_PUSH`.
  - Die History ging unverändert hoch. Das war seine Wahl („ne lassen wir alles so rauf“). Damit sind öffentlich: seine Gmail-Adresse in zwei alten Commits, Spielnamen und `E:\gta6`-Pfade. Nicht umschreiben, außer er sagt es.
- **Commits:**
  - `git -c gc.auto=0 -c maintenance.auto=false -c user.name=moritz-eckhard-nickel -c user.email=166907943+moritz-eckhard-nickel@users.noreply.github.com`
  - Nachricht endet mit `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- **Quellcode:** Kein geleakter Rockstar-Quellcode, kein Spiel-Maschinencode im Repo.
- **Spiel immer losgelöst starten:** `Start-Process explorer.exe -ArgumentList 'E:\gta6\VI-M-spiel\VI-M-NN-starten.cmd'`.
  - Ein larp-Fenster ohne Titel „VI-M Test“ heißt: **er spielt**. Dann nicht testen.
  - Eigene Starts nach dem Prüfen beenden, nur die eigene PID (StartTime nach deinem Start), dazu das eigene Starter-cmd-Fenster.

## 3. Ordner und Werkzeuge

| Was | Wo |
|---|---|
| Fork, `main` | `E:\gta6\VI-M` (Doku in `docs/moritz/`, je Version `VI-M-NN.md`) |
| Worktree für Runden-Zweige | `E:\gta6\VI-M-18`, Zweig `try32` (= Tag `vim-32`). Neue Runde: `git checkout -b tryNN main` |
| Worktree Exp2 | `E:\gta6\VI-M-28`, Zweig `exp29c` (Tag `vim-29exp2`) |
| Worktree Exp1 | `E:\gta6\VI-M-exp`, Zweig `exp29` (Tag `vim-29exp1`) |
| Worktree Exp2.1 | `E:\gta6\VI-M-exp2`, Zweig `exp29b` (Tag `vim-29exp2.1`) |
| Gemeinsames Build-Ziel | `CARGO_TARGET_DIR=E:\gta6\VI-M\target`; je Version `target\vimNNa\larp.exe`, Exps `target\vim29exp1`, `vim29exp2`, `vim29exp2-1` |
| Spielordner | `E:\gta6\VI-M-spiel` (Starter `VI-M-NN-starten.cmd` → `version-starten.ps1 -Version vimNN`, exe-Sicherungen `bin\larp.exe.vimNN`) |
| larp-Klon | `E:\gta6\larp-git`. Holen: `git fetch origin` und `git fetch origin '+refs/pull/*/head:refs/pr/*'`. Im Fork: `git fetch /e/gta6/larp-git origin/main:refs/larp/main-new +refs/pr/N:refs/larp-pr/N` |
| **vodka-Klon (NEU)** | `E:\gta6\vodka-git` (bare, `refs/heads/*` und `refs/pr/*`), siehe Abschnitt 6 |
| Testwerkzeuge | `E:\gta6\moritz-local\vim-test\tools`: `reihe.ps1`, `testlauf.ps1`, `werte.py`, `reihe-werte.txt`, **`sheet.py`** (Übersichtsbilder) |

**Eine Runde (die Pipeline):**
1. Prüfen, ob er spielt: `Get-Process larp` und Fenstertitel.
2. larp und vodka holen, neue PRs sichten.
   - **Zuletzt gesichtet:** larp-PRs bis **#5666**, larp main bis **`b99238c78`** (#5646), vodka bis **`f57e5a4`** (v0.5.1).
3. **Einbauen:** `cherry-pick -x` je Stück auf `tryNN`.
   - Konflikte: Hat VI-M die Datei oder Funktion nicht, ist das meist ein Grund zum Auslassen. Immer mit Grund in der Doku.
4. **Tests:**
   - `cargo test -p larp-gpu`, `-p larp-hle`, dazu die berührten Pakete (`larp-loader`, `larp-formats`, `larp`).
   - Der Test `queue::tests::held_pix_drains…` wackelt unter Last. Einzeln (`-p larp-gpu --lib`) ist er grün.
5. **Clippy beide Wege:**
   - Befehl: `cargo clippy --no-deps -p <pakete> --all-targets [--all-features] --keep-going -- -D warnings`.
   - Es gibt viele **alte** Funde. Prüfen nur: kein Fund auf neuen Zeilen (`git blame -L n,n`).
6. **Bau:** `cargo build --profile release-fat -p larp` (~5-6 min, cmake aus Python: `CMAKE_POLICY_VERSION_MINIMUM=3.5`, PATH auf `cmake.CMAKE_BIN_DIR`). Danach nach `target\vimNNa\` kopieren.
7. **2 Testläufe:**
   - `reiheNN.txt` mit den Zeilen `vNN-1|LARP_QE_STICKS=1|E:\gta6\VI-M\target\vimNNa\larp.exe` und `-2`.
   - Starten mit `powershell -File reihe.ps1 -Queue reiheNN.txt` (im Hintergrund, ~25 min).
   - Werte stehen in `reihe-werte.txt`.
8. **Bilder ansehen:** `python -I sheet.py <shots\vNN-1> <ausgabe-präfix> 6 36`, dann die Übersichten lesen. Verdächtige Bilder einzeln ansehen.
   - Kein Bildfehler: ein helles Band oder Unschärfe durch einen Ast direkt vor der Kamera.
   - Kein Bildfehler: ein weißes Bild bei 10 s (das Fenster geht gerade auf).
   - Kein Bildfehler: eine geduckte Figur (Autotest-Eingabe).
9. **Doku und Label:**
   - `docs/moritz/VI-M-NN.md` mit Genommen, Nicht genommen und Testwerten.
   - Abschnitt oben in `tools/moritz/vim-paket/README-VI-M.txt`.
   - Label in `paket.ps1` (`$Label = 'VI-M NN'`).
10. **Commit, Tag, main:** Commit und `tag vim-NN` auf `tryNN`, dann in `E:\gta6\VI-M` `git merge --ff-only tryNN`.
11. **Paket:** `paket.ps1 -Exe ...\vimNNa\larp.exe -NoCacheCopy`, `bin\larp.exe.vimNN` kopieren, Starter `VI-M-NN-starten.cmd` anlegen (ASCII, CRLF).
12. **Echter Start mit dem Starter.** Prüfen:
    - der Titel „VI-M NN“;
    - `mods\ViceHook.log` mit „natives bound“ und „plugin Kerosene.asi loaded“;
    - im Spiel-Log `logs\play-*.log` die Zeilen „Q or E held“ und „workers running“.
    Danach den eigenen Start und das Starter-Fenster beenden.
13. **README und Push nach GitHub** (Abschnitt 2), danach das Gedächtnis aktualisieren (`vi-m-fork.md`, `MEMORY.md`).

## 4. Versionen vom 10.12. (alle getaggt, alle auf GitHub)

| Version | Inhalt | Autotest |
|---|---|---|
| VI-M 26 | larp #5409 (fillclose, hudless-Cache, poolheap) | ~16,8 |
| VI-M 27 | Exp1 (Q/E-Sticks, jetzt Standard) + Exp2 (#5405 Mip-Stufen, `LARP_FILLED_LEVELS`) fest drin | ~16,8 |
| VI-M 28 | #5466 (wcheap), #5461 von Hand portiert (DStorage-Datei bleibt bis zum Lesen) | ~16,9 |
| VI-M 29 | #5470, #5488, #5469, #5473, #5480, #5484, #5490 | 16,9 / 16,9 |
| VI-M 30 | #5524 (Waffenrad beim Fahren), #5573 (Befehlsspeicher je Thread; VI-Ms `has_free` nachgebaut), #5538, #5522, #5507, #5543, #5556, #5557, #5561 | 16,9 / 16,8 |
| VI-M 31 | #3345 + #5548 (Absturzbericht), #5567, #5576, #5584, #5591, #5594, #5614 (F10 zeigt Startwerte), #5632 | 17,1 / 17,0 |
| **VI-M 32** (installiert) | #5635, #5648, #5663 (nur TLS-Teil) | 17,0 / 16,7 |

## 5. Exp-Builds, die auf sein Urteil warten (alle auf Basis VI-M 29)

| Starter | Inhalt | Ergebnis |
|---|---|---|
| `VI-M-29exp1-starten.cmd` | larp #5479: große Texturstufen entkachelt die Grafikkarte statt der CPU | 219 Bilder sauber, kein fps-Gewinn, p99 eher etwas schlechter |
| `VI-M-29exp2-starten.cmd` | #5464 (RT-Update nur wenn kompatibel, UAV-Barrieren gebündelt) + #5498 | 17,2 / 16,9, sauber |
| `VI-M-29exp2.1-starten.cmd` | nur #5498 (statische BLAS `PREFER_FAST_TRACE`, aus mit `LARP_RT_FAST_TRACE_STATIC=0`) | 16,8 / 16,9, sauber |

Findet er eins gut, kommt es auf die nächste Version. Die Zweige `exp29`, `exp29c` und `exp29b` sind auf VI-M 29 gebaut. Auf den aktuellen main also cherry-picken und neu testen.

## 6. vodka als Quelle (NEU, seit 10.12. ~19:20)

- **Sein Auftrag:** „lasse dich in zukunft auch von https://github.com/skuza-oss/vodka ‚inspirieren‘ (klau code und prs und allem was das zeug hält, aber mit credits!)“
- **Lizenz:** GPL-3.0 wie larp, Übernahme ist erlaubt.
- **Credits immer:**
  - im Commit `Ported from skuza-oss/vodka <hash> (<Autor>)`;
  - in `VI-M-NN.md`;
  - in der README unter „Credits and license“, sobald das erste Stück drin ist.
- **Basis:** CNFs ursprüngliches larp `src_3`, nicht LarpCity. Cherry-pick geht kaum, meist Port der Idee von Hand.
  - Viele vodka-Commits sind selbst larp-PR-Ports. Erst prüfen, ob VI-M sie hat.
- **Erste Sichtung und Kandidaten:** `docs/moritz/VODKA-SICHTUNG.md`. Darin die CPU-Wellen 1-8, Phase 1-4 und die Lehre aus v0.5.1: Audio-Threads nie in der Priorität senken, sonst knistert der Ton.
- **Noch nichts übernommen.**

## 7. Offene Aufgaben (der Reihe nach)

1. **Sein Urteil zu den drei 29exp-Builds** abwarten (Abschnitt 5).
2. **vodka-Port starten:** die stärksten CPU-Ideen aus `VODKA-SICHTUNG.md` gegen VI-M prüfen und portieren, mit Credits. Riskantes als Exp mit eigenem Starter.
3. **larp #5646 von Hand portieren:** card_dirty ohne Sperre und watch ohne Zuteilungen, ein CPU-Hebel.
   - Der shadow.rs-Teil braucht die neue watch-Schnittstelle (`writes_into` mit Ausgabepuffer, `asked_any`).
   - VI-Ms `watch.rs` ist umgebaut: Das Journal wird während `guard()` freigegeben (`PENDING_GUARD_PAGES`, `ActiveWrites`).
4. **Nachtschleife nur auf sein Wort neu starten.**
   - Den Text dafür findest du in `NAECHSTER-PROMPT.txt` (jetzt mit GitHub-Push und vodka).
   - Zwei CronCreate-Jobs: `17 */3 * * *` und `47 1-23/3 * * *`.
5. **Mögliche Exps**, nur wenn sinnvoll:
   - **larp #5602** (Fence-Warten 25 ms): In VI-M kann die Karte Fences ohne Wecken schreiben (`gpu_address`), das wäre ein Hänger-Risiko.
   - **#5559/#5616** (insertq nativ): VI-M schreibt 17 der 19 Stellen schon beim Laden um.

## 8. Nicht genommen, mit Grund (vor dem nächsten Versuch lesen)

- **#5504:** 5 Konflikte in draw.rs, dem Aufnahmepfad der Worker.
- **#5497:** Das DATA_STATIC-Versprechen bricht VI-Ms `write_shift`.
- **#4499:** gibt Pipelines eher frei, das bringt Ruckler.
- **#5534:** VI-Ms eigener Tonpfad, Knister-Risiko.
- **#936 / 60cf468e0:** Verdächtiger für schwarze Flächen seit VI-M 4.
- **#5548 in VI-M 30:** fehlte `readable()`. Seit VI-M 31 mit #3345 drin.
- **#5575:** abc.rs kam mit #3135 (Symbole folgen dem letzten Gerät), das VI-M nie hatte, weil es eigene Q/E-Symbole hat.
- **#5577:** VI-Ms XMA-Reste sind `i16`.
- **#5664:** VI-Ms `heap_buffers` ist schon sperrfrei (`FRAME.swap`).
- **#5655:** nur unter Wine.
- **#5656/#5660:** Maus-Extras (opt-in), Konflikte in VI-Ms mouse.rs. Nur auf Wunsch.
- **FG-PRs:** #5537, #5617, #5629, #5499.
- **Shader-PRs:** #5449, #5506-#5519, #5565, #5590, #5601, #5603, #5604, #5638. Shader-Neubau ~1 h.
- **Steuerung und Symbole:** #5471, #5500, #5539.

## 9. Trainer

- Nach jedem Update prüfen: `mods\ViceHook.log` muss „plugin Kerosene.asi loaded“ und „natives bound“ enthalten.
- F5 öffnet den Trainer, Strg+F5 die larp-Maus.
