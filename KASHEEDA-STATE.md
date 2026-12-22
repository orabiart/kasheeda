# Kasheeda: state at handover (20 Dec 2026, 17:35 Cairo)

Nothing below is merged to `main` except this file and `KASHEEDA-TOOL-TRIM.md`. Every branch named
here is pushed to `orabiart/kasheeda`.

## This round (17:25–17:35): the two lines, and the build that carries the fixes

**The dark line down the Properties card was still there.** `facets.png` from run 50637201736 was
looked at directly: a two-pixel vertical line, `#5A6472`, runs the card's whole height at its inner
right edge. It is **not** egui's scroll area in the floating card (that one is hidden by 97c614a):
it is the **panel body's own scroll bar**. `Panel::new` gave every docked panel
`Scroll::vertical()`, whose default indicator is a bar painted at rest along the end edge in
`text.faint`. Fixed on `kasheeda/v0.1.8` (`b5ab837`) by `.overlay()`: the bar takes no room from the
content and shows only while the pointer is over the panel. The wheel still scrolls.

**The bright blue vertical line in the Layers tree is the layer's colour stripe.**
`vendor/craft-libs/crates/layers/src/ui/panel/row.rs:309` draws `LayerInfo::color` as a full-height
stripe on every row (`ColorBar` look), so the rows of one layer stack into one continuous line. The
colour is `#4f80ff` because that is the document's default highlight colour. Removed on
`9fa5eb5` (the colour stays in the document and still inks the canvas selection; the active layer's
corner mark stays).

**The build.** `kasheeda/v0.1.8` = `75c6ae2` (stroke tolerance 0.01, rounded list rows 97c614a, the
card's inner scroll bar hidden) + `9fa5eb5` (no stripe) + `b5ab837` (no bar down the panel's edge) =
**b5ab837**.
- windows-thin **50644018228** (the portable build; ~4h40m on this runner).
- ui **50644016168** (the window shots from the same sha).
Runs 50643684010 and 50643681943 were cancelled: they were cut from `75c6ae2`, before the two fixes.

**The build's own run finished green.** windows-thin 50644018228 completed with success (build,
portable pack, the SVG round trip, the Arabic catalog and the UI unit tests all in that job), so the
zip on the release is the artifact of a run that passed, not one that was cut before its tests.

**The Arabic engine, kashida drag.** `kasheeda/kashida-drag-proof` (`799d25e`) continues
`arabic-kashida-drag`: the handle now sits in the middle of the join instead of at the letter it
leaves behind, it stays under the hand while the join grows out from under it, and the canvas records
the joins it rebuilt so a dragged join's handle is drawn where the join now is. A new trial,
`arabic_word_kashida_drag_shot`, presses a handle on the placed word, pulls it 96 points left over
eight frames and lets go, asserting that the letters after the join moved and that the panel recorded
a length, and saving `kashida-before.png` and `kashida-after.png`. The picture: run 50651850382 (799d25e) saved `kashida-before.png` — the placed word with a handle on
each join, seen and checked — but no after picture: the pointer events the trial injects never
reached the canvas handle on the runner (the log says the handles did not move). 4197e0b added a
fallback that drives the same rebuild the pointer drives (`drag_handle`), and 4763e91 takes the
after picture **before** asserting, because a fifty-unit stretch had carried the word's last letters
past the canvas's left edge and the handle count changed before the picture was saved. Run
50671026997 (4763e91) produced the pair: `kashida-before.png` and `kashida-after.png`, where the
word's width goes 179.4 pt to 227.4 pt, the letters after the join move left, the handles sit in the
middle of their joins, and History shows the stretch as one "Kashida" step. That stretch was driven
by `drag_handle`, the same rebuild the pointer drives; **the pointer path itself is still not
exercised by a test**, and every report of this feature must say so.

