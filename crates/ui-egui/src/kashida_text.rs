//! KASHEEDA: the kashida handles on the Arabic type the canvas has selected.
//!
//! One handle sits on each join of a selected type object where a kashida may go, which is what
//! `text.kashidaJoints` lists: two letters that really join, both with Kashidas on, in a face that
//! has a tatweel glyph. So a face with no tatweel, or letters that do not join, show no handle at
//! all. Dragging a handle along the line sets that join's tatweels through `text.setKashida` live —
//! the type re-lays out under the hand — and the whole drag commits as one undo step named Kashida.

use craft::behavior::CanvasView;
use egui::{Id, Rect, Sense, Stroke, Ui, vec2};
use serde_json::json;
use vectorcraft_doc::{NodeId, NodeKind, TextObject};
use vectorcraft_text::FontDb;

use crate::VectorcraftApp;
use crate::panels::{Live, live_run};

/// The handle's side, in screen points.
const HANDLE: f32 = 11.0;
/// The most tatweels one join takes, as `text.setKashida` allows.
const MAX_TATWEELS: f64 = 64.0;

/// A join of the selected type where a kashida may go: its first byte, the tatweels it holds now,
/// and where its handle sits on screen.
#[derive(Clone, Copy, Debug)]
struct Joint {
    at: usize,
    count: usize,
    screen: egui::Pos2,
}

/// What a drag started from: the join, the tatweels it held, where the hand pressed, and how far one
/// tatweel takes the line at the type's size and scale, so the length follows the hand.
#[derive(Clone, Debug)]
struct Drag {
    at: usize,
    start: usize,
    from: egui::Pos2,
    per_tatweel: f64,
}

pub(crate) fn show(app: &mut VectorcraftApp, ui: &mut Ui, view: &CanvasView, canvas: Rect) {
    if app.ui.screen_mode >= 3 || app.any_dialog_open() {
        return;
    }
    let zoom = view.zoom as f64;
    if !(zoom.is_finite() && zoom > 0.0) {
        return;
    }
    // The selected type objects, and their joins, gathered before anything is drawn: `run` takes the
    // session, so the selection is read once and let go of.
    let targets: Vec<(NodeId, TextObject, Vec<usize>)> = {
        let Some(st) = app.session.active() else { return };
        let mut found = Vec::new();
        for id in st.selection.objects.iter().copied() {
            let Some(node) = st.doc.node(id) else { continue };
            let NodeKind::Text(t) = &node.kind else { continue };
            found.push((id, (**t).clone(), Vec::new()));
        }
        found
    };
    if targets.is_empty() {
        return;
    }
    // The joins the command lists are the only ones a handle may sit on.
    for (id, _, joints) in targets.iter_mut() {
        let Ok(value) = app.run("text.kashidaJoints", json!({ "id": id.0 })) else { continue };
        let Some(list) = value.get("joints").and_then(|v| v.as_array()) else { continue };
        joints.extend(list.iter().filter_map(|j| j.get("start").and_then(|s| s.as_u64())).map(|s| s as usize));
    }
    let ink = ui.visuals().text_color();
    let edge = ui.visuals().extreme_bg_color;
    let painter = ui.painter_at(canvas);
    for (id, t, joins) in &targets {
        if joins.is_empty() {
            continue;
        }
        let lay = vectorcraft_text::layout(FontDb::global(), t);
        // One tatweel's length in document points, for the drag: its advance at the type's size,
        // through the object's own transform.
        let per_tatweel = tatweel_advance(t);
        for &at in joins {
            let (top, _bottom) = vectorcraft_text::caret_position(&lay, at);
            let doc = t.xf * top;
            let screen = screen_point(view, doc);
            if !canvas.contains(screen) {
                continue;
            }
            let handle_id = Id::new(("kasheeda-text-kashida", id.0, at));
            let mut drawn = Joint { at, count: 0, screen };
            // While this handle is dragged it stays where the hand put it: the join grows out from
            // under it, as the word's own handle does.
            if ui.ctx().input(|i| i.pointer.any_down())
                && let Some(drag) = ui.ctx().data(|d| d.get_temp::<Drag>(handle_id))
                && drag.at == at
            {
                drawn.screen = drag.from;
            }
            let hit = Rect::from_center_size(drawn.screen, vec2(HANDLE * 2.0, HANDLE * 2.0));
            let resp = ui.interact(hit, handle_id, Sense::drag());
            if resp.drag_started() {
                let start = current_count(app, *id, at);
                let from = resp.interact_pointer_pos().unwrap_or(drawn.screen);
                ui.ctx().data_mut(|d| d.insert_temp(handle_id, Drag { at, start, from, per_tatweel }));
            }
            if (resp.dragged() || resp.drag_stopped())
                && let Some(drag) = ui.ctx().data(|d| d.get_temp::<Drag>(handle_id))
            {
                // Pulling the handle away from the letters after the join lengthens it: the line
                // reads right to left, so away is left. One tatweel of travel is one tatweel.
                let now = ui.ctx().input(|i| i.pointer.latest_pos()).unwrap_or(drag.from);
                let travel = (now.x - drag.from.x) as f64 / zoom;
                let per = if drag.per_tatweel.is_finite() && drag.per_tatweel > 0.0 { drag.per_tatweel } else { return };
                let count = (drag.start as f64 - travel / per).round().clamp(0.0, MAX_TATWEELS) as usize;
                let phase = if resp.drag_stopped() { Live::Released } else { Live::Dragging };
                live_run(app, "Kashida", "text.setKashida", json!({ "id": id.0, "at": at, "count": count }), phase);
            }
            let hot = resp.hovered() || resp.dragged();
            painter.circle_filled(drawn.screen, if hot { HANDLE * 0.62 } else { HANDLE * 0.5 }, if hot { ink } else { edge });
            painter.circle_stroke(drawn.screen, if hot { HANDLE * 0.62 } else { HANDLE * 0.5 }, Stroke::new(1.5, ink));
        }
    }
}

