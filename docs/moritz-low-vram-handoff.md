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
| `main` des Forks | folgt `moritz-low-vram` (Ansage 2026-11-29 abends: Push in den Fork immer okay, auch `main`; nie ins Upstream-Repo, keine PRs dort) |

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

## Windows-Lauf 2026-11-29 (nativ, auf dem Spiele-PC)

Toolchain: rustup 1.29.3 (winget `Rustlang.Rustup`), Rust 1.98.1, VS Build Tools 2026
(MSVC 14.50.35717), Windows SDK 10.0.26100.0. Upstream als read-only Remote eingerichtet.

- Release-Build von `00a69856`: **ok**, 2 min 34 s. `victory.exe --help` und
  `play --help`: ok. SHA-256 `e6bfbf45ff00c5bec0d73d0b3448e900b324bf5de1b6805228090bfea5c85842`.
- `cargo test --workspace --locked --no-fail-fast`: **2183 grün, 6 rot, 81 ignoriert**,
  `victory-shader` 467 von 467 (787 s). Keiner der roten Tests kommt von den acht PRs oder
  den Fixes A bis C. Gegengeprüft in einem Worktree von `f889bb07`:

| Test | Ursache | auf upstream `main` |
|---|---|---|
| `victory-formats` `bcpack::tests::oracle_parity_*` (3) | `f9de61c5` liest BC7-Dictionary-Indizes neu (`Tables::parse`), das Test-Orakel `ref_oracle` nicht | rot (Quelltext identisch) → **Fix D** |
| `victory-gpu` `shader_cache::tests::every_switch_of_the_translator_is_in_the_key` | `KEYED` nennt `VICTORY_SCALAR_SPLITS`, das der Translator nicht mehr liest | rot |
| `victory-gpu` `host::card_steps::tests::places_written_after_sending_are_learned` | Flake: `late::PAGES` ist global und wird nie geleert, wiederverwendete Adressen anderer Tests | Flake (Modul-Lauf: main 1 von 4 rot, Branch 2 von 4) |
| `xtask` `policy::tests::repository_passes_policy` | `frame_users.rs` (s. o.) | rot |

  Je einmal gekippt, sonst grün: `host::menu::tests::a_change_is_saved_at_once_however_the_game_was_started`,
  `host::card_steps::tests::shared_scratch_eliminates_flight_settle_end_to_end`.
- **Fix D**, `8ec29cb9`: `ref_oracle` in
  `crates/victory-formats/src/bcpack.rs` liest die 32 BC7-Index-Slots wie `Tables::parse`.
  `cargo test -p victory-formats --lib`: 83 von 83. Nur Testcode, das gebaute `victory.exe`
  ist davon nicht betroffen.
- Clippy nativ: **noch nicht gelaufen**.
- `moritz-build` liegt unter `E:\gta6\moritz-build` (`victory.exe`, `SHA256SUMS.txt`,
  `BUILD-INFO.md`, `MERGED-PRS.md`, beide `.ps1` plus `.cmd`-Wrapper, weil die
  ExecutionPolicy dort `.ps1` direkt nicht startet). `victory.exe` und die Skripte liegen
  außerdem in `E:\gta6\gta6` (dort von Hand hinkopiert, die vorherige `victory.exe` ist ersetzt).
- **Abweichung vom Plan oben**: die Skripte warnen nicht nur, sie nehmen vor jedem Start
  `VICTORY_MENU_CONSOLE`, `_DLSS`, `_S_RES`, `_FRAMEGEN` aus `victory-settings.txt` (Sicherung
  `victory-settings-moritz-<Zeit>.bak` daneben). Vorher standen dort `DLSS=ultraperformance`,
  `S_RES=360`, `FRAMEGEN=6`, damit wäre keins der Profile wie beschrieben gelaufen. Das
  F1-Menü schreibt nur Werte, die man dort ändert (`host/menu.rs`, `save`), die übrigen Zeilen
  (`VICTORY_MFG_UNLOCKER=1`, `VICTORY_MOVIE_GATE=1`) bleiben.
- Die Skripte hängen beim ersten Start pro Build und Profil `--preload` an (Marke unter
  `%LOCALAPPDATA%\victory\moritz-preloaded`): `play` macht das von selbst nur mit Frame
  Generation (`play.rs`, `warmup_mark`), und dieser Build übersetzt alle Shader neu.
- Spieltest gestartet 2026-11-29 21:09, Profil stable, mit Preload. Log:
  `%LOCALAPPDATA%\victory\logs\victory-nvidia-play-20261129-200915-26980.log`.

## Runde 2, 2026-11-29 abends: Upstream-PRs für 8-GB-Karten

**Spieltest Runde 1** (Nutzer, stable ab 21:09 und performance ab 21:25): "läuft massiv
besser". Cutscene vorher 2 FPS mit toten Texturen, jetzt 10 FPS mit guten Texturen; im
Spiel 3 FPS, im Startraum bis 10 FPS.

**Logs der beiden Läufe** (`victory-nvidia-play-20261129-200915-26980.log`, `-202535-13960.log`):

- Karte über Budget: 6.929–6.934 MB belegt bei 6.732–6.797 MB Budget (Texturblöcke 3.776 MB,
  Render-Targets und geschriebene Texturen 1.383 MB, Kopien von Titel-Puffern 700 MB).
- `pipeline failures: 115 host pipelines failed (4 compute, 6 graphics, 105 mesh 0x8007000e)`,
  `retried=0`: die Draws dieser Pipelines fehlen.
- Memory Guard: `a compile is put off ... free_commit_mb=632 reason="the commit left would fall
  under its floor"` (Floor 4.096 MB).
- Lock der Textur-Queue: 914 ms Wartezeit in 5 s.
- Die Auslagerungsdatei ist **system-verwaltet und aktuell 6,5 GB** (nicht 110 GB wie oben
  angenommen), Commit-Limit 38,2 GB bei 32 GB RAM. CPU i5-10400F.

**Vorgehen**: alle 593 offenen PRs (API, Stand ca. 21:30) nach Titel gesichtet, 68
Kandidaten per `git fetch upstream refs/pull/N/head` geholt, mit `git merge-tree` gegen den
Branch auf Konflikte geprüft, Beschreibungen gelesen, die Diffs der aufgenommenen reviewt.
Maßstab des Nutzers: FPS zuerst, aber keine neuen Bildfehler, kein Raytracing nötig. Was
Upstream in `play.rs` wegen Flackern ausgeschaltet hat (`VICTORY_SAMPLED_EVICT=0`,
`VICTORY_LEVELS_ON_DEMAND=0`, `VICTORY_POOL_SMALL=0`), bleibt aus.

Upstream `main` `cec481f4` eingemergt (`d49d211f`: F1 SAVE AND CLOSE GAME; Wave64-Compute
zuerst gefaltet, gegen flackerndes Laub bei leerem Shader-Cache).

Aufgenommen, je ein `--no-ff`-Merge (Konflikte nur Nachbarschaft, aufgelöst):

| PR | Warum | Konflikt |
|---|---|---|
| #2392 memguard zählt Wachstum der Auslagerungsdatei | genau der Log-Befund oben | – |
| #2743 verschobener Compile ist keine abgelehnte Pipeline | falsche Zählung, F2-Hinweis | – |
| #2616 wegen Speicher abgelehnte Pipeline wird bis 3× neu versucht | die 115 fehlenden Pipelines | `make.rs` mit #2886 (`put_off`/`STARVED_AFTER`): beides behalten |
| #3125 Speicherlage beim ersten OOM je Stufe | Diagnose | `refused.rs`: zwei Testmodule, beide behalten |
| #2411 BC7-Mip-Offsets, Packed-RGB | Texturfehler | – |
| #2412 Teil-Readback ohne Nachbarpixel | Texturfehler | – |
| #2413 Sichtbarkeit erst nach verbrauchtem Readback | verfrühte Eviction | – |
| #2347 erster Upload erst nach Zulassung angerechnet | Textur-Admission | – |
| #2349 Textur nach kurzem E_OUTOFMEMORY später gebaut | "tote Texturen" | `resource.rs`: zwei Tests, beide behalten |
| #2724 Eviction prüft den ganzen Backing-Bereich | nur Sweeps über ausgemappten Speicher | – |
| #2877 belegter Slot nicht geräumt; 5-s-`VirtualQuery`-Scan in Release aus | Korrektheit, Ruckler | – |
| #2240 ungenutzte Detile-Puffer gehen bei voller Karte zurück | bis 256 MB VRAM | – |
| #1911 Series S: 1.536 statt 3.072 MB für Render-Targets | VRAM für Texturen | – |
| #2770 Depth-Twin nur bei schreibendem Depth-State; Held-Bit statt Map-Lookup | CPU, Lock | – |
| #2549 Textur-Sweep begrenzt (8.192 / 4 ms), leere Slot-Eviction pausiert | CPU-Spitzen | – |

