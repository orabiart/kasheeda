//! `logo.show`: the construction sheet drawn around a selected logo, and `logo.update`: the same
//! sheet drawn again when the panel changes one of its numbers.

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

/// The sheet's subpath count, for a show drawn on the square.
fn subpaths(s: &Session, id: NodeId) -> usize {
    let doc = s.doc().unwrap();
    doc.doc.node(id).expect("the show is in the document").path_data().expect("the show is a path").subpaths.len()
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
    assert!(subpaths(&s, id) >= 4, "the grid's lines, the circles and the clear space: {}", subpaths(&s, id));
    // Every line falls in or around the mark's box, not across the page.
    let doc = s.doc().unwrap();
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
    let out =
        s.execute("logo.show", &json!({"grid": false, "circles": false, "dimensions": false})).unwrap();
    assert_eq!(out["grid"], json!(0));
    assert_eq!(out["circles"], json!(0));
    assert_eq!(out["dimensions"], json!(0));
    let id = NodeId(out["id"].as_u64().unwrap());
    // What is left is the clear space and its unit square.
    assert_eq!(subpaths(&s, id), 2, "the clear space and the unit square alone: {}", subpaths(&s, id));
}

/// The panel changes one number: the sheet is drawn again in place, from the mark it kept, and one
/// undo puts the earlier sheet back.
#[test]
fn an_update_redraws_the_sheet_in_place_from_the_mark_it_kept() {
    let mut s = session();
    mark(&mut s);
    let out = s.execute("logo.show", &json!({})).unwrap();
    let id = NodeId(out["id"].as_u64().unwrap());
    let before = subpaths(&s, id);
    // Only the sheet is selected, not the mark: it is drawn from the outlines it kept.
    s.execute("select.set", &json!({"ids": [id.0]})).unwrap();
    let out = s.execute("logo.update", &json!({"divisions": [0.5]})).unwrap();
    assert_eq!(NodeId(out["id"].as_u64().unwrap()), id, "the same object, drawn again: {out}");
    assert_eq!(out["grid"], json!(2), "one division across and one down: {out}");
    let after = subpaths(&s, id);
    assert!(after < before, "fewer grid lines than the default four divisions: {before} then {after}");
    // One undo puts the earlier sheet back, and the object is still there.
    s.execute("edit.undo", &json!({})).unwrap();
    assert_eq!(subpaths(&s, id), before, "one undo restores the sheet as it was");
}

/// The numbers are kept on the object, so they survive saving and opening the file.
#[test]
fn the_numbers_are_kept_on_the_object_and_saved_with_it() {
    let mut s = session();
    mark(&mut s);
    let out = s.execute("logo.show", &json!({"clearFraction": 0.5, "weight": 0.8})).unwrap();
    let id = NodeId(out["id"].as_u64().unwrap());
    let kept = s.doc().unwrap().doc.node(id).unwrap().extras().logo_show.clone().expect("the show keeps its numbers");
    assert_eq!(kept.clear_fraction, 0.5);
    assert_eq!(kept.weight, 0.8);
    assert_eq!(kept.outlines.len(), 1, "the mark it was drawn around: one outline");
    let doc = &s.doc().unwrap().doc;
    let back = vectorcraft_format::load(&vectorcraft_format::save(doc, false)).unwrap();
    let kept = back.node(id).unwrap().extras().logo_show.clone().expect("the numbers came back with the file");
    assert_eq!(kept.clear_fraction, 0.5);
    assert_eq!(kept.divisions, doc.node(id).unwrap().extras().logo_show.clone().unwrap().divisions);
    assert_eq!(kept.outlines, doc.node(id).unwrap().extras().logo_show.clone().unwrap().outlines);
}

/// A selection with nothing to draw around, a selection with no show in it, and a value outside its
/// range, are errors.
#[test]
fn a_show_needs_a_path_and_sane_numbers() {
    let mut s = session();
    assert!(s.execute("logo.show", &json!({})).is_err(), "no selection");
    mark(&mut s);
    assert!(s.execute("logo.show", &json!({"clearFraction": 3})).is_err(), "a clear space past 2");
    assert!(s.execute("logo.show", &json!({"divisions": [1.5]})).is_err(), "a division past 1");
    assert!(s.execute("logo.show", &json!({"weight": 200})).is_err(), "a weight past 100");
    // An update on the mark alone, which no show was drawn around, is refused too.
    assert!(s.execute("logo.update", &json!({"grid": false})).is_err(), "the mark is not a show");
}

/// The dimensions are measured objects beside the sheet, not two lines in it: each carries the
/// mark's size in the document's unit, and one undo takes the sheet and them together.
#[test]
fn the_dimensions_are_measured_objects_with_their_numbers() {
    let mut s = session();
    mark(&mut s);
    let out = s.execute("logo.show", &json!({})).unwrap();
    assert_eq!(out["dimensions"], json!(2), "a width and a height: {out}");
    let id = NodeId(out["id"].as_u64().unwrap());
    let doc = s.doc().unwrap();
    let mut measured: Vec<(String, String)> = Vec::new();
    doc.doc.walk(|n| {
        if let Some(d) = n.extras().dimension.as_ref() {
            measured.push((n.name.clone().unwrap_or_default(), d.label().unwrap_or_default()));
        }
    });
    assert_eq!(measured.len(), 2, "the width and the height: {measured:?}");
    assert!(measured.iter().any(|(_, label)| label.starts_with("200")), "the mark is 200 pt wide: {measured:?}");
    assert!(measured.iter().all(|(name, _)| name.starts_with("Dimension")), "named as dimensions: {measured:?}");
    // One undo takes the sheet and both dimensions.
    s.execute("edit.undo", &json!({})).unwrap();
    let doc = s.doc().unwrap();
    assert!(doc.doc.node(id).is_none(), "the sheet is gone");
    let mut left = 0;
    doc.doc.walk(|n| {
        if n.extras().dimension.is_some() {
            left += 1;
        }
    });
    assert_eq!(left, 0, "and so are its dimensions");
}

/// A redraw takes the old dimensions away and draws the new ones, in the same undo step.
#[test]
fn an_update_redraws_the_dimensions_with_the_sheet() {
    let mut s = session();
    mark(&mut s);
    let out = s.execute("logo.show", &json!({})).unwrap();
    let id = NodeId(out["id"].as_u64().unwrap());
    let before = dimension_ids(&s);
    assert_eq!(before.len(), 2);
    s.execute("select.set", &json!({"ids": [id.0]})).unwrap();
    s.execute("logo.update", &json!({"clearFraction": 0.6})).unwrap();
    let after = dimension_ids(&s);
    assert_eq!(after.len(), 2, "still a width and a height: {after:?}");
    assert!(after.iter().all(|id| !before.contains(id)), "the old ones went: before {before:?}, after {after:?}");
    // One undo puts the earlier dimensions back and takes the new ones away.
    s.execute("edit.undo", &json!({})).unwrap();
    let undone = dimension_ids(&s);
    assert_eq!(undone, before, "the earlier dimensions are back");
}

/// The ids of the document's dimensions, in paint order.
fn dimension_ids(s: &Session) -> Vec<u64> {
    let doc = s.doc().unwrap();
    let mut ids = Vec::new();
    doc.doc.walk(|n| {
        if n.extras().dimension.is_some() {
            ids.push(n.id.0);
        }
    });
    ids
}
