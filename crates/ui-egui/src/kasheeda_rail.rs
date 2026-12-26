//! Kasheeda's own pieces of the tool rail that the framework has no place for.
//!
//! The approved comp puts one button under the rail's grid: the All Tools drawer's name and how
//! many tools it holds, inside a dashed edge, across the rail's full width. The framework draws
//! that opener as one icon cell, which a two-column rail cannot hold, so Kasheeda draws it here.

use egui::{Align2, Color32, CornerRadius, FontId, Rect, Response, Sense, Stroke, Ui, Vec2};

/// The button's corner radius, as the comp rounds it.
const RADIUS: u8 = 6;
/// The dash and the gap of its edge.
const DASH: f32 = 3.0;
const GAP: f32 = 2.5;

/// The comp's All Tools button: `label` across `width`, in a dashed rounded edge, one text row high.
pub fn all_tools_button(ui: &mut Ui, label: &str, width: f32) -> Response {
    let height = ui.spacing().interact_size.y.max(20.0);
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, height), Sense::click());
    let visuals = ui.style().interact(&response);
    let radius = CornerRadius::same(RADIUS);
    if response.hovered() {
        ui.painter().rect_filled(rect, radius, visuals.bg_fill);
    }
    ui.painter().text(rect.center(), Align2::CENTER_CENTER, label, FontId::proportional(10.0), visuals.text_color());
    dashed_edge(ui, rect, RADIUS as f32, visuals.bg_stroke.color);
    // Named as the framework's own opener was, so the button keeps its place for assistive tools.
    response.widget_info(|| egui::WidgetInfo::labeled(egui::WidgetType::Button, true, label));
    response
}

/// A dashed rounded rectangle around `rect`: the comp's edge, drawn as one path so the dashes run
/// round the corners instead of starting over on each side.
fn dashed_edge(ui: &Ui, rect: Rect, radius: f32, color: Color32) {
    let r = radius.min(rect.width() / 2.0).min(rect.height() / 2.0);
    let corners = [
        (rect.right_top() + Vec2::new(-r, r), -std::f32::consts::FRAC_PI_2),
        (rect.right_bottom() + Vec2::new(-r, -r), 0.0),
        (rect.left_bottom() + Vec2::new(r, -r), std::f32::consts::FRAC_PI_2),
        (rect.left_top() + Vec2::new(r, r), std::f32::consts::PI),
    ];
    let mut points: Vec<egui::Pos2> = Vec::with_capacity(4 * 5 + 1);
    for (center, start) in corners {
        for i in 0..=4 {
            let angle = start + std::f32::consts::FRAC_PI_2 * (i as f32 / 4.0);
            points.push(center + Vec2::new(angle.cos(), angle.sin()) * r);
        }
    }
    if let Some(first) = points.first().copied() {
        points.push(first);
    }
    ui.painter().extend(egui::Shape::dashed_line_with_offset(&points, Stroke::new(1.0, color), &[DASH], &[GAP], 0.0));
}

/// The rect the Tools rail was last drawn in.
///
/// The comp's rail has no grip bar, so the rail moves by a press on its own empty space: the press
/// goes to a button where there is one, and to the rail otherwise. The rect is kept here so a drag
/// can be tested by pressing on it, and so the line that says where it will dock is drawn at the
/// edge the pointer is on.
thread_local! {
    static RAIL_RECT: std::cell::Cell<Option<Rect>> = const { std::cell::Cell::new(None) };
}

/// Where a press on the rail's empty space grabbed it, while the pointer holds it.
thread_local! {
    static GRABBED: std::cell::Cell<Option<egui::Pos2>> = const { std::cell::Cell::new(None) };
    static GRABS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
    static DROPS: std::cell::Cell<u32> = const { std::cell::Cell::new(0) };
}

/// Counts the presses the rail took as its own since the last call, so a test can tell a press the
/// rail never received from one it received and did not act on.
pub fn take_grabs() -> u32 {
    GRABS.with(|count| count.replace(0))
}

/// Counts the drops the rail acted on since the last call.
pub fn take_drops() -> u32 {
    DROPS.with(|count| count.replace(0))
}

/// Keeps `rect`, the rect the Tools rail was drawn in this pass.
pub fn set_rail_rect(rect: Rect) {
    RAIL_RECT.with(|kept| kept.set(Some(rect)));
}

/// The rect the Tools rail was drawn in last, when it was.
pub fn rail_rect() -> Option<Rect> {
    RAIL_RECT.with(std::cell::Cell::get)
}

/// Takes a press on the rail's own space as the start of holding the rail, and returns where it was
/// grabbed once the pointer lets go: `(grabbed, dropped)`.
///
/// The press is read from egui's pointer, not taken as a widget's drag, and the rail's own space is
/// what is left when the buttons the grid showed and the footer under them are taken out: a press a
/// button would have taken is that button's, and a press on the rail between them is the rail's. The
/// dock draws an interactive widget over the rail's whole body, so a widget here would lose the
/// press to it; nothing is registered, and nothing a button needs is given up.
pub fn rail_grab(ui: &egui::Ui, rail: Rect, buttons: &[Rect], footer: Option<Rect>) -> Option<(egui::Pos2, egui::Pos2)> {
    let ctx = ui.ctx();
    let (pressed, down, at) = ctx.input(|input| (input.pointer.primary_pressed(), input.pointer.primary_down(), input.pointer.latest_pos()));
    if pressed
        && let Some(at) = at
    {
        // A button's own press is the button's: two points of slack around each, so the edge of a
        // button is still the button's.
        let taken = buttons.iter().chain(footer.iter()).any(|rect| rect.expand(2.0).contains(at));
        if rail.contains(at) && !taken {
            GRABBED.with(|kept| kept.set(Some(at)));
            GRABS.with(|count| count.set(count.get() + 1));
        }
    }
    let Some(from) = GRABBED.with(std::cell::Cell::get) else { return None };
    if down {
        if let Some(at) = at {
            ctx.set_cursor_icon(egui::CursorIcon::Grabbing);
            drop_line(ui, at);
        }
        return None;
    }
    GRABBED.with(|kept| kept.set(None));
    DROPS.with(|count| count.set(count.get() + 1));
    at.map(|to| (from, to))
}

/// The edge the rail docks on when it is dropped with the pointer at `at`: the window's start edge
/// for a pointer on the first half of it, and its end edge otherwise.
pub fn drop_edge(screen: Rect, at: egui::Pos2) -> craft::behavior::dock::DockEdge {
    if at.x < screen.center().x { craft::behavior::dock::DockEdge::Start } else { craft::behavior::dock::DockEdge::End }
}

/// The line the rail will dock on, while it is held: a bar in the accent at the window edge the
/// pointer is on, drawn over the window rather than in the rail, which is moving.
pub fn drop_line(ui: &Ui, at: egui::Pos2) {
    let ctx = ui.ctx();
    let screen = ctx.content_rect();
    let edge = drop_edge(screen, at);
    let env = craft::ui::runtime::env::Env::of(ui);
    let cx = craft::ui::style::StyleCx::of_env(ctx, &env);
    let accent = cx.color(env.tokens.color.accent.solid).egui();
    let x = if edge == craft::behavior::dock::DockEdge::Start { screen.left() + 1.5 } else { screen.right() - 1.5 };
    let bar = Rect::from_min_max(egui::pos2(x - 1.5, screen.top()), egui::pos2(x + 1.5, screen.bottom()));
    ctx.layer_painter(egui::LayerId::new(egui::Order::Foreground, egui::Id::new("kasheeda-rail-drop")))
        .rect_filled(bar, CornerRadius::ZERO, accent);
}