Von **#1944** (Draft) nur die Residency-Priorität, per `cherry-pick -x`: `3ad4c561`
(`4672bb24`), `68d12228` (`b2a9c52e`), `098e947c` (`03293907`, ohne `docs/8gb-cards.md`),
`5eeaea35` (`8fcd44bd`). Render-Targets, Depth und UAVs auf der Karte bekommen
`D3D12_RESIDENCY_PRIORITY_HIGH`, ab 24 GiB RAM standardmäßig. Nur ein Hinweis an Windows,
gemessen 3,4 → 14,9 FPS auf einer 4060 Ti 8 GB. Nicht übernommen: `64cfada3` (keine ersten
Uploads über Budget), denn damit blieben neue Texturen grau/schwarz.

**Fix E**, `b5642ada` (zu #2616): das OOM-Flag ist pro Thread (`thread_local`, wie
`memguard::DEFERRED`) und wird vor jedem Build gelöscht. Global hat ein Pipeline-Worker die
Ablehnung eines anderen geschluckt.

**Tests Runde 2** (`cargo test --workspace --locked --no-fail-fast`, nativ, auf `b5642ada`):
2.211 grün, 3 rot, 81 ignoriert; `victory-shader` 466 von 467 (737 s). Die drei
BC7-Orakel-Tests sind seit Fix D grün, der `card_steps`-Flake kam diesmal nicht.

| Test | Ursache | Stand |
|---|---|---|
| `victory-shader` `emit::cost::tests::every_rewrite_has_a_switch_in_the_fingerprint` | alte Ausgabe des `victory-shader`-Build-Skripts in `target\debug`: Quell-Hash = FNV-Startwert, also keine Datei gelesen. Das Skript nimmt `env!("CARGO_MANIFEST_DIR")` zur Compile-Zeit und war im inzwischen gelöschten Vergleichs-Worktree gebaut (gemeinsamer `target`) | nach `cargo clean -p victory-shader` grün |
| `victory-gpu` `shader_cache::tests::every_switch_of_the_translator_is_in_the_key` | im Lauf dieselbe leere Liste; danach `VICTORY_SCALAR_SPLITS is not read by the translator any more` | rot wie auf upstream `main` (bekannt) |
| `xtask` `policy::tests::repository_passes_policy` | `frame_users.rs`, 2022 Hex-Ziffern | rot (bekannt) |

Die Release-Ausgabe des Build-Skripts hatte den echten Hash; `victory.exe` ist davon nicht
betroffen. Für später: einen Worktree mit eigenem `--target-dir` bauen.

Clippy (`--workspace --all-targets --locked`, ohne `-D`): Exit 0, 34 verschiedene Warnungen,
alle auf Zeilen aus upstream `main` (`git blame` gegen `cec481f4`); bei den Dead-Code-Warnungen
ist die Zahl der Verwendungen gleich wie upstream, kein Merge hat einen Aufruf verloren.

**Bewusst nicht**:

| PR | Warum nicht |
|---|---|
| #3128, #3127, #3124, #3129 (Sampled Eviction) | `VICTORY_SAMPLED_EVICT` ist wegen Laub-Flackern aus; #3128 schaltet es bis 10 GB an |
| #2608 | ändert Readback-Timing und Prioritäten, überschneidet sich mit #2413 |
| #2361 | gibt Slots toter Render-Targets frei, die noch gesampelt werden könnten |
| #1998 | alte Basis; ausgelagerte Arenas lägen über PCIe im PC-RAM |
| #3138 | AMD-Megaport (2.797 Zeilen), mehrere Schalter standardmäßig an, auf NVIDIA ungetestet |
| #2986, #2600 | betreffen `VICTORY_LEVELS_ON_DEMAND=1`, das `play` ausschaltet |
| #2923 | `PORT_CONSTANTS` hat bei uns 0 Regionen in place, also keine Wirkung |
| #2657, #2671, #2717, #2234 | für PCs mit 16–24 GB RAM |
| #2493, #2747, #2338, #3070, #2697, #2776 | groß oder nur opt-in; später einzeln testbar |
| #3061 | Testfixes; Konflikte mit Fix D und `shader_cache.rs` |
| #2591, #2633, #2173, #2486, #1472, #3078 u. a. | doppelt zu Aufgenommenem, Konflikte oder für mehr RAM |

**Startskripte**: dazu `moritz-start-framegen.ps1`/`.cmd` (Series S, DLSS Performance,
`--framegen 2 --fg-type dlss`, MFG Unlocker). Ehrlicher Hinweis im Skript: unter ~30 echten
FPS bringt Frame Generation wenig und kostet 1,5–2 GB VRAM.

## Runde 3, 2026-11-29 spät: volle Karte, Texturen laden nicht

**Spieltest Runde 2** (`-210527-25936.log` performance, `-212807-8568.log` framegen): 0
fehlgeschlagene Pipelines (Runde 1: 251). Performance 17 FPS am Anfang, nach 15 min ~6; im
Boot "recht gut", im Dorf-Kampf schlecht. Bäume ab ~30 m neongrün/lila, Map-Texturen fehlen.
Die Logs zeigen, warum es mit der Zeit langsamer wird: Texturblöcke wachsen von 3,6 auf 4,6 GB,
die Karte endet bei 7,8 GB (framegen 8,4 GB) bei 6,8 GB Budget. Die Slot-Eviction gibt im ganzen
Lauf 10 MB frei (Runde 1: 0): von ~47.000 ungenutzt aussehenden Texturen zeigt ein Slot, den
Shader per Index wählen, 17.800; die gibt sie nicht frei, solange `VICTORY_SAMPLED_EVICT=0`.
Die Sampled Marks sagen, dass 15.513 davon (1.336 MB) seit ihrer Leerlaufzeit kein Shader
gelesen hat, etwa der Überhang. Am Ende warten 12.642 Texturen auf ihren Upload (die älteste
seit 20.387 Frames): die nicht geladenen Bäume und Map-Texturen.

Aufgenommen (je ein `--no-ff`-Merge):

| PR | Warum | Konflikt |
|---|---|---|
| upstream `main` `7995b81b` | XMem hält 8 GiB des Title-Fensters frei | – |
| #3124 verzögerte Sampled-Wakes einer abgebauten Heap verwerfen | sonst kann eine Textur in den Slot einer neuen Heap an derselben Adresse | – |
| #3128 Sampled Eviction bis 10 GB VRAM standardmäßig an | gibt die 1,3 GB frei; 8-GB-Test upstream: 11 → 14–15 FPS, p99 145 → 74–81 ms. Zurück: `--set VICTORY_SAMPLED_EVICT=0` | `sampled.rs` mit #3124: `SampledHeap`/`Wakes` von #3124, `small_card` von #3128, beide Tests |
| #2493 kleine Mips statt Warten (`VICTORY_SMALL_WHEN_FULL`, an) | eine nicht zugelassene Textur zeigt ihre kleinen Stufen statt Neutral/Grün; wächst bei Platz. Zurück: `--set VICTORY_SMALL_WHEN_FULL=0` | `draw.rs`: Zulassung von HEAD (`WindowAdmission`), danach der Small-Pfad; `resource.rs`: `refused` heißt seit #2349 `creation == CREATION_REFUSED` |

