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

**Not obtained yet, and a GitHub-hosted runner has not managed it.**

The command is:

```
CARGO_PROFILE_RELEASE_STRIP=none CARGO_PROFILE_RELEASE_DEBUG=1 \
  cargo bloat --release -p kasheeda --crates -n 40
```

Three attempts, three different ways to lose the runner before the table exists:

| Attempt | What happened |
|---|---|
| `measure.yml` job, run 52543304867 | the weighing step came back green and every step after it was skipped — the runner was gone |
| `measure.yml` job, run 52549914651 | same shape: step 8 green, steps 9-12 skipped, job failed |
| `size-once.yml`, run 52567104621 | the build ran 48 minutes and ended with `The runner has received a shutdown signal` / exit code 143 |

A second full build with debug info is simply more than a hosted runner gives this project. To get the
table, one of these has to change:

- **a lighter debug level** — `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only` (untried: less debug
  info, so less memory and disk, but a smaller table too);
- **a machine with more room** — a self-hosted runner or a workstation, running `size-once.yml`'s
  two commands by hand;
- **accept the section split above as the answer** and attribute the 103 MB of `.text` from the
  dependency tree instead of from symbols.

Update this file when the dependency tree changes materially, not on every push.

## Where the time goes (measured, for the same build)

See `kasheeda-size-speed-diagnosis.md`. The short version: the per-call cost of an engine command
grows with the document — 0.021 ms at 100 objects, 0.106 ms at 1 000, 0.808 ms at 10 000, while the
same 10 000 in one grid command is 0.15 ms.
