//! KASHEEDA: the UI comp's floating cards (phase 2).
//!
//! Three cards drawn over the canvas, as the comp shows them:
//! - **Properties** beside the selection: 264 wide, 16 from the selection's box, turned to the
//!   selection's other side when the box is near the canvas edge, with a notch on the edge facing
//!   the selection. It shows only while something is selected.
//! - **Layers** and **History** at the canvas's bottom end, stacked, each folded from its title,
//!   each dragged where the user leaves it and remembered there across runs.
//!
//! Each card has a ×, and Escape closes the card the pointer last pressed (and nothing else). A
//! card hosts the panel the dock would show ([`crate::panels::properties`] and friends), so the two
//! never disagree about what a control does.

use craft::behavior::CanvasView;
use craft::ui::runtime::env::Env;
use craft::ui::style::StyleCx;
use egui::{Area, Color32, CornerRadius, Frame, Id, Margin, Order, Pos2, Rect, Sense, Shadow, Stroke, Ui, Vec2, pos2, vec2};
use vectorcraft_geom::Rect as DocRect;

use crate::VectorcraftApp;
use crate::state::Card;

/// The Properties card's width, from the comp.
const CARD_W: f32 = 264.0;
/// Between the selection's box and the card: far enough that the card reads as standing off the
/// art rather than on it.
const GAP: f32 = 20.0;
/// The card's own margin from the canvas edge.
const EDGE: f32 = 8.0;
/// The folded card's disc, and the gap it keeps from the selection.
const FOLDED: f32 = 28.0;
/// The least of the Properties card a person can use: below it the card moves beside the bottom
/// cards rather than stopping this short above them.
const LEAST_ROOM: f32 = 220.0;
/// The height below which the card's body scrolls: a short window leaves fewer points than the
/// panel's rows need, and a card that clips them puts the fields under the transform row out of
/// reach. Above this the panel fits and nothing scrolls.
const SCROLL_BELOW: f32 = 340.0;
/// The notch's reach past the card's edge, and its half height.
const NOTCH: f32 = 6.0;
/// The bottom cards' width and heights.
const BOTTOM_W: f32 = 300.0;
const LAYERS_H: f32 = 236.0;
const HISTORY_H: f32 = 196.0;
const BETWEEN: f32 = 10.0;
/// The title row's height: tall enough for the 24 pt hit areas the close and pin buttons keep.
const HEAD: f32 = 26.0;
/// The close and pin buttons' side, and the glyph the close draws.
const BUTTON: f32 = 24.0;
const CLOSE_GLYPH: f32 = 18.0;
/// What a candidate side costs beyond the plain preference order: leaving the canvas, standing on
/// an object beside the selection, or landing under the pointer at the moment the card appears.
const OUTSIDE: f32 = 1000.0;
const OVER_OBJECT: f32 = 800.0;
const UNDER_POINTER: f32 = 600.0;
/// The frame's margin on each side: a card's content is this much narrower than its outer width.
const INNER: f32 = 20.0;
/// The card's width as it stands on the canvas: its content, the frame's margins and the hairline
/// edge. The placement works in these, so the gap it leaves is the gap that shows.
const CARD_OUT: f32 = CARD_W + INNER + 2.0;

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

/// Draw the cards over the canvas: `view` maps the document to `canvas`'s points.
pub(crate) fn show(app: &mut VectorcraftApp, ui: &mut Ui, view: &CanvasView, canvas: Rect) {
    if app.ui.screen_mode >= 3 || app.any_dialog_open() {
        return;
    }
    // The bottom cards first: a tall Properties card stands over them, as the comp shows it.
    bottom(app, ui, canvas);
    properties(app, ui, view, canvas);
}

/// The selection's box in screen points.
fn screen_box(view: &CanvasView, b: DocRect) -> Rect {
    Rect::from_points(&view.quad(b))
}