Das Laub-Flackern, wegen dem `play` die Sampled Eviction ausgeschaltet hatte, ist damit wieder
möglich; der Nutzer zieht nicht geladene Texturen vor (FPS zuerst, keine grünen Bäume).

**Spieltest dieses Builds ("Runde 2.5", `A0CBA01F`)**: `-215433-32104.log` endet nach zwei
Minuten mit `a host command list did not close (0x80070057)`; davor 19.294 kleine Kopien
(#2493), keine gewachsen, und Decoration Bakes. Mit `--set VICTORY_SMALL_WHEN_FULL=0`
(`-220020-3928.log`, 16 min) kein Absturz und am Ende 65 statt 12.642 wartende Texturen, aber
die Eviction ließ 75.867 Texturen (9,2 GB) gehen und machte 27.198 wieder (1.131 nach unter
2 s): Bild schlechter, Einbrüche auf 2–3 FPS. Daraufhin:

- `483b42b2`: `play` setzt `VICTORY_SMALL_WHEN_FULL=0` (Ursache des Absturzes nicht gefunden;
  Verdacht: ein Bake oder Upload kopiert Subresourcen einer kleinen Kopie, der Stufen fehlen).
- **Fix F** `73de4401`: über dem Budget gilt eine Textur erst nach 12 s (sonst 12–20 s) als frei,
  nicht nach 3 s, und eine zurückgekommene bleibt 30 s.
- upstream `main` `716a0c99` eingemergt (nur Workflow).

Tests dazu (`-p victory-gpu -p victory`): 1.040 grün, 2 rot: `shader_cache` (bekannt) und
`cardmem::tests::a_buffer_and_a_heap_are_counted_until_they_go` (Flake: globale Zähler, einzeln
4 von 4 grün). Clippy unverändert (34 Warnungen, alle schon upstream).

**Marvisak-PRs** (alle 19 Kandidaten für VRAM/Texturen/Eviction per Cherry-Pick der eigenen
Commits probiert, `try-marv.ps1`): keiner sauber; die kleinen (#3581, #3456) setzen an Code an,
den es hier so nicht gibt (`HostHeap::kept` ist hier schon je Slot gelockt).

**Autotest** (`moritz-build\moritz-autotest.ps1`/`.cmd`, nicht im Repo): startet ein Profil,
drückt Enter, bis zwei Frame-Zeilen über 15 ms liegen und die Texturblöcke über 1.500 MB, lässt
15 s stehen, hält W 20 s, macht Screenshots (nur lokal, `E:\gta6\moritz-autotest`) und schreibt
FPS, Karte, Eviction und wartende Texturen in `report.txt`. Rotes Banner auf Bildschirm 2
(`moritz-test-banner.ps1`) solange.

**Nicht aufgenommen**: #3129 (CPU-Zeit der Marks, baut `sampled.rs` wie #3124 um: Konflikt in
7 Stellen), #2747 und #3070 (opt-in, Konflikte in `draw.rs`/`resource.rs`/`pool.rs`), #3258
(`VICTORY_LEVELS_ON_DEMAND` ist bei `play` ohnehin aus).

**Andere Repos** (offene PRs per API gelesen: Marvisak/VIctory 1.300 von ~2.400,
fxceless/victory-fork 926, DexNom/VIctory 211, ivall/xcl 1.705, foxhound 1; alle GPL-3.0;
Belobug, cool_fox und 7900XTX gibt es nicht mehr): Marvisak, fxceless und DexNom haben mit
diesem Branch nur `ffe310e` gemeinsam, ihre PRs gehen nicht direkt. Marvisak #3817 (Schalter
für LOD-Distanz, Small-Cull, Schatten des Titels) patcht Maschinencode des Titels und hat
dessen Bytes samt Disassembly im Quelltext: gegen Regel 1 (`docs/asset-policy.md`), nicht
übernommen. xcl ist eine andere Schicht; Ideen dort (#3098 oberste Mips unter Budget
auslagern, #2385) nur als Vorbild. "portwatcher" (Nutzer) war im Netz nicht zu finden.

## Runde 4 und 4.1, 2026-11-30 nachts: upstream v2026.11.29.05 und 120 PRs

Basis Runde 3 (`892f5876`). Upstream `main` bis `41adb551` (Release v2026.11.29.05: parallele
kleine Host-Kopien, Shadow-Refresh-Hotpath, Write-Watch geteilt, Fault-Backoff) als erster Merge.
Danach alle 637 offenen Upstream-PRs probeweise gegen den Stand gemergt (`git merge-tree`):
353 sauber, 242 Konflikt, 42 schon drin. Übernommen, je ein `--no-ff`-Merge mit Link:

- Neueste: #3402 3399 3347 3126 3353 3127 3389 2018 3369 3309 3332 3381 3043 3380 3376;
  #3398 und #3408 mit gelösten Konflikten (nur Tests; Exporte in `emit/mod.rs`,
  `gbv::configure` in `host.rs`).
- Aus den sauberen, in drei Blöcken mit `cargo check` dazwischen: Stabilität (HLE, Loader,
  Leaks, GPU-Korrektheit), Shader- und Bildfehler-Fixes, CPU-Pfade. 104 PRs, Liste in
  `MERGED-PRS.md` (Build-Ordner).
- 4.1: #2580 portiert (ein Draw wartet höchstens 50 ms, wenn seine Pipeline zum Treiber-Compiler
  geht; Konflikt in `pipeline/make.rs`: Starved-Floor und `take_out_of_memory` behalten, die
  Wait-Schleife aus dem PR), #2462, #2487, #3097 (Konflikte nur in Testdateien: unsere Fassung).
