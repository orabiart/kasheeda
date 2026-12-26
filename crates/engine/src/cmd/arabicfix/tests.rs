//! `text.fixArabic`: preview changes nothing, apply changes the letters and keeps the styles
//! around them, locked type is passed over, and the document scope reaches every frame.

use serde_json::json;
use vectorcraft_doc::{NodeId, NodeKind};
use vectorcraft_testkit::fixtures::{self, exec, id_of};

fn text_of(s: &vectorcraft_engine::Session, id: NodeId) -> String {
    match s.doc().unwrap().doc.node(id).map(|n| &n.kind) {
        Some(NodeKind::Text(t)) => t.runs.iter().map(|r| r.text.as_str()).collect(),
        _ => panic!("not text"),
    }
}

fn sizes(s: &vectorcraft_engine::Session, id: NodeId) -> Vec<(String, f64)> {
    match s.doc().unwrap().doc.node(id).map(|n| &n.kind) {
        Some(NodeKind::Text(t)) => t.runs.iter().map(|r| (r.text.clone(), r.style.size)).collect(),
        _ => panic!("not text"),
    }
}

#[test]
fn a_preview_reports_what_would_change_and_leaves_the_text_alone() {
    let mut s = fixtures::session_with(400.0, 300.0);
    let id = id_of(&exec(&mut s, "text.create", json!({"x": 20, "y": 100, "text": "مدرسه  جميله ,جدا", "size": 20})));
    let before = text_of(&s, id);
    let report = exec(&mut s, "text.fixArabic", json!({"ids": [id.0], "tamarbuta": true}));
    assert_eq!(report["applied"], false);
    assert_eq!(report["changed"], 1);
    assert!(report["counts"]["total"].as_u64().unwrap_or(0) > 0);
    assert_eq!(report["previews"][0]["after"], "مدرسة جميله,جدا");
    assert_eq!(text_of(&s, id), before, "a preview changes nothing");
}

#[test]
fn apply_changes_the_letters() {
    let mut s = fixtures::session_with(400.0, 300.0);
    let id = id_of(&exec(&mut s, "text.create", json!({"x": 20, "y": 100, "text": "مدرسه شركه", "size": 20})));
    exec(&mut s, "text.fixArabic", json!({"ids": [id.0], "apply": true, "tamarbuta": true}));
    assert_eq!(text_of(&s, id), "مدرسة شركة");
}

#[test]
fn apply_keeps_the_size_of_the_words_it_changes() {
    let mut s = fixtures::session_with(400.0, 300.0);
    let id = id_of(&exec(&mut s, "text.create", json!({"x": 20, "y": 100, "text": "مدرسه شركه", "size": 20})));
    // The second word at 40 pt: "مدرسه " is 11 bytes, "شركه" 8 more.
    exec(&mut s, "text.setStyle", json!({"id": id.0, "start": 11, "end": 19, "size": 40}));
    exec(&mut s, "text.fixArabic", json!({"ids": [id.0], "apply": true, "tamarbuta": true}));
    let runs = sizes(&s, id);
    assert_eq!(runs.iter().map(|(t, _)| t.as_str()).collect::<String>(), "مدرسة شركة");
    assert_eq!(runs.first().map(|(_, s)| *s), Some(20.0), "the first word keeps its size");
    assert_eq!(runs.last().map(|(_, s)| *s), Some(40.0), "the second word keeps its size");
}

#[test]
fn locked_type_is_passed_over_and_counted() {
    let mut s = fixtures::session_with(400.0, 300.0);
    let id = id_of(&exec(&mut s, "text.create", json!({"x": 20, "y": 100, "text": "مدرسه", "size": 20})));
    exec(&mut s, "select.all", json!({}));
    exec(&mut s, "object.lock", json!({}));
    let report = exec(&mut s, "text.fixArabic", json!({"ids": [id.0], "apply": true, "tamarbuta": true}));
    assert_eq!(report["changed"], 0);
    assert_eq!(report["skipped"]["locked"], 1);
    assert_eq!(text_of(&s, id), "مدرسه");
}

#[test]
fn the_document_scope_reaches_every_frame() {
    let mut s = fixtures::session_with(400.0, 300.0);
    let a = id_of(&exec(&mut s, "text.create", json!({"x": 20, "y": 100, "text": "مدرسه", "size": 20})));
    let b = id_of(&exec(&mut s, "text.create", json!({"x": 20, "y": 200, "text": "شركه", "size": 20})));
    exec(&mut s, "select.none", json!({}));
    let report = exec(&mut s, "text.fixArabic", json!({"scope": "document", "apply": true, "tamarbuta": true}));
    assert_eq!(report["changed"], 2);
    assert_eq!(text_of(&s, a), "مدرسة");
    assert_eq!(text_of(&s, b), "شركة");
}

#[test]
fn a_text_with_nothing_to_fix_is_left_out_of_the_report() {
    let mut s = fixtures::session_with(400.0, 300.0);
    let id = id_of(&exec(&mut s, "text.create", json!({"x": 20, "y": 100, "text": "نص سليم", "size": 20})));
    let report = exec(&mut s, "text.fixArabic", json!({"ids": [id.0], "apply": true}));
    assert_eq!(report["changed"], 0);
    assert_eq!(report["previews"].as_array().map(Vec::len), Some(0));
    assert_eq!(text_of(&s, id), "نص سليم");
}

#[test]
fn the_switches_are_read_one_by_one_and_a_bad_digit_mode_is_refused() {
    let mut s = fixtures::session_with(400.0, 300.0);
    let id = id_of(&exec(&mut s, "text.create", json!({"x": 20, "y": 100, "text": "مدرسه 2026", "size": 20})));
    let report = exec(&mut s, "text.fixArabic", json!({"ids": [id.0], "tamarbuta": false, "digits": "arabic"}));
    assert_eq!(report["changed"], 1);
    assert_eq!(report["previews"][0]["after"], "مدرسه ٢٠٢٦");
    let err = s.execute("text.fixArabic", &json!({"ids": [id.0], "digits": "roman"})).unwrap_err().to_string();
    assert!(err.contains("digits"), "{err}");
}