/// The card's surface: the theme's raised fill, a hairline edge and the comp's soft shadow.
fn frame(ui: &Ui) -> Frame {
    let env = Env::of(ui);
    let cx = StyleCx::of_env(ui.ctx(), &env);
    // Opaque: the theme's raised surface is translucent, and a card over the canvas must not show it.
    let raised = cx.color(env.tokens.color.surface.raised).egui();
    let fill = Color32::from_rgb(raised.r(), raised.g(), raised.b());
    let edge = cx.color(env.tokens.color.line.border).egui();
    Frame::new()
        .fill(fill)
        .stroke(Stroke::new(1.0, edge))
        .corner_radius(CornerRadius::same(20))
        .shadow(Shadow { offset: [0, 2], blur: 18, spread: 0, color: Color32::from_rgba_premultiplied(20, 23, 28, 16) })
        .inner_margin(Margin::same(10))
}

/// The Properties card, beside the selection.
///
/// It stands outside the selection's box on the side with the most room, clear of the objects
/// beside it, never under the pointer at the moment it appears, and fades in rather than popping.
/// Pinned, it stays where it was dragged to, selection or none.
fn properties(app: &mut VectorcraftApp, ui: &mut Ui, view: &CanvasView, canvas: Rect) {
    // KASHEEDA: the card is summoned, not shown: it stands beside the selection as a small icon and
    // opens on a click or Shift+P. The dock may be on Properties while it does - the card carries
    // only what the dock is not showing, so the two never repeat a field.
    let pinned = app.ui.floating_cards.properties.pinned;
    let sel = app.selection_bounds().map(|b| screen_box(view, b));
    if sel.is_none() && !pinned {
        app.ui.floating_cards.placed = None;
        return;
    }
    // The card's height from its last pass: an area is laid out where it is put, so the side it
    // chooses has to use the height it had before this frame drew it.
    let height = app.ui.floating_cards.properties.rect.map_or(SCROLL_BELOW + HEAD, |r| (r[3] - r[1]).max(120.0));
    // What it must not stand on: the bottom cards' column, and the objects beside the selection.
    let mut obstacles = vec![Rect::from_min_max(pos2(bottom_x(canvas), bottom_top(canvas)), canvas.max)];
    if sel.is_some() {
        obstacles.extend(app.neighbour_bounds().into_iter().map(|b| screen_box(view, b)));
    }
    let pointer = ui.input(|i| i.pointer.hover_pos());
    let fresh = sel.map(|sel| beside(sel, height, canvas, &obstacles, pointer));
    let home = pos2(canvas.min.x + EDGE, canvas.min.y + EDGE);
    let placed = app.ui.floating_cards.placed;
    let mut at = match (pinned, placed, sel) {
        (true, _, _) => app.ui.floating_cards.properties.pos.map_or_else(|| fresh.unwrap_or(home), |p| pos2(p[0], p[1])),
        // The same selection as the card was placed for: it keeps the side it chose, so it follows
        // the art as the view moves instead of jumping around it.
        (false, Some((box_, off, used)), Some(sel)) if box_ == box_of(sel) && (used - height).abs() < 2.0 => {
            sel.min + vec2(off[0], off[1])
        }
        _ => fresh.unwrap_or(home),
    };
    at.x = at.x.clamp(canvas.min.x + EDGE, (canvas.max.x - EDGE - CARD_OUT).max(canvas.min.x + EDGE));
    at.y = at.y.clamp(canvas.min.y + EDGE, (canvas.max.y - EDGE - 120.0).max(canvas.min.y + EDGE));
    // KASHEEDA: it stands clear of the bottom cards' column, never touching its edge: where the side
    // it chose reaches into the column, it moves to the column's other side when that fits.
    let column_x = bottom_x(canvas);
    if at.x + CARD_OUT > column_x {
        let left = column_x - GAP - CARD_OUT;
        if left >= canvas.min.x + EDGE {
            at.x = left;
        }
    }
    // Over the bottom cards the card stops above them so all three stay reachable. Where that
    // leaves too little of the panel to be useful (a short window), it uses the room it has.
    let mut limit = canvas.max.y - EDGE;
    let over = at.x < bottom_x(canvas) + BOTTOM_W && at.x + CARD_OUT > bottom_x(canvas);
    if over {
        let above = bottom_top(canvas) - GAP;
        if above - at.y >= LEAST_ROOM {
            limit = above;
        }
    }
    let room = (limit - at.y - HEAD).max(120.0);
    if !app.ui.floating_cards.properties.expanded {
        folded(app, ui, at);
        return;
    }
    let id = Id::new("kasheeda-properties-card");
    let pressed = ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some());
    let mut card = None;
    let mut close = false;
    let mut pin = None;
    let mut next = at;
    let mut moved = false;
    Area::new(id).order(Order::Middle).fade_in(true).fixed_pos(at).show(ui.ctx(), |ui| {
        let shown = frame(ui)
            .show(ui, |ui| {
                ui.set_width(CARD_W);
                let inner = (CARD_W - INNER).max(40.0);
                let head = properties_head(ui, id, tl!("Properties"), inner, pinned, &mut close, &mut pin);
                if head.dragged() {
                    next = at + head.drag_delta();
                    moved = true;
                }
                // KASHEEDA: the quick shape edit, not the whole Properties panel. The dock already
                // shows the type, appearance, fill, stroke and align blocks for the same selection,
                // and a field on screen twice is what made the card read as noise. The dock stays
                // the authority for everything the card leaves out.
                if room < SCROLL_BELOW {
                    body_scrolled(app, ui, vec2(inner, room), crate::panels::properties::transform_section);
                } else {
                    body_box(app, ui, vec2(inner, room), crate::panels::properties::transform_section);
                }
            })
            .response;
        card = Some(shown.rect);
    });
    if let Some(rect) = card {
        let cards = &mut app.ui.floating_cards;
        cards.properties.rect = Some([rect.min.x, rect.min.y, rect.max.x, rect.max.y]);
        if let Some(want) = pin {
            cards.properties.pinned = want;
            cards.properties.pos = Some([rect.min.x, rect.min.y]);
        }
        if moved {
            // A card he moved stays where he put it.
            cards.properties.pinned = true;
            cards.properties.pos = Some([next.x, next.y]);
        }
        if !cards.properties.pinned && let Some(sel) = sel {
            cards.placed = Some((box_of(sel), [rect.min.x - sel.min.x, rect.min.y - sel.min.y], height));
        }
        if close {
            // Folds the card back to its icon beside the selection; the pin stays as he set it.
            cards.properties.expanded = false;
            cards.placed = None;
            if cards.active == Some(Card::Properties) {
                cards.active = None;
            }
        }
        if !cards.properties.pinned && let Some(sel) = sel {
            // The notch points back at the selection from whichever side the card landed on.
            notch(ui, rect, sel.center().y, rect.center().x < sel.center().x);
        }
        if pressed && ui.input(|i| i.pointer.interact_pos().is_some_and(|p| rect.contains(p))) {
            cards.active = Some(Card::Properties);
        }
    }
}