- Eigene Fixes: `compilemem::process_memory` `pub(crate)`, `refused.rs` liest das optionale
  `private` (nach #2586); `shader_cache::KEYED` 48 Einträge.
- Zurückgenommen: #2623 (DXIL-Opt, "coalesce single-pred blocks"): ließ eine Barriere zwischen
  zwei Lesezugriffen weg, `split_lds_wave32_read_after_read_barrier_coalescing_and_parity` rot;
  einzeln gegen upstream `main` gemergt bestätigt, #2703/#2357/#3106 sind es nicht.
- Nicht: #3395 (überschneidet sich mit qlfus schon gemergten #2530/#2604), #3406 (gleiches Ziel
  schon über #2349 und die Commit-Zulassung), #3081 (Backport von schon Gemergtem), 27 PRs mit
  Konflikt aus den Blöcken (Liste in `r4-merge.log`).

Tests 4.1: `-p victory-gpu --lib` 1.029 grün, 1 rot (`shader_cache` Key-Liste, bekannt);
`victory-shader --lib` (Stand ohne #2623) 544 grün. Drei Tests waren im Parallellauf rot und
allein grün (`cardmem`, `card_steps::places_written_after_sending_are_learned`,
`menu::a_change_is_saved_at_once…`): Flakes.

Spieltest 4.0 (Nutzer, Screenshots): Boot 10,5–11,7 FPS, Dorf-Kampf 5,6–7,6 FPS bei
6.000–8.000 Draws (CPU pro Draw), Cutscene 11 FPS. Erster Lauf nach neuem Übersetzer: 275
Pipelines neu, je 2,9 s. Bildfehler: weiße Palmenkronen und lila gesprenkelte Büsche beim
Titel "Just Like Paradise" (noch nicht geladene Texturen), feine diagonale Linien auf dem Wasser.
Runde 3.1 (Log): Karte etwa 65 ms pro Frame bei 960x540 (DLSS Performance), also nicht die
Auflösung, sondern die übersetzten Compute-Shader.

## Runde 5, 2026-11-30: Forks, 8-GB-PRs, Shader-Codegen

Basis 4.1 (`54d3f957`), im Worktree gebaut und getestet, dann als ein Merge übernommen.

- Forks (Cherry-Picks mit `-x`, Autoren behalten): JustOptimize 07ff09fb (nie hochgeladene
  Textur-Slots vor den Rechecks: `Due` hat `again` und `recheck` getrennt), KingDariusStim
  659cb2f6 (`VICTORY_RECHECK_ALIASED`, in `play.rs` auf 1), edge2labs 71bfdec5,
  gabrielsouza250g ee39faf6 / dd91ffef / a7112dce (Fenster höchstens ¼ des Budgets,
  8-GB-Split für große WC-Buffer, Sweep-Backoff), yassirboudir 658c88fd (Preload mit den
  Switches des Starts).
- Upstream gemergt: #3487 (State-Sanitizer), #3480, #3486, #3478, #2605, #2764, #3514
  (Queue-Heap opt-in `VICTORY_QUEUE_HEAP=1`, Batch 256; unser `QueueBatch` ist ein festes
  Array: `LIMIT` 256, Flush bei `queue_batch_max().min(LIMIT)`; der Heap-Pfad füllt `recheck`).
- #3500 (8-GB-Karten, 6-Kern-CPUs) Commit für Commit: First Uploads unter 92 % des Budgets,
  Sweep aside, `VICTORY_REFRESH_INLINE` (opt-in), untätige Host-Kopien freigegeben, Pools nach
  physischen Kernen. Angepasst an `Buffers.map`, `SparePool.bytes`, `now_ms()` im Sweep; der
  REFUSALS-Teil und die 8-Thread-Slot-Aufteilung fehlen (unser card_steps ist anders).
- #3501 (Shader-Codegen) 6 von 7: Wave32, FxHash, bfe, rcp mit arcp, GVN/LICM, PORT_CBV
  (opt-in). Unser `picked_load` blieb: der Diamant des PRs liest Stride 0 als CBV, genau
  GPU-Fehler 939. Nicht 2d113517 (eigene Dedup der SLOT_SAMPLED-Marks schon da).
- #3502 8 von 11; nicht 6ec7160e (lock-freie Watch-Pfade, kollidiert mit unserem cdfd133e)
  und 92a46db2 (let_go_idle: unsere 4-ms-Fassung ist schon da). 16c73884: unser Reset bei
  neuer Liste/Epoche (0x80070057) bleibt.
- #3503 nur 0feb746c (`VICTORY_RT_SKIP_DEAD=no_vbuffer`); die ReBAR-Kette hilft Turing nicht,
  der Leak-Fix 62636b8d steht als Einzelport aus.

Tests: Workspace-Check sauber; `-p victory-gpu --lib` 1.049 grün, 2 rot (die bekannte
`shader_cache`-Key-Liste und der Flake `places_written_after_sending_are_learned`, allein
grün); `victory-shader --lib` 547 grün. Der Übersetzer ist neu: beim ersten Start wird
neu übersetzt.

Messung (Logs 4.1, Nutzer): die Karte ist pro Frame etwa zur Hälfte untätig; der
Submit-Thread braucht 147 ms pro Frame (124 ms Listen-Schritte: 51 Refreshes, 47 Copies und
Fills), Textur-Refreshes 125 ms auf allen Threads, Landing 95 ms Merge. 4.1 Performance:
Median 7,7 FPS bei über 1.000 Draws, Framegen 11,0.

Autotest (Build-Ordner): `moritz-autotest.ps1` spielt eine Aufnahme ab Spielstand-Schnappschuss
ab (`moritz-input.ps1`, `moritz-save.ps1`), mit Sync-Punkten und FPS alle 2 s aus dem
Fenstertitel. Aufnahmen und Ergebnisse bleiben lokal.

## Runde 6, 2026-11-30 nachts: Upstream-Rest, Fork-Picks, zwei eigene Fixes

Basis Runde 5 (`7341b85d`), im Worktree gebaut und getestet, als Merge `5f872e04` übernommen.

- Upstream gemergt (alle sauber gegen Runde 5): #3551 (umgemappte Texturen nach der
  Grace-Zeit wieder in die Queue, Pop-in), #3043 (formatübergreifende Kopien über einen
  Buffer), #3389 (skalare cmov), #3553 (DirectStorage liest durch die View der Section),
  #3126 (XMem write-watch nur auf Wunsch), #3533 (Leerlauf des Soft-Budgets einstellbar),
  #3065 (Ambient-Tiefentabelle), #3073 (u. a. `VICTORY_RESIDENCY_LIMITED`), #2804
  (`VICTORY_SHAPE_CACHE`, opt-in), #3523 (`VICTORY_GUARD_SPIN`, opt-in).
- Forks (Cherry-Picks mit `-x`): HQasper 945ff6e9c (große Upload-Buffer in eigener Größe,
  auf 64 KiB gerundet), rubenalkapov b0387a6fa (Slot-Eviction über dem Budget) und
  8af618372 (Haut-Bake wartet auf laufende Flüge, schwarze Arme), seninhas a968a7b2e (zwei
  Timing-Tests zuverlässig; das CHANGELOG des Forks nicht übernommen).
- Eigene Fixes: `shader_cache`-Test nannte `VICTORY_SCALAR_SPLITS` und die vier
  `VICTORY_ORACLE_*`, die der Übersetzer nicht mehr liest (der Test war seit Runde 2 rot,
  auch upstream); der Diagnose-Build (`--features diagnostics`) kompilierte seit #3500 nicht
  mehr (`Buffers.map` in `shadow.rs`).
- Noch nicht: das CPU-Paket von iclytiktok (66fd67c5, 263141f4, 98c9f7dc, mit Cargo.lock),
  #3524, #3561, #3476, #2587 (Konflikte), Ahmedx360 (Render-Target-Reserve ist bei uns schon 0).
- `cargo xtask policy` meldet `victory-loader/src/heap_sites/frame_users.rs` (lange
  Hex-Folge): die Datei kommt aus upstream `main` (28403581), stand schon in Runde 5 und hält
  laut Kopf nur Offsets und BLAKE3-Hashes, keine Bytes des Spiels.

Tests: Workspace-Check sauber; `victory-gpu --lib` 1.056 grün (0 rot), `victory-hle --lib`
452 grün, `victory-shader --lib` 550 grün (768 s; einige `valu_tests` laufen über 60 s).

Screenshots: `moritz-autotest.ps1 -Bilder` spielt mit `diag\victory.exe` (Diagnose-Build)
und lässt das Spiel selbst alle 5 s ein Bild speichern (`VICTORY_CAPTURE`,
`VICTORY_CAPTURE_ON_REQUEST=1`, Anfrage-Datei `next-frame.request`), lokal unter
`E:\gta6\moritz-local\shots`. Das Bildschirm-Skript `moritz-shots.ps1` wird nicht mehr benutzt.

Befund Runde 5 (Log 01:51): der 0,2-FPS-Wert ist ein einzelner 5-s-Frame beim Laden in die
Szene (Submit-Thread steht, danach 1.996 Texturen erstmals bedient); 4.1 hat dort 6,2 s.
Kein Rückschritt von Runde 5.

Autotest (gleiche Aufnahme `rec-20261130-022550`, je ein Lauf, Profil performance): Runde 6
Log-Median 10,3 FPS, 10-%-Wert 7,5, min 0,9, p99 140,6 ms, preparing 44,7 ms, 4.464 Draws pro
Frame; Runde 5 11,1 / 5,0 / 0,2 / 142,4 ms / 45,6 ms bei 3.689 Draws. Runde 6 zeichnet gut ein
Fünftel mehr (vermutlich #3551, #3043) und hat die besseren Tiefs; der Median liegt im Rauschen
eines Laufs. Engpass bleibt der Submit-Thread.

## Runde 7, 2026-11-30 früh: stündlicher Scan, 15 Upstream-PRs

Basis Runde 6 (`4411a279`, mit Diagnose-Fix), im Worktree getestet, Merge `45d9e948`.

- Gemergt: #3603 (Watch: Loch im Rennen mit dem Unmap wird beim nächsten Fragen als Platzhalter
  erkannt), #3607 (DirectStorage nullt Quelle und zlib-Zwischenpuffer nicht mehr vorher),
  #3596 (Rolle eines Shader-Containers in einem Durchgang), #3592 (Stückhashes der
  Kartenkopien als Slices geteilter Buffer), #3612 (`VICTORY_SPLIT_SUBMIT`, aus), #3584
  (RAM-Linien verstellbar), #3657 (Fehler beim Aufzählen der Spielstände gemeldet), #3618,
  #3630 (Frame Generation überspringt abgelehnte Kamerakonstanten), #3634 (F3: VRAM-Zeile der
  Textur-Queue), #3574 (`VICTORY_CARD_WINDOWS_LATE`, aus), #3649, #3588, #2689 (Vollbild mit
  Rändern im richtigen Seitenverhältnis), #3458 (VPP1-Shaderteile: 644 von 869 Programmen ohne
  DXIL-Teil werden übersetzt).
