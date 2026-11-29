# Handoff: branch `moritz-low-vram` (8 upstream PRs for an 8 GB card)

Stand 2026-11-29. Dieser Branch integriert acht offene Upstream-PRs in den Fork
`moritz-eckhard-nickel/VIctory-NVIDIA`, für eine **RTX 2080 SUPER (8 GB)**, Windows 11,
D3D12, Series-S-Profil, Maus und Tastatur. Die Arbeit lief bis hierhin auf einem
**Linux-Host** (Cross-Build mit `cargo-xwin`). Weitergemacht werden soll auf dem
**Windows-PC**, auf dem gespielt wird: nativer MSVC-Build, Tests mit echtem
D3D12-Gerät, Laufzeittest im Spiel.

**Nichts hiervon ist im Spiel getestet.** Ob Flackern, E_OUTOFMEMORY, weiße/schwarze
Bilder oder die 0,2 FPS besser werden, ist offen.

## Repos und Branches

| | |
|---|---|
| origin (Fork, hier wird gepusht) | `https://github.com/moritz-eckhard-nickel/VIctory-NVIDIA` |
| upstream (nur lesen, nie pushen, keine PRs) | `https://github.com/trustno1-coder/VIctory-NVIDIA` |
| Basis | upstream `main` = origin `main` = `f889bb07` (Fork hatte keine eigenen Änderungen) |
| Backup | `backup/main-before-moritz-low-vram-2026-11-29` = `f889bb07` |
| Integration | `moritz-low-vram` (dieser Branch) |
| `main` des Forks | **unverändert**: erst nach erfolgreichem Build und Test mergen (kein Force-Push) |

Upstream als read-only Remote einrichten:

```powershell
git remote add upstream https://github.com/trustno1-coder/VIctory-NVIDIA.git
git remote set-url --push upstream DISABLED_NO_PUSH
```

## Status der acht PRs

Alle acht waren am 2026-11-29 **offen** (nicht gemergt, nichts davon schon in
upstream `main`, keine Review-Kommentare). Jeder PR ist mit `git merge --no-ff`
als eigener Merge-Commit drin; die Original-Commits und Autoren bleiben erhalten.
Textkonflikte gab es keine.

| Reihenfolge | PR | Autor | Head | Ergebnis |
|---|---|---|---|---|
| 1 | #2983 fold: Vorzeichen negativer Inline-Konstanten (Wave64) | RanoGames | `77d81539` | integriert |
| 2 | #2917 Translator-Panic ist eine Ablehnung, Schalter werden zurückgesetzt | Proudnoob4 | `04f60656` | integriert |
| 3 | #2886 Memory Guard: oft verschobene Pipeline bekommt niedrigeren Commit-Floor | gabrielecabrini | `b50bc1a3` | integriert |
| 4 | #2910 Window Growing + Card-Memory-Ledger (−24 % Shared Memory) | Remorce | `f20a38d2` | integriert, + Fix C |
| 5 | #2940 window_room_for rechnet freien Texture-Pool-Platz an | Maverick0351a | `081f13b4` | integriert, + Fix A |
| 6 | #2890 Slot-Eviction-Lookup per Raw-Key | SlyWater | `6278be16` | **gemergt und wieder revertiert** (fehlerhaft, s. u.) |
| 7 | #2888 Mesh-Pipeline nach E_OUTOFMEMORY erneut versuchen | SlyWater | `0ad981f8` | integriert, + Fix B |
| 8 | #2956 Descriptor-Sync auf den gespiegelten Bereich begrenzen | ghptc | `bbbacb49` | integriert |

Die Reihenfolge folgt den Dateiüberschneidungen: #2917 vor #2910 (beide in
`emit/lower.rs`, `emit/mod.rs`, `shader_cache.rs`); #2940, #2890, #2888 nach
#2910 (dieselben Dateien `shadow.rs`, `resource.rs`, `pipeline/host.rs`).

### Warum #2890 revertiert ist

