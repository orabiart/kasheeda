//! KASHEEDA: the kashida handles on the Arabic word the «Arabic Word» panel last placed.
//!
//! One small handle sits on each join the two letters really make. Dragging it left pulls the rest
//! of the word left, so that join lengthens; dragging it right shortens it. The word is rebuilt
//! through `shape.arabicWord {id, ...}` while the handle moves, so it re-lays out live, and the whole
//! drag is one undo step (the live run previews on an interaction snapshot and commits on release).

use craft::behavior::CanvasView;
use egui::{Id, Rect, Sense, Stroke, Ui, vec2};
use serde_json::json;
use vectorcraft_brush::qalam::{Kashida, layout_word_alternates};

use crate::VectorcraftApp;
use crate::panels::{Live, live_run};

/// The handle's side, in screen points.
const HANDLE: f32 = 11.0;
/// The badge's radius, in screen points: the mark on a letter drawn in a form of its own.
const BADGE: f32 = 7.0;
/// The longest one join stretches, in the letterforms' units (about 50 to the em).
const MAX_LEN: f64 = 60.0;

/// What a drag started from: the join, its length then, every join's length, so the drag moves one
/// join and leaves the others where they were, and where the handle was pressed, so it stays under
/// the pointer while the join grows out from under it.
#[derive(Clone, Debug)]
struct Drag {
    after: usize,
    start: f64,
    base: Vec<(usize, f64)>,
    at: egui::Pos2,
    /// Where the hand pressed: the join lengthens by how far the pointer has travelled from here, not
    /// by the last frame's step, so the length follows the hand and the release commits the whole pull.
    from: egui::Pos2,
}

/// KASHEEDA (test): where this pass put the handles, for a trial that drags one of them.
#[cfg(test)]
const HANDLES: &str = "kasheeda-kashida-handles";