- Wieder herausgenommen (Revert im Worktree):
  - #3582 (`VICTORY_UNDER_FUSED`, standardmäßig an): sein eigener Test
    `title_bytes_go_in_under_writes_the_same_in_one_pass_and_in_two` ist bei uns rot ("the
    CPU's side, in one pass"), also falsche Bytes auf der CPU-Seite. Erst gegen unser
    `merge_under_writes` portieren.
  - #3599 (Fault-Retry nach Instruktions-Patches): damit fielen die Loader-Tests in 4 von 11
    Läufen (`console_insn` clzero/sse4a, `crash` Breakpoint-Bytes), ohne in 0 von 8.
- Schon drin: #3454 (gleich dem rubenalkapov-Pick aus Runde 6), #3408, #3369, #3402, #3389,
  #3553, #3398, #3043. Konflikt, später: #3631, #3650, #3602, #3524, #3476, #3626, #2188, #3578.

Tests: `victory-gpu --lib` 1.066 grün, 2 rot nur als bekannte Flakes (`cardmem`
Zähler, `card_steps places_written_after_sending_are_learned`; allein grün); die
`texback`-GPU-Tests fallen nur, wenn das Spiel gleichzeitig läuft; `victory-hle` 461 grün,
`victory-loader` 77 grün (8 von 8 Läufen), `victory-shader` 558 grün (1.080 s).

iclytiktok-CPU-Paket: der Bitmap-Allocator ist schon drin (upstream c900ee53, Standard wieder
der einfache Scan, b214e008). Übrig sind drei Worker-Grenzen für kleine CPUs
(`VICTORY_THIN_THREADS=6`, `VICTORY_PIPELINE_WORKERS=4`, `VICTORY_DSTORAGE_WORKERS=4`); erst als
A/B-Autotest mit `-Set` messen, dann eventuell übernehmen.

Screenshots: `-Bilder` braucht die Schalter per `--set`, weil `play` geerbte `VICTORY_*`
abräumt; der zweite Lauf (Runde 6, Diagnose-Build) speicherte 80 Bilder. Stichprobe von 7
(Ladebild, Zwischensequenz mit Gesicht und Händen, Fenster im Gegenlicht, Flur, Aufenthaltsraum
im Dunst, Draufsicht): keine Bildfehler.

Autotest 05:04 (gleiche Aufnahme `rec-20261130-022550`, ein Lauf): Log-Median 10,7 FPS,
10-%-Wert 6,6, min 1,9, p95 126,7 ms, p99 142,8 ms, längster Frame 4.251 ms, preparing
45,2 ms, 3.754 Draws; 2-s-Median 11 (Runde 6: 10,3 / 7,5 / 0,9 / 122,2 / 140,6 ms, längster
4.942 ms, 4.464 Draws, 2-s-Median 10). Im Rauschen eines Laufs, eher etwas besser.

## Runde 8, 2026-11-30 früh: stündlicher Scan, 11 Upstream-PRs

Basis Runde 7 (`52c083a4`), Merge `00a0aa62`.

- Gemergt: #3695 (gefaltete Code-Tabellen enden vor dem VGPR-Basen-Anhang: Xid 13 beim
  Betreten der Welt), #3694 (edge2labs: weniger Write-Tracking und Overhead beim parallelen
  Refresh), #3681 (Host-Textur-Sweep behält Kopien, die das Spiel bald wieder will), #2102
  (ein Slot behält eine andere Textur derselben Beschreibung nur bei gleichen Bytes: keine
  falschen Texturen), #3675 (gepackte Ziele nur mit typisierten UAV-Stores), #3690 (Frame
  Generation: Tiefe und Bewegung beim Upscaling kopiert, Grieseln an der Minimap), #3689
  (NIS-Schärfen nach DLSS, `VICTORY_SHARPEN`, aus; NVIDIAs NIS-Shaderquelle, MIT),
  #3673, #3670, #3671, #3668 (die zwei `card_steps`-"late"-Tests vergessen, was ein früherer
  über ihre Seiten lernte: der bekannte Flake ist weg).
- Nicht: #128 (Fat LTO: viel längere Builds, und der Engpass ist jetzt die Karte), Konflikte
  #3524 #3686 #3103 #1561 #3411 #3604 #2927 #3677 #2600, dazu Wine/CI/Doku.

Tests: `victory-gpu --lib` 1.082 grün, 0 rot; `victory-hle` 461, `victory-loader` 76,
`victory-shader` 561 grün.

A/B CPU-Worker 6/4/4 (iclytiktok, per `moritz-autotest.ps1 -Set`): Paar 1 10,9 gegen 10,7,
Paar 2 10,8 gegen 11,3 FPS Median. Kein Gewinn, nicht übernommen; Lauf-zu-Lauf-Rauschen etwa
±0,5 FPS.

Befund: im spielbaren Teil ist die Karte 90–100 % beschäftigt (Log "the card's clock per
frame", ab etwa 04:01 im Runde-7-Lauf), der Submit-Thread wartet bis über 20 ms pro Frame auf
sie. Der Engpass ist jetzt die GPU. Nächster Schritt: `VICTORY_GPU_TIMES=1` im Diagnose-Build
(GPU-Zeit pro Pipeline), dann die teuersten Passes angehen.

Autotest: der erste Start nach dem neuen Build stürzte um 05:47 im Menü im NVIDIA-Treiber ab
(`nvwgf2umx.dll` 32.0.16.2101, `0xc0000409`), mitten im Übersetzen und Pipeline-Bauen; das
Log endet ohne Fehlerzeile. Der zweite Start lief durch: Log-Median 10,9 FPS, 10-%-Wert 6,8,
min 4,0, p95 116,6 ms, p99 141,1 ms, längster 4.906 ms, 3.957 Draws (Runde 7: 10,7 / 6,6 / 1,9 /
126,7 / 142,8 ms). Der Absturz sieht nach dem Treiber unter vielen gleichzeitigen Pipeline-Bauten
aus (nur beim ersten Start, wieder nicht aufgetreten); Verdacht, falls er wiederkommt: #3670
(Interpolation in `victory-shader/src/io.rs`). Der Autotest hat jetzt einen Wächter: ist das
Spiel 20 s weg ohne Ergebnis, endet der Lauf mit Code 2 und einer ABSTURZ-Zeile in
`results.txt` (mit Modul und Exception-Code aus dem Windows-Ereignisprotokoll).

## Runde 9, 2026-11-30 morgens: stündlicher Scan, Lichtschleife in Innenräumen

Basis Runde 8 (`4451edf6`), Merge `bdddd3f09`.

- Gemergt: #3717 (die geclusterte Schleife über lokale Lichter läuft als lokale Waves vor dem
  Falten: Innenräume, upstream 4 FPS), #3702 (die Pipeline-Bibliothek wird bei einem kalten
  Lauf früh gespeichert: nach 200 neuen Pipelines oder 30 s in der Welt), #3698 (ExitProcess bei
  Geräteverlust, Spielende und Beenden im Menü: der Treiber behält seinen Shader-Cache), #3718,
  #3712 (fehlerhafte Programme werden abgelehnt, nicht mit Panic), #3722 (von Hand
  gespeicherte `bindings.ini` wird im Lauf neu gelesen), #2938 (hängende Frame Generation wird
  neu angestoßen), #3726 (`VICTORY_SEND_OWN_COPIED`, aus).
