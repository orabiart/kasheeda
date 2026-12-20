//! KASHEEDA: the kashida handles on the Arabic word the «Arabic Word» panel last placed.
//!
//! One small handle sits on each join the two letters really make. Dragging it left pulls the rest
//! of the word left, so that join lengthens; dragging it right shortens it. The word is rebuilt
//! through `shape.arabicWord {id, ...}` while the handle moves, so it re-lays out live, and the whole
//! drag is one undo step (the live run previews on an interaction snapshot and commits on release).

use craft::behavior::CanvasView;
use egui::{Id, Rect, Sense, Stroke, Ui, vec2};
use serde_json::json;
use vectorcraft_brush::qalam::{Kashida, layout_word_kashidas};

use crate::VectorcraftApp;
use crate::panels::{Live, live_run};

/// The handle's side, in screen points.
const HANDLE: f32 = 11.0;
/// The longest one join stretches, in the letterforms' units (about 50 to the em).
const MAX_LEN: f64 = 60.0;

/// What a drag started from: the join, its length then, and every join's length, so the drag moves
/// one join and leaves the others where they were.
#[derive(Clone, Debug)]
struct Drag {
    after: usize,
    start: f64,
    base: Vec<(usize, f64)>,
}

pub(crate) fn show(app: &mut VectorcraftApp, ui: &mut Ui, view: &CanvasView, canvas: Rect) {
    if app.ui.screen_mode >= 3 || app.any_dialog_open() {
        return;
    }
    let Some(placed) = crate::panels::arabic_word::placed(ui.ctx()) else { return };
    if placed.text.trim().is_empty() {
        return;
    }
    let scale = placed.size / 50.0;
    let laid = layout_word_kashidas(&placed.style, &placed.text, &kashidas(&placed.kashidas));
    if laid.len() < 2 {
        return;
    }
    let zoom = view.zoom as f64;
    if !(zoom.is_finite() && zoom > 0.0 && scale.is_finite() && scale > 0.0) {
        return;
    }
    let ink = ui.visuals().text_color();
    let edge = ui.visuals().extreme_bg_color;
    let painter = ui.painter_at(canvas);
    for i in 1..laid.len() {
        let (a, b) = (&laid[i - 1], &laid[i]);
        // Only a join the two letters make can stretch.
        if b.key != 'm' && b.key != 'f' {
            continue;
        }
        let after = i - 1;
        // The join in document points, then on screen.
        let doc = vectorcraft_geom::Point::new(placed.x + (a.x + a.glyph.exit) * scale, placed.y);
        let at = screen_point(view, doc);
        if !canvas.contains(at) {
            continue;
        }
        let id = Id::new(("kasheeda-kashida", placed.id, after));
        let hit = Rect::from_center_size(at, vec2(HANDLE * 2.0, HANDLE * 2.0));
        let resp = ui.interact(hit, id, Sense::drag());
        if resp.drag_started() {
            let start = placed.kashidas.iter().find(|(i, _)| *i == after).map_or(0.0, |(_, l)| *l);
            let drag = Drag { after, start, base: placed.kashidas.clone() };
            ui.ctx().data_mut(|d| d.insert_temp(id, drag));
        }
        if resp.dragged()
            && let Some(drag) = ui.ctx().data(|d| d.get_temp::<Drag>(id))
        {
            // Pulling left lengthens the join: the letters after it move left, as the word reads.
            let moved = resp.drag_delta().x as f64 / zoom / scale;
            let length = (drag.start - moved).clamp(0.0, MAX_LEN);
            let mut list = drag.base.clone();
            match list.iter_mut().find(|(i, _)| *i == drag.after) {
                Some(entry) => entry.1 = length,
                None => list.push((drag.after, length)),
            }
            rebuild(app, &placed, &list, Live::Dragging);
        }
        if resp.drag_stopped()
            && let Some(drag) = ui.ctx().data(|d| d.get_temp::<Drag>(id))
        {
            let moved = resp.drag_delta().x as f64 / zoom / scale;
            let length = (drag.start - moved).clamp(0.0, MAX_LEN);
            let mut list = drag.base.clone();
            match list.iter_mut().find(|(i, _)| *i == drag.after) {
                Some(entry) => entry.1 = length,
                None => list.push((drag.after, length)),
            }
            rebuild(app, &placed, &list, Live::Released);
        }
        let hot = resp.hovered() || resp.dragged();
        painter.circle_filled(at, if hot { HANDLE * 0.62 } else { HANDLE * 0.5 }, if hot { ink } else { edge });
        painter.circle_stroke(at, if hot { HANDLE * 0.62 } else { HANDLE * 0.5 }, Stroke::new(1.5, ink));
    }
}

/// The word rebuilt with `list` as its joins, live while a handle moves and committed when it stops.
fn rebuild(app: &mut VectorcraftApp, placed: &crate::panels::arabic_word::Placed, list: &[(usize, f64)], phase: Live) {
    let params = json!({
        "id": placed.id,
        "text": placed.text,
        "style": placed.style,
        "size": placed.size,
        "x": placed.x,
        "y": placed.y,
        "kashidas": list.iter().filter(|(_, l)| *l > 0.0).map(|(a, l)| json!({ "after": a, "length": l })).collect::<Vec<_>>(),
    });
    live_run(app, "Kashida", "shape.arabicWord", params, phase);
}

fn kashidas(list: &[(usize, f64)]) -> Vec<Kashida> {
    list.iter().map(|(after, length)| Kashida { after: *after, length: *length }).collect()
}

/// A document point on screen, through the view's own mapping.
fn screen_point(view: &CanvasView, p: vectorcraft_geom::Point) -> egui::Pos2 {
    let r = vectorcraft_geom::Rect::new(p.x, p.y, p.x, p.y);
    Rect::from_points(&view.quad(r)).center()
}
