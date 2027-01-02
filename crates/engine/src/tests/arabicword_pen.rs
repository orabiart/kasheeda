//! `path.arabicPen`: a freehand stroke drawn with the Arabic reed pen as one filled path.

use serde_json::json;

use crate::*;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width": 600, "height": 300})).unwrap();
    s
}

/// The bounds of the path `r` drew.
fn bounds(s: &Session, r: &serde_json::Value) -> vectorcraft_geom::Rect {
    let id = NodeId(r["id"].as_u64().unwrap());
    s.doc().unwrap().doc.bounds_of(&[id], false).unwrap()
}

/// A stroke from (40, 150) to (260, 150), the page's middle.
fn straight() -> serde_json::Value {
    json!({"points": [[40, 150], [100, 150], [180, 150], [260, 150]]})
}

#[test]
fn a_stroke_becomes_one_filled_path() {
    let mut s = session();
    let r = s.execute("path.arabicPen", &straight()).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    let doc = s.doc().unwrap();
    let node = doc.doc.node(id).unwrap();
    assert!(matches!(node.kind, vectorcraft_doc::NodeKind::Path { .. }), "a path");
    assert!(node.appearance.stroke().is_none_or(|st| st.paint.is_none()), "the pen draws the shape, not a stroke");
    assert!(node.appearance.fill().is_some_and(|f| !f.paint.is_none()), "the shape is filled with the pen's ink");
    let b = doc.doc.bounds_of(&[id], false).unwrap();
    assert!(b.x0 > 30.0 && b.x1 < 270.0, "the outline stays near the stroke: {b:?}");
    assert!(b.height() > 1.0, "a flat nib gives the stroke a width: {b:?}");
}

#[test]
fn the_nib_angle_sets_which_way_the_stroke_is_thick() {
    // The nib's long axis runs along its angle: at 0 degrees it lies along a stroke drawn along x,
    // so that stroke is thin; at 90 degrees the nib lies across it, so the stroke is wide.
    let width = |angle: f64| {
        let mut s = session();
        let r = s.execute("path.arabicPen", &json!({"points": [[40, 150], [260, 150]], "angleStart": angle, "angleEnd": angle, "size": 24})).unwrap();
        bounds(&s, &r).height()
    };
    let (along, across) = (width(0.0), width(90.0));
    assert!(across > 10.0, "a nib at 90 degrees is wide across the stroke: {across}");
    assert!(along < across / 2.0, "a nib at 0 degrees is thin across it: {along} vs {across}");
}

#[test]
fn size_scales_the_stroke() {
    let height = |size: f64| {
        let mut s = session();
        let r = s.execute("path.arabicPen", &json!({"points": [[40, 150], [260, 150]], "angleStart": 0, "angleEnd": 0, "size": size})).unwrap();
        bounds(&s, &r).height()
    };
    let (small, big) = (height(10.0), height(20.0));
    assert!((big / small - 2.0).abs() < 0.05, "{small} {big}");
}

#[test]
fn a_preset_sets_the_pen_the_parameters_do_not() {
    let mut s = session();
    let plain = s.execute("path.arabicPen", &json!({"points": [[40, 150], [260, 150]], "size": 20})).unwrap();
    let thuluth = s.execute("path.arabicPen", &json!({"points": [[40, 150], [260, 150]], "preset": "thuluth"})).unwrap();
    let (a, b) = (bounds(&s, &plain), bounds(&s, &thuluth));
    assert!((a.height() - b.height()).abs() > 1.0, "Thuluth's pen is not the plain one: {a:?} {b:?}");
}

#[test]
fn a_stroke_with_a_bend_is_one_path_over_both_arms() {
    let mut s = session();
    let r = s.execute("path.arabicPen", &json!({"points": [[60, 240], [160, 240], [160, 120]]})).unwrap();
    let b = bounds(&s, &r);
    assert!(b.width() > 60.0 && b.height() > 60.0, "both arms are drawn: {b:?}");
}

#[test]
fn bad_input_is_an_error() {
    let mut s = session();
    assert!(s.execute("path.arabicPen", &json!({})).is_err(), "no points");
    assert!(s.execute("path.arabicPen", &json!({"points": [[10, 10]], "preset": "kufic"})).is_err(), "an unknown preset");
    assert!(s.execute("path.arabicPen", &json!({"points": [[10, 10]], "size": 0})).is_err(), "a size of 0");
    assert!(s.execute("path.arabicPen", &json!({"points": [[10, 10]], "roundness": 2})).is_err(), "roundness past 1");
    assert!(s.execute("path.arabicPen", &json!({"points": [[10, 10]], "fidelity": 1e9})).is_err(), "fidelity past the range");
    assert!(s.execute("path.arabicPen", &json!({"points": [[f64::INFINITY, 10]]})).is_err(), "a point off the page");
}