pub(crate) fn show(app: &mut VectorcraftApp, ui: &mut Ui, view: &CanvasView, canvas: Rect) {
    #[cfg(test)]
    ui.ctx().data_mut(|d| d.insert_temp(Id::new(HANDLES), Vec::<(usize, egui::Pos2)>::new()));
    if app.ui.screen_mode >= 3 || app.any_dialog_open() {
        return;
    }
    let Some(placed) = crate::panels::arabic_word::placed(ui.ctx()) else { return };
    if placed.text.trim().is_empty() {
        return;
    }
    let scale = placed.size / 50.0;
    // The word as the document now draws it: the joins it stretches and the letters drawn in a form
    // of their own, so the handles sit on the joins that are there.
    let laid = layout_word_alternates(&placed.style, &placed.text, &kashidas(&placed.kashidas), &placed.alternates);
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
    // KASHEEDA (probe): every handle this pass draws, written to a file after the loop, so a script on
    // a real machine knows where each one is and can try them in turn.
    let probing = std::env::var_os("KASHEEDA_KASHIDA_PROBE").is_some();
    let mut probe_handles: Vec<(usize, egui::Pos2)> = Vec::new();
    for i in 1..laid.len() {
        let (a, b) = (&laid[i - 1], &laid[i]);
        // Only a join the two letters make can stretch.
        if b.key != 'm' && b.key != 'f' {
            continue;
        }
        let after = i - 1;
        // The join in document points, then on screen: its middle, so a stretched join is marked where
        // it stretched rather than at the letter it left behind.
        let mid = (a.x + a.glyph.exit + b.x + b.glyph.entry) / 2.0;
        let doc = vectorcraft_geom::Point::new(placed.x + mid * scale, placed.y);
        let mut at = screen_point(view, doc);
        if !canvas.contains(at) {
            continue;
        }
        let id = Id::new(("kasheeda-kashida", placed.id, after));
        // While this handle is dragged it stays where the hand put it: the join grows out from under it.
        if ui.ctx().input(|i| i.pointer.any_down())
            && let Some(drag) = ui.ctx().data(|d| d.get_temp::<Drag>(id))
            && drag.after == after
        {
            at = drag.at;
        }
        #[cfg(test)]
        ui.ctx().data_mut(|d| {
            let mut list = d.get_temp::<Vec<(usize, egui::Pos2)>>(Id::new(HANDLES)).unwrap_or_default();
            list.push((after, at));
            d.insert_temp(Id::new(HANDLES), list);
        });
        if probing {
            probe_handles.push((after, at));
        }
        let hit = Rect::from_center_size(at, vec2(HANDLE * 2.0, HANDLE * 2.0));
        let resp = ui.interact(hit, id, Sense::drag());
        if resp.drag_started() {
            let start = placed.kashidas.iter().find(|(i, _)| *i == after).map_or(0.0, |(_, l)| *l);
            let from = resp.interact_pointer_pos().unwrap_or(at);
            let drag = Drag { after, start, base: placed.kashidas.clone(), at, from };
            ui.ctx().data_mut(|d| d.insert_temp(id, drag));
        }
        if resp.dragged()
            && let Some(drag) = ui.ctx().data(|d| d.get_temp::<Drag>(id))
        {
            // Pulling left lengthens the join: the letters after it move left, as the word reads.
            let moved = hand_travel(ui.ctx(), drag.from) / zoom / scale;
            let length = (drag.start - moved).clamp(0.0, MAX_LEN);
            let mut list = drag.base.clone();
            match list.iter_mut().find(|(i, _)| *i == drag.after) {
                Some(entry) => entry.1 = length,
                None => list.push((drag.after, length)),
            }
            rebuild(app, ui.ctx(), &placed, &list, Live::Dragging);
        }
        if resp.drag_stopped()
            && let Some(drag) = ui.ctx().data(|d| d.get_temp::<Drag>(id))
        {
            let moved = hand_travel(ui.ctx(), drag.from) / zoom / scale;
            let length = (drag.start - moved).clamp(0.0, MAX_LEN);
            let mut list = drag.base.clone();
            match list.iter_mut().find(|(i, _)| *i == drag.after) {
                Some(entry) => entry.1 = length,
                None => list.push((drag.after, length)),
            }
            rebuild(app, ui.ctx(), &placed, &list, Live::Released);
        }
        let hot = resp.hovered() || resp.dragged();
        painter.circle_filled(at, if hot { HANDLE * 0.62 } else { HANDLE * 0.5 }, if hot { ink } else { edge });
        painter.circle_stroke(at, if hot { HANDLE * 0.62 } else { HANDLE * 0.5 }, Stroke::new(1.5, ink));
    }
    // KASHEEDA: the badge on a letter drawn in a form of its own, so the alternate is visible in the
    // document and not only in the panel: a disc above the letter, carrying the form's letter.
    for (at, form) in &placed.alternates {
        let Some(p) = laid.get(*at) else { continue };
        let mid = p.x + p.glyph.width * 0.5;
        // Above the letter: the glyph's own `top` is the height of its ink, measured upwards.
        let doc = vectorcraft_geom::Point::new(placed.x + mid * scale, placed.y + (p.glyph.top - 6.0) * scale);
        let mark = screen_point(view, doc);
        if !canvas.contains(mark) {
            continue;
        }
        painter.circle_filled(mark, BADGE, ui.visuals().selection.bg_fill);
        painter.text(mark, egui::Align2::CENTER_CENTER, &form.to_ascii_uppercase().to_string(), egui::FontId::proportional(10.0), egui::Color32::WHITE);
    }
    if probing {
        let (inner_w, inner_h) = ui.ctx().input(|i| i.raw.screen_rect).map(|r| (r.width(), r.height())).unwrap_or((1.0, 1.0));
        // Written every pass: the window of a shipped program has no console, and a script reads the
        // file before the drag and after it to know where the handles are and what the joins became.
        let mut text = format!("KASHIDA-PROBE inner_w={inner_w:.1} inner_h={inner_h:.1} kashidas={:?}\n", placed.kashidas);
        for (after, at) in &probe_handles {
            text.push_str(&format!("handle={after} x={:.1} y={:.1}\n", at.x, at.y));
        }
        let _ = std::fs::write("kashida-probe.txt", &text);
        use std::sync::atomic::{AtomicBool, Ordering};
        static SAID: AtomicBool = AtomicBool::new(false);
        if !SAID.swap(true, Ordering::Relaxed) {
            println!("{text}");
        }
    }
}

/// KASHEEDA (probe): the document and the one word the probe is about. A program started with
/// `KASHEEDA_KASHIDA_PROBE` set has a window with nothing open, so the probe opens a document first;
/// then it places one word and records it, so the handles are drawn for a script to put a real mouse
/// on. Nothing happens in a window nobody asked this of.
pub(crate) fn probe_document(app: &mut VectorcraftApp, ctx: &egui::Context) {
    use std::sync::atomic::{AtomicBool, Ordering};
    static ONCE: AtomicBool = AtomicBool::new(false);
    if ONCE.swap(true, Ordering::Relaxed) {
        return;
    }
    if app.session.active().is_none() {
        if let Err(why) = app.run("file.new", json!({})) {
            println!("the probe could not open a document: {why}");
            return;
        }
    }
    probe_word(app, ctx);
    // A line before the handles exist: the canvas writes the file again with them, and a script that
    // finds only this one knows the word was placed but the canvas never drew its handles.
    let (inner_w, inner_h) = ctx.input(|i| i.raw.screen_rect).map(|r| (r.width(), r.height())).unwrap_or((1.0, 1.0));
    let _ = std::fs::write("kashida-probe.txt", format!("KASHIDA-PROBE stage=placed inner_w={inner_w:.1} inner_h={inner_h:.1} kashidas=[]\n"));
}