Der PR nimmt an, dass `descriptor::evictable_slots` seine Slots nach dem rohen
Host-Texturzeiger schlüsselt. Tut es nicht: die Funktion sammelt nach Raw-Pointer,
übersetzt aber vor der Rückgabe jeden Schlüssel zurück auf die Titeladresse
(`crates/victory-gpu/src/descriptor.rs`, `evictable_slots`:
`by_texture.into_iter().filter_map(|(raw, slots)| Some((*raws.get(&raw)?, slots)))`,
`cold` ebenso). Das alte `slots.contains_key(&at)` war also richtig. Mit dem PR
sucht `retain` einen Raw-Pointer in einer Map mit Titeladressen, findet nie etwas,
und Slot-Eviction (`VICTORY_SLOT_EVICT=1`, Standard in `victory play`) gibt nie
mehr eine Textur frei. Passt zur eigenen Testnotiz des Autors ("0 textures (0 MB)").
Revert-Commit: `9351d276`, Begründung steht ausführlich in der Commit-Message.

## Eigene Kompatibilitäts-Fixes (je ein Commit)

- **Fix A, `548e7e8b`, zu #2940** (`shadow.rs`, `window_fits_in_vram`): #2940
  hatte die alte Prüfung `resource::card_copy_fits` entfernt, dadurch wurde auch
  die harte Texture-Line (`room_line`) gegen die *gutgeschriebene* Belegung
  gemessen. Fenster hätten die Karte bis Budget − 256 MiB füllen können, also in
  den Platz, den Render-Targets, Upload-Queue und DLSS brauchen (#971: genau das
  lief auf einer 8-GB-RTX-3070 übers Budget). Jetzt gilt die Gutschrift nur für die
  Fenster-eigene `window_line`; `room_line` wird wieder an der echten Belegung
  gemessen. Der Fall, für den #2940 gemacht ist, funktioniert weiter. Testfall für
  ein 8-GB-Budget ergänzt.
- **Fix B, `c570235e`, zu #2888** (`pipeline/host.rs`): `refused::failed` wurde vor
  dem Retry aufgerufen, eine beim Retry gelungene Pipeline stand also trotzdem als
  "failed" im Log und in der Exit-Statistik. Jetzt erst nach dem letzten
  Fehlversuch. Außerdem räumt per `try_lock` immer nur ein Worker Speicher frei
  (`let_go_idle`, `trim_spare_chunks`), die anderen fragen nur erneut; der normale
  Sweep ist auf einmal pro Sekunde begrenzt, der Retry war es nicht. Ein Retry, der
  mit einem anderen Fehler als E_OUTOFMEMORY scheitert, bricht ab.
- **Fix C, `8260e8f8`, zu #2910** (`cardmem.rs`, `scoped`): der Owner-Scope des
  Ledgers wurde bei einem Panic nicht zurückgesetzt (dieselbe Fehlerklasse, die
  #2917 im Translator behebt). Drop-Guard plus Test.

## Review-Notizen zu den übernommenen PRs

- **#2910** schaltet `VICTORY_WINDOW_GROW` **standardmäßig ein** und legt Fenster als
  eigene Allokationen statt in den 64-MiB-Shared-Blöcken an (`VICTORY_WINDOWS_POOLED=1`:
  alt). Laut eigener Doku sind beim Wachsen zwei Fenster kurz zwei Kopien derselben
  Bytes; Shader-Writes durch das eine erreichen das andere einen Frame später. Beim
  Laden werden ersetzte Fenster ca. 10 s gehalten (im Messlauf 3,7 GB). Wenn Flackern
  schlimmer wird: zuerst `--set VICTORY_WINDOW_GROW=0` testen. Neue Logzeile alle 5 s:
  `card memory by owner:` (`VICTORY_CARD_MEMORY=0` aus). `VICTORY_VIEW_REACH=1` ist
  nur Messung (2–3 FPS), standardmäßig aus.
- **#2886** senkt den Commit-Floor nur für Pipelines, die 3× wegen Speicher verschoben
  wurden, von 4096 auf 1024 MB (`VICTORY_STARVED_COMMIT_FLOOR_MB`). Mit 110 GB
  Auslagerungsdatei greift der Commit-Floor bei dir kaum.
- **#2917** fängt Translator-Panics in `shader_cache` mit `catch_unwind` ab (vorher
  Abbruch, wenn der Panic auf einem Titel-Thread kam); der Shader wird dann abgelehnt.
