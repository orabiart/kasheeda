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