/// The pen's nib can be cut flat and run dry (`nibShape`, `dryness`): the two the pens our five did
/// not have need, a rectangular naskh and a dry copy of each pen.
#[test]
fn a_flat_nib_and_a_dry_pen_reach_the_stroke() {
    // A nib cut flat keeps its width out to the corner, so drawn between its axes it reaches
    // further across the stroke than the same pen cut round.
    let height = |nib: &str| {
        let mut s = session();
        let p = json!({"points": [[40, 150], [260, 150]], "angleStart": 45, "angleEnd": 45, "size": 24, "nibShape": nib});
        let r = s.execute("path.arabicPen", &p).unwrap();
        bounds(&s, &r).height()
    };
    assert!(height("rect") > height("ellipse"), "a flat nib reaches past the round one");
    // A dry pen cuts its nib into ribs, each swept on its own, so the stroke is drawn as streaks.
    let pieces = |dryness: f64| {
        let mut s = session();
        let p = json!({"points": [[40, 150], [260, 150]], "size": 24, "dryness": dryness});
        let r = s.execute("path.arabicPen", &p).unwrap();
        let id = NodeId(r["id"].as_u64().unwrap());
        s.doc().unwrap().doc.node(id).unwrap().path_data().unwrap().subpaths.len()
    };
    assert_eq!(pieces(0.0), 1, "a wet pen draws one shape");
    assert!(pieces(65.0) > 1, "a dry pen draws streaks");
    // A nib shape that is neither, and a dryness outside its range, are errors.
    let mut s = session();
    assert!(s.execute("path.arabicPen", &json!({"points": [[40, 150], [260, 150]], "nibShape": "round"})).is_err(), "a nib shape that is not ellipse or rect");
    assert!(s.execute("path.arabicPen", &json!({"points": [[40, 150], [260, 150]], "dryness": 120})).is_err(), "dryness past 100");
}

/// A stroke drawn too thin or too thick is put right after the hand has lifted: the pen it kept is
/// changed and the stroke swept again from the spine it was drawn along.
#[test]
fn the_pen_can_be_restroked_thicker_after_the_stroke_is_drawn() {
    let mut s = session();
    let p = json!({"points": [[40, 150], [260, 150]], "angleStart": 0, "angleEnd": 0, "size": 10});
    let r = s.execute("path.arabicPen", &p).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    let before = bounds(&s, &r).height();
    let kept = |s: &Session, id: NodeId| s.doc().unwrap().doc.node(id).unwrap().extras().arabic_pen.as_ref().unwrap().pen.size;
    assert_eq!(kept(&s, id), 10.0, "the stroke keeps the pen it was drawn with");
    s.execute("select.all", &json!({})).unwrap();
    let out = s.execute("path.arabicPen.restroke", &json!({"size": 20})).unwrap();
    assert_eq!(out["restroked"], json!(1));
    let id = s.doc().unwrap().selection.objects[0];
    assert_eq!(kept(&s, id), 20.0, "the stroke keeps the pen it was restroked with");
    let after = s.doc().unwrap().doc.bounds_of(&[id], false).unwrap().height();
    assert!((after / before - 2.0).abs() < 0.1, "twice the pen, twice the stroke: {before} {after}");
    // The spine is the one it was drawn along, so the stroke stays where it was drawn.
    let b = s.doc().unwrap().doc.bounds_of(&[id], false).unwrap();
    assert!(b.x0 > 30.0 && b.x1 < 270.0, "the stroke stays where it was drawn: {b:?}");
    // A call that names nothing to change, a value outside its range, and a selection with no pen
    // stroke in it are errors.
    assert!(s.execute("path.arabicPen.restroke", &json!({})).is_err(), "nothing to change");
    assert!(s.execute("path.arabicPen.restroke", &json!({"size": 0})).is_err(), "a size of 0");
    // A fresh document whose only object is a rectangle: nothing in the selection was drawn with the
    // reed pen, so there is nothing to restroke.
    s.execute("file.new", &json!({"width": 300, "height": 300})).unwrap();
    s.execute("shape.rectangle", &json!({"x": 10, "y": 10, "width": 20, "height": 20})).unwrap();
    s.execute("select.all", &json!({})).unwrap();
    assert!(s.execute("path.arabicPen.restroke", &json!({"size": 12})).is_err(), "no pen stroke in the selection");
}

