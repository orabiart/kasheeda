# Illustrator's keyboard shortcuts, and ours

Mohammed asked (23 Dec, 12:23 PM): every Illustrator keyboard shortcut should match, key for key —
tools, menus, transform, view, layers, type, paths — except the ones we changed on purpose, and those
should stay changed but be written down: the shortcut, what it does here, and what it does in
Illustrator.

This is queued behind the drawing frame times and the Arabic script work. It is not dropped.

## Where our shortcuts are

| What | Where |
| --- | --- |
| Menu and command defaults | `crates/ui-egui/src/menus.rs`, `UI_COMMANDS`: `(id, label, shortcut)` |
| Tool keys | the tool catalogue's letter for each tool (`crates/tools/src/catalog.rs`) and the toolbar's key handling |
| Panel shortcuts | `crates/ui-egui/src/shortcut_editor.rs`, `PANEL_SHORTCUTS` |
| Chord parsing, per-platform defaults, stored overrides | `crates/ui-egui/src/keymap.rs` |
| The editor a person uses to change one | `crates/ui-egui/src/shortcut_editor.rs` (overrides are stored per command) |

So the inventory is mechanical: read those four tables, and compare them against Illustrator's.

## Plan

1. **Their list.** Take Illustrator's published Windows shortcut list as the source (Adobe's own help
   page for the current Illustrator version), and record it verbatim in this repo as
   `docs/illustrator-shortcuts-source.md` with the URL and the date it was read, so the comparison can
   be re-run later against a newer Illustrator.
2. **The diff.** One table, one row per Illustrator shortcut: the chord, what it does there, our
   command that does the same thing (by `UI_COMMANDS` id), and a verdict — `match`, `missing` (we have
   the command but not the key), `absent` (we have no such command yet), `conflict` (the chord does
   something else here), or `changed` (we moved it on purpose).
3. **Implement** the `missing` and `conflict` rows on a separate branch,
   `kasheeda/illustrator-shortcuts`, not on the parity branch, so this work never sits between the
   performance and Arabic commits.
4. **The changed-on-purpose list.** `docs/shortcut-changes.md`: the chord, what it does here, what it
   does in Illustrator, and one line of why. Every entry is a decision someone made, so every entry
   needs a reason.
5. **The conflict test.** A test over the final tables that fails when two commands claim the same
   chord in the same context. Contexts (a text field has focus, a path is being drawn, a modal is
   open) are part of the comparison: Illustrator reuses keys across contexts, so the test compares
   within a context, not across all of them.

## Open questions for the person who knows the product

- Illustrator's Windows list has keys that depend on what is selected (for example the type tool's
  keys). Ours has to decide whether to mirror that behaviour or to keep one key doing one thing.
- Some Illustrator chords collide with Windows itself or with the system IME, which matters for an
  Arabic-first program: those go in the changed-on-purpose list with that reason.
