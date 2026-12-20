# Kasheeda: state at handover (20 Dec 2026, 17:00 Cairo)

Nothing below is merged to `main` except this file. Every branch named here is pushed to
`orabiart/kasheeda`.

## Branches and what is on them

| Branch | Head | What it holds |
| --- | --- | --- |
| `main` | 30d8ebc | The app as it was before this run. No UI or engine work of this run is merged here. |
| `kasheeda/comfort-release` | 6840b29 | The release lineage. v0.1.5 and v0.1.7 were cut from this line. |
| `ui-ink-rows` | 7c0c802 | The ink selected row in Layers and History, and `view.propertiesCard` (Shift+P) in the shortcut map. v0.1.7 was cut from 319b1a6, two commits after this line's base. |
| `arabic-kashida` | 96403cc | Kashida geometry: `Kashida { after, length }` and `layout_word_kashidas` in `crates/brush/src/qalam.rs`, `kashidas` on `shape.arabicWord`, the Arabic Word panel's join and length fields, tests. |
| `arabic-kashida-drag` | e0796c7 | The kashida handles on the canvas: `crates/ui-egui/src/kasheeda_kashida.rs` draws a handle on every join, dragging left lengthens the join (clamp 0..60 units), the word rebuilds live through `shape.arabicWord { id }`, one undo step per drag. Also a new shot test `arabic_word_kashida_shot` that saves `kashida-handles.png`. **The picture has never been produced**: the ui run on this branch failed on the four tests that fail on Linux everywhere. |
| `ui-cards` | 8c8ce63 | The reference interface Mohammed sent, taken by its spirit: white panels and rail on a very light green-grey ground (#F1F5F2), 20-point corners, a barely-there shadow, light grey fields and pills, near-black ink #14171C, one deep primary orange #C2410C carrying white type (5.2:1). List rows are rounded chips (a patch in `vendor/craft-libs/crates/ui-widgets/src/list/row/show.rs`), the card body's scroll bar is hidden, card padding is 14, icon stroke is 0.048/0.052. Layout, RTL, the 28 tool groups and every function are untouched. |
| `ink/stroke-facets` | 75c6ae2 | `ui-cards` plus one number: the stroke outline's flattening tolerance in `crates/render/src/renderer/paint.rs` goes from `f.px * 0.25` to `f.px * 0.01`, so a thick stroke's mitres stop showing as facets. **Not verified by a picture.** |

## Releases

- **v0.1.7-comfortable is the live build** (what Mohammed has): 63,196,733 bytes, cut from
  319b1a6 on `ui-ink-rows`, windows-thin run 50558436936 finished green (the whole UI suite).
  https://github.com/orabiart/kasheeda/releases/tag/v0.1.7-comfortable
- v0.1.5-comfortable: 63,182,605 bytes from 6d38188.
  https://github.com/orabiart/kasheeda/releases/tag/v0.1.5-comfortable
- v0.1.6-comfortable was an earlier UI agent's release from 99cf920; v0.1.7 supersedes it.

## Open, in order of what Mohammed asked for

1. **Facets on a thick black stroke.** Cause, from his own picture and the code: the stroke band
   is built by cutting the path into straight chords and mitring at every cut
   (`crates/render/src/stroke.rs` -> `effects::stroke::line_outline` -> `kurbo::stroke(..., tol)`),
   at a tolerance of a quarter of a device pixel bucketed to a power of two. On a 60-wide stroke
   that is a corner every 35 to 50 pixels, which is what his picture measures. The path itself is a
   smooth curve (his blue spine is smooth).
   With `ink/stroke-facets` (tolerance `f.px * 0.01`) the shot test's circle stroked 60 wide is
   smooth at five times magnification (`facets.png` from run 50637201736, shots branch at 75c6ae2).
   There is no before picture of the same test at 0.25, so the pair still has to be taken: one build
   of `ui-cards` with the same test gives the before frame.
2. **The dark vertical line at the Properties card's edge** was egui's default scroll bar; it is
   hidden on `ui-cards`, and the card's edge is clean in `facets.png` (75c6ae2). List rows are
   rounded chips there too (the selected "Layer 1" row).
3. **The bright blue vertical line inside the Layers tree** is still there and its source is not
   found. It is #4f80ff, which is the document's `highlightColor` default, and it is not a scroll
   bar. Start from `crates/ui-egui/src/panels/layers/` and the framework's list/tree paint.
4. **Icons are still heavier than the reference's.** `stroke.icon` was lowered to 0.048 (0.052
   compact) but nobody has looked at a picture of that.
5. **The reference's soft green-lavender gradient background is not painted.** The canvas fills its
   pasteboard with one flat colour from the theme; a gradient needs the framework's pasteboard paint
   to take a gradient instead of a colour. About half a day including a verification build, on its
   own branch, with some risk to the canvas screenshot tests.
6. **The Arabic engine.** Built: kashida geometry and the drag handles (above). Not built: in-place
   letter alternates (pick an alternate for one letter, badge it), the pen profile card with a live
   sample, the tashkeel panel, and Arabic spacing work.
7. **Known kashida-drag limits** (honest list): only the word the panel placed last is editable; the
   handles use the placement the panel recorded, so they drift if the word is moved afterwards; a
   stretched join has no badge or marker.

## Builds that were running at handover

- 50625729458, ui, `ui-cards` 8c8ce63: **stuck** in "Build tests" for about two hours (the runner
  was pulled mid-build, the log is not retrievable). Cancelled by the dispatch below.
- 50637201736, ui, `ink/stroke-facets` 75c6ae2: finished with the build job failed (the four tests
  that fail on Linux), but its early shot step published `facets.png` on the `shots` branch at
  75c6ae2: the circle stroked 60 wide is smooth at five times magnification, and the window shows
  the rounded list rows and the clean card edge. `arabic_word_window.png` there carries the new UI
  language. The kashida handles picture is not on this branch.

Shots land on the `shots` branch; `COMMIT` there names the sha they were taken from.

## Next steps, in order

1. Look at `facets.png` from run 50637201736. If the 60-wide circle's edge is smooth, the tolerance
   fix is right and `ink/stroke-facets` is ready to go to Mohammed. If it is still faceted, lower
   the number further (0.003) and build again.
2. Take the same picture with the old tolerance (0.25) on one branch so the before and after pair
   exists, and send both.
3. Merge `ui-cards` into `ink/stroke-facets` once the facets question is settled, take one set of
   pictures of the whole window, the Layers card and the Properties card, and put them beside
   Mohammed's reference screenshot.
4. Find the blue line in the Layers tree.
5. Then the Arabic engine's next slice: in-place letter alternates.