/// `rect` as the four numbers a saved card keeps.
fn box_of(rect: Rect) -> [f32; 4] {
    [rect.min.x, rect.min.y, rect.max.x, rect.max.y]
}

/// How much of `a` and `b` share.
fn overlap(a: Rect, b: Rect) -> f32 {
    let w = (a.max.x.min(b.max.x) - a.min.x.max(b.min.x)).max(0.0);
    let h = (a.max.y.min(b.max.y) - a.min.y.max(b.min.y)).max(0.0);
    w * h
}

/// Where the card stands for `sel`: of the four sides, the one that keeps it inside the canvas,
/// off `obstacles` and away from the pointer, in that order of weight, and the reading-order side
/// (after the selection, then before it, then below, then above) when two are equally free.
fn beside(sel: Rect, height: f32, canvas: Rect, obstacles: &[Rect], pointer: Option<Pos2>) -> Pos2 {
    let inner = Rect::from_min_max(canvas.min + vec2(EDGE, EDGE), canvas.max - vec2(EDGE, EDGE));
    let mid = (sel.center().x - CARD_OUT / 2.0).clamp(inner.min.x, (inner.max.x - CARD_OUT).max(inner.min.x));
    let candidates = [
        pos2(sel.max.x + GAP, sel.min.y),
        pos2(sel.min.x - GAP - CARD_OUT, sel.min.y),
        pos2(mid, sel.max.y + GAP),
        pos2(mid, sel.min.y - GAP - height),
    ];
    let area = (CARD_OUT * height).max(1.0);
    let mut best = candidates[0];
    let mut best_score = f32::INFINITY;
    for (order, at) in candidates.into_iter().enumerate() {
        let r = Rect::from_min_size(at, vec2(CARD_OUT, height));
        let outside = (inner.min.x - r.min.x).max(0.0)
            + (r.max.x - inner.max.x).max(0.0)
            + (inner.min.y - r.min.y).max(0.0)
            + (r.max.y - inner.max.y).max(0.0);
        let covered: f32 = obstacles.iter().map(|o| overlap(r, *o)).sum::<f32>() / area;
        let mut score = order as f32 + outside * OUTSIDE + covered.min(1.0) * OVER_OBJECT;
        if pointer.is_some_and(|p| r.contains(p)) {
            score += UNDER_POINTER;
        }
        if score < best_score {
            best_score = score;
            best = at;
        }
    }
    best
}

