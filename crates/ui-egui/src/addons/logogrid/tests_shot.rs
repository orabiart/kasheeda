//! The Logo Grid panel in an Arabic window: it opens from Window, its switches and numbers are
//! there, and the grid the command draws stands above the artwork. The picture is saved when
//! `KASHEEDA_SHOT_DIR` is set, which is how the ui workflow's shots reach the shots branch.

use std::cell::RefCell;
use std::rc::Rc;

use craft::ui::contract::Role;
use craft::ui::testing::Fixture;
use egui_kittest::TestRenderer as _;
use serde_json::json;
use vectorcraft_engine::Session;

use crate::{Services, VectorcraftApp};

/// An app with one document holding a rectangle, selected, as a logo would be.
fn app_with_a_logo() -> VectorcraftApp {
    let mut app = VectorcraftApp::new(Session::new(), Services::default());
    app.session.add_document(vectorcraft_doc::Document::new(612.0, 792.0), None);
    app.sync_views();
    app.run("shape.rectangle", json!({"x": 180, "y": 300, "width": 240, "height": 200})).unwrap();
    app.run("select.all", json!({})).unwrap();
    app
}

/// The grid layers in the document, top level: the name the engine's draw gives its layer.
fn grid_layers(app: &VectorcraftApp) -> usize {
    let Ok(st) = app.session.doc() else { return 0 };
    st.doc.layers.iter().filter(|l| l.name.as_deref() == Some("شبكة الشعار")).count()
}

#[test]
fn the_logo_grid_panel_draws_a_grid_and_is_photographed() {
    let app = Rc::new(RefCell::new(app_with_a_logo()));
    app.borrow_mut().session.prefs.interface_language = "ar".to_owned();
    let shown = Rc::clone(&app);
    let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = app.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    fixture.direction(craft::ui::runtime::env::Direction::Rtl);
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    fixture.record_paint();
    let frames = |fixture: &mut Fixture, n: usize| {
        for _ in 0..n {
            crate::testing::arabic_frame(&app, fixture);
        }
    };
    frames(&mut fixture, 3);
    app.borrow_mut().run("window.panel", json!({ "panel": super::ID })).unwrap();
    frames(&mut fixture, 4);

    // The six switches the panel's grids are set by, and the button that draws them.
    let switches = fixture.by_role(Role::CHECK_BOX).len();
    assert!(switches >= 6, "the panel shows its grid switches, found {switches}");
    assert!(!fixture.by_role(Role::BUTTON).is_empty(), "the panel shows its buttons");

    // Draw the grid the panel's defaults ask for, as its own Draw Grid button does.
    app.borrow_mut().run(super::DRAW, json!({})).unwrap();
    frames(&mut fixture, 4);
    assert_eq!(grid_layers(&app.borrow()), 1, "one grid layer above the artwork");

    let dir = std::env::var("KASHEEDA_SHOT_DIR").ok();
    let _render = dir.as_ref().map(|_| crate::testing::render_lock());
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    if let Some(dir) = dir.as_deref() {
        let mut paint = fixture.take_paint().expect("paint");
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/panel-logogrid.png")).expect("save");
        println!("saved panel-logogrid.png {}x{}", img.width(), img.height());
    }
}
