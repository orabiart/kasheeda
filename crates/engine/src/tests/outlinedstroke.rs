//! `object.path.returnToStroke`: an outlined stroke goes back to the stroke it was outlined from,
//! because Outline Stroke keeps the path it swept and the appearance it had.

use serde_json::json;
use vectorcraft_doc::{AppearanceItem, NodeId, NodeKind};

use crate::*;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width": 400, "height": 300})).unwrap();
    s
}

/// A 100 pt line from (0, 50), black, 4 pt stroke, selected.
fn line(s: &mut Session) -> NodeId {
    let r = s.execute("shape.line", &json!({"x1": 0, "y1": 50, "x2": 100, "y2": 50})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    s.execute("stroke.set", &json!({"weight": 4})).unwrap();
    id
}

#[test]
fn an_outlined_stroke_goes_back_to_its_stroke() {
    let mut s = session();
    line(&mut s);
    let r = s.execute("object.path.outlineStroke", &json!({})).unwrap();
    let out = NodeId(r["ids"][0].as_u64().unwrap());
    {
        let doc = s.doc().unwrap();
        let n = doc.doc.node(out).unwrap();
        assert!(n.extras().outlined_stroke.is_some(), "Outline Stroke keeps the stroke it came from");
        assert!(matches!(n.appearance.items.as_slice(), [AppearanceItem::Fill(_)]), "the outline is a filled path");
    }
    let r = s.execute("object.path.returnToStroke", &json!({})).unwrap();
    let back = NodeId(r["ids"][0].as_u64().unwrap());
    let doc = s.doc().unwrap();
    let n = doc.doc.node(back).unwrap();
    assert!(n.extras().outlined_stroke.is_none(), "the record goes with the return");
    let path = match &n.kind {
        NodeKind::Path { path, .. } => path.clone(),
        other => panic!("a path again: {other:?}"),
    };
    assert_eq!(path.subpaths.len(), 1, "one line, not the outline's loop");
    assert_eq!(path.subpaths[0].anchors.len(), 2, "the two ends the line had");
    assert!(!path.subpaths[0].closed, "the line is open again");
    // The line's look is the stroke it had and the empty fill that says it is not filled.
    let strokes: Vec<&AppearanceItem> =
        n.appearance.items.iter().filter(|i| !matches!(i, AppearanceItem::Fill(f) if !f.visible || f.paint.is_none())).collect();
    match strokes.as_slice() {
        [AppearanceItem::Stroke(st)] => assert!((st.width - 4.0).abs() < 0.001, "its weight comes back: {}", st.width),
        other => panic!("a stroke again: {other:?}"),
    }
}

#[test]
fn a_path_without_a_record_is_an_error() {
    let mut s = session();
    line(&mut s);
    assert!(s.execute("object.path.returnToStroke", &json!({})).is_err(), "a plain stroked line has no outline to return");
}
