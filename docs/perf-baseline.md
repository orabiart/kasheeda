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