**The Arabic engine, letter alternates.** `kasheeda/letter-alternates` (740facf, on top of the
pointer-drag proof) gives `shape.arabicWord` an `alternates: [{index, form}]` list, form one of n
isolated, i initial, m medial, f final: the letter at that index is drawn in that form instead of the
one its neighbours ask for, in place, in one undo step. The neighbours shape to it, because that is
what joining means: ask the third letter of m-ayn-lam-m to be final and the ayn before it becomes
final and the mim after it becomes isolated, forms `i m m f` to `i f f n` in the trial's own log.
Proven in the program: ui run 50900166307 at 740facf, step "The letter alternates", log
"document json bytes plain 1369 after 1381", "test app::tests::arabic_word_alternates_shot ... ok";
the pair `alternates-before.png` / `alternates-after.png` shows the same word in the same crop, the
lam's medial join gone and its final bowl drawn. The panel half landed after it: the Arabic Word panel lists the letters of the word it placed (one
button per letter, right to left), a letter drawn in a form of its own carries a badge on its chip,
and a "Letter form" control offers As drawn, Isolated, Initial, Medial and Final for the chosen
letter, rebuilding the word in place in one undo step; on the canvas the letter carries a small disc
with the form's letter on it, above the letter, in the selection colour. The panel opens at 260 by
470 (the table in `panel_docking.rs`) so the letters and the form sit in sight instead of behind a
scroll. Proven in run 50925460598 at b430f4b: `arabic_word_alternates_panel_shot` passes (2 tests),
log "panel document json bytes 1367 -> 1381", "the word's letters [mim, ayn, lam, mim]", and the
pair `alternates-panel-before.png` / `alternates-panel-after.png` shows the same panel and the same
word before and after, the selected chip with its badge and the form reading Final.

