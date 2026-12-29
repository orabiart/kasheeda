//! KASHEEDA: the kashida handles on the Arabic type the canvas has selected.
//!
//! One handle sits on each join of a selected type object where a kashida may go, which is what
//! `text.kashidaJoints` lists: two letters that really join, both with Kashidas on, in a face that
//! has a tatweel glyph. So a face with no tatweel, or letters that do not join, show no handle at
//! all. Dragging a handle along the line sets that join's tatweels through `text.setKashida` live —
//! the type re-lays out under the hand — and the whole drag commits as one undo step named Kashida.
//! A click on a handle adds one tatweel where it stands (Shift-click takes one away): a hand that
//! presses and lets go should see the join grow, and a pull shorter than one tatweel is no pull.

use craft::behavior::CanvasView;
use craft::theme::variant::Tone;
use craft::ui::runtime::env::WindowKey;
use craft::ui::runtime::toast::{self, Toast};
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

/// KASHEEDA (test): where this pass put the handles, for a trial that drags one of them.
#[cfg(test)]
const HANDLES: &str = "kashida-text-handles";

/// KASHEEDA (test): the handles the last pass drew, each with the byte of its join.
#[cfg(test)]
pub(crate) fn handles(ctx: &egui::Context) -> Vec<(usize, egui::Pos2)> {
    ctx.data(|d| d.get_temp::<Vec<(usize, egui::Pos2)>>(Id::new(HANDLES))).unwrap_or_default()
}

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
    #[cfg(test)]
    ui.ctx().data_mut(|d| d.insert_temp(Id::new(HANDLES), Vec::<(usize, egui::Pos2)>::new()));
    if app.ui.screen_mode >= 3 || app.any_dialog_open() {
        return;
    }
    let zoom = view.zoom as f64;
    if !(zoom.is_finite() && zoom > 0.0) {
        return;
    }
    // The selected type objects, and their joins, gathered before anything is drawn: `run` takes the
    // session, so the selection is read once and let go of.
    let mut targets: Vec<(NodeId, TextObject, Vec<usize>)> = {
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
    for (id, _, joins) in targets.iter_mut() {
        *joins = joints(app, *id);
    }
    let ink = ui.visuals().text_color();
    let edge = ui.visuals().extreme_bg_color;
    let painter = ui.painter_at(canvas);
    for (id, t, joins) in &targets {
        if joins.is_empty() {
            continue;
        }
        let lay = vectorcraft_text::layout(FontDb::global(), t);
        for &at in joins {
            // One tatweel's length in document points, for the drag: its advance in the face and at the
            // size of the run that holds this join, through the object's own transform.
            let per_tatweel = tatweel_advance_at(t, at);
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
            #[cfg(test)]
            ui.ctx().data_mut(|d| {
                let mut list = d.get_temp::<Vec<(usize, egui::Pos2)>>(Id::new(HANDLES)).unwrap_or_default();
                list.push((at, drawn.screen));
                d.insert_temp(Id::new(HANDLES), list);
            });
            let hit = Rect::from_center_size(drawn.screen, vec2(HANDLE * 2.0, HANDLE * 2.0));
            let resp = ui.interact(hit, handle_id, Sense::click_and_drag());
            // A click lengthens the join by one tatweel where the dot stands (Shift-click takes one
            // away): a hand that presses and lets go expects the join to grow, not to wait for a pull.
            if resp.clicked() {
                let start = current_count(app, *id, at);
                let back = ui.ctx().input(|i| i.modifiers.shift);
                let count = if back { start.saturating_sub(1) } else { (start + 1).min(MAX_TATWEELS as usize) };
                set_kashida(app, ui, *id, at, count, Live::Released);
            }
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
                let count = drag_count(drag.start, travel, drag.per_tatweel);
                let phase = if resp.drag_stopped() { Live::Released } else { Live::Dragging };
                set_kashida(app, ui, *id, at, count, phase);
            }
            // Three states a hand reads without being told: at rest a small disc on the edge colour, under
            // the pointer a bigger one in the ink colour, and held a bigger one again filled with the
            // accent — so a press that is about to stretch a join looks like one before it moves.
            let hot = resp.hovered() || resp.dragged();
            let held = resp.is_pointer_button_down_on() || resp.dragged();
            let radius = if held { HANDLE * 0.74 } else if hot { HANDLE * 0.62 } else { HANDLE * 0.5 };
            let fill = if held { ui.visuals().selection.bg_fill } else if hot { ink } else { edge };
            painter.circle_filled(drawn.screen, radius, fill);
            painter.circle_stroke(drawn.screen, radius, Stroke::new(if held { 2.5 } else { 1.5 }, ink));
        }
    }
}

