# The Pen tool: parity with Illustrator

Mohammed's request, in his words (Dec 14, 2026): «البن تول عايز خصائصها بالظبط من
اليستريتور وباختصاراتها» — the Pen tool's properties and its shortcuts, exactly
Illustrator's. This file is the contract for that: what Illustrator does, what
Kasheeda does today, and what is left. Every row is meant to be checkable, by a
test where the behaviour is mechanical and by his own hand where it is a feel.

Nothing here is a promise about Illustrator that I have not seen. Rows I have
only from memory of Illustrator are marked **(confirm on his machine)**: he runs
Illustrator on his own PC, so those get settled by him in one sitting rather
than by me guessing.

## The tool group

The pen group as the catalog declares it (`crates/tools/src/catalog.rs`):

| Tool | Key | Today |
| --- | --- | --- |
| Pen Tool | `P` | implemented, `crates/tools/src/pen.rs` |
| Add Anchor Point Tool | `+` | implemented as its own tool; the Pen also adds anchors with Auto Add/Delete on |
| Delete Anchor Point Tool | `-` | same, for deleting |
| Anchor Point Tool (convert) | `Shift+C` | implemented; the Pen lends it while Alt is held |
| Quick Pen Tool | `Alt+P` | implemented, `crates/tools/src/quickpen.rs` |
| Smart Pen Tool | none | implemented, `crates/tools/src/addons/smart_pen.rs` |
| Curvature Tool | `Shift+~` | implemented, separate group in the toolbar |

Illustrator's own letters are the same ones, which is why they are the letters
here: `P`, `+`, `-`, `Shift+C`, `Shift+~`. Quick Pen (`Alt+P`) and Smart Pen are
Kasheeda's own additions and have no Illustrator counterpart to match.

## The pointer and keyboard contract while drawing

Verified in `crates/tools/src/pen.rs` (module doc and the tool's `pointer`):

- **Click** adds a corner anchor.
- **Click-drag** adds a smooth anchor with symmetric handles.
- **Alt** during the drag breaks the handles: the incoming one stays where it was
  when Alt went down, only the outgoing one follows the pointer.
- **Space** held while dragging moves the anchor, handles and all.
- **Shift** constrains the new anchor to 45° steps.
- **Press on the first anchor** closes the path; the drag shapes the closing
  curve. A click leaves the closing segment straight (the anchor's incoming
  handle retracted, so it stays a corner).
- **Click the last anchor** retracts its outgoing handle, so the next segment
  leaves it as a corner; dragging from it pulls a new handle out.
- **Alt over a handle end, an anchor or a segment** of a selected path (the one
  being drawn too) works as the Anchor Point tool: dragging a handle moves it
  alone, clicking a smooth anchor makes it a corner, dragging an anchor pulls out
  symmetric handles, dragging a segment reshapes it.
- **Cmd** lends the selection tool used last for a drag, then the path goes on.
- **Enter / Esc**, or switching tools, ends the path.
- **Clicking an end of an open path** continues it; clicking the end of another
  open path while drawing joins the two into one.
- **Auto Add/Delete**: between paths, a click on a segment of a selected path adds
  an anchor there and a click on one of its anchors deletes it. Shift held, or
  General → Disable Auto Add/Delete, starts a new path instead.
- **The pointer badge** shows the new-path asterisk where a click starts a new
  path, and while drawing shows no badge except where a click would close the
  path, join another, or convert an anchor.
- **Snapping**: each anchor snaps to Smart Guides (anchors, centres and paths of
  the other art and of the path being drawn, lines through them, the construction
  guides through the last anchor); Shift slides along the 45° step into line.
  Hovering shows where the next anchor would go.
- **The Info panel** shows the handle from anchor to end while it is dragged.

## The preferences that change it

- **Enable Rubber Band for Pen Tool** (`prefs.pen_rubber_band`, on by default):
  the preview segment from the last anchor to the pointer.
- **Disable Auto Add/Delete** (General): the Pen stops adding and deleting
  anchors on a selected path and always starts a new one.
- **Measurement Labels**: the length and angle readout while dragging a handle,
  independent of the rubber band.

## Parity, row by row

| Behaviour | Illustrator | Kasheeda today | Next step |
| --- | --- | --- | --- |
| Click adds a corner anchor | yes | yes | — |
| Drag pulls symmetric handles | yes | yes | — |
| Alt breaks the handle pair mid-drag | yes | yes | — |
| Space moves the anchor mid-drag | yes | yes | — |
| Shift constrains to 45° | yes | yes | — |
| Click the first anchor closes the path | yes | yes | — |
| Drag on the first anchor shapes the closing curve | yes | yes | — |
| Click the last anchor retracts its handle | yes | yes | — |
| Alt = Anchor Point tool over the path | yes | yes | — |
| Cmd = last selection tool for a drag | yes | yes | — |
| Enter/Esc ends the path | yes | yes | — |
| Click an open path's end continues it | yes | yes | — |
| Joining two open paths by clicking an end | yes | yes | — |
| Auto Add/Delete on a selected path | yes | yes | — |
| Rubber band preview | yes | yes, with the preference | — |
| Smart Guides snapping while placing | yes | yes | — |
| **Handles stay visible on the path just closed** | yes | to check | Confirm on his machine, then a test |
| **Double-click the Pen tool icon opens its options** | yes | no options dialog for the Pen | Decide whether the three preferences above are enough |
| **Alt-click a segment with the Pen converts it to a straight line** | yes **(confirm)** | covered by the segment drag, not by a click | Confirm, then a test |
| **The path preview shows the next segment's curvature live while dragging a handle** | yes | the Info panel shows the handle, the preview follows | Confirm the feel |
| **Pen closes the path when the click lands on the first anchor within a tolerance** | yes | snaps onto the first anchor (Smart Guides) | Confirm the tolerance feels the same |

## How each behaviour is proven

The project's rule holds here: a behaviour is done when a test names it and a run
shows it passing. The Pen's tests live in `crates/tools/src/pen/tests.rs`; the
toolbar's keys are checked in `crates/tools/src/catalog.rs`'s own tests, and the
shortcut editor's view of them in `crates/ui-egui/src/keymap.rs`.

## What is not in this file

The Arabic calligraphy pen — the pen that draws with a qalam's angle and width,
which is Mohammed's larger goal — is a different tool and a different spec. This
file is only the Illustrator-compatible vector pen that the app already has.
