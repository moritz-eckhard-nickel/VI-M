# VI-M Übergabe (Stand 2026-12-11, ~21:15)

Für den nächsten Agenten. Lies diese Datei ganz. Danach liest du das Gedächtnis unter
`C:\Users\wcpbr\.claude\projects\E--gta6\memory\` (Index `MEMORY.md` und die verlinkten Dateien).

- `HANDOFF-2026-12-10-abend.md` gilt weiter für PC, Testwerkzeuge (`reihe.ps1`, `sheet.py`), Trainer und die
  Liste „Nicht genommen“. Wo sich etwas widerspricht, gilt diese Datei.
- Den Prompt für die neue Sitzung findest du in `NAECHSTER-PROMPT.txt` (gleicher Ordner).

**Stand jetzt:**
- **Fork:** `main` in `E:\gta6\VI-M` = **VI-M 47** (Tag `vim-47`, Commit `c144fc9f9`). Upstream larp main ist
  bis `3bd694ac6` per **Merge** drin: VI-M ist 0 Commits hinter larp main.
- **GitHub:** `https://github.com/moritz-eckhard-nickel/VI-M`, gleicher `main`, alle **71** `vim-*`-Tags.
- **Spielordner `E:\gta6\VI-M-spiel`:**
  - `bin\larp.exe` ist gerade **VI-M 47**, weil ich es mit `VI-M-47-starten.cmd` gestartet habe.
    `BUILD.txt` sagt noch „VI-M 46.2“.
  - Starter für **46, 46.1, 46.2, 47 und 47exp1** liegen bereit.
  - Die letzte Version, die er wirklich gespielt hat, ist **VI-M 46**. Mit **46.1** war er ~33 min im Spiel,
    dann stürzte es im NVIDIA-Treiber ab (Abschnitt 6).
- **Läuft gerade (von mir gestartet, nicht von ihm!):** VI-M 47, PID **33516**, gestartet 21:05.
  - Es baut die Shader neu, ~1 h.
  - Fertig ist es, wenn im Log `logs\play-2026-12-11_21-05-*.log` die Zeile
    „warm start reusing … (warm reuse)“ steht oder `sessionwatch` „in the world“ meldet.
  - Danach **dieses** larp schließen (nur PID 33516 und das zugehörige Starter-Fenster).
  - Ist er inzwischen selbst am Spielen (anderes Fenster, andere PID, oder er sagt es), **nichts schließen**.
- **47exp1** baut beim Schreiben noch: `target\vim47exp1\larp.exe`.
  - Bau-Log: `C:\Users\wcpbr\AppData\Local\Temp\claude\s\250520793841\scratchpad\c47x\build.log`.
  - Fehlt die exe, den Bau neu anstoßen (Abschnitt 4.3) und dann nach `bin\larp.exe.vim47exp1` kopieren.
- **Nachtschleife:** lief in der alten Sitzung als zwei CronCreate-Jobs. Die sterben mit der Sitzung.
  In der neuen Sitzung **neu anlegen**, mit dem Text aus `NAECHSTER-PROMPT.txt`.
- **Er hat für heute fertig gespielt** („dann lassen wirs für heute mit zocken“). Bis er etwas anderes sagt,
  darfst du testen und starten, wenn kein larp von ihm läuft.

---

## 1. Wer und wie

- Moritz ist Deutscher und programmiert nicht. Antworte in einfachem Deutsch, kurz, ohne Fachwörter.
  Er schreibt locker und mit Tippfehlern, oft von unterwegs (Remote Control).
- **Nicht fragen, machen** (CLAUDE.md: „mach was du nicht lassen kannst … teste, merge, baue um. es sollte nur
  nichts massiv kaputt machen“). Frag nur, wenn du die Antwort wirklich nicht selbst herausfinden kannst.
- **PC:** i5-10400F mit 6 Kernen / 12 Threads (die CPU ist die Wand), RTX 3060 12 GB (Budget im Log 11345 MB),
  31 GB RAM, Spiel auf E:.
- **Er spielt nur Maus und Tastatur.**
- **Er beurteilt fps von Hand.** Der Autotest ist nur eine Prüfung auf Bildfehler, Abstürze und massive
  Einbrüche. Behaupte nie kleine Gewinne.
