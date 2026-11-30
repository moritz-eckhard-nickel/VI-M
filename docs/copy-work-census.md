# Bounded refresh-work census

`VICTORY_COPY_WORK=1` in a diagnostics build observes work by **Shadow lifetime**,
including clean checks that skip `update`. It complements the refresh/readback
observer in PR #2960 and positive-update timing census in PR #3271; it does not
replace their timing or reader probes.

The switch is off by default. With diagnostics compiled, a dormant `OnceLock`
field and cached flag check remain while off; no census records or batch
observation arrays are allocated. Builds without diagnostics omit the hooks.
The census changes no copies, readbacks, protections, fences or admission policy.

## Running

From the repository, build the diagnostics CLI. These environment-only profile
overrides retain optimisation level 3 and avoid fat-LTO libtest codegen issues;
this is a diagnostic/visual build, not a release FPS baseline.

```powershell
$env:CARGO_BUILD_JOBS = "2"
$env:CARGO_PROFILE_DIAG_LTO = "off"
$env:CARGO_PROFILE_DIAG_CODEGEN_UNITS = "16"
cargo build --locked --profile diag -p victory --features diagnostics
target\diag\victory.exe play "C:\titles\title.exe" --set "VICTORY_COPY_WORK=1"
```

Append the `--set` to your usual play command to retain its other choices.
`play` filters inherited switches, so pass this override explicitly. Logs contain
`copy work census` at the existing approximately five-second frame-meter cadence
while presents continue. `VICTORY_PROCESS_MEMORY=0` does not disable this report.
Use a fresh process per fixed off/on comparison, without `VICTORY_AB` toggling.
Keep title files, caches, saves and logs outside the repository.

## Reading a report

Each row is an interval since its previous snapshot; the first row covers work
since that copy registered. The ID names one host-copy lifetime, including when
an address is reused. It is not a physical allocation or ownership identity.

| Fields | Meaning |
| --- | --- |
| `refresh_*` | Refresh requests scheduled for submission |
| `check_*`, `clean_*` | All three clean-check paths, including checks that bypass update |
| `update_calls`, `update_reported` | Calls and byte result reported by the existing update method, including zero results |
| `mirror_copy_*` | Requested mirror-copy ranges |
| `live`, `retired_in_interval` | Host-copy lifetime status, independent of resource ownership |

Request bytes are clipped to the copy; empty overlap is ignored. Repeated and
overlapping requests count repeatedly, not as distinct bytes or memory traffic.
`two_sided` includes a GPU-visible system-memory fallback; it does not mean VRAM.
Native CPU reads, shader stores, GPU-only memory and ownership are not inferred.
Rows rank check calls first, then update/mirror bytes; this is not a CPU-cost rank.

The book retains the **first 8192 registered lifetimes, including retired ones**.
Later lifetimes are untracked and counted: this is neither a rolling sample nor
8192 simultaneously live records. Reports show at most 12 changed rows, but
interval snapshots cover every retained record. A batch keeps at most 8192
borrowed metadata entries. `untracked_lifetimes_total` and
`batch_unobserved_spans_total` are cumulative coverage counters; the latter counts
skipped input spans, not whole batch calls. Their requested-byte total uses raw
input lengths. If coverage is incomplete, do not extrapolate the shown rows to
the whole workload. Independent relaxed snapshots are approximate; counters
saturate rather than wrap.

## Checks and measured scope

Ten model tests cover caps, address reuse, retirement, clipping, saturation,
concurrent producers and interval deltas. The ignored authored GPU fixture checks
all 128 KiB before/after a 96-byte cross-page CPU edit and after deferred refresh,
all three clean paths under a real `ask_once` lifecycle, hook counters and metadata
retirement. Its private bounded error-callback storage has process lifetime, even
on failed unregister; no callback-join guarantee is assumed. Run it alone in a
fresh process with `VICTORY_D3D12_DEBUG=1` and `VICTORY_PROCESS_MEMORY=0`.

