# Kasheeda's patches to craft-libs

This tree is the pinned craft-libs rev `77ade517ecb2a6ad86feb2f9983a098ad5738fc6`, copied in so
Kasheeda can draw its tool rail as the approved comp. Only the crates the app builds are here (76),
and their tests, benches, examples and docs are stripped; fixtures that `include_bytes!` reads stay.

## Every change Kasheeda makes lives in one file

`crates/ui-panels/src/rails/kasheeda.rs` holds the rail's comp values and the drawing that differs
from upstream. The patched upstream files only call into it, each call marked `KASHEEDA:`, so
`grep -rn KASHEEDA crates` lists every touched line.

| Upstream file | What the patch does |
| --- | --- |
| (filled in as the Phase 1 changes land) | |

## Reverting to stock craft-libs

1. `git rm -r vendor/craft-libs` and drop the `exclude` line from the root `Cargo.toml`.
2. Delete the `[patch."https://github.com/storytold/craft-libs"]` section from the root `Cargo.toml`.
3. `cargo update -p craft-ui-panels` (and any other patched crate) to re-resolve from git.