- **Standard in `bin\launch.ps1`:** 6 Record-Worker (`LARP_DEFER_RECORD=worker`, `LARP_DEFER_WORKERS=6`),
  Q/E-Sticks (`LARP_QE_STICKS=1`), `LARP_PROMPTS=keys`, `LARP_PROMPT_MOUSE_ICONS=1`, `LARP_KEEP_WORLD_LOAD=1`.
  Ein Starter setzt eigene Schalter mit `set VIM_LARP_<NAME>=...`; daraus wird `LARP_<NAME>`.

## 2. Harte Regeln (alle von ihm)

- **NEU 11.12.: Sein Spiel nie schließen, beenden, neu starten oder stören.**
  Seine Worte: „aber niemals mein game schliessen o.ä.“
  - Solange ein larp von ihm läuft: kein `Stop-Process larp`, kein Starter, kein `reihe.ps1`, kein Tausch
    von `bin\larp.exe` oder `BUILD.txt`.
  - Bauen nur gedrosselt (Idle-Priorität, `-j 2`). Neue Versionen nur als `bin\larp.exe.vimNN` mit eigenem Starter.
  - Neu starten nur, wenn er es in seiner aktuellen Nachricht sagt („kp start mal game neu“ war so ein Fall).
- **Einstellungen und Spielstände:** „Fass meine Einstellungen (settings.ini, menu_style.ini, options.ini,
  controls.ini) und meine Spielstaende nicht an und verschieb nichts im Spielordner; teste nur ueber
  LARP_-Umgebungsvariablen und nie, waehrend ich spiele.“
- **Trainer und Mods:** nur aus Quellcode selbst bauen, nie fertige aus dem Netz.
- **Sicherungen nie anfassen:** `VI-M-4-Stable`, `VI-M-Stable`, `VI-M-Stable-spiel`,
  **NEU `VI-M-46-Stable` und `VI-M-46-Stable-spiel`** (Abschnitt 5).
- **GitHub:** Jede fertige Version geht nach `moritz-eckhard-nickel/VI-M` (Abschnitt 4.5).
  **Nie nach larp (upstream) pushen.** Die Remotes `larp` und `victory-m` haben Push gesperrt.
- **Commits:** `-c user.name=moritz-eckhard-nickel -c user.email=166907943+moritz-eckhard-nickel@users.noreply.github.com`,
  Nachricht endet mit `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`.
- **Kein Spiel-Maschinencode im Repo.** Code mit Bytes oder Adressen aus der Spiel-exe nur lokal bauen,
  nie committen oder pushen (Gedächtnis `local-only-title-bytes.md`). Das betrifft jetzt **Join-Wake** (47exp1).
- **Kein geleakter Rockstar-Quellcode.**
- **vodka-Code nur mit Credits** (Commit, `VI-M-NN.md`, README-Abschnitt „Credits and license“).
- **Shader-Neubau vorher ansagen** (~1 h beim ersten Start).
- **Spiel immer losgelöst starten:** `Start-Process explorer.exe -ArgumentList 'E:\gta6\VI-M-spiel\VI-M-NN-starten.cmd'`.
- **Logs, zip-logs und Einstellungsdateien** von ihm nie irgendwo hochladen (Issues, PRs), außer er sagt es
  ausdrücklich für genau diese Datei.

## 3. Versionen vom 11.12. (alle getaggt und auf GitHub, außer 47exp1)