Use the profile overrides above, clear `VICTORY_AB`, and run this exact fixture
once per fresh process with `VICTORY_COPY_WORK` set to `0`, `1`, then `0`:

```powershell
Remove-Item Env:VICTORY_AB -ErrorAction SilentlyContinue
$env:VICTORY_ASK_ONCE = "1"
$env:VICTORY_PROCESS_MEMORY = "0"
$env:VICTORY_D3D12_DEBUG = "1"
$env:VICTORY_COPY_WORK = "0" # Repeat with "1", then "0" in fresh processes.
cargo test --locked --profile diag -p victory-gpu --features diagnostics --lib shadow::copy_work_tests::copy_work_hooks_preserve_full_gpu_bytes_and_report_with_other_memory_logs_off -- --exact --ignored --nocapture --test-threads=1
```

The separate ignored `shadow::copy_work_bench::actual_shadow_clean_check_overhead`
uses 64 real 128 KiB Shadows and a held kernel asking, with 2,097,152 checks per
sample, five samples per path. It submits no GPU work per iteration. Use the same
frozen binary in fresh `VICTORY_COPY_WORK=0/1/0` processes, `VICTORY_ASK_ONCE=1`,
`VICTORY_D3D12_DEBUG=0` and `VICTORY_PROCESS_MEMORY=0`.

Keep the other environment settings above, change the debug flag to `0`, and
repeat this exact benchmark command in fresh off/on/off processes without
changing the compiled executable. Run it alone, without background builds or
other GPU tests:

```powershell
$env:VICTORY_D3D12_DEBUG = "0"
$env:VICTORY_COPY_WORK = "0" # Repeat with "1", then "0" in fresh processes.
cargo test --locked --profile diag -p victory-gpu --features diagnostics --lib shadow::copy_work_bench::actual_shadow_clean_check_overhead -- --exact --ignored --nocapture --test-threads=1
```

One earlier Windows fixture on c71899d9, diagnostics opt3/LTO-off/16 codegen units,
measured enabled versus **instrumented off**, with these paired medians:

| Path | Off → on, ns/check | Added | Relative |
| --- | --- | --- | --- |
| Serial | 43.05 → 56.99 | 13.94 ns | 32.4% |
| Snapshot | 35.12 → 49.16 | 14.05 ns | 40.0% |
| Batch, including its actual allocations | 92.43 → 111.97 | 19.54 ns | 21.1% |
| Four workers, disjoint copies, aggregate wall throughput | 31.19 → 31.22 | 0.04 ns | 0.12% |

Off-run reversal drift was at most 0.94%; the parallel difference was smaller
than its 0.37% drift. Report snapshot/selection/field formatting to a sink took
11.7–19.0 µs for 64 retained records/top 12 rows. This excludes disk I/O and does
not measure an 8192-record report, cold registration, shared-record contention,
patched-off versus unpatched cost, gameplay FPS or release-build overhead. Those
earlier figures are not a measurement of the current release or a performance fix.

A separate native Series X diagnostic run on `84bd61e2` emitted 13 reports with
`VICTORY_PROCESS_MEMORY=0`. Its last report retained 7,191 registered lifetimes,
including 1,278 retired ones, with no untracked lifetimes, saturated records or
batch-observation overflow in the reported snapshots. At roughly 6,000–7,000
records, report elapsed time was about 0.7–0.99 ms. This includes the actual log
sink and does not measure all event-hook overhead or an 8,192-record book.

The selected rows exposed both clean-check work and positive updates: one 1 MiB
window had 5,195 checks, 4,566 clean results and 1.77 MB reported by 629 updates;
one 174 MiB non-window lifetime had 28,695 checks and 8.89 GB reported by 14,612
updates. These repeated results are selected top-12 interval **lower bounds**,
not whole-renderer totals or physical traffic. They direct further profiling;
they establish neither ownership nor an optimization or FPS improvement. That
run stopped at its existing 6 GiB system-commit headroom guard. The current
source's GPU fixture passed fresh off/on/off full-byte checks separately; the
warm-check timing table above belongs to the earlier, different binary.
