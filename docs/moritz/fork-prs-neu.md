# VIctory-NVIDIA – neue und aktualisierte Fork-PRs

**21 PRs in 9 Forks** seit dem bisherigen Sichtungsstand vom **30.11.2026, 00:23 Uhr**. Erfasst am 30.11.2026, 02:06 Uhr (Europe/Berlin).

Geprüft wurden die PR-Listen aller 2.859 direkt gelisteten Forks aus 29 API-Seiten sowie die 1.103 Einträge der 45 Seiten der aktiven Fork-Ansicht. Die aktiven Einträge waren bereits unter den direkt gelisteten Forks. 2.845 PR-Listen waren abrufbar. Geprüft wurden offene, gemergte und geschlossene PRs. [Fork-Ansicht](https://github.com/trustno1-coder/VIctory-NVIDIA/forks?include=active&page=1&period=2y&sort_by=last_updated)

Aufgenommen sind neue Fork-PRs und ältere Fork-PRs mit geändertem Head, neuem Merge oder Wiederöffnung. Bei bereits bekannten PRs steht nur die Änderung seit der letzten Sichtung. Reine Aktivität ohne Code- oder Statusänderung blieb draußen. 32 automatisch gespiegelte Upstream-PRs wurden anhand identischer Head-Commits erkannt und ausgelassen. Die Links in der Ergebnisliste führen ausschließlich in Forks.

Für RTX 2080 SUPER (8 GB) und i5-10400F fallen zuerst **Ahmedx360 #1** (VRAM-Reserve), **iclytiktok #8** (CPU pro Frame) und bei Fehlschlägen beim Weltladen **HQasper #8** (Upload-Buffer) auf. Builds, FPS und Übertragbarkeit auf moritz-low-vram wurden in dieser Runde nicht getestet.

## GPU-Leistung, VRAM und Bildfehler

### [Ahmedx360/VIctory-NVIDIA](https://github.com/Ahmedx360/VIctory-NVIDIA)

- [#1](https://github.com/Ahmedx360/VIctory-NVIDIA/pull/1) · **offen / neu** · Commit fe992a48b – Senkt die Freigabeschwelle für die Render-Target-Reserve von 40 auf 35 % und vermeidet die pauschale Halbierung des View-Heaps. Ziel ist, mehr Texturen nachzuladen, wenn physisch noch VRAM frei ist. Schalter: VICTORY_CARD_ROOM_FOR_TARGETS_RELEASE_PERCENT und VICTORY_VIEW_HEAP. Die Messung im PR stammt von einer RTX 5050 mit 8 GB. Betroffen u. a. findings-2026-11-29-rtx5050.md, findings-2026-11-30-rtx5050.md.

### [HQasper/VIctory-NVIDIA](https://github.com/HQasper/VIctory-NVIDIA)

- [#8](https://github.com/HQasper/VIctory-NVIDIA/pull/8) · **Entwurf / neu** · Commit 945ff6e9c – Große Upload-Buffer oberhalb des wiederverwendbaren Pools werden auf 64 KiB gerundet statt auf die nächste Zweierpotenz. So wird aus knapp über 2 GiB beim Weltladen kein abgelehnter 4-GiB-Buffer. Relevant bei demselben Allokationsproblem, auch wenn der Bericht von einer RTX 5090 stammt. Betroffen u. a. send.rs.

### [iclytiktok/VIctory-NVIDIA](https://github.com/iclytiktok/VIctory-NVIDIA)

- [#8](https://github.com/iclytiktok/VIctory-NVIDIA/pull/8) · **gemergt / neu** · Commit 4e6d4bf0e – Reduziert Frame-Vorbereitung durch CPU-abhängige Worker-Limits, frühes Aussortieren unveränderter Shadow-Spans, kompaktere View-Bereiche und einen Bitmap-Allocator für Descriptor-Slots. Enthalten in [v1.0.7](https://github.com/iclytiktok/VIctory-NVIDIA/releases/tag/v1.0.7). Der PR nennt keinen A/B-Nachweis für dein Setup. Betroffen u. a. slots.rs, draw.rs.
- [#9](https://github.com/iclytiktok/VIctory-NVIDIA/pull/9) · **gemergt / neu** · Commit 0a059297c – Dokumentiert den erneuten Windows-Build für v1.0.7. Der Diff betrifft nur die Release-Notizen. Betroffen u. a. v1.0.7.md.
- [#10](https://github.com/iclytiktok/VIctory-NVIDIA/pull/10) · **gemergt / neu** · Commit df292c994 – Ändert die CI-Nebenläufigkeit, damit alte Windows-Builds den Release-Lauf nicht blockieren. Betroffen u. a. build-windows.yml.
- [#11](https://github.com/iclytiktok/VIctory-NVIDIA/pull/11) · **gemergt / neu** · Commit f8ccdba8c – Erlaubt, dass ein manuell gestarteter Windows-Build das Release veröffentlicht. Betroffen u. a. build-windows.yml.
- [#12](https://github.com/iclytiktok/VIctory-NVIDIA/pull/12) · **gemergt / neu** · Commit 98e271383 – Verhindert, dass ein Retry einen bereits laufenden Windows-Release-Build abbricht. Betroffen u. a. build-windows.yml.

### [rubenalkapov/VIctory-NVIDIA](https://github.com/rubenalkapov/VIctory-NVIDIA)

- [#4](https://github.com/rubenalkapov/VIctory-NVIDIA/pull/4) · **gemergt / neu** · Commit ccbd91470 – Übernimmt LDS-Analyse für Shader sowie Änderungen an Tastaturhinweisen und Fensterverhalten in den Fork. Betroffen u. a. lds.rs, lifecycle.rs.
- [#5](https://github.com/rubenalkapov/VIctory-NVIDIA/pull/5) · **gemergt / neu** · Commit b0387a6fa – Portiert Slot-Eviction bei überschrittenem GPU-Budget. Ein gezielter VRAM-Kandidat aus dem Fork. Betroffen u. a. resource.rs.
- [#6](https://github.com/rubenalkapov/VIctory-NVIDIA/pull/6) · **gemergt / neu** · Commit 0c485b320 – Bündelt Shader-Unterstützung für VPCS/VPP1, Meshlet-Arbeit und Änderungen an der Pipeline-Bibliothek. Betroffen u. a. vpp1.rs, lower.rs.
- [#7](https://github.com/rubenalkapov/VIctory-NVIDIA/pull/7) · **gemergt / neu** · Commit 52016c4e0 – Integriert 23 Änderungen an Write-Watch, Kopierpfaden, Schattenkopien und Descriptor-Verwaltung. Größeres Importpaket mit möglichen Überschneidungen zu anderen Forks. Betroffen u. a. watch.rs, shadow.rs.
- [#8](https://github.com/rubenalkapov/VIctory-NVIDIA/pull/8) · **gemergt / neu** · Commit 8af618372 – Wartet vor dem Haut-Bake auf noch laufende GPU-Submissions. Das zielt auf schwarze Arme nach einer zu frühen Speicherabfrage. Der zusätzliche Wait kann die Framezeit beeinflussen. Betroffen u. a. draw.rs.
- [#9](https://github.com/rubenalkapov/VIctory-NVIDIA/pull/9) · **gemergt / neu** · Commit f4173a91c – Integriert Texturverhalten unter RAM-Druck, CPU-Pfad-Änderungen und Stabilitätsfixes für fehlerhafte D3D12-Zustände. Größeres Importpaket. Betroffen u. a. resource.rs, list.rs.
- [#10](https://github.com/rubenalkapov/VIctory-NVIDIA/pull/10) · **gemergt / neu** · Commit 64fcffa6a – Integriert Änderungen an Textur-Queue, XOR-Texturtile-Verarbeitung und ausgewählte Lock-/Stutter-Fixes. Betroffen u. a. host.rs, texture.rs.

## Proton und Diagnose

### [MCraftetHD/VIctory-NVIDIA](https://github.com/MCraftetHD/VIctory-NVIDIA)

- [#6](https://github.com/MCraftetHD/VIctory-NVIDIA/pull/6) · **offen / aktualisiert** · [Änderung seit letztem Stand](https://github.com/MCraftetHD/VIctory-NVIDIA/compare/75b38c4637c1742a728cb03954efc7d10d591d6c...aaff8a96043e0f276fa426e6af7fd2e7b12261b8) – Seit der letzten Sichtung wurde der Branch auf den neueren Basisstand gezogen. Neue Änderungen stellen Clippy-Fixes nach dem Merge wieder her und korrigieren Referenzen im Diagnose- und Compositor-Code. Der ursprüngliche Linux-/Proton-Port war bereits in der alten Liste.

### [oreo1298/VIctory-NVIDIA-Proton](https://github.com/oreo1298/VIctory-NVIDIA-Proton)

- [#3](https://github.com/oreo1298/VIctory-NVIDIA-Proton/pull/3) · **gemergt / neu** · Commit 111ccd7ac – Integriert Write-Watch- und Kopieroptimierungen sowie Korrekturen an Auflösung und Preload in den Proton-Fork. Inhaltlich teilweise ähnlich zu anderen Importpaketen. Betroffen u. a. watch.rs, shadow.rs.

### [icher06/VIctory-NVIDIA](https://github.com/icher06/VIctory-NVIDIA)

- [#9](https://github.com/icher06/VIctory-NVIDIA/pull/9) · **gemergt / neu** · Commit 2904f5d29 – Erweitert die Pipeline-Telemetrie zur Zuordnung von Stalls und bindet einen Python-Reader mit Formatprüfungen an. Hilft beim Messen, insbesondere bei unklaren Pipeline-Zeiten. Betroffen u. a. telemetry_reader.py, telemetry_reader_check.py.

### [breathnature-coder/VIctory-NVIDIA-5070ti](https://github.com/breathnature-coder/VIctory-NVIDIA-5070ti)

- [#1](https://github.com/breathnature-coder/VIctory-NVIDIA-5070ti/pull/1) · **Entwurf / aktualisiert** · [Änderung seit letztem Stand](https://github.com/breathnature-coder/VIctory-NVIDIA-5070ti/compare/12f8a75efa7f82eee26ed3e2574a88438315c724...80baa3089dcf710b8357e54620950552f078e0ac) – Drei neue Commits korrigieren die MiB-Anzeige und die Verwendung des GPU-Timing-Schalters im Diagnose-Build. Der PR dient weiterhin der Startdiagnose für Series X. Die PR-Beschreibung enthält Disassembly-Bezüge, daher nur lokal im Sinne der bisherigen Sichtungsregel.

## Bereits separat betreuter Fork

### [seninhas/VIctory-NVIDIA](https://github.com/seninhas/VIctory-NVIDIA)

- [#27](https://github.com/seninhas/VIctory-NVIDIA/pull/27) · **offen / neu** · Commit a968a7b2e – Eine kurze Liste bereits verwendeter Pipelines überspringt den vollständigen Warm-up nicht mehr. Relevant, wenn der Cache noch unvollständig ist. Betroffen u. a. warm.rs, card_steps.rs.
- [#28](https://github.com/seninhas/VIctory-NVIDIA/pull/28) · **offen / neu** · Commit d347e39e6 – Portiert gebündelte CPU-Optimierungen für Write-Watch, Shadow-Refresh und Descriptor-Verwaltung. Betroffen u. a. watch.rs, shadow.rs.
- [#29](https://github.com/seninhas/VIctory-NVIDIA/pull/29) · **offen / neu** · Commit 624f506e4 – Opt-in-Experiment mit VICTORY_BACK_WATCH. Erkennt, welche GPU-beschriebenen Puffer die CPU tatsächlich anfasst, um unnötiges Copy-back untersuchen und optional auslassen zu können. Laut PR standardmäßig aus und am Ziel-PC unbestätigt. Falsche Einstufung kann Daten veralten lassen. Betroffen u. a. backwatch.rs, shadow.rs.

## Abdeckung

GitHub gab für 14 gelistete Forks auf der PR-Liste HTTP 404 zurück. Deren PR-Stand ist offen.

- [0xkn0wh3r3/VIctory-NVIDIA](https://github.com/0xkn0wh3r3/VIctory-NVIDIA/pulls)
- [claudeFrancoisAI/VIctory-NVIDIA](https://github.com/claudeFrancoisAI/VIctory-NVIDIA/pulls)
- [elai-ops/VIctory-NVIDIA](https://github.com/elai-ops/VIctory-NVIDIA/pulls)
- [JCreecher/VIctory-NVIDIA](https://github.com/JCreecher/VIctory-NVIDIA/pulls)
- [kebbino/VIctory-NVIDIA](https://github.com/kebbino/VIctory-NVIDIA/pulls)
- [lilbeefaroni/jjjjjjjjj](https://github.com/lilbeefaroni/jjjjjjjjj/pulls)
- [majoba7174/VIctory-NVIDIA](https://github.com/majoba7174/VIctory-NVIDIA/pulls)
- [nathanielpj90-ctrl/VIctory-NVIDIA](https://github.com/nathanielpj90-ctrl/VIctory-NVIDIA/pulls)
- [Navneet123456789/VIctory-NVIDIA](https://github.com/Navneet123456789/VIctory-NVIDIA/pulls)
- [Opako-Cyber/Mine](https://github.com/Opako-Cyber/Mine/pulls)
- [pb7280/VIctory-NVIDIA](https://github.com/pb7280/VIctory-NVIDIA/pulls)
- [q2662719115/VIct-si-rem](https://github.com/q2662719115/VIct-si-rem/pulls)
- [starrockanonigtavi-collab/VIctory-NVIDIA](https://github.com/starrockanonigtavi-collab/VIctory-NVIDIA/pulls)
- [tianze20030307-crypto/VIctory-NVIDIA](https://github.com/tianze20030307-crypto/VIctory-NVIDIA/pulls)

Die Übersicht bezieht sich auf die von GitHub gelisteten und abrufbaren Forks zum Erfassungszeitpunkt.
