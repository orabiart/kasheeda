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