/// Sets join `at` of type `id` to `count` tatweels. A refusal is a toast over the canvas as well as the
/// status bar's line: a message where the hand is looking is the difference between a tool that says
/// why it will not stretch a join and one that looks broken.
fn set_kashida(app: &mut VectorcraftApp, ui: &Ui, id: NodeId, at: usize, count: usize, phase: Live) {
    let was = app.ui.status.clone();
    live_run(app, "Kashida", "text.setKashida", json!({ "id": id.0, "at": at, "count": count }), phase);
    if phase == Live::Released && app.ui.status != was && !app.ui.status.is_empty() {
        let message = app.ui.status.clone();
        toast::post(ui.ctx(), &WindowKey::main(), Toast::new(message).tone(Tone::Bad).timeout(Some(8.0)));
    }
}

/// The joins of type `id` where a kashida may go, from the document's cache: `text.kashidaJoints`
/// lays the whole type out, which is too slow to run on every frame of a canvas pass. Kept for
/// (document uid, revision, object), so it is read again when any of the three changes.
fn joints(app: &mut VectorcraftApp, id: NodeId) -> Vec<usize> {
    let key = {
        let Some(st) = app.session.active() else { return Vec::new() };
        (st.uid, st.revision, id)
    };
    if let Some((cached, joins)) = &app.canvas.kashida_joints
        && *cached == key
    {
        return joins.clone();
    }
    let Ok(value) = app.run("text.kashidaJoints", json!({ "id": id.0 })) else { return Vec::new() };
    let joins: Vec<usize> = value
        .get("joints")
        .and_then(|v| v.as_array())
        .map(|list| list.iter().filter_map(|j| j.get("start").and_then(|s| s.as_u64())).map(|s| s as usize).collect())
        .unwrap_or_default();
    app.canvas.kashida_joints = Some((key, joins.clone()));
    joins
}

/// The tatweels join `start` holds after a drag that moved the hand `travel` document points away
/// from it, one tatweel taking `per` points: away from the letters after the join lengthens it and
/// back shortens it, within what `text.setKashida` takes. A face whose tatweel takes no room leaves
/// the join as it was rather than adding characters that do nothing.
fn drag_count(start: usize, travel: f64, per: f64) -> usize {
    if !(per.is_finite() && per > 0.0) || !travel.is_finite() {
        return start;
    }
    (start as f64 - travel / per).round().clamp(0.0, MAX_TATWEELS) as usize
}

/// KASHEEDA (test): drag the handle on join `at` to `count` tatweels through the path a hand drives
/// — the live preview on the interaction snapshot, then the commit — for a trial that cannot hand a
/// pointer to the canvas.
#[cfg(test)]
pub(crate) fn drag_handle(app: &mut VectorcraftApp, id: NodeId, at: usize, count: usize) {
    let params = json!({ "id": id.0, "at": at, "count": count });
    live_run(app, "Kashida", "text.setKashida", params.clone(), Live::Dragging);
    live_run(app, "Kashida", "text.setKashida", params, Live::Released);
}