- Eigener Fix: `VICTORY_LIGHT_LOOP_LOCAL` (neu mit #3717) steht im Shader-Cache-Key; ohne ihn
  war `every_switch_of_the_translator_is_in_the_key` rot, und ein Lauf mit umgeschaltetem
  Schalter hätte die andere Übersetzung aus dem Cache bekommen.
- Nicht: Konflikte #3699 #3700 (Ladefreezes) #3474 #3108 #3705 #3697 #2783 #3711 #3703 #3701,
  #3723 (zu groß), #3706 (Raytracing), Wine/CI/Sprache.

Tests: `victory-gpu --lib` 1.086 grün, `victory-hle` 462, `victory-loader` 76,
`victory-shader` 561 grün.

GPU-Zeit (Diagnose-Build Runde 8, `VICTORY_GPU_TIMES=1`): im Gefängnis 80–137 ms Kartenzeit pro
Frame in rund 100 Listen. Größter Einzelposten eine Compute-Liste mit 4 Pipelines (Shader
`2561af95…` und `c06aa621…`), 18–22 ms pro Frame. Probe mit beiden in `VICTORY_LEAVE_OUT`:
7,5 statt 7,2 FPS (Diagnose), Kartenzeit 77–120 ms, also kaum Gewinn; nicht weiterverfolgt.
`moritz-autotest.ps1 -Set` trennt Schalter jetzt mit `;` (Kommas bleiben im Wert).

Autotest (2 Läufe, kein Absturz): Log-Median 10,6 und 11,2 FPS, 10-%-Wert 7,9 / 6,6, min 4,8 / 3,8,
p95 116,2 / 115,4 ms, p99 139,5 / 133,1 ms, preparing 40,1 / 43,9 ms (Runde 8: 10,9 / 6,8 / 4,0 /
116,6 / 141,1 ms). Gleichauf, Frametimes etwas ruhiger.

Eigener Fix danach (`5585a6c9`): die Kartenseite der vorab gemachten 64-KiB-Buffer (`crate::ahead`)
begann erst, wenn ein Titel-Buffer eine Kartenkopie wollte; mit `VICTORY_CARD_BUFFERS_MIN_KB=64` ist das
der erste Szenen-Frame, und da war die Karte über der 70-%-Linie des Vorrats: "4096 the CPU maps,
0 on the card". Der Frame machte 3.682 Kartenkopien (514 MB, davon 3.498 zu 64 KiB) selbst, ~4,4 s.
Jetzt starten die Frame-Waits des Titels den Vorrat (alle 16 Frames bis der Host bereit ist; Tools
warten nie auf Frames). Log: "4096 on the card" schon während der Logos. Autotest 2 Läufe: längster
Frame 3.163 / 3.211 ms statt 4.656 / 4.412 ms, Log-Median 11,9 / 10,2 FPS, p95 103,2 / 119,3 ms,
p99 125,8 / 133,0 ms. `VICTORY_BUFFERS_AHEAD_EARLY=0`: wie vorher.

## Runde 10, 2026-11-30 morgens: stündlicher Scan, 11 Upstream-PRs

Basis Runde 9 mit dem Fix Kartenpuffer früh (`878b2e22`), Merge `b1cd295eb`.

- Gemergt: #3729 (Speicher einer Submission über dem Gehaltenen in eigener Größe: ein
  4-GiB-Upload-Buffer wurde beim Laden der Welt abgelehnt), #3743 (die Konstanten des
  DLSS-Upscalings nennen die nähere Ebene als nahe, wie die der Frame Generation: Schmieren),
  #3759 (VCCZ nach skalaren Schreibzugriffen auf VCC), #2678 (keine doppelte Rundung bei
  Float-zu-Integer), #3762 (Refresh-Sieben verschmolzen), #3753 (Landing-Bitmap ohne Lock),
  #3730 (Remap-Bereiche nur bei vollem Burst indiziert), #3751 (Kartenbuchhaltung zählt nur die
  Ebenen einer Host-Kopie), #3747 (Pipeline-Bibliothek: die neuere Sicherung ersetzt die alte
  auch, wenn der vorige Lauf sie noch hält), #3740 (Bericht bei Geräteverlust), #2689
  (Aktualisierung: Seitenverhältnis-Option).
- Wieder heraus: #3760 (VirtualProtect der Guards außerhalb des GUARDS-Locks): damit war
  `watch::many_askers_tests::a_hole_noted_absent_in_a_race_is_known_at_the_next_asking` in 10
  von 10 Läufen rot, ohne in 0 von 5.
- Nicht: #3749 (leert das Working Set bei wenig freiem RAM: Paging), #3757, #3742 (21:9),
  #3723 (groß), Doku.

