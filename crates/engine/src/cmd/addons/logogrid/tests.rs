//! Logo Grid's commands: the layer and its sublayers, the artwork left as it was, a second draw
//! replacing the first, the clear, the scan, and the params and documents refused.

use serde_json::{Value, json};
use vectorcraft_doc::{Node, NodeId};

use super::{CLEAR, DRAW, LAYER, LEGACY_LAYER, SCAN};
use crate::{EngineError, Session};

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width": 400, "height": 400})).unwrap();
    s
}

fn rect(s: &mut Session, x: f64, y: f64, w: f64, h: f64) -> NodeId {
    let r = s.execute("shape.rectangle", &json!({"x": x, "y": y, "width": w, "height": h})).unwrap();
    NodeId(r["id"].as_u64().unwrap())
}

fn draw(s: &mut Session, p: Value) -> Value {
    s.execute(DRAW, &p).unwrap()
}

/// The grid layers in the document, top level.
fn grid_layers(s: &Session) -> Vec<Node> {
    let d = &s.doc().unwrap().doc;
    d.layers.iter().filter(|l| l.name.as_deref() == Some(LAYER) || l.name.as_deref() == Some(LEGACY_LAYER)).map(|l| (**l).clone()).collect()
}

/// The sublayers of `layer`.
fn sublayers(layer: &Node) -> Vec<String> {
    layer.children().map(|c| c.iter().filter_map(|n| n.name.clone()).collect()).unwrap_or_default()
}

fn undo_len(s: &Session) -> usize {
    s.doc().unwrap().history.undo.len()
}

fn object_count(s: &Session) -> usize {
    let mut n = 0;
    s.doc().unwrap().doc.walk(|_| n += 1);
    n
}

#[test]
fn a_draw_builds_one_layer_of_sublayers_above_the_art() {
    let mut s = session();
    let art = rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    s.execute("select.all", &json!({})).unwrap();
    let before = undo_len(&s);
    let r = draw(&mut s, json!({"preset": "geometry"}));
    assert!(r["lines"].as_u64().unwrap() > 0, "{r}");
    let layers = grid_layers(&s);
    assert_eq!(layers.len(), 1, "one grid layer");
    // The grid is the top layer, above the artwork's.
    assert_eq!(s.doc().unwrap().doc.layers.last().unwrap().id, layers[0].id);
    let names = sublayers(&layers[0]);
    for expected in ["حدود ومحاور المنتصف", "مساحة الأمان", "محاذاة النقاط", "امتداد الخطوط"] {
        assert!(names.iter().any(|n| n == expected), "{expected} in {names:?}");
    }
    // The artwork is untouched and the draw is one undo step.
    assert!(s.doc().unwrap().doc.node(art).is_some(), "the rectangle stays");
    assert_eq!(undo_len(&s), before + 1);
}

#[test]
fn the_presets_turn_their_own_grids_on() {
    let mut s = session();
    rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    s.execute("select.all", &json!({})).unwrap();
    // presentation leaves the clear space out; geometry has it.
    draw(&mut s, json!({"preset": "presentation"}));
    assert!(!sublayers(&grid_layers(&s)[0]).iter().any(|n| n == "مساحة الأمان"));
    draw(&mut s, json!({"preset": "geometry"}));
    assert!(sublayers(&grid_layers(&s)[0]).iter().any(|n| n == "مساحة الأمان"));
}

#[test]
fn a_key_given_wins_over_the_preset() {
    let mut s = session();
    rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    s.execute("select.all", &json!({})).unwrap();
    draw(&mut s, json!({"preset": "presentation", "clearspace": true, "bounds": false}));
    let names = sublayers(&grid_layers(&s)[0]);
    assert!(names.iter().any(|n| n == "مساحة الأمان"));
    assert!(!names.iter().any(|n| n == "حدود ومحاور المنتصف"), "{names:?}");
}

#[test]
fn a_second_draw_replaces_the_first() {
    let mut s = session();
    rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    s.execute("select.all", &json!({})).unwrap();
    draw(&mut s, json!({}));
    let after_first = object_count(&s);
    draw(&mut s, json!({}));
    assert_eq!(grid_layers(&s).len(), 1, "still one grid layer");
    assert_eq!(object_count(&s), after_first, "the first grid's paths went with its layer");
}

#[test]
fn a_grid_the_illustrator_panel_drew_is_replaced_too() {
    let mut s = session();
    rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    s.execute("layer.new", &json!({"name": LEGACY_LAYER, "top": true})).unwrap();
    s.execute("select.all", &json!({})).unwrap();
    draw(&mut s, json!({}));
    let names: Vec<Option<String>> = s.doc().unwrap().doc.layers.iter().map(|l| l.name.clone()).collect();
    assert!(!names.iter().any(|n| n.as_deref() == Some(LEGACY_LAYER)), "{names:?}");
    assert_eq!(grid_layers(&s).len(), 1);
}

