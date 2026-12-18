//! A picture of the Stroke panel as it stands, for looking at rather than asserting: the whole panel
//! with a line selected, then with its options hidden, saved to `KASHEEDA_SHOT_DIR` when the ui
//! workflow sets it and published with the other shots.

use serde_json::json;

use super::tests_appearance::{app_with_rect, run};
use super::*;
use crate::tests::panel_harness::Panel;

#[test]
fn the_stroke_panel_pictured() {
    let mut app = app_with_rect();
    run(&mut app, "paint.setStroke", json!({"color": "#222222"}));
    let mut p = Panel::new(app, stroke::show);
    p.room(egui::vec2(320.0, 700.0));
    p.frame();
    p.shot("stroke-panel");
    // The panel's ≡ menu row Hide Options, then the compact panel it leaves.
    p.app().run("ui.stroke.options", json!({})).unwrap();
    p.frame();
    p.shot("stroke-panel-hidden");
}