Tests: `victory-gpu --lib` 1.090 grün (ohne #3760), `victory-hle` 463, `victory-loader` 76,
`victory-shader` 563 grün.

Autotest (2 Läufe, kein Absturz): Log-Median 10,3 / 10,0 FPS, 10-%-Wert 8,3 / 8,1, min 4,8 / 6,0,
p95 130,4 / 126,6 ms, p99 144,9 / 144,0 ms, längster Frame 3.103 / 2.476 ms, 4.227 / 3.853 Draws
(Runde 9 + Kartenpuffer früh: 11,9 / 10,2, 8,0 / 5,6, 5,3 / 2,9, 103 / 119 ms, 126 / 133 ms,
3.163 / 3.211 ms, 3.275 / 3.591 Draws). Mehr Draws, Median etwas tiefer, Einbrüche und längster
Frame besser: für "stabile Framerate zuerst" behalten.

## Runde 11

- Basis Runde 10 plus Runde 11a (Fork-Commits blacksonlight, breathnature, stasadance, Ahmedx360).
- Upstream: alle 180 sauber mergebaren offenen PRs aus dem Vollscan (785 PRs) per merge-clean.ps1, ohne Linux/Proton/Wine und AMD/FSR: 149 sauber, 16 Konflikte.
- Von Hand eingearbeitet: #3063 (RT: BVH-Schleifenlimit 32, Speicher koharent nur wo gefragt; +15 % fps mit RT), #2246 (VICTORY_AHEAD_GAP_KB), #1853 (VICTORY_GUARD_PARTS), #2785.
- Eigene Merge-Fixes: library.rs USED_CHANGED -> SLOW_CHANGED (fd1732f56), host.rs Test ohne RecordedSteps::extend.
- Wieder heraus (Tests rot): #3472 (Menue es unvollstaendig), #2330 (eigener Test rot), #1581 (Cache-Test rot).
- Autotest performance: Log-Median 11,8 / 12,0 FPS (R10: 10,3 / 10,0), p95 103 ms (R10: 130). Laengster Frame 4,7 / 4,0 s (R10: 3,1 / 2,5): Startfreeze wieder laenger, offen.
- Runde 12: Belobug-Kandidaten in moritz-build/RUNDE12-KANDIDATEN.md (Regel 1 geprueft: Offset-Patches ausgeschlossen).

## Runde 12

- Eigener Port nach Belobug 9576c45f1/b4ba4bbb3: der Licht-Stand-in mittelt nach Zeit (VICTORY_AMBIENT_SETTLE, Standard 250 ms; 0 = 0,04 pro Frame). Bei 10-12 fps brauchte die Raumhelligkeit vorher 2-3 s.
- Upstream: #3799 #3785 #3798. Wieder heraus: #1944 und #3804 (alte Staende, nehmen die Residency-Prioritaet weg bzw. machen sie opt-in), #3808 (toggled! waere ungesetzt aus: alle Standard-Optimierungen weg).
- Belobug (jarvisasi/VIctory-Belobug-NVIDIA): 22 fps dort auf RX 7900 XTX (Karte allein ~36 ms). Port 5/2/7 bei uns gemessen: kein Gewinn ueber dem Rauschen (GPU-gebunden). Offset-Patches (VICTORY_OUTPUT, FRAME_INTERVAL) wegen Regel 1 nicht.
- foxhound/victory-amd: Snapshots ohne Historie; CARD_BATCH schon upstream; foxhound-Schalter-Rest gemessen schlechter (10,7).
- PORT_CBV aendert jeden Shader-Key: erster Lauf uebersetzt alles neu (beim Messen einen Cache-Lauf voranstellen).
- Autotest: 11,4 / 11,6 FPS (R11 11,8 / 12,0, Rauschen).
- Spur fuer Runde 13: 4,1 GB Fenster auf Titelspeicher und 572 MB Pufferkopien im geteilten PC-Speicher, die Karte liest ueber PCIe; Commit-Limit 41 GB bei 0,3 GB frei waehrend des Tests.

## Runde 13

- Upstream aus dem stuendlichen Scan: #2240, #2234 (Reclaim unter VRAM-/RAM-Druck), #3818 (Kopien merken sich ganz geholte Bereiche).
- Autotest: 12,0 / 11,4 FPS (R12 11,4 / 11,6), gleich.
- Naechstes: eigene Untersuchung des geteilten PC-Speichers (4,1 GB Titelfenster, 572 MB Pufferkopien) mit dem Diagnose-Build.

## Runde 14

- Upstream: #3840 (verzoegerte Texturwechsel), #3850 (`VICTORY_MAP_ONCE`, opt-in), #3833 und #3851 (Frame-Pacing, opt-in; Konflikte geloest).
- Autotest: 11,4 / 11,4 FPS, gleich wie R13. Bilderlauf in der Zelle nach der ersten Cutscene alle 0,5 s (R13) und 0,1 s (R14): keine schwarzen Artefakte, kein weisser Blitz.
- A/B: `SWEEP_ASIDE=1` 11,9 / 11,6 (p95 etwas besser), `FRAME_PACE=auto` eher schlechter; `LDS_BOUNDS=0` (R13) p95 -8 %, bleibt aus.
- Autotest-Skripte: Mauszeiger vor jedem Lauf zentriert; `-Every` in Sekundenbruchteilen, `-AfterSync` (Bilder ab dem Sync-Punkt, Marker-Datei aus `moritz-input.ps1`) und `-ForSeconds`.

## Runde 15

- Befund, warum seit Runde 3 nichts schneller wurde:
  - Die GPU laeuft mit PCIe Gen3 x4 statt x16 (CPU-Slot des Biostar B560M-SILVER, Root Port 8086:1901, Link trainiert x4). Unter Last ~120 von 250 W, Speichercontroller 6 %, 3-7 GB/s ueber PCIe: die Shader warten auf den Bus. Muss vor Ort geprueft werden (Karte neu stecken, BIOS-PCIe-Einstellung).
  - `default_window_card_mb` gab 8-GB-Karten 0 MB fuer Fenster auf der Karte (Schwelle 8 GiB, das WDDM-Budget einer 8-GB-Karte liegt darunter: 7.219 MB). Alle 3.726 MB Fenster lagen im PC-Speicher.
- Eigener Fix: Schwelle 6,5 GiB, 9 % des Budgets (649 MB auf der 2080 SUPER).
- Upstream: #3896 (Lichtatlas als lokale Waves), #3809 (Play-Standards), #3895, #3888, #3868, #3627, #3889 (Konflikt geloest). Wieder heraus: #3871 (IR-Vorbedingungstest rot auf unserer Basis). Nicht: #3848 (Konflikt mit unserer Slot-Plan-Logik).
- Autotest: 12,2 / 12,6 FPS (Lauf 1 fuellte den Cache: 13,4), +8-10 % gegen R14; p95 112 / 114 ms.
- Naechstes: nach dem Hardware-Fix (x16) dieselbe Aufnahme messen; A/B `VICTORY_CARD_WINDOWS_MB=1024`; mit dem Diagnose-Build pruefen, wie viele Fenster auf der Karte landen.

## Runde 16 (Bildfehler-Runde)

- Moritz: FPS erst nach dem PCIe-Fix bewerten; Bildfehler (weisse/graue Texturen, schwarze Flaechen,
  Schatten) sind von der Bandbreite unabhaengig und werden jetzt behoben.
- Upstream: #3874 (Schattenstrahlen ohne BVH verdeckt statt lit: das weisse Punktgitter im Schatten
  kam von `VICTORY_BVH_MISS=1`), #3686 (Null-Slot statt fremder Tabelle; unser `d7c2d8a7` oeffnete
  das Fenster), #3918 (nur die Slot-Eviction-Linien), #3881, #3894, #3531.
- Fork: OGShotz/VIctory-Turing `ba6e5be107` (Wasser auf 32-Lane-Karten). Dieser Fork misst eine
  RTX 2070 8 GB mit 12,4 fps (Submit-Thread 44 ms + Karte 48 ms nacheinander): x16 allein wird die
  FPS nicht verdoppeln.
- Eigener Port: Kern von #3475 (`VICTORY_SWEEP_HELD_GRACE_S`, 10 s): eine Kopie, die gerade gehalten
  oder von einem Slot-Schreiben genannt wurde, gibt der Sweep nicht frei (Flackern zum grauen Ersatz).
- Tests nach #3686: Shader mit Host-View-Limit fragen `USER_TITLE_VIEWS` ab; der alte
  picked_subword-Test gibt jetzt alle Slots, der PR-Test bindet unsere Slot-Klassen-Tabelle (ohne sie
  las die Karte daneben und die Hardware meldete "device removed").
- Nicht: #3917, #3699 (Fehler bei uns nicht vorhanden), #3792 (spaeter von Hand).
- Naechstes A/B: `VICTORY_AMBIENT_FLOOR=0.4` (Code ist da, aus cool_fox) gegen die schwarzen
  Flaechen im Prolog; Kandidatenliste `RUNDE16-KANDIDATEN.md` im Build-Ordner.

## Arbeitsweise: immer weitermachen (Ansage 2026-11-30)

Wenn ein Nutzungslimit zurückgesetzt wird oder der stündliche PR-Scan anstößt, wird nicht
nur berichtet, sondern weitergearbeitet, bis der nächste Schritt fertig ist: offene Runde
weiterbauen (Merge, Tests, Release-Build, Docs, nach `E:\gta6\gta6` kopieren, Autotest,
Fork pushen), danach die nächste Runde aus der Kandidatenliste (`RUNDE6-KANDIDATEN.md` im
Build-Ordner) anfangen. Dabei nicht nur auf PRs anderer warten: Fehler und Engpässe, die
Logs, Autotest oder Screenshots zeigen, selbst beheben (eigene Commits, mit Messung davor und
danach im Autotest), auch dort, wo es schon fremde PRs gibt. Es gelten weiter: nichts kopieren und keinen Autotest starten,
während das Spiel läuft; nie ins Upstream-Repo; kein Force-Push; Regel 1.

## Was noch fehlt

1. Spieltest von Runde 3 (performance), vor allem: laden ferne Bäume und die Map, flackert Laub.
2. Auslagerungsdatei: das muss der Nutzer selbst umstellen, siehe Startskripte/Antwort.
3. Weitere Kandidaten: #2747 (`VICTORY_COARSE_AT_PRESSURE=1`), #3070 (`VICTORY_TEXTURES_IN_PC`),
   #3129, #2338 (`VICTORY_DETILE_LEASE=1`); den Rest der Marvisak-PRs lesen; portwatcher-Liste.
4. Pushen in den Fork ist immer erlaubt, `main` eingeschlossen (Ansage 2026-11-29 abends).
   Ins Upstream-Repo nie pushen, keine PRs dort, außer der Nutzer sagt es. Kein Force-Push.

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
`target\release\victory.exe` hineinkopieren. Der Nutzer will `victory.exe` und die
Startskripte auch in `E:\gta6\gta6` haben (dort startet er), also nach grünen Tests dorthin
kopieren, wenn das Spiel nicht läuft. Saves, Caches,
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

### Runde 16b: Haenger-Fix (2026-11-30)

Neuer Bench (`moritz-bench.ps1`: Zelle + Spielstand nach dem Prolog, offene Welt; Messung erst ab Zeile `R`).
Runde 16 fror einmal ein (Zelle, nichts im Log). Ursache vermutlich der #3475-Port: `placed_named` wartete unter
der Slot-Sperre auf `PLACED_TEXTURES`, das `texture_at` beim Anlegen haelt. Jetzt nur `try_lock` (b9a68bf00).
Gegenprobe 6 Laeufe ohne Haenger. Zelle 12,4-12,9 fps, offene Welt 8,6-9,2 fps (R16 vorher 12,1 / 8,4-8,6).