#[test]
fn the_grid_leaves_the_selection_as_it_was() {
    let mut s = session();
    let art = rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    s.execute("select.all", &json!({})).unwrap();
    draw(&mut s, json!({}));
    let selected = s.doc().unwrap().selection.objects.clone();
    assert_eq!(selected, vec![art], "the artwork stays selected");
}

#[test]
fn clear_takes_the_grid_away_and_leaves_the_art() {
    let mut s = session();
    let art = rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    s.execute("select.all", &json!({})).unwrap();
    draw(&mut s, json!({}));
    let r = s.execute(CLEAR, &json!({})).unwrap();
    assert_eq!(r["removed"], 1);
    assert!(grid_layers(&s).is_empty());
    assert!(s.doc().unwrap().doc.node(art).is_some());
}

#[test]
fn clear_with_no_grid_removes_nothing() {
    let mut s = session();
    rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    let r = s.execute(CLEAR, &json!({})).unwrap();
    assert_eq!(r["removed"], 0);
}

#[test]
fn scan_reads_the_artwork_and_not_the_grid() {
    let mut s = session();
    rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    s.execute("select.all", &json!({})).unwrap();
    let first = s.execute(SCAN, &json!({})).unwrap();
    assert_eq!(first["points"], 4, "{first}");
    assert_eq!(first["edges"], 4, "{first}");
    assert_eq!(first["bounds"]["width"], 200.0);
    // A square mirrors about both centre lines.
    assert_eq!(first["sym"], "VH");
    // With the grid selected as well, the grid's own lines are not read.
    draw(&mut s, json!({}));
    s.execute("select.all", &json!({})).unwrap();
    let second = s.execute(SCAN, &json!({})).unwrap();
    assert_eq!(second["points"], 4, "{second}");
    assert_eq!(second["edges"], 4, "{second}");
}

#[test]
fn a_line_is_not_symmetric_and_has_no_clear_width() {
    let mut s = session();
    s.execute("shape.line", &json!({"x1": 50, "y1": 100, "x2": 250, "y2": 140})).unwrap();
    s.execute("select.all", &json!({})).unwrap();
    let r = s.execute(SCAN, &json!({})).unwrap();
    assert_eq!(r["points"], 2);
    assert_eq!(r["edges"], 1);
    assert_eq!(r["sym"], "");
}

#[test]
fn bad_params_are_refused_and_the_document_stays() {
    let mut s = session();
    rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    s.execute("select.all", &json!({})).unwrap();
    let before = object_count(&s);
    for p in [
        json!({"preset": "nope"}),
        json!({"preset": 3}),
        json!({"clearPct": 1}),
        json!({"clearPct": 101}),
        json!({"divisions": 1}),
        json!({"divisions": 201}),
        json!({"margin": -1}),
        json!({"stroke": -1}),
        json!({"theme": "neon"}),
        json!({"theme": 4}),
    ] {
        assert!(s.execute(DRAW, &p).is_err(), "{p}");
    }
    assert_eq!(object_count(&s), before);
    assert!(grid_layers(&s).is_empty());
}

#[test]
fn drawing_with_nothing_selected_is_refused() {
    let mut s = session();
    rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    // A new shape is selected as it is drawn, so the selection has to be let go of first.
    s.execute("select.none", &json!({})).unwrap();
    match s.execute(DRAW, &json!({})) {
        // The command is refused by its own gate, not by its parameters.
        Err(EngineError::Disabled(cmd, why)) => {
            assert_eq!(cmd, DRAW);
            assert!(why.contains("nothing selected"), "{why}");
        }
        other => panic!("{other:?}"),
    }
}

#[test]
fn the_dash_and_the_theme_reach_the_lines() {
    let mut s = session();
    rect(&mut s, 100.0, 100.0, 200.0, 200.0);
    s.execute("select.all", &json!({})).unwrap();
    draw(&mut s, json!({"preset": "presentation", "theme": "white", "stroke": 3}));
    let mut layers = grid_layers(&s);
    let layer = layers.remove(0);
    let sub = layer.children().and_then(|c| c.first().cloned()).expect("a sublayer");
    let path = sub.children().and_then(|c| c.first().cloned()).expect("the grid has a line");
    let stroke = path.appearance.stroke().expect("a stroke");
    assert_eq!(stroke.width, 3.0);
    assert!(stroke.dash.as_ref().is_some_and(|d| d.is_dashed()), "the bounds are dashed");
}
