//! Pen Tool Options is the Pen's preferences: the dialog shows them, and OK writes them back.

use serde_json::json;

use super::*;
use crate::dialogs::tests::{app, confirm, fields, flag, is_open, set};

/// Rubber Band changes from the dialog: OK writes the preference the Pen draws from, and the Pen
/// keeps no copy of it, so the dialog, the Preferences dialog and the Control bar cannot disagree.
#[test]
fn rubber_band_changed_in_the_dialog_is_the_preference_the_pen_draws_from() {
    let mut app = app();
    let before = app.session.prefs.pen_rubber_band;
    open(&mut app);
    assert!(is_open(&app), "the Pen's options open");
    assert_eq!(flag(&app, "penRubberBand"), before, "the row shows the preference as it stands");
    set(&mut app, "penRubberBand", json!(!before));
    assert!(confirm(&mut app));
    assert_eq!(app.session.prefs.pen_rubber_band, !before, "OK writes the preference");
    assert_eq!(values(&app)["penRubberBand"], json!(!before), "the rows read the preference, not a copy");
}

/// The other two rows are the Pen's other two preferences, and a change to one leaves the rest
/// alone: Add/Delete is shown as the behaviour it turns on, read from the preference that disables it.
#[test]
fn add_delete_and_constrain_angle_are_the_other_two_preferences() {
    let mut app = app();
    app.session.prefs.disable_auto_add_delete = true;
    app.session.prefs.constrain_angle = 30.0;
    open(&mut app);
    assert_eq!(flag(&app, "autoAddDelete"), false, "Add/Delete shows the behaviour, not the disabling preference");
    assert_eq!(fields(&app)["constrainAngle"], json!(30.0));
    set(&mut app, "autoAddDelete", json!(true));
    assert!(confirm(&mut app));
    assert!(!app.session.prefs.disable_auto_add_delete);
    assert_eq!(app.session.prefs.constrain_angle, 30.0, "the untouched row is left as it was");
    assert!(app.session.prefs.pen_rubber_band, "and so is the rubber band");
}