/// KASHEEDA (probe): the one word the probe is about, placed and recorded so the handles are drawn.
fn probe_word(app: &mut VectorcraftApp, ctx: &egui::Context) {
    let word = "\u{645}\u{639}\u{644}\u{645}";
    let Ok(value) = app.run("shape.arabicWord", json!({"text": word, "style": "naskh", "size": 220, "x": 60, "y": 300})) else { return };
    let Some(id) = value["id"].as_u64() else { return };
    crate::panels::arabic_word::set_placed(
        ctx,
        crate::panels::arabic_word::Placed { id, text: word.to_owned(), style: "naskh".to_owned(), size: 220.0, x: 60.0, y: 300.0, kashidas: Vec::new(), alternates: Vec::new() },
    );
}

/// The word rebuilt with `list` as its joins, live while a handle moves and committed when it stops.
fn rebuild(app: &mut VectorcraftApp, ctx: &egui::Context, placed: &crate::panels::arabic_word::Placed, list: &[(usize, f64)], phase: Live) {
    let params = json!({
        "id": placed.id,
        "text": placed.text,
        "style": placed.style,
        "size": placed.size,
        "x": placed.x,
        "y": placed.y,
        "kashidas": list.iter().filter(|(_, l)| *l > 0.0).map(|(a, l)| json!({ "after": a, "length": l })).collect::<Vec<_>>(),
        "alternates": placed.alternates.iter().map(|(at, form)| json!({ "index": at, "form": form.to_string() })).collect::<Vec<_>>(),
    });
    live_run(app, "Kashida", "shape.arabicWord", params, phase);
    // The handles are drawn from the joins the panel recorded, so the one just dragged is recorded
    // too: the next pass puts it where the join now is instead of where it started.
    crate::panels::arabic_word::set_kashidas(ctx, list);
}

/// How far the hand has travelled across from `from`, in screen points: the whole pull, not the step
/// since the last frame, so a join lengthens by where the pointer is rather than by how fast it moved.
fn hand_travel(ctx: &egui::Context, from: egui::Pos2) -> f64 {
    let now = ctx.input(|i| i.pointer.latest_pos()).unwrap_or(from);
    (now.x - from.x) as f64
}

fn kashidas(list: &[(usize, f64)]) -> Vec<Kashida> {
    list.iter().map(|(after, length)| Kashida { after: *after, length: *length }).collect()
}

/// A document point on screen, through the view's own mapping.
fn screen_point(view: &CanvasView, p: vectorcraft_geom::Point) -> egui::Pos2 {
    let r = vectorcraft_geom::Rect::new(p.x, p.y, p.x, p.y);
    Rect::from_points(&view.quad(r)).center()
}

/// KASHEEDA (test): the handles the last pass drew, as the join each stretches and where it sits on
/// screen. A trial drags one of them the way a hand would.
#[cfg(test)]
pub(crate) fn handles(ctx: &egui::Context) -> Vec<(usize, egui::Pos2)> {
    ctx.data(|d| d.get_temp::<Vec<(usize, egui::Pos2)>>(Id::new(HANDLES)).unwrap_or_default())
}

/// KASHEEDA (test): drag the handle on join `after` by `length` letterform units, through the path
/// the pointer takes — the lengths it started from, the clamp, the live preview and the commit — for
/// a trial that cannot hand a pointer to the canvas.
#[cfg(test)]
pub(crate) fn drag_handle(app: &mut VectorcraftApp, ctx: &egui::Context, placed: &crate::panels::arabic_word::Placed, after: usize, length: f64) {
    let mut list = placed.kashidas.clone();
    let length = length.clamp(0.0, MAX_LEN);
    match list.iter_mut().find(|(i, _)| *i == after) {
        Some(entry) => entry.1 = length,
        None => list.push((after, length)),
    }
    rebuild(app, ctx, placed, &list, Live::Dragging);
    rebuild(app, ctx, placed, &list, Live::Released);
}