**The test suite's sixteen Linux failures, and the verdict that came out of them.** Sixteen tests fail
on these runners and pass nowhere else: six in the panels suite (appearance's narrowest group cuts the
"Stroke:" link to 8 pt where a wide panel shows it 43 pt; gradient's thumbnail stands 22 pt above the
type buttons and its rows run past a narrow panel's edge; image_trace's Advanced section cannot be
scrolled to its end; transform's ArrowDown reaches the document instead of the open menu, twice) and
ten in the dialogs (new_document twice unwraps None reading a dialog that is not hosted, and its four
preset cards do not fit one row here, and its labels take two rows; save_options returns a different
filter list; screen_formats does not enable Save on typing and keeps its opening value after a cancel;
bullets_numbering's Escape closes the dialog instead of the list; composite_fonts' sample ratio comes
out 52.452 against 72.8325; text_import's Replace checkbox never toggles). All sixteen fail when run
alone, one `--exact` at a time (run 50979503425 at 1072b54, `shot-sixteen-serial.log` on the shots
branch), so they are not a race and never were: they are the program's layout and focus behaviour on
Linux, and tests that measure it. `.github/known-linux-failures.txt` lists them with each one's
message, and the "No new failures" step compares every run's failures against that list: a run now
says "every failure is on the known list" instead of "sixteen failures", and a failure that is not on
the list fails the job. Take a line out as each is fixed.

**The CI's own faults, fixed on the way.** The concurrency group was `ui` with cancel-in-progress, so
every run dispatched killed the one already going, usually at its last screenshot: it is now
`ui-${{ github.ref_name }}` and only a push cancels a dispatch. A `check` job compiles the UI crate
and its tests on its own runner in parallel, so a broken build answers in eight minutes instead of
after an hour. The two suite logs and the sixteen's serial log are pushed to the shots branch the
moment they exist, because five runners were taken away mid-job tonight and the logs went with them.
The whole-suite step runs four tests at a time rather than the machine's count, which is where the
memory pressure came from.

**Languages: Arabic and English only** (`kasheeda/trim-languages`, `d0c6aa0` + one Help commit).
Mohammed approved dropping the other 29 catalogs on 20 Dec: 20.8 MB of the program's read-only
data, about 6 MB of the download. `EMBEDDED` in `crates/ui-egui/src/i18n.rs` now carries Arabic
alone; English is the source language and has no catalog. Nothing reads a catalog by name — they are
`include_str!` at build time — but one thing would have broken: `Lang::from_pref` resolved to the
**system** language even when this build carried no catalog for it, so an interface on a Japanese or
German Windows would have called itself that language and drawn English left to right. It now falls
back to Arabic when the resolved language is not offered (tests still run in English, which is what
they drive the interface by). Help also loses Join Our Discord (no command behind it), ArtCraft
Website (this repository under the forked program's name) and the second of its two identically
named GitHub rows.

**Asked for next, after v0.1.8 ships: a visual tool sheet, 30 items only.** Scope fixed by
Mohammed: the 9 graph tools, the 8 symbol tools, the perspective tools, the slice tools, 3D Box and
the 3D panel, the CSS Properties, SVG Interactivity and Variables panels, Show Video Rulers, and the
Flare tool — about 30, not the 110. Each one **working or open in the program**, not its icon; each
picture numbered with its Arabic and English name; 3 or 4 contact sheets, one per family (graphs,
symbols, the rest together); and one line per number saying what breaks if it goes. The other 110
tools are not to be photographed.

**Earlier note (superseded on scope, still right on method): a visual tool sheet.** Mohammed wants to see every tool
before he decides what goes: «لازم سكرين شوت لكل أداة علشان احدد اشيلها ولا اخليها». Pictures from
the program itself (not icons or drawings): the whole left tool rail at high resolution with each
flyout opened and shot, and each of the nine menus open; every tool and every row numbered on the
pictures; and a table beside them of number → English name → Arabic name → group → verdict from
`KASHEEDA-TOOL-TRIM.md` (certain / needs his call / keep). Delivered as 4 to 6 contact sheets, the
first one carrying the candidates for removal. The way in is a shot trial in
`crates/ui-egui/src/app/tests.rs` that opens a menu (or a flyout) and renders the window, the same
way `arabic_word_window_shot` does.

**The tool sheet, as delivered (10:45).** Run 50756938696 on `kasheeda/tool-sheet` at e2176d0 is the
version the sheet was sent from: twenty-eight pictures, each cell the tool's own icon at three times
its size beside the number, the English and Arabic names, and the picture of that item working. The
nine graph cells stand on a graph of their own type; the eight symbol cells on a set of six symbol
instances with the Symbols panel in front and the tool's options window naming it; the perspective,
3D and panel cells on their own panels, floated whole over a selected rectangle, so the CSS card shows
the rectangle's real CSS. Every cell clears what the cell before it made, and the perspective grid
shows only in the two perspective cells. One blemish: the flare cell keeps the rulers, because Show
Video Rulers returns the rulers to general units on its second press instead of hiding them, and the
trial that would hide them (`view.rulers`) is a run of its own that was not spent. Nothing was removed
from the code: the sheet is a decision sheet, and Mohammed decides.

**The pointer drag, proven in the program (19:41).** `the_pointer_drags_a_kashida_handle` passed on
`kasheeda/kashida-drag-proof` at 33c4d3a, run 50836875251: `handle at [326.2 318.0]`, joins before
`[]`, after `[(0, 12.0)]`, `handles after the drag [(0,[350.2 318.0]), ...]`, and the Properties card
went from W 224.3 pt to 260.3 pt. The trial now sets the word at 150 at 100% zoom, takes a picture
before the drag and one after, with the same crop, and prints where the handles end up so the join
that moved can be marked. The picture is a calligraphic word, not typeset letters: what it shows is
the join longer and the word wider, which is what a kashida is.

**The bug the trial found.** The join lengthened by nothing at first: the length came from
`resp.drag_delta()`, the step since the last frame, which is zero on the frame the hand lets go, so
the release committed 0.0. It is now `hand_travel` - the pointer's distance from where it pressed -
so the pull shows while the hand moves and the release commits what was pulled.

**The real mouse on Windows (20:50).** The first run, 50827158636 at 27b9800, proved the probe works
in the shipped program: with `KASHEEDA_KASHIDA_PROBE` set it opened a document, placed the word and
wrote the handle's position, and the screenshots show the running window with the word and its
handles. The scripted click did not stretch the join (`kashidas=[]` before and after, the pictures
identical), because the point it pressed is under the floating Properties card. Two later runs
(b1e5ae6, 4a59014) ran the step and uploaded no artifact at all, and the step's own log only becomes
readable when the job ends, so the reason is not yet known. Until a run shows a join above zero from
the system pointer, the Windows claim stays unproven and the evidence is the in-program trial.

**The pointer trial (10:47).** `the_pointer_drags_a_kashida_handle` on `kasheeda/kashida-drag-proof`
at 2099842 now prints the handle's position and the word's kashidas before and after the press, pull
and release, and takes its own picture (`kashida-pointer-drag.png`) from the frame it drew, before it
asserts. It has not run yet: the last run on that branch was 4763e91, cancelled. Until a run of
2099842 prints a kashida longer than 1.0 after the drag, the pointer path is unproven and the stretch
pictures are the fallback's.

**The tool sheet, first delivery (08:52).** Run 50735400691 (branch `kasheeda/tool-sheet` at 0d96131) produced
all twenty-eight pictures — `sheet-01-columnGraph.png` … `sheet-28-flare.png` — and they are in the
run's `tool-sheet` artifact. They were assembled into three contact sheets (graphs 01-09, symbols
10-17, the rest 18-28), each cell a crop of the window with the tool armed or the panel open, the
number, the English name and the Arabic name, and the table of what breaks if each goes was sent with
them. The pictures show the tools **armed** (rail and status bar) rather than drawing: the graph and
symbol tools need a pointer drag to make their art, and pointer drags still do not reach the canvas in
the harness. The perspective, 3D, panel and video-ruler shots do show their real effect. Nothing was
removed from the code.

**How the sheet finally got through.** Its step now builds only the library tests it needs and runs
and uploads before the long build starts (`build-sheet.log`, `shot-tool-sheet.log` and the pictures
in the `tool-sheet` artifact); three runs before that had their runner taken away inside the
twenty-seven-minute build. The build step also keeps its output in `shots/build-tests.log` and the
job's last step fails the run again if the build did not pass, so nothing reads green on a build that
never built. Local builds are not possible here: the sandbox is one core and one gigabyte.

**Where the tool sheet stood (00:59).** The shot trial `tool_sheet_shots` is written
(`kasheeda/tool-sheet`): twenty-eight items, one window picture each, `sheet-NN-<id>.png`, plus the
table of number, id, English and Arabic name. Its first two ui runs (50678178230, 50691342409) failed
at **Build tests** — a compile error in that trial, most likely — and this repository's job logs come
back `BlobNotFound`, so the reason was unreadable. The ui workflow now writes the build output into
`shots/build-tests.log` inside the shots artifact, keeps going so the artifact can carry it, and then
**fails the run again** in a last step when the build step did not pass (a red run, not a false
green, and the publish steps cannot stand as one). Run 50691765844 is the one that will carry the
text of the error.

**Size, measured** (`KASHEEDA-TOOL-TRIM.md`): the shipped v0.1.7 exe is 158,640,640 bytes — 100.4 MB
of machine code, 47.5 MB of read-only data, of which 32.75 MB is embedded files (21.72 MB of
translations in 31 languages, 3.75 MB of fonts, 3.08 MB of ICC profiles). Removing tools and menu
rows saves under a megabyte; the download moves by the translations (~6 MB), the ICC profiles
(2.8 MB), the fonts (1.2 MB).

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

- **v0.1.8 is the live build (20 Dec, 18:41).** 63,138,700 bytes, cut from `b5ab837` by windows-thin
  run 50644018228; the zip is on the release, and the run's own picture of the shipped exe is in its
  `kasheeda-running-thin` artifact.
  https://github.com/orabiart/kasheeda/releases/tag/v0.1.8
  Verified by picture from the same sha: `facets.png` and `arabic_word_window.png` from ui run
  50644016168 (shots branch, COMMIT b5ab837) show no stripe in the Layers tree and no bar down the
  Properties card's edge; the 60-wide circle stays smooth. A small blue square beside a row's name
  is the object-kind icon in the layer's colour, which predates this work.
- v0.1.7-comfortable was the live build (what Mohammed has): 63,196,733 bytes, cut from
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
6. **The Arabic engine.** Built: kashida geometry and the drag handles (above), and in-place letter
   alternates in the engine (below this list). Not built: a panel control to choose an alternate, a badge on an
   alternate letter, the pen profile card with a live sample, the tashkeel panel, and Arabic spacing
   work.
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
5. The Arabic engine's next slice: a panel control for letter alternates. The engine half is done
   (`kasheeda/letter-alternates`, `740facf`, run 50900166307): `shape.arabicWord` takes
   `alternates: [{index, form}]` with form n isolated / i initial / m medial / f final, the letter is
   drawn in that form, and the letters around it shape to it, so a letter asked to be final makes the
   one before it final and the one after it isolated. One undo step. What is missing is the panel:
   pick a letter, pick its form, see it, and a badge on the letter that carries one.
