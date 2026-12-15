//! KASHEEDA: the UI comp's floating cards (phase 2).
//!
//! Three modeless cards drawn over the canvas, as the comp shows them:
//! - **Properties** beside the selection: 264 wide, 16 right of the selection's box, turned to the
//!   selection's other side when the box is near the canvas edge, with a notch on the edge facing
//!   the selection. It shows only while something is selected.
//! - **Layers** and **History** at the canvas's bottom end, stacked, each folded from its title,
//!   each dragged where the user leaves it and remembered there across runs.
//!
//! Each card has a ×, and Escape closes the card the pointer last pressed (and nothing else).
//! Every card hosts the panel the dock would show ([`crate::panels::properties`] and friends), so
//! the two never disagree about what a control does.

use craft::behavior::{CanvasView, IconId};
use craft::ui::buttons::IconButton;
use craft::ui::contract::overlay::{Dismiss, DragBounds, Outside, Overlay};
use craft::ui::contract::{Bind, Props as _, Show as _, ShowContainer as _};
use craft::ui::popover::Popover;
use craft::ui::runtime::env::Env;
use craft::ui::style::StyleCx;
use egui::{Align, Layout, Pos2, Rect, Sense, Shape, Ui, Vec2, pos2, vec2};
use vectorcraft_geom::Rect as DocRect;

use crate::VectorcraftApp;
use crate::state::Card;

/// The Properties card's width, from the comp.
const CARD_W: f32 = 264.0;
/// Between the selection's box and the card.
const GAP: f32 = 16.0;
/// The card's own margin from the canvas edge.
const EDGE: f32 = 8.0;
/// The notch's reach past the card's edge, and its half height.
const NOTCH: f32 = 6.0;
/// The bottom cards' width, and the least room one keeps above the other.
const BOTTOM_W: f32 = 300.0;
const LAYERS_H: f32 = 236.0;
const HISTORY_H: f32 = 196.0;
const BETWEEN: f32 = 10.0;

/// Escape closes the active card, before the canvas pass reads the key. Without an active card the
/// key is left for the canvas, as before.
pub(crate) fn escape(app: &mut VectorcraftApp, ctx: &egui::Context) {
    if app.ui.floating_cards.active.is_none() {
        return;
    }
    let pressed = ctx.input_mut(|i| i.consume_key(egui::Modifiers::NONE, egui::Key::Escape));
    if pressed && let Some(card) = app.ui.floating_cards.active.take() {
        app.ui.floating_cards.state_mut(card).closed = true;
    }
}

/// Draw the cards over window `win`'s canvas: `view` maps the document to `canvas`'s points.
pub(crate) fn show(app: &mut VectorcraftApp, ui: &mut Ui, view: &CanvasView, canvas: Rect) {
    if app.ui.screen_mode >= 3 || app.any_dialog_open() {
        return;
    }
    properties(app, ui, view, canvas);
    bottom(app, ui, canvas);
}

/// The selection's box in screen points.
fn screen_box(view: &CanvasView, b: DocRect) -> Rect {
    Rect::from_points(&view.quad(b))
}

/// The Properties card, beside the selection.
fn properties(app: &mut VectorcraftApp, ui: &mut Ui, view: &CanvasView, canvas: Rect) {
    if app.ui.floating_cards.properties.closed {
        return;
    }
    let Some(b) = app.selection_bounds() else { return };
    let sel = screen_box(view, b);
    // Beside the selection, on the side reading order puts after it; the other side when this one
    // has no room for the card.
    let mut x = sel.max.x + GAP;
    let mut flipped = false;
    if x + CARD_W > canvas.max.x - EDGE {
        x = sel.min.x - GAP - CARD_W;
        flipped = true;
    }
    let x = x.max(canvas.min.x + EDGE);
    let least = canvas.min.y + EDGE;
    let most = (canvas.max.y - EDGE - 120.0).max(least);
    let y = sel.min.y.clamp(least, most);
    let at = pos2(x, y);
    let room = (canvas.max.y - EDGE - y).max(120.0);
    let mut pressed = false;
    let mut placed = None;
    let _ = Popover::new(tl!("Properties"), Bind::given(true))
        .overlay(|_| Overlay::floating().modeless().body_scroll(false).bounds(canvas).placed_at(at))
        .dismiss(Dismiss::new().outside(Outside::Keep))
        .escape(false)
        .show(ui, |ui, cx| {
            let rect = cx.rect;
            placed = Some(rect);
            pressed = press_inside(ui, rect);
            ui.set_width(CARD_W);
            // The panel's own collections own their scrolling, so the card gives them a bounded
            // body instead of a scroll area of its own.
            ui.allocate_ui(vec2(CARD_W, room), |ui| crate::panels::properties::show(app, ui));
            notch(ui, rect, sel, flipped);
        });
    if let Some(rect) = placed {
        app.ui.floating_cards.properties.rect = Some([rect.min.x, rect.min.y, rect.max.x, rect.max.y]);
    }
    if pressed {
        app.ui.floating_cards.active = Some(Card::Properties);
    }
}

