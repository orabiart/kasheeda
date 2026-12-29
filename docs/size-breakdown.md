# What Kasheeda weighs

The per-crate breakdown is produced **once** and kept here, not on every push: it needs a second
full build with debug info, and the CI runner was taken away during that build every time it was
tried in the periodic workflow. The periodic workflow watches the total instead (`measure.yml`, the
binary's own size against the run before, a warning at +5%).

## How this was measured

| | |
|---|---|
| Binary | `kasheeda.exe`, the shipped Windows x64 portable build |
| Build | `kasheeda-0.2.2-windows-x64-df1e764.zip`, commit `df1e764`, 28 Dec 2026 |
| Size on disk | 133 978 624 bytes (133.98 MB) in the zip: 55 722 423 bytes (55.7 MB) compressed |
| Sections | `objdump -h kasheeda.exe` |
| Comparison | Line Vector 1.0.1 (Mac), the Mach-O inside its DMG, parsed with its own load commands |

## The sections

| Section | Bytes | Share | What it is |
|---|---:|---:|---|
| `.text` | 103 381 392 | 77.2% | the code |
| `.rdata` | 26 966 246 | 20.1% | read-only data: embedded assets, Unicode tables, strings |
| `.pdata` | 2 550 388 | 1.9% | one exception entry per function |
| `.reloc` | 546 572 | 0.4% | relocations |
| `.data` | 307 712 | 0.2% | writable data |
| `.rsrc` | 21 968 | 0.02% | Windows resources |

## What is embedded in it (measured from the tree)

| Item | Size | Note |
|---|---:|---|
| Fonts | 3.3 MB | eight whole faces: Inter ×3, SourceSans3 ×4, SourceSerif4, JetBrainsMono |
| Icons | 1.5 MB | SVGs |
| Arabic translation catalog | 0.93 MB | `crates/ui-egui/src/i18n/ar.tsv` |
| Cursors | 0.07 MB | |
| **Total** | **5.8 MB** | |

The other 29 translation catalogs (20.8 MB) were dropped on 20 Dec and are **not** in the binary
(`crates/ui-egui/src/i18n.rs`: `SHIPPED` carries Arabic only). `rustls`, `hyper` and `tokio` are not
in the binary either — the update check is gone.

## Why it is 14× Line Vector, and why that comparison is not like for like

Line Vector's whole executable is **9.5 MB** (`__TEXT` 8.7 MB). Its binary references `Metal`,
`AppKit`, `CoreText`, `CoreGraphics`, `QuartzCore`, `Foundation` and the Swift runtime: the drawing,
text shaping and font layers come from macOS itself.

Kasheeda on Windows has to ship those layers: `wgpu_core`, `naga`, `resvg`, `icu_provider` are all
present in the binary. That is the gap, and it is the platform's, not the code's. The honest
question is not "why are we not 9 MB" but "what is in our 134 MB that does not have to be".

## Per crate

**Not obtained from symbols. This section is an estimate from the dependency tree, and is labelled
as one.**

Four attempts, four ways to lose the runner before a table existed:

| Attempt | What happened |
|---|---|
| `measure.yml`, run 52543304867 | the weighing step came back green, every step after it was skipped — the runner was gone |
| `measure.yml`, run 52549914651 | same shape: step 8 green, steps 9-12 skipped, job failed |
| `size-once.yml`, run 52567104621 | `The runner has received a shutdown signal` / exit 143 after 48 minutes |
| `size-once.yml`, run 52578623502 (`line-tables-only`) | the build itself **finished in 10.35 s** off the cache, and the runner was shut down 49 minutes later anyway |

The fourth one says the time is not the build: with a warm cache the compile took ten seconds and
something else held the job until it was reclaimed. Whatever it is, a hosted runner does not give
this project a second full build with debug info.

### What the tree says (estimate, not symbols)

947 crates are in `Cargo.lock`. By family:

| Family | Crates | Estimated share of `.text` (103.4 MB) | Why |
|---|---:|---|---|
| `craft-*` — the framework the app is built on | 78 | the largest single block | it is the UI shell, docking, dialogs and the document plumbing the app drives |
| wgpu + naga — the graphics stack and the shader compiler | 13 | large | naga is a shader compiler and validator; wgpu carries three backends |
| ICU — Unicode data and segmentation | 20 | large, and mostly **data** in `.rdata`, not code | `icu_*_data` crates embed tables |
| resvg / usvg / tiny-skia / rustybuzz / fontdb | 26 | moderate | an SVG renderer and a text shaper shipped whole |
| egui and its paint stack | 10 | moderate | immediate-mode UI, redrawn every frame |
| image and codecs | 17 | small | format readers |
| `windows-*` bindings | 25 | small | generated FFI |
| serde / json | 8 | small | |
| everything else (761 crates) | 761 | the remainder | mostly small utilities, macros and platform shims |

The honest reading: the 103 MB is the price of the stack the app chose — a framework, a graphics
stack with its shader compiler, Unicode tables, an SVG renderer and a text shaper — not of any one
heavy dependency that could simply be dropped. The measured `.rdata` (27.0 MB) is consistent with
that: 5.8 MB of assets, and the rest mostly Unicode and framework tables.

To replace this section with real numbers, one of these has to happen:

- **a machine with room** — a self-hosted runner or a workstation, running the two commands above by
  hand, then pasting the table here with the run id or the machine;
- **a lighter build** — `debug = "line-tables-only"` was tried and did not save the runner, so the
  next thing to try is building only the crates of interest, or `cargo llvm-lines`-style output
  rather than a whole-program table.

Update this file when the dependency tree changes materially, not on every push.

## Where the time goes (measured, for the same build)

See `kasheeda-size-speed-diagnosis.md`. The short version: the per-call cost of an engine command
grows with the document — 0.021 ms at 100 objects, 0.106 ms at 1 000, 0.808 ms at 10 000, while the
same 10 000 in one grid command is 0.15 ms.
