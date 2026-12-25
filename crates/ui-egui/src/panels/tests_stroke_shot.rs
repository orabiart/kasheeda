//! A picture of the Stroke panel as it stands, for looking at rather than asserting: the whole panel
//! with a line selected, then with its options hidden, saved to `KASHEEDA_SHOT_DIR` when the ui
//! workflow sets it and published with the other shots.

use serde_json::json;

use super::tests_appearance::{app_with_rect, run};
use crate::i18n::LangExt as _;
use super::*;
use crate::tests::panel_harness::Panel;

// The name carries the ui workflow's early screenshot filter on purpose: that step (Rail screenshot,
// real window) is the only one whose pictures reach the shots branch, because the steps that publish
// the later shots are cut off when the runner is pulled at the end of a long build.
#[test]
fn stroke_panel_arabic_word_window_shot() {
    let mut app = app_with_rect();
    run(&mut app, "paint.setStroke", json!({"color": "#222222"}));
    let mut p = Panel::new(app, stroke::show);
    p.room(egui::vec2(320.0, 700.0));
    // A new room settles over two frames; one leaves the picture blank.
    p.frame();
    p.frame();
    p.shot("stroke-panel");
    // The panel's ≡ menu row Hide Options, then the compact panel it leaves.
    p.app().run("ui.stroke.options", json!({})).unwrap();
    p.frame();
    p.frame();
    p.shot("stroke-panel-hidden");
}

/// A picture of a Transform glyph's tooltip: hovering the field spells out what its one Arabic
/// letter means (س is «الإحداثي السيني (X)»), saved to `KASHEEDA_SHOT_DIR` with the other shots.
#[test]
fn transform_glyph_tooltip_window_shot() {
    let mut app = app_with_rect();
    let ar = crate::i18n::Lang::from_code("ar").expect("ar registered");
    crate::i18n::set_current(ar);
    app.session.prefs.interface_language = "ar".to_owned();
    app.session.ui_language = Some("ar".to_owned());
    let mut p = Panel::new(app, properties::show);
    p.room(egui::vec2(340.0, 700.0));
    // The panel measures its sections over more than one pass before it paints.
    for _ in 0..6 {
        p.frame();
    }
    // First the panel on its own, so a blank picture says which of the two is missing.
    p.shot("transform-panel");
    let name = crate::i18n::tr_id(ar, "transform.xName", "X position").to_string();
    p.hover(&name);
    // The tooltip waits out its hover delay, then draws.
    for _ in 0..40 {
        p.frame();
    }
    p.shot("transform-glyph-tooltip");
}