/// The Properties card's title row: the title at the reading-order start, the pin and the × at the
/// far edge. The row beside the buttons drags the card, which pins it where he drops it.
fn properties_head(ui: &mut Ui, id: Id, title: &'static str, width: f32, pinned: bool, close: &mut bool, pin: &mut Option<bool>) -> egui::Response {
    let row = Rect::from_min_size(ui.cursor().min, vec2(width, HEAD));
    let env = Env::of(ui);
    let cx = StyleCx::of_env(ui.ctx(), &env);
    let ink = cx.color(env.tokens.color.text.normal).egui();
    let accent = cx.color(env.tokens.color.accent.solid).egui();
    ui.painter().text(pos2(row.max.x, row.center().y), egui::Align2::RIGHT_CENTER, title, egui::FontId::proportional(13.0), ink);
    // The close: a large cross in the card's own ink, always drawn, on a 24 pt target.
    let close_at = Rect::from_center_size(pos2(row.min.x + BUTTON / 2.0, row.center().y), Vec2::splat(BUTTON));
    let close_hit = ui.interact(close_at, id.with("close"), Sense::click());
    ui.painter().text(close_at.center(), egui::Align2::CENTER_CENTER, "\u{d7}", egui::FontId::proportional(CLOSE_GLYPH), ink);
    if close_hit.clicked() {
        *close = true;
    }
    close_hit.on_hover_text(tl!("Close"));
    // The pin: a small circle beside it, hollow while the card follows the selection and filled in
    // the accent while it is pinned in place. A different shape from the cross, and its own words.
    let pin_at = Rect::from_center_size(pos2(row.min.x + BUTTON + BUTTON / 2.0 + 2.0, row.center().y), Vec2::splat(BUTTON));
    let pin_hit = ui.interact(pin_at, id.with("pin"), Sense::click());
    let c = pin_at.center();
    if pinned {
        ui.painter().circle_filled(c, 5.0, accent);
    } else {
        ui.painter().circle_stroke(c, 5.0, Stroke::new(1.0, ink));
    }
    if pin_hit.clicked() {
        *pin = Some(!pinned);
    }
    pin_hit.on_hover_text(if pinned { tl!("Unpin") } else { tl!("Pin") });
    ui.advance_cursor_after_rect(row);
    // The part of the row past the buttons moves the card.
    let drag = Rect::from_min_max(pos2(row.min.x + BUTTON * 2.0 + 6.0, row.min.y), pos2(row.max.x, row.max.y));
    ui.interact(drag, id.with("head"), Sense::click_and_drag())
}

/// The bottom cards' left edge: their home corner at the canvas's bottom end.
fn bottom_x(canvas: Rect) -> f32 {
    (canvas.max.x - EDGE - BOTTOM_W).max(canvas.min.x + EDGE)
}

/// The top edge of the upper bottom card (Layers), which the Properties card stops above when it
/// stands over them.
fn bottom_top(canvas: Rect) -> f32 {
    let history_y = (canvas.max.y - EDGE - HISTORY_H).max(canvas.min.y + EDGE);
    (history_y - BETWEEN - LAYERS_H).max(canvas.min.y + EDGE)
}

