# VI-M 47 (11.12.2026 nachts)

Basis: VI-M 46.2 (main 9f840887a). Upstream larp main de4ae5b48..3bd694ac6 per `git merge` geholt
(47 Commits, Merge c331049db). Danach VI-M bleibt 0 hinter larp main.

## Was drin ist

- **larp main, 47 Commits**, u.a.:
  - #3330 Submit-Scopes an terminalen Texturzugriffen (barriers/host), #1642 kein Voll-Warten im selben Frame,
    #1945 Pipeline-Kataloge per mmap statt Kopie (`LARP_CATALOG_MMAP=0` = alt), #5930/#5948 Descriptor-Suche,
    #5956/#5119 shadow (SSE2-Fallback, hochgeladene Kopien in Karten-Heaps), #5914 DStorage-Bereichspruefung,
    #5945/#2535/#5869/#4276 F10-Belegungen und Karten-Cursor, #2259 Telefonfotos auf AMD, #5925 NVIDIA-DXCache.
  - **Shader-Fixes (Cache: FULL, ~1 h Neubau beim ersten Start):** #5929, #2096 (wave32 lane_uniform/DPP),
    #2068, #2088, #5918 (64-Bit-Inline-Float), #5601, #5604, #5603, #5912, #5848.
- **vodka (skuza-oss/vodka), mit Credits:**
  - #440 (Mae McConigly): Descriptor-Hotpath mit Shifts, kein View-Klon, sperrfreies leeres make_waiting
    (Ordnungsfehler aus vodka beim Port behoben: Flag vor dem Sichtbarmachen setzen). Commit 5dbbb4bfb.
  - #432 (Mae McConigly): nur der staerkere Stresstest; larp #1260 ist seit VI-M 16 drin. 14acfe2ff.
  - #435 (Mae McConigly): heapfeed ohne Scratch-Nullen, ohne Allokationen je Send, Sortieren nur bei
    verschraenkten Shards. Die Overlap-Partitionierung selbst fehlt VI-M (kein Gegenstueck). d6697e84b.
- **VI-M 46.1/46.2** (rechter Stick zeigt die Maus; Q/E-Ziehen erst ab 200 Mauszaehlern).

## Bewusst nicht drin

- **larp #4764** (AVX2/BMI2-BCPack-Decoder): VI-M behaelt seinen eigenen SWAR-Decoder (f54b8bccd).
  Ein neuer Decoder haette den DStorage-Ladecache (Format "another decoder") wieder geleert.
- **larp #2007** (Seeded Catalog Index) bleibt draussen; #1945 ist auf VI-Ms Katalog-Leser portiert.
- **vodka #453** (T-Pose-Flackern): braucht sendprep/Batch-Refresh, die VI-M nicht hat, und legt den
  Buffer-View-Pass unter die Submit-Sperre: auf der CPU-Wand ein fps-Risiko. Eigenes Exp, wenn gewuenscht.
- **vodka #438, #441, #513**: Dateien (list/thin.rs, host/sendprep.rs, SysDependency-Hook) gibt es in VI-M nicht.
- **vodka #514** (Subrender-Phasen dreigeteilt, 1700 Zeilen): zu gross fuer blind, eigenes Exp.
- **vodka #512 Join-Wake**: enthaelt Spiel-Maschinencode -> nur lokal als **VI-M 47exp1** (nie committen/pushen).
- Offene larp-PRs #5918-#6010: fast nur Tests/Doku, ungepruefte Shader-Opt-Fixes (#5949, #5970, #5974,
  #5978, #5980, #5982), Blob-/Manifest-Schluessel (#5928, #6004: Cache-Neubau), AMD/UMA (#6010).

## Pruefung

- Tests: larp-core 70, formats 93, game 110, shader 208 + sources 3 (Audit kennt VI-Ms zwei dx_code-Stellen),
  loader 105, gpu 965 (+1 rot: `heaps::trim_tests::uploaded_copies_are_card_heap_pieces_up_to_the_largest`,
  echter D3D12-Hardwaretest, Adresse eines zurueckgegebenen Stuecks; larp-PR #5997 serialisiert genau diese
  Pool-Tests; kein Spielpfad), hle 568, pe 24, larp 195.
- Clippy beide Wege: 26 Funde, 0 auf neuen Zeilen.
- Exe `target\vim47a\larp.exe` SHA-256 01784688BECCA12E...
- Merge-Reste behoben: doppelte Tracy-Tests, ein verschachtelter Test in host.rs.
- Autotest-Laeufe und echter Start: siehe HANDOFF-2026-12-11-nacht.md (Shader-Neubau ~1 h vorher).
