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

/// KASHEEDA: the tools rail as the comp he approved draws it: a pill standing off the window edge,
/// with the tools inside it exactly where they were. `rect` is the column the dock gave the rail;
/// painted before the rail's own content, so the tools sit on it.
pub fn pill_backdrop(ui: &Ui, rect: Rect) {
    use craft::ui::runtime::env::Env;
    use craft::ui::style::StyleCx;
    let env = Env::of(ui);
    let cx = StyleCx::of_env(ui.ctx(), &env);
    let fill = opaque(cx.color(env.tokens.color.surface.raised).egui());
    let surround = opaque(cx.color(env.tokens.color.surface.canvas).egui());
    // Off the window edge on every side, so the column reads as a rail standing on the window
    // rather than as a band cut into it.
    let outer = rect.shrink2(egui::vec2(5.0, 8.0));
    if outer.width() < 12.0 || outer.height() < 24.0 {
        return;
    }
    // Fully round ends: the radius is half the width, so the top and bottom are true semicircles.
    let radius = (outer.width() / 2.0).round().clamp(0.0, 255.0) as u8;
    let painter = ui.painter();
    painter.rect_filled(outer, egui::CornerRadius::same(radius), surround);
    painter.rect_filled(outer.shrink(1.0), egui::CornerRadius::same(radius.saturating_sub(1)), fill);
}

/// The token's colour with no alpha: a rail over a column must not show what lies under it.
fn opaque(c: egui::Color32) -> egui::Color32 {
    egui::Color32::from_rgb(c.r(), c.g(), c.b())
}