/// A stroke drawn with a light hand is restroked as a pressed one: the same spine and the same nib
/// angle, a wider nib, and the pen the stroke keeps carries the pressure, so the next restroke
/// starts from it. Pressure is the one number `restroke` used to leave out.
#[test]
fn a_stroke_is_restroked_at_a_new_pressure() {
    let mut s = session();
    let p = json!({"points": [[40, 150], [260, 150]], "angleStart": 0, "angleEnd": 0, "size": 10});
    let r = s.execute("path.arabicPen", &p).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    let light = bounds(&s, &r).height();
    let kept = |s: &Session, id: NodeId| s.doc().unwrap().doc.node(id).unwrap().extras().arabic_pen.as_ref().unwrap().pen.pressure;
    let spine = |s: &Session, id: NodeId| s.doc().unwrap().doc.node(id).unwrap().extras().arabic_pen.as_ref().unwrap().spine.clone();
    let drawn = spine(&s, id);
    assert_eq!(kept(&s, id), 0.0, "a pen that sets no pressure is light");
    s.execute("select.all", &json!({})).unwrap();
    s.execute("path.arabicPen.restroke", &json!({"pressure": 100})).unwrap();
    let id = s.doc().unwrap().selection.objects[0];
    assert_eq!(kept(&s, id), 100.0, "the stroke keeps the pressure it was restroked at");
    let pressed = s.doc().unwrap().doc.bounds_of(&[id], false).unwrap();
    let wider = pressed.height() / light;
    assert!((wider - (1.0 + vectorcraft_brush::PRESSURE_WIDTH)).abs() < 1e-3, "a pressed nib is wider by the pen's share: {light} then {}", pressed.height());
    // The spine is the one it was drawn along, so the stroke widens about it instead of moving: the
    // centre line is the one kept with the stroke, unchanged, and the outline still sits on the
    // stroke's line. (The two ends are not the same width: the entry lands with its blunt cut and
    // the exit thins to the hairline, so the bounds are not symmetric about the middle.)
    assert_eq!(spine(&s, id), drawn, "the pressed stroke keeps the spine it was drawn along");
    assert!(((pressed.y0 + pressed.y1) / 2.0 - 150.0).abs() < 1e-3, "the pressed stroke stays on its path: {pressed:?}");
    // Back to a light hand, and the width comes back with it.
    s.execute("path.arabicPen.restroke", &json!({"pressure": 0})).unwrap();
    let id = s.doc().unwrap().selection.objects[0];
    let back = s.doc().unwrap().doc.bounds_of(&[id], false).unwrap().height();
    assert!((back / light - 1.0).abs() < 1e-3, "a light hand draws the width it drew before: {light} then {back}");
    // Pressure past 100 is an error, as every other value outside its range is.
    assert!(s.execute("path.arabicPen.restroke", &json!({"pressure": 120})).is_err(), "pressure past 100");
}

/// The nib turns with the way the stroke travels: a bent stroke drawn with a follow is not the one
/// the pen held on the page draws, the stroke keeps the follow it was drawn with, and `restroke`
/// changes it where the stroke lies.
#[test]
fn the_nib_follows_the_way_the_stroke_travels() {
    let mut s = session();
    let bent = |follow: f64| json!({"points": [[60, 240], [160, 240], [160, 120]], "size": 20, "angleStart": 0, "angleEnd": 0, "follow": follow});
    let held = s.execute("path.arabicPen", &bent(0.0)).unwrap();
    let followed = s.execute("path.arabicPen", &bent(100.0)).unwrap();
    let (a, b) = (bounds(&s, &held), bounds(&s, &followed));
    assert!((a.width() - b.width()).abs() > 0.5 || (a.height() - b.height()).abs() > 0.5, "the follow turns the nib: {a:?} {b:?}");
    // The stroke keeps the follow it was drawn with, as it keeps the rest of its pen.
    let follow_of = |s: &Session, id: NodeId| s.doc().unwrap().doc.node(id).unwrap().extras().arabic_pen.as_ref().unwrap().pen.follow;
    let id = NodeId(followed["id"].as_u64().unwrap());
    assert_eq!(follow_of(&s, id), 100.0, "the stroke keeps the follow it was drawn with");
    // `restroke` changes it where the stroke lies, and the spine stays where it was drawn.
    s.execute("select.all", &json!({})).unwrap();
    let out = s.execute("path.arabicPen.restroke", &json!({"follow": 0})).unwrap();
    assert_eq!(out["restroked"], json!(2));
    let id = s.doc().unwrap().selection.objects[0];
    assert_eq!(follow_of(&s, id), 0.0, "the stroke keeps the follow it was restroked with");
    let after = s.doc().unwrap().doc.bounds_of(&[id], false).unwrap();
    assert!(after.x0 > 50.0 && after.x1 < 270.0, "the stroke stays where it was drawn: {after:?}");
    // A follow outside 0..100 is an error rather than a clamp, in either call.
    assert!(s.execute("path.arabicPen", &bent(101.0)).is_err(), "a follow past 100");
    assert!(s.execute("path.arabicPen.restroke", &json!({"follow": -1})).is_err(), "a follow below 0");
}