/// The Layers and History cards, stacked at the canvas's bottom end.
fn bottom(app: &mut VectorcraftApp, ui: &mut Ui, canvas: Rect) {
    let x = bottom_x(canvas);
    let history_at = pos2(x, (canvas.max.y - EDGE - HISTORY_H).max(canvas.min.y + EDGE));
    let layers_at = pos2(x, bottom_top(canvas));
    // KASHEEDA: each card stays off while its own panel is the dock's visible tab, the same rule the
    // Properties card follows: the dock shows those rows once, not twice.
    if !crate::panel_docking::visible(app, "layers") {
        card(app, ui, canvas, Card::Layers, tl!("Layers"), layers_at, vec2(BOTTOM_W, LAYERS_H), crate::panels::layers::show);
    }
    if !crate::panel_docking::visible(app, "history") {
        card(app, ui, canvas, Card::History, tl!("History"), history_at, vec2(BOTTOM_W, HISTORY_H), crate::panels::history::show);
    }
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
    let id = Id::new(("kasheeda-card", which == Card::Layers));
    let mut next = at;
    let mut moved = false;
    let mut close = false;
    let mut fold = None;
    let mut rect = None;
    Area::new(id).order(Order::Middle).fade_in(false).fixed_pos(at).show(ui.ctx(), |ui| {
        let shown = frame(ui)
            .show(ui, |ui| {
                ui.set_width(size.x);
                let inner = (size.x - INNER).max(40.0);
                let head = header(ui, id, title, inner, collapsed, &mut close, &mut fold);
                if head.dragged() {
                    next = at + head.drag_delta();
                    moved = true;
                }
                if !collapsed {
                    body_box(app, ui, vec2(inner, (size.y - HEAD).max(80.0)), body);
                }
            })
            .response;
        rect = Some(shown.rect);
    });
    if let Some(rect) = rect {
        let cards = &mut app.ui.floating_cards;
        if moved {
            // Kept inside the canvas, so a card can always be dragged back.
            let size = rect.size();
            let x = next.x.clamp(canvas.min.x, (canvas.max.x - size.x).max(canvas.min.x));
            let y = next.y.clamp(canvas.min.y, (canvas.max.y - size.y).max(canvas.min.y));
            cards.state_mut(which).pos = Some([x, y]);
            cards.active = Some(which);
        } else if ui.input(|i| i.pointer.any_pressed() && i.pointer.interact_pos().is_some_and(|p| rect.contains(p))) {
            cards.active = Some(which);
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
    }
}

/// A panel's body in a box of `size`, clipped to it: the panels own their scrolling and would
/// otherwise draw past the card and over what lies under it.
/// The card's body inside a scroll area of `size`: the panel draws its rows at their own height
/// and the card scrolls to the ones below the fold, which is what a short window needs.
fn body_scrolled(app: &mut VectorcraftApp, ui: &mut Ui, size: Vec2, body: fn(&mut VectorcraftApp, &mut Ui)) {
    let rect = Rect::from_min_size(ui.cursor().min, size);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    egui::ScrollArea::vertical()
        // KASHEEDA: no bar down the card's edge. egui's default is a thick dark one, and the
        // reference interface shows none; the wheel and the trackpad still scroll the card.
        .scroll_bar_visibility(egui::scroll_area::ScrollBarVisibility::AlwaysHidden)
        .id_salt("kasheeda-properties-scroll")
        .max_height(rect.height())
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.set_width(rect.width());
            body(app, ui);
        });
    ui.advance_cursor_after_rect(rect);
}

fn body_box(app: &mut VectorcraftApp, ui: &mut Ui, size: Vec2, body: fn(&mut VectorcraftApp, &mut Ui)) {
    let rect = Rect::from_min_size(ui.cursor().min, size);
    let mut child = ui.new_child(egui::UiBuilder::new().max_rect(rect));
    child.set_clip_rect(rect.intersect(ui.clip_rect()));
    body(app, &mut child);
    ui.advance_cursor_after_rect(rect);
}