### Runde 17: upstream/main und offene PRs (2026-11-30)

Grafikkarte laeuft jetzt mit PCIe Gen3 x16 (vorher x4): alle FPS-Zahlen davor sind nicht vergleichbar.

Upstream `main` (84bd61e2c, 386 Commits) gemergt (bb3e54185), 49 Konfliktdateien von Hand. Wo beide Seiten
dieselbe Stelle geaendert hatten, gilt Upstreams neuere Form; unsere Fork-Features obendrauf, wo sie noch passen:
- `host/send.rs` ganz von Upstream; mit ihm weg: unsere direkten Sends, pack_scatter, Spare-Low-Water, #3881.
- Upstreams Ruecknahme von #2580 (Compile-Hurry) gilt: damit malte ein erster Start mit leerem Shader-Cache
  alle Schattenflaechen schwarz, bis zum Neustart. Unser Hurry/Compile-Grace-Code darauf ist entfernt.
- Refresh/Sift-Pfad von Upstream; `VICTORY_REFRESH_INLINE` und `VICTORY_REFRESH_GRAIN` obendrauf.
- Card-Compare: Upstreams Capture und vorbereitete Ranges; unser optionaler Batch und die Hash-Slices bleiben.
- xmem Port 1: ungesetzt aus (Upstream: an 2,6-3,3 fps, aus 18,5-18,9).
- Nur noch mimalloc als globaler Allokator (unser Heap-Allokator raus).
- Raus: #3798 (BCPack AVX-512; passt nicht mehr zu Upstreams Lane-Fix, i5-10400F hat kein AVX-512).
- Unsere frueheren Ruecknahmen #1581, #2623, #3871 bleiben.

Danach 87 offene Upstream-PRs, die sauber auf den Stand passten (`merge-clean.ps1`, Scan `pr-scan-voll.txt`):
von 767 offenen waren 221 schon drin, 107 sauber, 415 mit Konflikten, 24 Entwuerfe. Ausgelassen: Linux/Proton/Wine
und AMD/FSR (17), #4203 (Label-Bot). Nach frueheren Merges im Konflikt: #2500, #4255.

Clippy `-D warnings` gruen mit und ohne `--all-features` (die 23 alten Fork-CI-Befunde mit behoben).

Tests nach dem Merge (Release, Workspace): 8 rot, alle Testfehler, nicht Spielcode. #4210 schreibt ein echtes
NUL-Byte in `inplace.rs` (Policy); `tools/keymap-overlay` (.cs, .manifest) fehlte in der Policy-Liste (schon vor
dem Merge); #2504 bringt einen 0x403-Metadatentest mit, der schon auf seinem Zweig scheitert; drei Upstream-Tests
der RemapQueue pruefen Upstreams Kompaktierung, der Fork hat selebates Index-Variante; Upstreams Reihenfolge-Test
erwartet Rechecks vor kalten frischen Slots, im Fork kommen sie zuletzt; `bindings_record_no_work` fehlen
BEGIN_QUERY/END_QUERY (auch in Upstream rot); die Kontrolle von #2993 greift nicht, weil der Fork-Retry 7dacdef3e
(packed scalar words) das Programm schon nimmt. Die Anpassungen liegen als eigener Commit vor, sobald sie
gelaufen sind.

Erster Start von r17: Der Shader-Cache-Key ist neu (FORMAT), damit ist auch die Liste der benutzten Pipelines weg.
Der automatische Preload uebersetzt dann alle Shader, waermt aber keine Pipeline (Liste leer), und das Spiel baut
jede live (im Schnitt ~1 s, Haenger bis 3 s, 2.300 in 8 min). Danach waermt der Preload nur die zuletzt benutzten
(~2.000 von 74.725 bekannten). Abhilfe: `moritz-start-performance.cmd --preload-all` (alle bekannten Pipelines;
sie landen im Shader-Cache des Treibers, dessen Groesse in der NVIDIA-Systemsteuerung 10 GB oder unbegrenzt sein
sollte). Frame Generation 2x lief (MFG Unlocker, 10 echte -> 20 gezeigte Bilder/s), verdoppelte aber das
Verdraengen sichtbarer Texturen (Texturplatz 80 statt 86 %, Karte 6,4 von 7,0 GB): mehr Platzhalter-Texturen.

### Runde 18: weiße Texturen und CPU-Zeit (2026-11-30)

Nach R17 drei Fork-Commits: die acht roten Tests passend gemacht (952780208); bei neuem Übersetzer bleibt der
`pipelines`-Ordner (a50a71cdb, inzwischen von Upstream #4231 ersetzt); Slot-Eviction ohne Schalter wieder an der
Linie der Textur-Queue (#3918) statt fest 85 % (c394183f3, der R17-Merge hatte Upstreams 85 % genommen).

Dazu upstream/main e1251c319 (#4231, #4176: Pipeline-Buch bleibt über Übersetzer-Updates, Preload auch ohne Frame
Generation, wenn keine Pipelines gebaut sind) und diese offenen PRs:
- #4441 Render-Target-XOR-Texturen werden hochgeladen (vorher nie).
- #4509 neue Texturen starten kalt; #4493 Hash-Runde jedes 64. Bild (zusammen ~3 ms CPU pro Bild weniger).
- #4506 `VICTORY_SAMPLED_MARKS=0` (5-7 ms GPU pro Bild auf einer 3090). Damit ist auch die Sampled-Eviction aus,
  die der Fork auf 8-GB-Karten automatisch anschaltete: sie ließ per Index gelesene Texturen los, die dann bis
  zum Neuladen den grauen Platzhalter zeigten (ein Kandidat für die weißen Flächen).
- #4432 Backoff der Slot-Eviction auch auf dem Aside-Pfad (vorher lief die Suche jede Sekunde).
- #4348 Prefetch nur bei knappem Commit gebremst, nicht bei wenig freiem RAM (32-GB-PC war dauernd gebremst).
- #4339 Idle-Sweep hält die dynamische VRAM-Reserve; #4242 Kartenkopien von Titel-Puffern hören an der Linie der
  Textur-Queue auf (vorher bis 97 %: R17 hatte 486 MB solcher Kopien, die Texturen verdrängten).
- #4319 neuer Speicher wird abseits der List-Threads vorbereitet (Residency-Wartezeiten).
- Ausgelassen: #4454 (kollidiert mit der 8-GB-Aufnahmelogik des Forks).

Startprofil `moritz-start-performance` (nur lokal) bekommt den Satz aus Upstream-Issue #3199 (RTX 2070 SUPER
8 GB, PCIe 3: 15,9 -> 17,4 fps, p95 90 -> 73 ms): `VICTORY_WAVE_FOLDED=1`, `VICTORY_WATER_LIGHT=0`,
`VICTORY_TEXBACK_SAME=1`, `VICTORY_TEXTURE_TURN_SPREAD=1`, `VICTORY_CLOSE_LEAN=2`, dazu `VICTORY_STORE_BESIDE=1`
(#4491: +6 % fps, halb so viele 100-ms-Hänger). `LEVELS_ON_DEMAND=0` und `POOL_SMALL=0` aus #3199 sind im Fork
schon Standard.

Gescheitert: alle Puffer im RAM (`VICTORY_CARD_ALL=0`, `CARD_BUFFERS=0`, `CARD_WINDOWS_MB=0`, `WC_BAR=0`):
4,5 fps, 144 ms Rückkopieren, danach hing der ganze PC (Neustart). Nie wieder alle zusammen.

CPU-Bild aus R17 (schwere Szene, 6-8 fps): der Submit-Thread brauchte ~108 ms pro Bild, davon 60 ms in den
List-Schritten (35 ms Puffer-Refreshes, 6.300 pro Bild, 5.100 davon kopieren nichts), 14,5 ms Write-Watch,
11 ms Titel-Bytes; die Karte war zu ~82 % beschäftigt. 20 fps heißt: diese Zeit halbieren.

Tests R18 (d68007402): 2.936 bestanden, 0 rot; clippy `-D warnings` mit und ohne `--all-features` grün.
