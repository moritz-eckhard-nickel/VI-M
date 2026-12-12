# VI-M

**VI-M** is a personal fork of **[LarpCity (`larp`)](https://github.com/larpcity/larp)**, the
compatibility layer that runs an Xbox Series title natively on Windows from files the user supplies.
It is tuned for one machine (RTX 3060, mouse and keyboard, FSR) and built for smooth frame pacing
first and picture quality second.

**This repository contains no game files, code or assets.** You need your own copy of the game.
VI-M is not affiliated with or endorsed by the game's developer or publisher, and it is not an
official LarpCity release.

Current version: **VI-M 50.2** (tag `vim-50.2`), level with larp `main` at 85c5af108 (0 commits behind)
([notes](docs/moritz/VI-M-50.md)).

---

## What VI-M adds on top of larp

- **larp main plus hand-picked larp PRs.** Every round takes new larp PRs and main commits that
  apply cleanly and break nothing, mostly CPU, frame-pacing and stability fixes. Each version lists
  what it took and what it left out, and why, in [`docs/moritz/VI-M-NN.md`](docs/moritz/).
- **Pieces from VIctory-NVIDIA-M**, rebuilt on larp's code (not copied): see
  [`docs/moritz/VI-M.md`](docs/moritz/VI-M.md).
- **6 deferred record workers** by default (`LARP_DEFER_RECORD=worker`): draw recording runs on
  worker threads.
- **Mouse and keyboard:** a `controls.ini` laid out like a PC action game, Esc frees the mouse,
  drawn key prompts (including Space), and **Q/E stick puzzles**: hold Q or E and move the mouse to
  drag the left or right stick (`LARP_QE_STICKS=1`, on by default since VI-M 27).
- **Texture streaming:** full mip levels for UI, loading screens and people; filled levels first.
- **Own starters and package:** [`tools/moritz/vim-paket/`](tools/moritz/vim-paket/) builds the play
  folder (`paket.ps1`), with one starter per version so older builds stay one click away.

Experiments that are not in the main line yet live on their own tags (for example `vim-29exp1`,
`vim-29exp2`, `vim-29exp2.1`, `vim-33exp1`), each with notes in `docs/moritz/`.

## Versions

| Tag | What |
|---|---|
| `vim-50.2` | the NVIDIA driver's background shader compiles are off by default: likely cause of crashes in `nvwgf2umx.dll` (needs Windows' developer mode; `LARP_D3D12_BACKGROUND=on` brings them back) |
| `vim-50.1` | the interface fits the width of a 16:10 monitor (nothing cut off at the sides); each version brings its own replacement shaders |
| `vim-50` | larp main merged whole, up to 85c5af108 (327 commits; shader rebuild); a 16:10 monitor always runs at its own size (1680x1050, 1920x1200); list workers woken per batch and run above normal (after larp #6004); static RT levels built to trace fast (#5498); decoded zlib kept in the streaming store (#3629); released textures' views go at once (after #4831, without its deadlock); #3700, #6123, #6124, #5018 |
| `vim-49-test1` | test build: with `LARP_RT=off` a stand-in for the indirect light, reflections and room air (DarlingLucia v2.4.3, larp #3083, #4576); guards against NVIDIA driver crashes (larp #2438, #5497 off on NVIDIA, a minidump on a crash); larp main merged up to 82aecdd6a (shader and pipeline rebuild) |
| `vim-48` | larp main merged up to 6827bce9a (19 commits, shader fixes: ~1 h rebuild) and PR #6026; water halo fix from vodka 79a6612; RT prebuild-size cache and mouse-wheel scope zoom from DarlingLucia; mouse swipe blend and EcoQoS off from Delusion; game language `LARP_GAME_LANGUAGE` (de-DE in VI-M's launcher) |
| `vim-48exp1` | vim-48 + title thread priority cap on <=12 threads (vodka a89d025, MiniXS #501) + lock-free title memory reads (Revive 26093dd, #58, Szabolcs05) |
| `vim-48exp2` | vim-48 + native 1680x1050 and 1920x1200 output through the ultrawide path |
| `vim-47` | larp main merged up to 3bd694ac6 (47 commits, incl. 10 shader fixes: one ~1 h shader rebuild); from vodka #440, #435 (descriptor and heapfeed hot paths, Mae McConigly) and #432's stress test |
| `vim-46.2` | Q/E single-stick drag starts only after a deliberate mouse pull (holding Q to drink walked sideways) |
| `vim-46.1` | right-stick prompt icons show the mouse again, not larp's new I/J/K/L keys (trunk break-in showed J) |
| `vim-46` | **larp main merged** (de4ae5b48, 660 commits): VI-M is level with upstream larp again; VI-M's own pieces kept (Q/E sticks, Esc pause, deferred record workers, raw mouse thread, hitchcpu, mods, playtime). Shader cache rebuilds once |
| `vim-45` | larp main to de4ae5b48: reused title-memory walk buffers (#3091), frame line copy time in ns (#4909), radar viewport follows the screen-edge layout (#4681), guards #4927, #3557, #2232, localized startup reasons (#5878), caps probe tool (#3037) |
| `vim-44` | larp main to 77482fb12: lock-free per-thread cache for the added recording threads (#2697), session and total playtime in F10 (#3649), F9 VRAM target (#2220), frame generation counts only accepted presents (#5120), stall stacks at the first report (#5891), warm-start log line (#2993), #5126, #5894 |
| `vim-43` | larp #5409 (batched region checks of table constant fills, larp's form of VI-M's batching), #2783 (window erased black at start), #4215 (F10 Controls default hint), PRs #5876, #5872 |
| `vim-42` | larp main to 3e9fdb0dd: fewer CPU allocations (#3004, #3010, #3756), SLFG frees evicted inputs (#4409), the title's last two static samplers (#3431), RT meshlet bounds and NaN guards (#2004), Through layout checks (#1998); env switch parsing PRs #5847, #5852, #5856, #5861, #5862, #5863 |
| `vim-41` | larp #1274 (padded numeric env values are read), #5840 (volumetrics_quality locale messages) |
| `vim-40` | larp release v1.3.1 (#5804): FOV rows, vignette / film grain / lens flare switches, opt-in weather fix, Tab + Q item wheel at the wheel, alias pool priority (#4650, #4585), no double shader compiles (#4434); VI-M rows and rules kept |
| `vim-39` | larp #4359 (title DLL imports stay inside the title folder), #2265 (crash handler path clamp), #3303 (warn on unparsable LARP_LOG) |
| `vim-38` | larp #3364 by hand (every KB/M press, click and wheel notch reaches the title through hitches; VI-M's stuck-button guard kept), #5722, #3608 |
| `vim-37` | opt-in raw-input thread for the mouse (`LARP_MOUSE_RAW_THREAD=1`, used by `VI-M-37exp1-starten.cmd`), ported from skuza-oss/vodka 79a6612; otherwise as vim-36 |
| `vim-36` | 10 more upstream merges: #1025 (finals refresh without O(H x F) retain and hot-path allocations), #4011 (barriers keep depth twins and owned textures alive), #3372 (bounded card waits), #3328, #4380 and small fixes |
| `vim-35` | ~40 single upstream merges from larp's GitHub sync: #4283 (an older frame's thread takes none of a newer frame's pipeline wait budget), #1893, #3669, #2670, #4257, #716, #2911 and stability fixes; no shader-translator changes |
| `vim-34` | larp #5712; #5706 opt-in submit-ahead worker (`LARP_SUBMIT_AHEAD=1`, used by the 34exp1 starter) |
| `vim-33` | larp #5646 (lock-free card_dirty, zero-alloc write-watch scans), #5681, #5676; first pieces from vodka: VB/IB re-set dedup, per-thread draw counters, inline counter fast paths |
| `vim-33exp1` | experiment: reuse a buffer view's slot within a list (from vodka) |
| `vim-32` | larp #5635, #5648, #5663 (TLS part) |
| `vim-31` | larp #3345 + #5548 (better crash reports), #5567, #5576, #5584, #5591, #5594, #5614 (F10 shows launcher overrides), #5632 |
| `vim-30` | larp #5524 (weapon wheel buttons while driving), #5573 (per-thread command allocator pools), #5538, #5522, #5507, #5543, #5556, #5557, #5561 |
| `vim-29` | larp #5470, #5488, #5469, #5473, #5480, #5484, #5490 |
| `vim-28` | larp #5461 (a DirectStorage read keeps its file alive until it ran), #5466 (read-lock unlock leaves a write lock alone) |
| `vim-27` | Q/E stick puzzles on by default |
| `vim-1` ... `vim-26` | see [`docs/moritz/VI-M.md`](docs/moritz/VI-M.md) and the per-version notes |

The player-facing changelog (German) is
[`tools/moritz/vim-paket/README-VI-M.txt`](tools/moritz/vim-paket/README-VI-M.txt).

## Building

Requirements: Windows 10/11 x64, Rust (`stable`), Visual Studio 2022 C++ Build Tools, the Windows
10/11 SDK (`dxc.exe`) and CMake.

```powershell
cargo test -p larp-gpu -p larp-hle -p larp-loader -p larp-game
cargo build --profile release-fat -p larp
```

`release-fat` is the fat-LTO profile every VI-M release is built with. The runtime pieces that are
not in this repository (Agility SDK, DLSS, FSR) are described in larp's
[Building from Source](docs/larp-README.md#building-from-source) section.

## Running

Put `larp.exe` into a LarpCity package's `Larp\bin\` folder, or build the VI-M play folder with
`tools/moritz/vim-paket/paket.ps1`, and start the game with `series-s.cmd`. All of larp's settings
and `LARP_*` switches work as documented in [`docs/environment-variables.md`](docs/environment-variables.md).

## Deutsch, kurz

VI-M ist Moritz' eigener larp-Fork fuer seinen PC (RTX 3060, Maus und Tastatur, FSR): larp plus
ausgewaehlte larp-PRs, Stuecke aus VIctory-NVIDIA-M und eigene Aenderungen. Ziel: zuerst
gleichmaessige Bilder, dann Bildqualitaet. Die Notizen zu jeder Version stehen in `docs/moritz/`.

## Credits and license

VI-M stands on the work of everyone behind **LarpCity**, **CNF's original `larp`**,
**[VIctory](https://github.com/Marvisak/VIctory)**, **Darner** and **XCL**. The full credits are in
larp's README, kept at [`docs/larp-README.md`](docs/larp-README.md#credits-contributors--license).

Since VI-M 33, VI-M also ports CPU and input work (VI-M 37: the raw-input mouse thread) from **[vodka](https://github.com/skuza-oss/vodka)** by
**skuza-oss** (GPL-3.0). Every ported piece names its vodka commit in the VI-M commit message and in
[`docs/moritz/VI-M-NN.md`](docs/moritz/).

Since VI-M 48, pieces also come from **[DarlingLucia](https://github.com/Praisser/DarlingLucia)** (Praisser),
**[Delusion](https://github.com/DelusionalWizard/Delusion)** (DelusionalWizard, with LarpCeption's work),
**[Revive](https://github.com/VictoryX-dev/Revive)** (VictoryX-dev, Szabolcs05); reviewed but not taken:
**[kestrel-next](https://github.com/niansi12580/kestrel-next)** and **[victory-rx580](https://github.com/bymsec/victory-rx580)**.
Each ported piece names its source commit and author in the commit message and in `docs/moritz/VI-M-NN.md`.

The light with ray tracing off (VI-M 49) is **Praisser**'s from DarlingLucia v2.4.3, which carries work of
**beloooo** (VIctory-Belobug-AMD), **lobomfz** (VIctory-xmem #186), **ReTerryDavis** (ReVIctory), **HUAXIANs**
(VIctory-RTX) and **avatarmanz** (VIctory-7900XTX), with pieces of **Dan** (larp #3083, #3084) and **iguessrob**
(larp #4576). The frame generation lifetime fixes are **RedactedMule**'s (larp #2438).

VI-M 50 carries work of **yahiake** and **Psy4Jok3r** (larp #6004, #3751), **larp-local** (#5498), **Pop993** (#3700),
**Logan** (#6123, #6124), **stpwin** (#5018), **byburak3525** and **Altroo** (#3629), **ZorionTen** (#4831), and an idea of
**larpneo** (aa60a1f).

Licensed under **GPL-3.0-or-later**. See [LICENSE](LICENSE).
