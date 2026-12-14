//! Kasheeda's tool rail, as the approved comp draws it.
//!
//! This module holds every value and every piece of drawing Kasheeda changes from upstream craft-libs,
//! so the rest of the framework differs only where a `KASHEEDA:` line calls in here. Deleting this
//! file and its calls (`grep -rn KASHEEDA crates`) returns the tree to stock.

use crate::style::UiTokens;

/// The side of a rail button: two of them and the padding make the comp's 78 px rail.
pub const BUTTON: f32 = 32.0;
/// The padding on each side of the rail's buttons.
pub const PAD: f32 = 5.0;
/// The corner mark of a group button: the comp's 3.5 px triangle, drawn at [`MARK_ALPHA`].
pub const CORNER_MARK: f32 = 3.5;
/// The corner mark's opacity.
pub const MARK_ALPHA: f32 = 0.4;

/// The rail's widths for a two-column dock: `first` is one column, `step` what each further column
/// adds, so two columns make [`BUTTON`] twice plus the padding and the gap between them.
pub fn rail_widths(tokens: &UiTokens) -> ((f32, f32), (f32, f32)) {
    let gap = tokens.space.gap.tight;
    let regular = (BUTTON + 2.0 * PAD, BUTTON + gap);
    let dense = (tokens.size.control.md + 2.0 * tokens.space.pad.control, tokens.size.control.md + gap);
    (regular, dense)
}
