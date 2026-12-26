# Interaction baseline, before any of the parity work

Measured on the CI runner by `app::tests::interaction_frame_times`, run 51168614287 at 434252d,
22 Dec 2026. The test builds a document of 5,000 paths, selects 200 of them, draws the whole app
in a 1440×900 fixture, and times every frame: 60 frames of scrolling with the wheel, then 60
frames that each move the selection by half a point and draw.

These are the numbers everything after this is measured against. They come from a shared runner,
so they are worth comparing only with numbers from the same runner, the same file and the same
test; they are not a promise about any person's machine.

| | p50 | p95 | 60 fps would be |
| --- | --- | --- | --- |
| scroll, one frame | 38.14 ms | 41.28 ms | 16.6 ms |
| move the 200-object selection, one frame | 121.36 ms | 131.88 ms | 16.6 ms |

Read plainly: scrolling this document draws at about 26 frames a second, and dragging a selection
of 200 objects at about 8. Both are far from smooth, and the drag is seven times off the frame
budget. Whatever else the parity work changes, these two numbers are what "أسرع وأنعم" has to
move, and they are the first thing to attack rather than the last.

The log line, verbatim, from `shot-app.log` on the `shots` branch:

    interaction: 5000 paths, 200 selected, 1440x900
    scroll frame ms: p50 38.14 p95 41.28
    move+frame ms: p50 121.36 p95 131.88

The suite around it: `test result: ok. 21 passed; 0 failed` for the `app::` tests.

## The first split: where the drag's milliseconds go

Run 51199469297 at 539ca50, the same test, now in its own CI step and alone on the runner rather
than beside the screenshot suites. `shot-interaction.log` on the `shots` branch, verbatim:

    interaction: 5000 paths, 200 selected, 1440x900
    scroll frame ms: p50 50.78 p95 63.84
    move+frame ms: p50 146.46 p95 149.13
      the move alone ms: p50 5.12 p95 5.38
      an unchanged frame ms: p50 53.81 p95 55.87

What these say:

- **The command is not the problem.** `object.move` over 200 objects costs 5 ms; the frame after
  it costs 141. Whatever "أسرع وأنعم" needs, it is not a faster move command.
- **A frame of this document costs about 54 ms even when nothing changed.** No edit, no scroll, no
  new pixels: 53.81 ms a frame. Whatever that is, it is paid on every frame of every interaction,
  and it is more than three times the 16.6 ms budget on its own.
- **A move adds about 87 ms on top of that frame.** 146.46 − 53.81 − 5.12 ≈ 87. That is the part
  the move's own frame costs beyond an idle one: measuring what changed, and drawing it again.

The same run also says the **scroll row above is not a scroll**. Its frames carried a wheel event
but no pointer position, and a wheel reaches the canvas only under the pointer, so those frames
measured an idle frame: 50.78 against 53.81 for the idle frames measured on purpose. The 38.14 ms
row at the top of this file was measured the same way and should be read as an idle frame too, not
as scrolling. The harness now moves the pointer onto the canvas first and prints whether the view
actually moved.

The two runs are also not comparable with each other: the same idle-frame measurement came out at
38.14 ms beside the screenshot suites and 50.78 ms alone, so only numbers from the same step
configuration belong in the same comparison. From here on, the isolated step is the one that
counts, and 539ca50 is its "before".

## The split: run 51214870219 at 5f9cd5d

The same test, now with the wheel reaching the canvas (the view moved from centre y 396 to
3080.75) and with the canvas's own real times printed beside the frame's. `shot-interaction.log`:

    interaction: 5000 paths, 200 selected, 1440x900
    scroll frame ms: p50 34.17 p95 39.54
    move+frame ms: p50 88.24 p95 97.95
      the move alone ms: p50 3.36 p95 3.67
      an unchanged frame ms: p50 38.72 p95 43.24
      scroll: measuring the edit 0.00 ms a frame (0 of 60), drawing 4.33 ms a frame (60 of 60)
      move: measuring the edit 2.09 ms a frame (60 of 60), drawing 0.11 ms a frame (60 of 60)
      unchanged: measuring the edit 0.00 ms a frame (0 of 60), drawing 0.00 ms a frame (0 of 60)

What these say:

- **The canvas is not what a dragged frame pays for.** Measuring the change costs 2.09 ms a frame
  and drawing it 0.11 ms, against a frame of 88.24. Even a scroll frame draws in 4.33 ms.
- **An idle frame costs 38.72 ms with no canvas work at all.** That is the interface around the
  canvas, paid on every frame of every interaction.
- **A move frame is 88.24 − 38.72 ≈ 50 ms dearer than an idle one, and only about 2.2 ms of that
  is the canvas.** The command is 3.36 ms. The other ~45 ms is the rest of the interface reacting
  to the document having changed — the panels, which are the parts that read the document.

So the next number to get is which panel. `c0189f9` times every panel's body by id in unit tests
and the harness prints the dearest six for each phase.

**These are unoptimized-build numbers.** The CI sets `CARGO_PROFILE_TEST_OPT_LEVEL: 0`, while the
shipped build is `opt-level = "s"` with fat LTO: they are worth comparing with each other, before
and after, and not worth reading as what a person sees.

## The floating cards, and the objects beside the selection

Run `51374558427` @ `ea764c4`, same harness, same document. A drag frame p50 62.93, an idle frame
p50 46.58: the drag's own work is 16.35 ms, against 44.78 ms in the run before it (`51340044814` @
`d4e73d3`: drag 106.50, idle 61.72). The comparison is drag minus idle inside each run, because two
runs on different runners are not comparable.

The harness prints its parts as a **mean** over the phase's frames, and the drag phase includes the
release frame, which is slower than the rest: read the parts against each other, never as a
breakdown of the p50.

A drag frame's parts: `«dock»` 67.37, and inside it `«canvas»` 55.54, `«canvas show»` 54.58,
`«canvas after»` 29.57, `«canvas widget»` 24.55. `«floating cards»` 29.55 (`«bottom cards»` 14.98,
`«properties card»` 14.55, of it `«properties body»` 13.71). `«tool host»` 8.44, `«picture»` 7.80.
The same document, unchanged: `«dock»` 42.20, `«canvas»` 32.61, `«floating cards»` 14.67,
`«canvas widget»` 17.13, `«tool host»` 7.96.

Two things these say:

- **The dock holds the canvas.** The canvas area is drawn from inside the dock's pass, so the two
  numbers are not two costs. The dock's own part, the panel bodies and the rails, is 11.83 of a drag
  frame and 9.59 of an idle one.
- **The cards are the drag.** 29.55 against 14.67 unchanged is +14.9, and the whole difference
  between a drag frame and an idle one is 16.35. Before `ea764c4` the same pair was 64.02 against
  18.95, +45: the card asked for the bounds of the objects beside the selection on every pass, and
  `neighbour_bounds` was cached on the document's revision, which a drag moves on every frame, so
  every frame re-measured up to sixty-four objects. While a tool is in an interaction the boxes now
  wait for the frame that ends it, as the content bounds already did.

### Properties was drawn twice a frame

The dock's front tab was Properties, and the card beside the selection draws the same panel body:
5.87 + 6.50 of an idle frame, twice for the same panel. `c5d9cae` fronts the column on Layers
(`default_workspace`), which is what the comp shows: Properties is the card, and the tab stays in
the column a click away for the document settings the card has no room for.

Still above budget: the drag frame is 62.93 against 16.6. These are unoptimized-build numbers; the
application's own readout, in the shipped build, said `ui 18.6 ms` in the same shot.
