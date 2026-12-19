//! Kasheeda's tool rail, as the approved comp draws it.
//!
//! This module holds every value and every piece of drawing Kasheeda changes from upstream craft-libs,
//! so the rest of the framework differs only where a `KASHEEDA:` line calls in here. Deleting this
//! file and its calls (`grep -rn KASHEEDA crates`) returns the tree to stock.

use egui::layers::ShapeIdx;
use egui::{Color32, CornerRadius, Rect, Shadow, Shape, Ui};

use crate::style::UiTokens;

/// The shadow under the active tool's tile: a neutral one now that the tile is the ink's circle, not
/// the comp's orange glow - an orange halo round a black disc reads as a colour, and selection is
/// neutral everywhere else.
pub const TILE_SHADOW: Shadow = Shadow { offset: [0, 3], blur: 9, spread: 0, color: Color32::from_rgba_premultiplied(0, 0, 0, 40) };

/// Reserves the place of the active tile's shadow, painted under the tile once its rect is known.
pub fn reserve_tile_shadow(ui: &Ui, active: bool) -> Option<ShapeIdx> {
    active.then(|| ui.painter().add(Shape::Noop))
}

/// Paints the reserved shadow under the tile at `rect`, rounded as the tile is.
pub fn paint_tile_shadow(ui: &Ui, at: Option<ShapeIdx>, rect: Option<Rect>) {
    let (Some(at), Some(rect)) = (at, rect) else { return };
    let radius = CornerRadius::same((rect.height() * 0.25).round().clamp(0.0, 255.0) as u8);
    ui.painter().set(at, Shape::Rect(TILE_SHADOW.as_shape(rect, radius)));
}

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
