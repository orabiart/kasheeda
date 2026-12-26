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
| `crates/ui-panels/src/rails/kasheeda.rs` | The rail's own values: the 32 px button, 5 px padding, the 3.5 px corner mark at 0.4 opacity, and the two-column widths that make the comp's 78 px rail. New file. |
| `crates/ui-panels/src/rails/mod.rs` | Declares the module and reads the rail's widths from it. |
| `crates/ui-panels/src/rails/flyout.rs` | Draws the group's corner mark at the comp's 3.5 px and 0.4 opacity. |
| `crates/ui-panels/src/rails/tool.rs` | Reserves a place under the active tool's tile and paints the comp's `0 4px 10px rgba(255,92,51,.28)` shadow in it. |
| `crates/ui-panels/src/docking/targets.rs` | Sizes the docked rail as two 78 px columns, as the comp draws it. |
| `crates/ui-widgets/src/buttons/face.rs` | Adds `ActiveLook::SolidAccent`, the solid accent tile the active tool wears, and its strong ink. |
| `crates/ui-widgets/src/buttons/mod.rs` | Builds the rail's on look from the accent's solid fill and the strong ink, and the icon face's solid accent. |
| `crates/ui-widgets/src/choice/segmented.rs` | The rail's solid accent on look for the segmented control. |
| `crates/layers/src/ui/panel/drag.rs` | Lets an object's effects rows be dragged among themselves, not only a smart object's Smart Filter rows: `layer_drop` reports `LayerDrop::SubRows` for the `Effects` group too. |

## Reverting to stock craft-libs

1. `git rm -r vendor/craft-libs` and drop the `exclude` line from the root `Cargo.toml`.
2. Delete the `[patch."https://github.com/storytold/craft-libs"]` section from the root `Cargo.toml`.
3. `cargo update -p craft-ui-panels` (and any other patched crate) to re-resolve from git.