- **#2956**: geprüft gegen `watch::Tracked::take` (Journal pro Leser, teilweise
  genommene Seiten bleiben dirty); deshalb rundet der PR auf die volle Grenzseite.
- **#2983**: korrekt, `halves()` (fold.rs) macht für Codes 193..=208 in der oberen
  Hälfte schon −1, nur `mask9` nicht.
- **#2888**: blockiert bei E_OUTOFMEMORY den Pipeline-Thread bis 4 × 200 ms. Auf der
  eigenen 8-GB-Karte des Autors wurde die Pipeline bei jedem Versuch abgelehnt; der
  Nutzen ist nur für den vorübergehenden Fall belegt.
- **Shader-Cache**: der Translator-Fingerprint (`crates/victory-gpu/build.rs`) hasht
  `victory-shader/src` und `shader_cache.rs`; #2910/#2917/#2983 ändern beides. Der
  erste Start übersetzt die Shader neu (neue Cache-Einträge, alte bleiben unangetastet).
  Erster Start ruckelt also stark; ggf. einmal `--preload`.

## Schon vorher kaputt in upstream `main` (nicht von diesen PRs)

- CI-Gate 1 (`cargo clippy --workspace --all-targets --locked -- -D warnings`)
  scheitert schon auf `main`: `function unwind_copy is never used`,
  `crates/victory-loader/src/crash.rs:804` (auch im PR #2917 erwähnt).
- `--all-features` (Feature `diagnostics`) kompiliert auf `main` nicht: 9 Fehler in
  `crates/victory-gpu/src/copystat.rs:1349-1352` (`mb` fehlt) und
  `crates/victory-gpu/src/host.rs:9228-9281` (`SubmissionTiming`). CI-Gate 2 ist damit
  auch rot, und `victory-gpu` wird unter `--all-features` nicht vollständig geprüft.
- `cargo xtask policy` (ganzer Baum, Teil von `cargo test` über
  `repository_passes_policy`) meldet auf `main` schon einen Verstoß:
  `crates/victory-loader/src/heap_sites/frame_users.rs: 2022 hex digits in one run`
  (seit Upstream-Commit `28403581`). Dieser Branch ändert `victory-loader` nicht;
  `cargo xtask policy --staged` für die eigenen Dateien ist ok. Der Test
  `repository_passes_policy` wird deshalb auf Windows wohl auch fehlschlagen.

## Was geprüft ist (Linux, Cross-Build `x86_64-pc-windows-msvc`)

Toolchain: Rust 1.98.1 (aus `rust-toolchain.toml`), `cargo-xwin` 0.24.2, clang/lld,
Wine 10.0.

- Baseline-Release-Build von upstream `main` mit `cargo xwin build --release --locked -p victory`: **ok** (1 min 22 s).
- Clippy-Zählung pro Integrationsschritt (Gate 1 ohne `-D`, weil `main` dort schon
  scheitert), Standard-Features:

| Schritt | Commit | Was | Warnungen | Fehler |
|---|---|---|---|---|
| 0 | `f889bb07` | Baseline upstream main | 43 | 0 |
| 1 | `c02b45df` | Merge #2983 | 43 | 0 |
| 2 | `d485eabc` | Merge #2917 | 43 | 0 |
| 3 | `7888aa4d` | Merge #2886 | 43 | 0 |
| 4 | `52e8775c` | Merge #2910 | 43 | 0 |
| 5 | `75d03ae3` | Merge #2940 | 43 | 0 |
| 6 | `4463d6e3` | Merge #2890 | 43 | 0 |
| 7 | `788a9df3` | Merge #2888 | 43 | 0 |
| 8 | `989905b1` | Merge #2956 | 43 | 0 |
| 9 | `9351d276` | Revert #2890 | 43 | 0 |
| 10 | `548e7e8b` | Fix A (#2940) | 43 | 0 |
| 11 | `c570235e` | Fix B (#2888) | 43 | 0 |
| 12 | `8260e8f8` | Fix C (#2910) | 43 | 0 |

Die Menge der Warnungen (Datei und Meldung) ist in jedem Schritt dieselbe wie auf
`main`: keine neue Warnung, kein neuer Fehler. `--all-targets` kompiliert die neuen
Tests mit. **Ausgeführt** wurden die Tests noch nicht (der Test-Lauf unter Wine wurde
abgebrochen); das gehört auf den Windows-PC.

## Was noch fehlt

1. Release-Build des Branch-Stands und `cargo test --workspace --locked`, **nativ auf
   Windows** (unter Wine kehren GPU-/WARP-Tests früh zurück, prüfen also wenig).
2. `victory.exe --help` / `victory.exe play --help` laufen lassen, SHA-256 bilden.
3. Ordner `moritz-build` mit `victory.exe`, `SHA256SUMS.txt`, `BUILD-INFO.md`,
   `MERGED-PRS.md`, `moritz-start-stable.ps1`, `moritz-start-performance.ps1`.
4. Spieltest (stable, dann performance), Logs aus `%LOCALAPPDATA%\victory\logs`.
5. Erst danach `moritz-low-vram` in `main` des Forks mergen und pushen (kein Force-Push).

## Weitermachen auf dem Windows-PC

Voraussetzungen laut README: Rust über rustup, Visual Studio Build Tools mit
"Desktop development with C++".

```powershell
git clone https://github.com/moritz-eckhard-nickel/VIctory-NVIDIA
cd VIctory-NVIDIA
git checkout moritz-low-vram
rustup toolchain install                    # nimmt 1.98.1 aus rust-toolchain.toml
cargo build --release --locked -p victory   # -> target\release\victory.exe
cargo test --workspace --locked
cargo clippy --workspace --all-targets --locked   # ohne -D: crash.rs:804 bleibt eine Warnung, Zahl mit der Tabelle oben vergleichen
.\target\release\victory.exe --help
Get-FileHash .\target\release\victory.exe -Algorithm SHA256
```

Danach `moritz-build` anlegen (außerhalb des Spielordners, z. B. neben dem Repo) und
`target\release\victory.exe` hineinkopieren. **Nicht** in `E:\gta6\gta6` kopieren:
dort liegende `victory.exe`, Saves und Caches bleiben unangetastet. Saves, Caches,
Settings und NVIDIAs DLSS-Dateien liegen unter `%LOCALAPPDATA%\victory` und werden von
jeder `victory.exe` gemeinsam genutzt; `VICTORY_HOME` deshalb **nicht** umbiegen.

## Startparameter (gegen den Quellcode geprüft, nicht im Spiel getestet)

Fakten aus `apps/victory/src/play.rs` und `crates/victory-hle`:

- `victory.exe play <exe>`: `--series-s`, `--dlss off|dlaa|quality|balanced|performance|ultraperformance`,
  `--framegen 2..6` (ohne: aus), `--framegen-ready` (ohne: nicht bereit, Standard),
  `--fps 1..1000` (Standard 1000), `--set NAME=WERT` (mehrfach), `--preload`.
- `play` **löscht alle `VICTORY_*`-Umgebungsvariablen** außer der Liste `KEPT`
  (u. a. `VICTORY_HOME`, `VICTORY_LOG`, `VICTORY_NATIVE_MOUSE`, `VICTORY_MOUSE_SENS`).
  Schalter deshalb mit `--set` übergeben, nicht als Umgebungsvariable.
- **Gespeicherte F1-Menü-Einstellungen gewinnen gegen die CLI-Flags**:
  `VICTORY_MENU_CONSOLE`, `VICTORY_MENU_DLSS`, `VICTORY_MENU_S_RES`,
  `VICTORY_MENU_FRAMEGEN`, `VICTORY_MENU_FG_TYPE`, `VICTORY_MENU_FPS` in
  `%LOCALAPPDATA%\victory\victory-settings.txt`. Die Skripte sollen nur warnen, die
  Datei nicht ändern.
- Maus und Tastatur: `VICTORY_MNK=1` (`--set VICTORY_MNK=1` oder F1 "MOUSE AND
  KEYBOARD"); Bindings werden beim ersten Mal nach
  `%LOCALAPPDATA%\victory\bindings.ini` geschrieben. Native Mausführung ist dann an,
  außer `VICTORY_NATIVE_MOUSE=0`.
- Series S mit DLSS: Modus und Szenengröße sind gekoppelt (`S_SIZES`), `performance`
  = Szene 540 p, Ausgabe 1920×1080. DLSS braucht NVIDIAs Dateien (`victory.exe get-dlss`).
- Frame Generation: ohne `--framegen` und ohne `--framegen-ready` aus. RTX 20 hat
  keine DLSS-FG.
- `VICTORY_SCREEN_WAIT_MS` (`pipeline/make.rs:517-522`, Standard 10000): wie lange ein
  Bildschirm-Pass auf seine Pipeline wartet. `0` = nach einer halben Sekunde pro Frame
  verwerfen (deine 2–5 FPS statt 0,2), kostet aber fehlende Passes.

Geplante Aufrufe (Pfad zum Spiel `E:\gta6\gta6\game_scarlett_master.exe`):

```powershell
# moritz-start-stable.ps1: Series S, DLSS aus, keine Frame Generation, Maus+Tastatur
& "$PSScriptRoot\victory.exe" play 'E:\gta6\gta6\game_scarlett_master.exe' `
    --series-s --dlss off --set VICTORY_MNK=1

# moritz-start-performance.ps1: wie oben, DLSS Performance, Bildschirm-Passes warten nicht
& "$PSScriptRoot\victory.exe" play 'E:\gta6\gta6\game_scarlett_master.exe' `
    --series-s --dlss performance --set VICTORY_MNK=1 --set VICTORY_SCREEN_WAIT_MS=0
```

Die Skripte sollen vorher prüfen, dass `victory.exe` und `game_scarlett_master.exe`
existieren, und die oben genannten `VICTORY_MENU_*`-Zeilen aus
`victory-settings.txt` anzeigen, falls vorhanden.

Rückfall-Schalter zum Eingrenzen, falls es schlechter wird:

| Verdacht | Schalter |
|---|---|
| Flackern durch wachsende Fenster (#2910) | `--set VICTORY_WINDOW_GROW=0` |
| Fenster in Shared-Blöcken wie vorher (#2910) | `--set VICTORY_WINDOWS_POOLED=1` |
| Ledger-Logzeile aus (#2910) | `--set VICTORY_CARD_MEMORY=0` |
| Starved-Floor höher/niedriger (#2886) | `--set VICTORY_STARVED_COMMIT_FLOOR_MB=2048` |
| Slot-Eviction aus | `--set VICTORY_SLOT_EVICT=0` |

## Offene bekannte Probleme

- Keine Laufzeit-Verifikation; die gemeldeten Symptome (E_OUTOFMEMORY, Flackern,
  fehlende Texturen, ca. 30.000 wartende Texturen, 4 % GPU-Last) sind nicht als behoben
  belegt.
- Die rund 30.000 wartenden Texturen und das Leerlaufen der Slot-Eviction (#2778) sind
  durch keinen der PRs gelöst; der eigentliche Grund laut #2890 sind Slots, die Shader
  per Index wählen (`blocked`).
- Rotes CI-Gate auf upstream `main` (s. o.) bleibt bestehen.
