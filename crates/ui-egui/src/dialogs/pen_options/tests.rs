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

/// The dialog as it stands, in an Arabic interface, over the window: the three rows, their labels
/// and the values the preferences hold, saved to `KASHEEDA_SHOT_DIR` as `pen-options.png`.
#[test]
fn pen_options_dialog_shot() {
    use craft::ui::testing::Fixture;
    use egui_kittest::TestRenderer;
    use std::cell::RefCell;
    use std::rc::Rc;
    let app = Rc::new(RefCell::new(app()));
    app.borrow_mut().session.prefs.interface_language = "ar".to_owned();
    let shown = Rc::clone(&app);
    let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = app.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    fixture.direction(craft::ui::runtime::env::Direction::Rtl);
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    // The recording starts before the first frame, so the shot has the font's textures.
    fixture.record_paint();
    for _ in 0..4 {
        crate::testing::arabic_frame(&app, &mut fixture);
    }
    open(&mut app.borrow_mut());
    for _ in 0..6 {
        crate::testing::arabic_frame(&app, &mut fixture);
    }
    let mut paint = fixture.take_paint().expect("paint");
    let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") else { return };
    let _render = crate::testing::render_lock();
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    renderer.handle_delta(&mut paint.textures_delta);
    let img = renderer.render(fixture.ctx(), &paint).expect("render");
    img.save(format!("{dir}/pen-options.png")).expect("save");
    println!("saved pen-options {}x{}", img.width(), img.height());
}
