# R17 Upstream-Merge: Stand bei der Pause (2026-11-30)

Worktree `E:\gta6\try-wt`, Branch `r17-upstream`, Merge von upstream/main (84bd61e2c) offen
(`--no-ff --no-commit`, zdiff3). Alles gestaged ausser `crates/victory-gpu/src/host.rs` (38 Hunks).
`descriptor/host.rs` ist fertig und gestaged (inkl. `QueueFlusher::mirror_tabled_for_table`).
Werkzeuge: `moritz-local\r16\hunks.py`, `res.py` (o/t/ot/to/@datei).
Vergleichskopien neu ziehen: `git show MERGE_HEAD:crates/victory-gpu/src/host.rs` usw.

## host.rs: Plan je Hunk (Nummern wie hunks.py sie zaehlt)
- #1 upstream (send::tick)
- #2 `sweep_spare_chunks();` + `crate::texback::sweep_read_backs();`
- #3 ours, aber `else if !reclaimed { let_go_idle() }`: `sweep_now(aside, reclaimed)`;
  Aufrufer `sweep_now(false, reclaimed_request)`, Sweep-Thread `sweep_now(true, false)`
- #4/#5 Format `...in use; working-set trims {}{}`, Argumente TRIMS und breakdown
- #6 ours (OnceLock-Casts); upstream-Init `list7: list.cast...` (~Z. 8719) und upstream `fn list7` (#22) raus
- #7-#10 ours (landable -> Option, Work::DeviceLost); andere landable-Aufrufer pruefen
- #11 ours ohne letzte Zeile + upstream slots/capture-Block ohne letzte Zeile + ours letzte Zeile
- #12 upstream (CardDeclared/CardLooked/card_take_prepared) + unser diag-Timer RECORD
- #13 upstream-Zeile `looked.iter(&declared)` + unsere Closure `|bytes| self.uav_buffer(bytes)`
- #14/#15 upstream (CardRecordScratchGuard)
- #16 upstream capture + `if let Some(batch) = shared.batch.as_ref().filter(|_| capture.is_none())`
- #17 `batch.jobs.1` + `batcher.iter_group(group)`
- #18/#19 upstream `sub_timing`; danach nach `timing_spans` greppen
- #20 ours ask_inline + `else if own.is_some() { asked_more ... }`
- #21 upstream `wait_host_fence` ansehen, unser `removed_seen` erhalten
- #22 ours (ambient_gathered), upstream list7-fn weg
- #23-#34 OFFEN: Refresh/Sift. Upstream (sift_indexed, sift_spans, refresh_front_spans,
  front_dirty) gegen ours (sift_in_place, refresh_inline = VICTORY_REFRESH_INLINE, opt-in seit R5).
  Tendenz: upstream nehmen, refresh_inline/INLINE/inline_refresh behalten, Inline-Check angepasst wieder rein
- #35 upstream + `crate::cardmem::resource(&buffer, Owner::Uploads)`
- #36 ours (intervals/budget) + upstream Placement-Ledger-Block
- #37 beide (cardmem::line, pacer::line, hwrt::report_line)
- #38 pruefen, warum ours den Composer-Block nicht hat; dann upstream (present_aside)

## Danach
build (`cargo build --release --locked -p victory`), Tests, beide Clippy-Laeufe (-D warnings,
inkl. der 23 alten Fehler), #3881 neu anwenden, Merge-Commit (noreply), Diag-Build, Bench.
WICHTIG: Nach dem PCIe-Umbau ist die R16b-Basis (x4) nicht mehr vergleichbar: erst x16 pruefen,
dann R16b-exe neu messen, dann r17.
