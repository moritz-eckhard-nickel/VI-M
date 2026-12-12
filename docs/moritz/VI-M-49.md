# VI-M 49 (12.12.2026 nachts) - Teststand

Basis: VI-M 48 (main 63e66c41f). Zweig `up49` im Worktree VI-M-18. Tag dieses Stands: `vim-49-test1`.
Der Tag `vim-49` kommt erst, wenn Moritz gespielt hat und die volle Pruefung durch ist.

Ziele (Moritz): keine Abstuerze, Deutsch, und RT aus ohne haessliche Raeume.

## Was drin ist

- **larp main bis 82aecdd6a** (12 Commits, u. a. Shader-Fixes #5329 und #3641).
  **Cache PARTIAL: der erste Start baut Shader neu.**
- **Licht fuer RT aus** (`crates/larp-gpu/src/ambient.rs`, nur mit `LARP_RT=off`): Ersatz fuer das indirekte
  Licht, Reflexionen, Raumluft, Glas. Portiert aus Praisser/DarlingLucia v2.4.3 (86e4aa1, dazu 44c39ae, 5cb2eeb).
  Series-S-Stelle des Lichts aus larp PR #3083 (Dan). Barriere um MaterialTilesInitial und
  `LARP_RT_OFF_SKIP` aus larp PR #4576 (iguessrob). Aus: `LARP_AMBIENT=0`.
- **Absturz-Schutz** (Befund: `VIM49-ABSTURZ.md`; die Ursache ist nicht bewiesen):
  - NVIDIA: alle Root-Deskriptoren wieder `DATA_VOLATILE`. larp #5497 (Vezlin1) gilt nur noch auf anderen Karten.
    Die Pipelines werden dadurch einmal neu gemacht.
  - larp PR #2438 (RedactedMule): laeuft die Wartezeit der Frame Generation ab, bleiben ihre Objekte am Leben und
    die Swap-Chain wird noch nicht neu gemacht. Ein gescheitertes Signal nach dem Ausfuehren zaehlt als gesendet.
  - Eigenes: die Start-Pipeline einer Befehlsliste wird gehalten, bis die Worker fertig sind.
  - Eigenes: bei einem unbehandelten Absturz ein kleines Minidump neben `crashes.log` (hoechstens 5, bleibt auf dem PC).
- **Deutsch**: im Spiel einmal Settings > Interface > Language > Deutsch. Die gespeicherte Sprache des Profils
  gewinnt gegen `LARP_GAME_LANGUAGE` (`VIM49-DEUTSCH.md`).

## Urteil von Moritz zu RT aus (12.12., gespielt)

- Drinnen mit dem Ersatz-Licht ganz huebsch, aber das Licht ist noch fehlerhaft.
- Draussen haesslich: Schatten zu dunkel, graue Raender an Leuten, helle Ringe auf dem Boden.
- RT an sieht in allen Faellen besser aus. **VI-M 49 laeuft mit RT an**, `LARP_RT=off` bleibt nur als Schalter.

## Pruefung

- `cargo check --workspace --all-targets`: ohne Fehler.
- release-fat gebaut, Exe SHA-256 452a1431d834f78b..., das ist die Exe, die Moritz testet.
- Testkopie mit deutschem Profil: "KONTOAUSWAHL" im Startbild.
- **Noch offen:** Tests (larp-gpu, larp-hle, larp-loader), Clippy beide Wege, Autotest-Bilder RT an/aus,
  Dauerlaeufe gegen die Treiber-Abstuerze. Nicht gemacht, weil waehrend seines Spiels nichts gebaut wird.

## Gesichtet in dieser Runde, nicht drin

- **larp main 82aecdd6a..a84de192d**: bringt wieder Shader-Aenderungen (#3387, #3825, #3586) und damit noch einen
  Neubau, deshalb VI-M 50. Vorne auf der Liste: #6005 (mihalij, WindSlashKing: abgelehnte Pipelines neu versuchen;
  Konflikte in `pipeline/host.rs`), #4774 (shreezzz: schnelle kleine Lesezugriffe), #6050 (vanya890: Scratch-Stufe),
  #2214 (gaoxin: Kopierplanung).
- **kestrel-next v0.19.0 / v0.19.1** (niansi12580, 08e84c1): hat jetzt auch Licht fuer RT aus, aus MiniXS v2.1.2.
  Vergleich mit unserem, falls Raeume noch schlecht aussehen. Moeglich spaeter: Heap-Sweeps vor der Sperre
  (62e9b27, larp #5664), Speichermangel neu versuchen (620e832, larp #5119, #4620, #5997).
- **larpneo** Test 7 (aa60a1f): C++-Ausgabe als ein grosser Quellstand, noch nicht im Einzelnen gelesen.
- **DarlingLucia**: nach v2.4.3 nichts Neues. Offen: FOLD_SENDS, BLAS mit PREFER_FAST_TRACE (3fe09bd, larp #5498).
- **vodka, Delusion, Revive, victory-rx580**: seit der letzten Runde nichts Neues.
- larp PR #4998 (s3lverd, Fence laeuft nie rueckwaerts): nicht genommen, D3D12 erlaubt kleinere Werte.

## Credits

larp / LarpCity und alle dort, Praisser (DarlingLucia), beloooo (VIctory-Belobug-AMD), lobomfz (VIctory-xmem #186),
ReTerryDavis (ReVIctory), HUAXIANs (VIctory-RTX), avatarmanz (VIctory-7900XTX), Dan (larp #3083/#3084),
iguessrob (larp #4576), RedactedMule (larp #2438), Vezlin1 (larp #5497). Gesichtet: niansi12580 (kestrel-next),
MiniXS, skuza-oss (vodka), DelusionalWizard (Delusion), VictoryX-dev und Szabolcs05 (Revive), bymsec (victory-rx580),
larpneo.