/// The document-space points of the handles of type `t`: one per join, at the caret that starts it.
#[cfg(test)]
pub(crate) fn handle_points(t: &TextObject, joins: &[usize]) -> Vec<(usize, vectorcraft_geom::Point)> {
    let lay = vectorcraft_text::layout(FontDb::global(), t);
    joins.iter().map(|&at| (at, t.xf * vectorcraft_text::caret_position(&lay, at).0)).collect()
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

/// One tatweel's advance in document points at the join `at`: the advance in the face and at the size
/// of the run that holds that byte, through the object's transform — the same face `text.setKashida`
/// measures the join in. The first run's face is not it: a type of several runs took every pull for
/// nothing when the first run's face had no tatweel of its own. Zero when the face has no tatweel.
fn tatweel_advance_at(t: &TextObject, at: usize) -> f64 {
    let mut start = 0;
    let mut style = t.runs.last().map(|r| &r.style);
    for run in &t.runs {
        let end = start + run.text.len();
        if at < end {
            style = Some(&run.style);
            break;
        }
        start = end;
    }
    let Some(style) = style else { return 0.0 };
    let Some(face) = FontDb::global().face(&style.font_family, &style.font_style) else { return 0.0 };
    let gid = face.glyph_for('\u{0640}');
    let upem = face.units_per_em();
    if gid == 0 || upem <= 0.0 {
        return 0.0;
    }
    let scale = style.size / upem;
    let (a, b) = (t.xf * vectorcraft_geom::Point::new(0.0, 0.0), t.xf * vectorcraft_geom::Point::new(face.advance(gid) * scale, 0.0));
    (b - a).hypot()
}

/// A document point on screen, through the view's own mapping.
fn screen_point(view: &CanvasView, p: vectorcraft_geom::Point) -> egui::Pos2 {
    let r = vectorcraft_geom::Rect::new(p.x, p.y, p.x, p.y);
    Rect::from_points(&view.quad(r)).center()
}

#[cfg(test)]
mod tests {
    use super::*;
    use vectorcraft_doc::CharStyle;
    use vectorcraft_doc::{TextObject, TextRun};
    use vectorcraft_text::test_fonts::{ArabicFont, arabic_font};

    fn style(kind: ArabicFont) -> CharStyle {
        CharStyle { font_family: kind.family().into(), size: 100.0, ..CharStyle::default() }
    }

    /// A face whose letters join and carry a tatweel: the one a kashida handle is drawn for.
    fn joining_face() -> ArabicFont {
        let kind = ArabicFont::PresentationForms;
        FontDb::global().add_font(arabic_font(kind).expect("the test font builds"));
        kind
    }

    /// A face whose letters do not join: a kashida there has nothing to lengthen, so the canvas
    /// draws no handle.
    #[test]
    fn a_type_whose_letters_do_not_join_has_no_handle() {
        let kind = ArabicFont::NoForms;
        FontDb::global().add_font(arabic_font(kind).expect("the test font builds"));
        let t = TextObject::point(vectorcraft_geom::Point::ZERO, "بت", style(kind));
        assert!(handle_points(&t, &[]).is_empty(), "no join, no handle");
    }

    /// A handle sits at the caret that starts its join, not at the letter's own edge: the join in the
    /// middle of a word is marked where the two letters meet.
    #[test]
    fn a_handle_sits_where_its_join_starts() {
        let kind = joining_face();
        let t = TextObject::point(vectorcraft_geom::Point::ZERO, "بت", style(kind));
        let lay = vectorcraft_text::layout(FontDb::global(), &t);
        let points = handle_points(&t, &[2]);
        assert_eq!(points.len(), 1, "one join, one handle");
        assert_eq!(points[0].0, 2, "the join's byte");
        assert_eq!(points[0].1, t.xf * vectorcraft_text::caret_position(&lay, 2).0, "at the join's caret");
    }

    /// A drag counts tatweels by the face's own advance: away from the letters after the join adds
    /// one per advance travelled, back takes them away, and a tatweel that takes no room changes
    /// nothing.
    #[test]
    fn a_drag_counts_tatweels_by_their_advance() {
        assert_eq!(drag_count(0, -20.0, 10.0), 2, "two tatweels pulled away");
        assert_eq!(drag_count(3, 10.0, 10.0), 2, "one tatweel pushed back");
        assert_eq!(drag_count(2, 0.0, 10.0), 2, "no travel, no change");
        assert_eq!(drag_count(2, 10_000.0, 10.0), 0, "no fewer than none");
        assert_eq!(drag_count(0, -10_000.0, 10.0), MAX_TATWEELS as usize, "no more than the command takes");
        assert_eq!(drag_count(2, -20.0, 0.0), 2, "a tatweel that takes no room changes nothing");
    }

    /// The drag measures a join in the face and at the size of the run that holds it, not the first
    /// run's: a type of several runs took every pull for nothing when its first run's face had no
    /// tatweel of its own.
    #[test]
    fn the_drag_measures_the_join_in_the_face_that_draws_it() {
        let kind = joining_face();
        let elsewhere = CharStyle { font_family: "no face of this name".into(), ..style(kind) };
        let mut t = TextObject::point(vectorcraft_geom::Point::ZERO, "بت", style(kind));
        t.runs = vec![TextRun::new("ب".to_owned(), elsewhere), TextRun::new("ت".to_owned(), style(kind))];
        assert_eq!(tatweel_advance_at(&t, 0), 0.0, "the first run's face is not there");
        assert!(tatweel_advance_at(&t, 2) > 0.0, "the join's own face has a tatweel");
    }
}