/// The Layers and History cards, stacked at the canvas's bottom end.
fn bottom(app: &mut VectorcraftApp, ui: &mut Ui, canvas: Rect) {
    let x = (canvas.max.x - EDGE - BOTTOM_W).max(canvas.min.x + EDGE);
    let history_at = pos2(x, (canvas.max.y - EDGE - HISTORY_H).max(canvas.min.y + EDGE));
    let layers_at = pos2(x, (history_at.y - BETWEEN - LAYERS_H).max(canvas.min.y + EDGE));
    card(app, ui, canvas, Card::Layers, tl!("Layers"), layers_at, vec2(BOTTOM_W, LAYERS_H), crate::panels::layers::show);
    card(app, ui, canvas, Card::History, tl!("History"), history_at, vec2(BOTTOM_W, HISTORY_H), crate::panels::history::show);
}

/// One of the bottom cards: a title that folds it, a × that closes it, and the panel's own body.
fn card(
    app: &mut VectorcraftApp,
    ui: &mut Ui,
    canvas: Rect,
    which: Card,
    title: &'static str,
    home: Pos2,
    size: Vec2,
    body: fn(&mut VectorcraftApp, &mut Ui),
) {
    let state = app.ui.floating_cards.state(which).clone();
    if state.closed {
        return;
    }
    let at = state.pos.map(|p| pos2(p[0], p[1])).unwrap_or(home);
    let collapsed = state.collapsed;
    let mut close = false;
    let mut fold = None;
    let mut placed = None;
    let mut pressed = false;
    let _ = Popover::new(title, Bind::given(true))
        .overlay(|_| Overlay::floating().modeless().body_scroll(false).bounds(canvas).placed_at(at).movable(true).drag_bounds(DragBounds::Inside))
        .dismiss(Dismiss::new().outside(Outside::Keep))
        .escape(false)
        .show(ui, |ui, cx| {
            let rect = cx.rect;
            placed = Some(rect);
            pressed = press_inside(ui, rect);
            ui.set_width(size.x);
            let head = header(ui, title, collapsed, &mut close, &mut fold);
            if !collapsed {
                let room = vec2(size.x, (size.y - head).max(80.0));
                ui.allocate_ui(room, |ui| body(app, ui));
            }
        });
    let cards = &mut app.ui.floating_cards;
    if let Some(rect) = placed
        && cards.state(which).pos.is_some()
    {
        // Only a card the user moved keeps its corner: a fresh one stays at its home corner as the
        // canvas resizes.
        cards.state_mut(which).pos = Some([rect.min.x, rect.min.y]);
    }
    if let Some(fold) = fold {
        cards.state_mut(which).collapsed = fold;
    }
    if close {
        cards.state_mut(which).closed = true;
        if cards.active == Some(which) {
            cards.active = None;
        }
    }
    if pressed {
        cards.active = Some(which);
    }
}

/// The card's title row: the title (a click folds the card) at the reading-order start, the × at the
/// far edge. Returns the row's height.
fn header(ui: &mut Ui, title: &'static str, collapsed: bool, close: &mut bool, fold: &mut Option<bool>) -> f32 {
    let top = ui.cursor().min.y;
    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
        let label = ui.add(egui::Label::new(egui::RichText::new(title).strong()).sense(Sense::click()));
        if label.clicked() {
            *fold = Some(!collapsed);
        }
        let gap = (ui.available_width() - 26.0).max(0.0);
        ui.add_space(gap);
        let button = IconButton::new(IconId::new("x")).label(tl!("Close")).tooltip(tl!("Close")).show(ui);
        if button.clicked() {
            *close = true;
        }
    });
    ui.cursor().min.y - top
}

/// Is the pointer pressed inside `rect` this pass? The card the press lands on is the one Escape
/// closes.
fn press_inside(ui: &Ui, rect: Rect) -> bool {
    ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p)))
}

/// The small arrow on the card's edge facing the selection.
fn notch(ui: &mut Ui, rect: Rect, sel: Rect, flipped: bool) {
    let fill = {
        let env = Env::of(ui);
        StyleCx::of_env(ui.ctx(), &env).color(env.tokens.color.surface.raised).egui()
    };
    let y = sel.center().y.clamp(rect.min.y + 18.0, (rect.max.y - 18.0).max(rect.min.y + 18.0));
    let (tip, edge) = if flipped { (rect.max.x + NOTCH, rect.max.x) } else { (rect.min.x - NOTCH, rect.min.x) };
    let painter = ui.painter().with_clip_rect(rect.expand(NOTCH + 2.0));
    painter.add(Shape::convex_polygon(vec![pos2(tip, y), pos2(edge, y - NOTCH), pos2(edge, y + NOTCH)], fill, egui::Stroke::NONE));
}
