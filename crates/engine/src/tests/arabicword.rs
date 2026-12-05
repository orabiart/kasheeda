//! `shape.arabicWord`: a joined Arabic word from the Qalam letterforms as one path.

use serde_json::json;

use crate::*;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width": 600, "height": 300})).unwrap();
    s
}

#[test]
fn a_word_becomes_one_filled_path_on_the_page() {
    let mut s = session();
    let r = s.execute("shape.arabicWord", &json!({"text": "كتاب", "size": 100, "x": 20, "y": 150})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    let doc = s.doc().unwrap();
    let node = doc.doc.node(id).unwrap();
    assert!(matches!(node.kind, vectorcraft_doc::NodeKind::Path { .. }));
    let b = doc.doc.bounds_of(&[id], false).unwrap();
    assert!(b.x0 >= 15.0 && b.x1 > 100.0, "left edge near x, word wider than 80pt: {b:?}");
    assert!(b.y0 < 150.0 && b.y1 > 150.0, "the baseline y runs through the word: {b:?}");
}

#[test]
fn size_scales_the_word() {
    let mut s = session();
    let small = s.execute("shape.arabicWord", &json!({"text": "قلم", "size": 50})).unwrap();
    let big = s.execute("shape.arabicWord", &json!({"text": "قلم", "size": 100})).unwrap();
    let w = |r: &serde_json::Value, s: &Session| {
        let b = s.doc().unwrap().doc.bounds_of(&[NodeId(r["id"].as_u64().unwrap())], false).unwrap();
        b.x1 - b.x0
    };
    let (a, b) = (w(&small, &s), w(&big, &s));
    assert!((b / a - 2.0).abs() < 0.01, "{a} {b}");
}

#[test]
fn bad_input_is_an_error() {
    let mut s = session();
    assert!(s.execute("shape.arabicWord", &json!({"text": "abc"})).is_err());
    assert!(s.execute("shape.arabicWord", &json!({"text": "قلم", "style": "kufi"})).is_err());
    assert!(s.execute("shape.arabicWord", &json!({"text": "قلم", "size": 0})).is_err());
    assert!(s.execute("shape.arabicWord", &json!({})).is_err());
}