/// The card's title row: the title at the reading-order start, the × at the far edge. A click on
/// the row folds the card and a drag moves it. `width` is the card's inner width: a floating area
/// gives no room of its own to measure against.
fn header(ui: &mut Ui, id: Id, title: &'static str, width: f32, collapsed: bool, close: &mut bool, fold: &mut Option<bool>) -> egui::Response {
    let row = Rect::from_min_size(ui.cursor().min, vec2(width, HEAD));
    let env = Env::of(ui);
    let cx = StyleCx::of_env(ui.ctx(), &env);
    let ink = cx.color(env.tokens.color.text.normal).egui();
    // The window reads right to left: the title sits at the row's right edge.
    ui.painter().text(pos2(row.max.x, row.center().y), egui::Align2::RIGHT_CENTER, title, egui::FontId::proportional(13.0), ink);
    let button = Rect::from_min_size(pos2(row.min.x, row.center().y - 8.0), vec2(22.0, 16.0));
    let hit = ui.interact(button, id.with("close"), Sense::click());
    ui.painter().text(button.center(), egui::Align2::CENTER_CENTER, "×", egui::FontId::proportional(15.0), ink);
    if hit.clicked() {
        *close = true;
    }
    ui.advance_cursor_after_rect(row);
    let head = ui.interact(row, id.with("head"), Sense::click_and_drag());
    if head.clicked() {
        *fold = Some(!collapsed);
    }
    head
}

/// The small arrow on the card's edge facing the selection.
fn notch(ui: &mut Ui, rect: Rect, y: f32, flipped: bool) {
    let env = Env::of(ui);
    let fill = StyleCx::of_env(ui.ctx(), &env).color(env.tokens.color.surface.raised).egui();
    let y = y.clamp(rect.min.y + 18.0, (rect.max.y - 18.0).max(rect.min.y + 18.0));
    let (tip, edge) = if flipped { (rect.max.x + NOTCH, rect.max.x) } else { (rect.min.x - NOTCH, rect.min.x) };
    let painter = ui.ctx().layer_painter(egui::LayerId::new(Order::Middle, Id::new("kasheeda-notch"))).with_clip_rect(rect.expand(NOTCH + 2.0));
    painter.add(egui::Shape::convex_polygon(vec![pos2(tip, y), pos2(edge, y - NOTCH), pos2(edge, y + NOTCH)], fill, Stroke::NONE));
}

/// The card folded to a small, quiet disc beside the selection: the way back to the full card, by a
/// click or Shift+P, with the key named in its tooltip.
fn folded(app: &mut VectorcraftApp, ui: &mut Ui, at: Pos2) {
    let id = Id::new("kasheeda-properties-folded");
    let side = FOLDED;
    let env = Env::of(ui);
    let cx = StyleCx::of_env(ui.ctx(), &env);
    let raised = cx.color(env.tokens.color.surface.raised).egui();
    let fill = Color32::from_rgb(raised.r(), raised.g(), raised.b());
    let edge = cx.color(env.tokens.color.line.border).egui();
    let ink = cx.color(env.tokens.color.text.normal).egui();
    let mut opened = false;
    Area::new(id).order(Order::Middle).fade_in(true).fixed_pos(at).show(ui.ctx(), |ui| {
        let (rect, hit) = ui.allocate_exact_size(Vec2::splat(side), Sense::click());
        let painter = ui.painter();
        painter.circle_filled(rect.center(), side / 2.0, fill);
        painter.circle_stroke(rect.center(), side / 2.0, Stroke::new(1.0, edge));
        // Three short rules: the quiet mark of a card of controls, drawn rather than set in a font.
        for (i, w) in [11.0_f32, 7.0, 9.0].into_iter().enumerate() {
            let y = rect.center().y - 4.0 + i as f32 * 4.0;
            painter.line_segment([pos2(rect.center().x - w / 2.0, y), pos2(rect.center().x + w / 2.0, y)], Stroke::new(1.0, ink));
        }
        if hit.clicked() {
            opened = true;
        }
        hit.on_hover_text(format!("{} (Shift+P)", tl!("Properties")));
    });
    if opened {
        app.ui.floating_cards.properties.expanded = true;
    }
}

/// KASHEEDA: View › Properties Card, the command Edit › Keyboard Shortcuts lists and reassigns like
/// any other (Shift+P by default): `open` sets the card open or folded, and without it the card
/// folds what is open and opens what is folded. Returns whether the card is open.
pub(crate) fn toggle(app: &mut VectorcraftApp, open: Option<bool>) -> bool {
    let cards = &mut app.ui.floating_cards;
    cards.properties.expanded = open.unwrap_or(!cards.properties.expanded);
    cards.properties.expanded
}
