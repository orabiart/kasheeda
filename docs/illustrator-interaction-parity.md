# Illustrator's interaction behaviour, and ours

Mohammed's clarification (23 Dec, 12:23 PM): «اقصد كل شيء — يعني تفاصيل السحب والحركة جوه المستند
وتفاصيل البن تول كيبورد». So this is not a shortcut list: it is behaviour parity — what the program
does while the mouse is down and while keys are held, in the document and in the pen tool.

Priority is after the drawing frame times and the Arabic script work. This file is the inventory that
sizes it.

## Sources

- **Their keys.** Adobe's published Illustrator shortcut table, read 23 Dec 2026 from
  `helpx.adobe.com/illustrator/desktop/get-started/preferences-and-settings/default-keyboard-shortcuts-for-illustrator.html`:
  257 rows of Action / Windows / macOS. Every row below marked *their table* comes from it.
- **Their pen behaviour.** `helpx.adobe.com/illustrator/using/tool-techniques/pen-tool.html` and
  `…/desktop/draw-shapes-and-paths/draw-shapes/draw-curves-with-the-pen-tool.html`, same date.
- **Ours.** Read in this repo: `crates/tools/src/pen.rs`, `crates/tools/src/xform/artboard.rs`,
  `crates/tools/src/xform/free.rs`, `crates/ui-egui/src/shortcuts.rs` (`nudge`),
  `crates/ui-egui/src/keymap.rs`, `crates/ui-egui/src/menus.rs` (`UI_COMMANDS`),
  `crates/ui-egui/src/shortcut_editor.rs` (`PANEL_SHORTCUTS`).

## A. Dragging and moving inside the document

| # | State | Illustrator | Ours | Verdict |
| --- | --- | --- | --- | --- |
| A1 | Drag the selection | Moves it | `move_delta(start, p, shift, cx.constrain_angle)` in the transform tools | match, to confirm on screen |
| A2 | Shift held while dragging | Constrains to 45° | Same call with `shift`, `constrain_angle` | match |
| A3 | Alt-drag | Duplicates and moves | `snap_move(cx, rect, d, copy)` takes a copy flag; the artboard tool passes Alt. The selection tool's own drag: **to verify** | likely match, one gap to confirm |
| A4 | Arrow keys | Moves by the Keyboard Increment | `shortcuts::nudge` with `cx.keyboard_increment` | match; the default value and the Preferences field to verify |
| A5 | Shift + arrows | 10× the increment | `keyboard_increment * if shift { 10.0 }` | match |
| A6 | Snap to Grid / Snap to Point | Shift+Ctrl+' / Alt+Ctrl+' | `cx.snap_to_grid`, pixel snapping, smart guides (`snap_move`, `snap_move_along`); the two toggles and their keys: **to verify** | partly |
| A7 | Space while dragging an object | Space is the Hand tool (view pans) | The canvas reads Space (`canvas.rs`, `held_mods`); whether it pans mid-drag: **to verify** | to verify |
| A8 | Drag a point of a selected path with the Direct Selection tool | Moves that anchor, Shift constrains | Not read yet | to verify |

## B. The Pen tool

| # | State | Illustrator | Ours | Verdict |
| --- | --- | --- | --- | --- |
| B1 | Click | Adds an anchor with no handles | `path.create` / `path.appendAnchor` with `in = out = anchor` | match |
| B2 | Click, move, click | A straight segment; Shift constrains it to 45° | Shift constrains the *handle* (`constrain_angle_from(…, 45.0, …)`); the segment angle between two plain clicks: **to verify** | partly |
| B3 | Drag | Symmetric direction handles | `in_h = a - (out_h - a)` | match |
| B4 | Alt held during the drag | Breaks the pair: only the outgoing handle follows | `if alt { self.in_h }` — the shaped incoming handle is kept | match |
| B5 | Spacebar-drag while drawing | Moves the anchor point being drawn | `if ev.mods.space { … }` translates the anchor and the closing handle | match |
| B6 | Alt over a handle end, an anchor or a segment | The Anchor Point tool (convert) | `alt_converts` + `alt_cursor` | match |
| B7 | Click the first (hollow) anchor | Closes the path | `pick_endpoint(…, Endpoint::First)` | match |
| B8 | Ctrl-click away from the path | Leaves the path open | **No Ctrl handling in `pen.rs`** | **missing** |
| B9 | Ctrl while drawing | Temporarily the last selection tool | **No Ctrl handling** | **missing** |
| B10 | Spacebar without dragging, while drawing | Hand tool: pans the view | The canvas reads Space; whether the pen defers to it: **to verify** | to verify |
| B11 | Pen over an existing anchor | Shows the delete-anchor cursor; clicking removes it | Not read yet | to verify |

## C. The key list

The 257 rows of their table, each mapped to a command of ours by `UI_COMMANDS` id, or marked absent.
That is the mechanical part and the biggest: every row needs a decision (match, missing, absent,
conflict, changed on purpose) and the ones we changed go in `docs/shortcut-changes.md` with a reason.

## Size

- **B8 and B9** are the two real behaviour gaps found so far, both in `crates/tools/src/pen.rs`, both
  small: Ctrl-click away to end the path open, and Ctrl lending the last selection tool while the pen
  is active. Each needs its gesture test in `pen/tests.rs`.
- **A3, A6, A7, A8, B2, B10, B11** are verification passes: each is a test that pins what we already
  do, or a small fix if it turns out we do not.
- **C** is the large piece: 257 rows to map, then the missing and conflicting ones to implement on
  `kasheeda/illustrator-shortcuts`, then the conflict test over the final tables.

Nothing here is started: it sits behind the frame times and the Arabic script, as agreed.
