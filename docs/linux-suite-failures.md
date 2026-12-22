# The tests that fail only on the Linux runners

Sixteen tests pass on the machine they were written on and fail on the Linux runner. Nine are
fixed and proven by a run; seven are left. `.github/known-linux-failures.txt` lists the seven, and
the run's "No new failures" step compares the two suites against it.

Each entry below carries the exact message the last run printed, because the message is the
diagnosis: a failure that names the rects or the fields it saw can be worked from a log, and one
that says "assertion failed" cannot.

## Fixed and proven

| Test | Fix | Proven by |
| --- | --- | --- |
| `panels::transform::tests::properties_panel_single_rectangle_corner_kind_applies_only_when_chosen` | the corner kind applies on commit, not on highlight (1b6aca3) | run 51025319418 at 131db39 |
| `panels::transform::tests::transform_panel_single_rectangle_corner_kind_applies_only_when_chosen` | the corner select stands on its own line under its radius field (131db39) | run 51025319418 at 131db39 |
| `panels::appearance::tests::the_narrowest_group_shows_the_stroke_and_fill_labels_whole` | the Appearance panel keeps 264 pt (212eea5, `APPEARANCE_MIN_WIDTH`) | run 51032846628 at c6d92c5 |
| `panels::gradient::tests::the_gradient_rows_wrap_in_a_narrow_panel` | the panel keeps its width and the rows wrap inside it | run 51059964426 at 7fbafcf |
| `panels::image_trace::tests::*advanced*` | the Advanced section scrolls | run 51059964426 at 7fbafcf |
| `panels::composite_fonts::tests::*vertical scale*` | the scale is read in the field's own units | run 51059964426 at 7fbafcf |
| `dialogs::new_document::tests::*labels above fields*` | the labels sit above their fields at this width | run 51059964426 at 7fbafcf |
| `dialogs::new_document::tests::*four columns*` | four preset cards fit the row | run 51059964426 at 7fbafcf |
| `dialogs::save_options::tests::save_a_copy_and_template_suggest_their_names` | the test holds the formats offered, not one platform's extension list (e915fd5) | run 51102651485 at 292a654 |

## Left: seven

The messages are from run 51102651485 at 292a654 (panels 1549 passed / 1 failed, dialogs 1575
passed / 6 failed). Where a later commit added a sharper message or a fix, it is named.

### `panels::gradient::tests::the_gradient_rows_stay_on_one_line_in_a_wide_panel`

    the thumbnail [[532.0 196.0] - [562.0 226.0]] is not level with the type buttons
    [[572.2 232.0] - [618.2 262.0]]; Type: stands at [[532.0 239.0] - [566.2 255.0]] and
    Edit Gradient at [[532.0 268.0] - [628.3 296.0]]

The header came out as three lines at 400 pt: the thumbnail alone, then Type: with the buttons
beside it, then Edit Gradient. The panel took its "beside" branch (the old threshold was 350 pt)
and the grid wrapped the second cell onto a line of its own.

Fixed in 750c4c7, unverified: the header now measures the grid it is about to draw
(`Proposal::Ideal`, the size its content wants) and stacks when the panel is narrower than that.
`HEADER_BESIDE_MIN` is gone. The test holds the beside form at 400, 520 and 700 pt.

### `dialogs::bullets_numbering::tests::a_highlighted_alignment_applies_only_once_it_is_chosen`

    the press opens the alignment list; the frame names [] of its entries

That message was useless: the old filter looked for entry names in a frame where the field
carries Left as its value, not as a name. 251be14 replaced it with a check that the frame names
"Right", which exists only while the list is open, and prints every name when it fails.

If "Right" is still absent the press is not opening the Select's list inside that dialog, which
is a product defect and not a test assumption.

### `dialogs::new_document::tests::canceled_new_document_preview_preserves_preset`

    New Document is not open; the app says "" and has 0 documents

The path is `canceled_detail_choice("Preview Mode")`: click Advanced Options, click the Preview
Mode combo, press End, then Escape. The Escape closes the dialog where the test expects it to
close only the list. The same shape of Escape works in the export dialog
(`dialogs::screen_formats::tests::cancelled_format_choices_preserve_the_complete_row_and_preset`
passes), so the difference is either that this combo's list never opens or that the dialog takes
the Escape as well. 6e47b38 guessed the close landed late and was wrong about this test: it fixed
the numeric path, which passes.

Next: assert that the list is open before the Escape (name an entry that the closed field cannot
show), then the message says which of the two it is.

### `dialogs::new_document::tests::new_document_choice_enter_commits_before_create`

    assertion `left == right` failed: one Advanced Options to click, found 3

The frame names the header three times (row, caption, toggle) and all three open it. 724388c
drops the count and keeps the check that the dialog is still open after the click. What the test
actually asks, whether the Escape after a choice closes only the list, is still unanswered.

### `dialogs::screen_formats::tests::a_new_preset_name_can_be_saved_by_a_direct_click_without_tab`

    typing a name enables Save before the field loses focus

80eb0e6 made the row read the field's `value_text` as well as its events; the test still fails,
so the typed name is not reaching the row at all. 63c3a6a prints what the Name: field itself
shows beside what the dialog's map holds, which separates "the typing missed the field" from
"the row stopped reading it".

### `dialogs::screen_formats::tests::cancelled_scale_suffix_and_preset_name_typing_keep_the_opening_values`

    assertion `left == right` failed
      left: String("Original")
     right: "Changed"

The same Name: field: the typed name never lands, so the map keeps the value the test set. The
same print covers it.

### `dialogs::text_import::tests::refused_text_import_does_not_change_the_next_files_options`

    assertion `left == right` failed: actual toggle: the Replace box stands at
    [[372.6 403.0] - [390.6 433.0]] in the dialog [[198.0 25.0] - [602.0 475.0]]
      left: Bool(false)
     right: true

The click is aimed at a box inside the dialog and the toggle still does not change. 63c3a6a
prints every field after the click, so a toggle that landed on another key or on nothing says
which.

## The runner

The ui workflow's build job has been killed by the runner mid-build repeatedly on 2026-12-22:
51069170667 at 70 minutes, 51088244725 at 63, 51102651485 at 50 (after its logs had published at
37), 51125755268 at 66 with no logs at all. A killed job saves no cache, so the next build starts
cold and takes longer still.

When a run reaches its suite steps, the two logs are published to the `shots` branch (git fetch
origin shots) before the "No new failures" step, so a run that dies later still leaves evidence.
Read `shot-panels.log` and `shot-dialogs.log` from that branch for the commit in question.
