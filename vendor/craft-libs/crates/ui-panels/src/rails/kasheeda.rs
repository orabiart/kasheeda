//! Kasheeda's tool rail, as the approved comp draws it.
//!
//! This module holds every value and every piece of drawing Kasheeda changes from upstream craft-libs,
//! so the rest of the framework differs only where a `KASHEEDA:` line calls in here. Deleting this
//! file and its calls (`grep -rn KASHEEDA crates`) returns the tree to stock.

use egui::layers::ShapeIdx;
use egui::{Color32, CornerRadius, Rect, Shadow, Shape, Ui};

use crate::style::UiTokens;

/// The comp's shadow under the active tool's tile: `0 4px 10px rgba(255,92,51,.28)`.
/// `rgba(255, 92, 51, .28)`, premultiplied as the constant egui's `Shadow` takes.
pub const TILE_SHADOW: Shadow = Shadow { offset: [0, 4], blur: 10, spread: 0, color: Color32::from_rgba_premultiplied(71, 26, 14, 71) };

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

/// Paints the card the comp's rail stands on: a rounded raised surface with a hairline edge, drawn
/// under the tools and the footer at `at` (the rail's own body, inside its padding).
///
/// No shadow: the comp's is a 16 pt blur, and on a rail this tall it cost 2.85 ms of an idle frame in
/// the harness (39.41 to 42.26) for a difference no one would notice at a glance.
pub fn paint_rail_card(ui: &Ui, at: Rect) {
    if !rail_card() {
        return;
    }
    let env = crate::runtime::env::Env::of(ui);
    let cx = crate::style::StyleCx::of_env(ui.ctx(), &env);
    let raised = cx.color(env.tokens.color.surface.raised).egui();
    let fill = Color32::from_rgb(raised.r(), raised.g(), raised.b());
    let edge = cx.color(env.tokens.color.line.border).egui();
    ui.painter().rect(at, CornerRadius::same(10), fill, egui::Stroke::new(1.0, edge), egui::StrokeKind::Inside);
}

/// Whether the rail paints the comp's card under its tools. On everywhere but a measurement that
/// compares the interface with and without it in one run: two runs on different machines differ by
/// more than the card costs, so the question can only be asked inside one process.
static RAIL_CARD: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Whether the rail paints its card ([`paint_rail_card`]).
pub fn rail_card() -> bool {
    RAIL_CARD.load(std::sync::atomic::Ordering::Relaxed)
}

/// Turns the rail's card on or off, for a measurement that compares the two in one run.
pub fn set_rail_card(on: bool) {
    RAIL_CARD.store(on, std::sync::atomic::Ordering::Relaxed);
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