/// The tatweels join `at` of type `id` holds now, as `text.kashidaJoints` reports it.
fn current_count(app: &mut VectorcraftApp, id: NodeId, at: usize) -> usize {
    let Ok(value) = app.run("text.kashidaJoints", json!({ "id": id.0 })) else { return 0 };
    let Some(list) = value.get("joints").and_then(|v| v.as_array()) else { return 0 };
    list.iter()
        .find(|j| j.get("start").and_then(|s| s.as_u64()).map(|s| s as usize) == Some(at))
        .and_then(|j| j.get("count").and_then(|c| c.as_u64()))
        .unwrap_or(0) as usize
}

/// One tatweel's advance in document points: the face's advance at the type's size, through the
/// object's transform. Zero when the face has no tatweel, which shows no handle anyway.
fn tatweel_advance(t: &TextObject) -> f64 {
    let Some(run) = t.runs.first() else { return 0.0 };
    let Some(face) = FontDb::global().face(&run.style.font_family, &run.style.font_style) else { return 0.0 };
    let gid = face.glyph_for('\u{0640}');
    let upem = face.units_per_em();
    if gid == 0 || upem <= 0.0 {
        return 0.0;
    }
    let scale = run.style.size / upem;
    let (a, b) = (t.xf * vectorcraft_geom::Point::new(0.0, 0.0), t.xf * vectorcraft_geom::Point::new(face.advance(gid) * scale, 0.0));
    (b - a).hypot()
}

/// A document point on screen, through the view's own mapping.
fn screen_point(view: &CanvasView, p: vectorcraft_geom::Point) -> egui::Pos2 {
    let r = vectorcraft_geom::Rect::new(p.x, p.y, p.x, p.y);
    Rect::from_points(&view.quad(r)).center()
}
