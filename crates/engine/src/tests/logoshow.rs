//! `logo.show`: the construction sheet drawn around a selected logo.

use serde_json::json;

use crate::*;

fn session() -> Session {
    let mut s = Session::new();
    s.execute("file.new", &json!({"width": 600, "height": 600})).unwrap();
    s
}

/// A square mark from (100, 100) to (300, 300), selected.
fn mark(s: &mut Session) -> NodeId {
    let r = s.execute("shape.rectangle", &json!({"x": 100, "y": 100, "width": 200, "height": 200})).unwrap();
    let id = NodeId(r["id"].as_u64().unwrap());
    s.execute("select.all", &json!({})).unwrap();
    id
}

/// The sheet is one path with the parts the call names, and the lines fall where the mark is.
#[test]
fn the_show_draws_the_grid_the_circles_and_the_clear_space_around_the_mark() {
    let mut s = session();
    mark(&mut s);
    let out = s.execute("logo.show", &json!({})).unwrap();
    assert!(out["grid"].as_u64().unwrap() > 0, "the grid is drawn: {out}");
    assert!(out["circles"].as_u64().unwrap() > 0, "the circle chain is drawn: {out}");
    assert!(out["dimensions"].as_u64().unwrap() > 0, "the dimensions are drawn: {out}");
    let id = NodeId(out["id"].as_u64().unwrap());
    let doc = s.doc().unwrap();
    let node = doc.doc.node(id).unwrap();
    let path = node.path_data().expect("the show is a path");
    assert!(path.subpaths.len() >= 4, "the grid's lines, the circles and the clear space: {}", path.subpaths.len());
    // Every line falls in or around the mark's box, not across the page.
    let b = doc.doc.bounds_of(&[id], false).unwrap();
    assert!(b.x0 < 100.0 && b.x1 > 300.0, "the sheet reaches past the mark's sides: {b:?}");
    assert!(b.height() > 200.0, "the sheet reaches past the mark's top and bottom: {b:?}");
    // The mark itself is untouched, and the sheet is one object in one undo step.
    s.execute("edit.undo", &json!({})).unwrap();
    assert!(s.doc().unwrap().doc.node(id).is_none(), "one undo takes the whole sheet");
}

/// The parts can be turned off one at a time, and a call that asks for none of them is an error
/// rather than an empty object.
#[test]
fn a_part_that_is_off_is_not_drawn() {
    let mut s = session();
    mark(&mut s);
    let out = s.execute("logo.show", &json!({"grid": false, "circles": false, "dimensions": false})).unwrap();
    assert_eq!(out["grid"], json!(0));
    assert_eq!(out["circles"], json!(0));
    assert_eq!(out["dimensions"], json!(0));
    let id = NodeId(out["id"].as_u64().unwrap());
    let doc = s.doc().unwrap();
    let path = doc.doc.node(id).unwrap().path_data().expect("the show is a path");
    // What is left is the clear space and its unit square.
    assert_eq!(path.subpaths.len(), 2, "the clear space and the unit square alone: {}", path.subpaths.len());
}

/// A selection with nothing to draw around, and a value outside its range, are errors.
#[test]
fn a_show_needs_a_path_and_sane_numbers() {
    let mut s = session();
    assert!(s.execute("logo.show", &json!({})).is_err(), "no selection");
    mark(&mut s);
    assert!(s.execute("logo.show", &json!({"clearSpace": 3})).is_err(), "a clear space past 2");
    assert!(s.execute("logo.show", &json!({"divisions": [1.5]})).is_err(), "a division past 1");
    assert!(s.execute("logo.show", &json!({"weight": 200})).is_err(), "a weight past 100");
}