| Version | Inhalt | Status |
|---|---|---|
| VI-M 44 | Picks #2697, #3649 (F10-Spielzeit), #2220, #5120, #5891, #2993, #5126, #5894, #5728 | Läufe 16,7 / 16,9 |
| VI-M 45 | Picks #3091, #4909, #4681, #4927, #3557, #2232, #5878, #3037 | Läufe 16,7 / 17,2. Er: weniger Durchschnitts-fps in vollen Gegenden |
| **VI-M 46** | **larp main per Merge** (de4ae5b48, 660 Commits, 149 Konfliktdateien). Shader-Neubau ~1 h, DStorage-Ladecache wurde einmal geleert | **Sein Urteil: „echt spielbar … läuft besser als Vorgängerversion“**, fps sinken nach vielen getöteten Cops |
| VI-M 46.1 | Bilder für den rechten Stick zeigen die Maus statt J | ~33 min gespielt, dann Treiber-Absturz (Abschnitt 6) |
| VI-M 46.2 | Q/E-Ziehen startet erst nach 200 Mauszählern (Trinken mit Q lief seitwärts) | gebaut und gepackt, **noch nicht von ihm gespielt** |
| **VI-M 47** | larp main bis 3bd694ac6 (47 Commits, 10 Shader-Fixes), vodka #440 und #435, #432-Test | Tests und Clippy sauber; Shader-Neubau läuft (PID 33516); **Autotest-Läufe fehlen noch** |
| VI-M 47exp1 | 47 + **Join-Wake** (vodka #512, nur lokal) | Bau läuft; **testen** (Abschnitt 7) |

Details je Version: `docs/moritz/VI-M-44.md` bis `VI-M-47.md`.

## 4. Wie eine Runde jetzt geht

### 4.1 Upstream per Merge statt Cherry-Pick (sein Wunsch seit 11.12.)

- Seine Worte: „wir müssen wenn möglich so nah an upstream bleiben as possible“.
- Ablauf in der Worktree `E:\gta6\VI-M-18`:
  1. `git -C E:\gta6\larp-git fetch origin`
  2. In `E:\gta6\VI-M`: `git fetch /e/gta6/larp-git refs/remotes/origin/main:refs/remotes/larp/main`
     (dieser Ref ist auch die Basis für das Label in `paket.ps1`).
  3. In `VI-M-18`: `git checkout -b upNN main`, dann `git merge --no-ff --no-commit refs/remotes/larp/main`.
  4. Konflikte lösen, VI-M-Eigenes behalten (Abschnitt 4.2), committen, `cargo check --workspace --all-targets`.
- **Typische Merge-Reste:** doppelte Funktionen oder Test-Module (beide Seiten haben dasselbe hinzugefügt),
  ein Test, der in einen anderen hineingerutscht ist. Der Compiler zeigt sie, der Test-Lauf auch.
- **Shader-Änderungen** (alles unter `crates/larp-shader/`, `shaders/`, `shader_cache.rs`) bedeuten ~1 h Neubau
  beim ersten Start. Der Cache liegt getrennt je Treiber/Übersetzer: Zurückwechseln auf die alte Version kostet
  keinen Neubau.

### 4.2 Was beim Merge immer VI-M-seitig bleiben muss

- **BCPack-Decoder:** VI-Ms eigener (f54b8bccd). larp #4764 (AVX2) wurde weggelassen, damit der DStorage-Ladecache
  nicht wieder geleert wird. Bei jedem Merge erneut prüfen: `crates/larp-formats/src/bcpack.rs` = ours,
  `bcpack/avx2.rs`, `bc7_fast.rs`, `reference.rs` löschen.
- **Pipeline-Kataloge:** larp #2007 (Seeded Index) bleibt draußen, #1945 (mmap) ist auf VI-Ms Leser portiert.
  Format und Schlüssel nie ändern (sein warmer Cache ist ~40 GB).
- **Maus:** Einzelfenster-Fang, Q/E-Sticks (`SingleDrag`, Start ab 200 Zählern), Pair-Drag/Kurzschließen,
  `hotwire_keys()`/`bound_keys()` für die Symbole, Waffenrad-Tasten.
- **Symbole (`crates/larp-game/src/prompts.rs`):** `vim_labels`, `hotwire_labels_with`, `labels_for_with`
  (rechter Stick = Maus-Bild, seit 46.1).
- **dstorage:** VI-Ms `QueuedRequest`/`file_source` (Datei bleibt bis zum Lesen), Staging-Klammer.
- **Barrieren:** VI-Ms `says` trägt den Titel-Ressourcenzeiger (für `wrote`), dazu upstreams `terminal`.

### 4.3 Bau, Tests, Clippy

- Skripte liegen jetzt dauerhaft in `E:\gta6\moritz-local\vim-test\tools\runde\`:
  - `runde-run.sh`: Tests aller Pakete, release-fat, Clippy beide Wege.
  - `check.sh`: gedrosselter Check.
  - `build-gedrosselt.sh`: release-fat mit Idle-Priorität.
  - `newfind.py`: Clippy-Funde nur auf neuen Zeilen.
  - `res.py`/`resall.py`: Konflikte in Doku und JSON (`union`, `json`).
  - `stable-sicherung.ps1`: wartet aufs Spielende und kopiert dann.
  - **Pfade in den Skripten anpassen** (sie zeigen noch auf die alte Scratchpad-Ablage `c47a`).
- Ziel-Ordner: `CARGO_TARGET_DIR=E:\gta6\VI-M\target`, `CMAKE_POLICY_VERSION_MINIMUM=3.5`.
- Eine **frische** Target-Ablage braucht cmake:
  `C:\Program Files (x86)\Microsoft Visual Studio\18\BuildTools\Common7\IDE\CommonExtensions\Microsoft\CMake\CMake\bin`
  in den PATH. Besser die gemeinsame Ablage nehmen: Worktrees mit anderem Pfad stören sich dort nicht.
- **Testergebnis VI-M 47:** alles grün bis auf
  `larp-gpu heaps::trim_tests::uploaded_copies_are_card_heap_pieces_up_to_the_largest`.
  - Das ist ein echter D3D12-Hardwaretest, auch einzeln rot.
  - larp-PR #5997 serialisiert genau diese Pool-Tests. Kein Spielpfad. Bei Gelegenheit klären.
- Der alte Wackel-Test `queue::tests::held_pix_drains…` ist unter Last manchmal rot, einzeln grün.
- **Clippy:** 26 Funde, alle alt (0 auf neuen Zeilen).

### 4.4 Testläufe und Paket

- Wie in `HANDOFF-2026-12-10-abend.md`, Abschnitt 3, Schritte 7-12:
  - `reihe.ps1` mit `reiheNN.txt`;
  - Bilder mit `sheet.py` ansehen;
  - `paket.ps1` (Label steht auf „VI-M 47“);
  - echter Start.
- Die Testläufe nutzen **seinen** Cache (`LARP_CACHE_DIR = VI-M-spiel\cache`). Also erst nach dem Shader-Neubau
  laufen lassen.
- Starter-Muster (ASCII, CRLF), z. B. für VI-M 47:
  ```
  @echo off
  rem VI-M 47: ...
  set VIM_LARP_WINDOW_NAME=VI-M 47
  powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0version-starten.ps1" -Version vim47
  pause
  ```
- `version-starten.ps1` kopiert `bin\larp.exe.vimNN` nach `bin\larp.exe`. Dadurch wird die Version zum Standard
  für `series-s.cmd`.

### 4.5 GitHub-Push

- Aus `E:\gta6\VI-M`:
  ```
  U=https://github.com/moritz-eckhard-nickel/VI-M.git
  refs=$(git for-each-ref --format='%(refname):%(refname)' 'refs/tags/vim*')
  git push $U refs/heads/main:refs/heads/main $refs
  ```
- **Tags immer mit vollem Ref-Namen** (`refs/tags/...`). `vim-10` und `vim-15` gibt es auch als Zweig, mit
  Kurznamen bricht der Push ab.
- Danach mit `git ls-remote` prüfen: Remote-`main` gleich lokal, Tag-Anzahl gleich (jetzt 71).
- Vorher `README.md` nachziehen: Zeile „Current version“ und die Versionstabelle, auf Englisch.

## 5. Sicherungen

- **`E:\gta6\VI-M-46-Stable`** (Quellcode): Klon, Zweig `stable` = Tag `vim-46.1`.
- **`E:\gta6\VI-M-46-Stable-spiel`** (Spielordner, 43,8 GB, 956.240 Dateien):
  - VI-M 46.1 mit seinen Einstellungen, Spielständen, Shader-Cache und Trainer.
  - Kopiert am 11.12. um 20:49, nach dem Absturz.
  - Siehe `STABLE-LIES-MICH.txt` dort.
- Ältere Sicherungen: `VI-M-Stable(-spiel)` = VI-M 15, `VI-M-4-Stable`. **Alle nie anfassen.**

## 6. Was er heute gemeldet hat (offen)

1. **Kofferraum knacken zeigt / braucht J.**
   - Die Ursache: Das Spiel will den rechten Stick. Die Maus dreht aber direkt die Kamera (`mousehook`), also
     kommt beim Stick nichts an. J ist die Tastatur-Ersatztaste für den rechten Stick (I/J/K/L).
   - 46.1 zeigt dort das Maus-Bild. Er sagt zu Recht: „das bild bringt nix, die steuerung muss anders werden“.
   - Gebaut ist schon: **E halten + Maus ziehen** = rechter Stick (bleibt stehen, wo man hinzieht). Seit 46.2
     erst nach 200 Zählern.
   - **Er wurde gefragt, ob „E halten und Maus nach links ziehen“ am Kofferraum geht. Antwort steht aus.**
     - Geht es: Bild dort auf E stellen, damit er nicht rät.
     - Geht es nicht: dafür sorgen, dass am Kofferraum die Maus allein den Stick bewegt (z. B. wenn die Kamera
       nicht gefragt wird, `camera_live()` in `mousehook.rs`), oder J auf eine bessere Taste legen.
   - Wichtig: **Welches Symbol der Kofferraum zeigt, ist nicht sicher.** Einzelne Richtungen (Icon 23) zeigen mit
     Q/E schon E. Er sah J, also ist es vermutlich der ganze rechte Stick (Icons 26/29/59). Am besten selbst im
     Spiel nachsehen, wenn er nicht spielt.
2. **Trinken mit Q lief seitwärts** → in 46.2 behoben (Q/E-Ziehen erst nach einem deutlichen Zug). Er muss es
   noch bestätigen.
3. **Absturz 20:29 in 46.1 nach 33 min:**
   - `0xc0000005` in `nvwgf2umx.dll+0xb1722c` (NVIDIA-Treiber), beim Present (dxgi aus larp.exe).
   - Davor nichts Auffälliges: ~20 fps, Karte 7,8/11,3 GB.
   - Log: `VI-M-spiel\logs\play-2026-12-11_19-56-05-series-s.log`.
   - 46 lief vorher 2,5 h ohne Absturz. Beobachten. Kommt es wieder: `LARP_D3D12_DRED=1` in einem Starter.
4. **fps:**
   - 46 hatte 15-21 fps in der Welt.
   - Ein Einbruch auf 11,5 fps (43 ms GPU-Warten) beim Cop-Kampf. Er sagt, die fps sinken, je länger der
     Kampf dauert.
   - Zu VI-M 45 sagte er: „weniger Durchschnitts-fps als sonst, nur wo es easy ist, hohe fps“.
   - Ansatz: in seinen Logs die `sessionwatch`-Minuten über die Spielzeit ansehen; ob Speicher oder Zahl der
     Draws mit der Zeit steigt (Leck?).
5. **Langes Laden bei VI-M 46:** einmalig (Shader-Neubau, ~1 h, wegen Treiber-Wechsel und Merge, dazu DStorage-
   Ladecache geleert: 3,9 GB → 0,66 GB). Der füllt sich beim Spielen wieder (jetzt 1,3 GB).

## 7. VI-M 47exp1: Join-Wake (lokal, nur auf seinem PC)

- **Was:** Wenn der Haupt-Thread des Spiels auf einen noch nicht fertigen Task-Graph wartet, weckt larp die
  schlafenden Job-Worker für die dort wartende Arbeit. Ohne das bleibt die Arbeit liegen, bis Windows einen
  Worker einplant. Ein CPU-Hebel, er findet es „sehr interessant“.
- **Quelle:** vodka PR #512 (MunchkinSlayer), selbst aus GimzzyLarp V4.
- **Sicherheit:** Prüft 8 Codestellen Byte für Byte und nur für Build `b99f876b…`. Das ist genau seine
  Spielversion. Passt etwas nicht, legt es keinen Hook.
- **Schalter:** `LARP_JOIN_WAKE=0|report|1|all`, Standard 1. Aus im Starter mit `set VIM_LARP_JOIN_WAKE=0`.
- **Nur lokal:**
  - Patch: `E:\gta6\moritz-local\vodka-512-joinwake.patch`.
  - Angewendet, nicht committet, in der Worktree `E:\gta6\VI-M-local47` (detached auf VI-M 47 + vodka-Ports).
  - **Dort nie committen, nichts davon pushen.**
  - Exe: `target\vim47exp1\larp.exe`, im Spielordner `bin\larp.exe.vim47exp1`, Starter `VI-M-47exp1-starten.cmd`.
- **Testen:**
  - 2 Läufe mit `reihe.ps1` gegen 2 Läufe VI-M 47.
  - Im Log nach Zeilen von `larp_hle::joinwake` suchen: muss „placed“ oder Ähnliches sagen, keine Warnung.
  - CPU-Last der Threads vergleichen (Werkzeuge im Gedächtnis `bench-tools-and-pitfalls.md`).
  - Bilder ansehen.
  - Absturzfrei? Dann ihm sagen, er soll es von Hand spielen.

## 8. Quellen und was dort noch liegt

- **larp** (`E:\gta6\larp-git`):
  - PR-Köpfe holen: `git fetch origin '+refs/pull/*/head:refs/pull/*/head'`.
  - Gesichtet bis **#6010**. Nicht genommen:
    - Tests und Doku: #5924, #5963, #5991, #5992, #5997.
    - Ungeprüfte Shader-Opt-Fixes (bräuchten Neubau): #5949, #5970, #5974, #5978, #5980, #5982.
    - Cache-Schlüssel ändern sich: #5928, #6004.
    - AMD/UMA: #6010.
    - Weitere: #5926, #5983, #5996, #5999-#6009.
  - Interessant für später: **#5997** (macht den roten Heaps-Test stabil).
- **vodka** (`E:\gta6\vodka-git`, bare, Zweig `main` = 8c65543 unverändert, PRs in `refs/pull/N/head`):
  - Gesichtet bis **#555**.
  - Genommen: #440, #435, #432 (Test). Lokal als Exp: #512.
  - Kandidaten:
    - **#514** (Subrender-Licht dreigeteilt, groß, Exp-würdig).
    - **#453** (T-Pose-Flackern; braucht Submit-seitigen Pass, fps-Risiko).
    - #516 (`LARP_KEPT_FLOOR_MB`).
    - #546 (zweiter CCD, für ihn egal).
    - #547 (8-GB-Karten, egal).
    - #532 / #536 (Tastatur-Taps, VI-M hat eigene).
  - Nicht übertragbar: #513 (SysDependency-Hook fehlt), #438, #441 (Dateien fehlen in VI-M).
- **larpcity-neo** (`E:\gta6\larpneo-git`, C++): seit 10.12. nichts Neues.
  - `LARP_KEEP_WORLD_LOAD=1` ist schon Standard.
  - Offene Idee aus `design/PERF-ROADMAP.md`: Pager-Ablehnungen sperrfrei mit geparktem Streaming-Thread (Punkt 6).

## 9. Offene Aufgaben (der Reihe nach)

1. **Shader-Neubau VI-M 47 abwarten** (PID 33516), dann diese Instanz schließen. Nur wenn sie meine ist.
2. **47exp1 fertig bauen** falls nötig, nach `bin\larp.exe.vim47exp1` kopieren.
3. **Je 2 Autotest-Läufe** für VI-M 47 und 47exp1 (Bilder ansehen, Join-Wake-Log prüfen), Werte in
   `VI-M-47.md` eintragen, committen, pushen. 47exp1 nur lokal dokumentieren: kein Code, nur Text in
   `VI-M-47.md` ist ok.
4. **Danach `bin\larp.exe` und `BUILD.txt`** auf die Version stellen, die er spielen soll:
   - 47, wenn sauber;
   - sonst 46.2.
   - `BUILD.txt` passend schreiben: erste Zeile `VI-M NN (...)`; daraus macht `launch.ps1` den Fenstertitel.
5. **Nachtschleife neu anlegen** (Text in `NAECHSTER-PROMPT.txt`).
6. Seine Antwort zum **Kofferraum (E + Maus)** abwarten und dann die Steuerung umbauen (Abschnitt 6.1).
7. Cop-Kampf-fps und den Treiber-Absturz im Auge behalten (Abschnitt 6.3 und 6.4).
8. Exps aus vodka #514 / #453 bauen, wenn Zeit ist, jeweils mit eigenem Starter, selbst testen.

## 10. Worktrees und Zweige

| Ort | Zweig | Zweck |
|---|---|---|
| `E:\gta6\VI-M` | `main` (= `vim-47`) | Fork, Doku in `docs/moritz/` |
| `E:\gta6\VI-M-18` | `up47` (= main) | Runden-Worktree, neue Runde: `git checkout -b upNN main` |
| `E:\gta6\VI-M-462` | `fix462` (= `vim-46.2`) | kann weg (`git worktree remove`) |
| `E:\gta6\VI-M-local47` | detached + Join-Wake-Patch (uncommitted) | **nur lokal**, für 47exp1 |
| `E:\gta6\VI-M-46-Stable` | eigener Klon, `stable` | Sicherung, nie anfassen |
