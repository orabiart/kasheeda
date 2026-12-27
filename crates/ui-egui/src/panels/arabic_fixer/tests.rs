//! The panel in an Arabic window: it opens from Window, its switches are there, a preview reports
//! without changing the document, and Apply changes it. The pictures are saved when
//! `KASHEEDA_SHOT_DIR` is set, which is how the ui workflow's shots reach the shots branch.

use std::cell::RefCell;
use std::rc::Rc;

use craft::ui::contract::Role;
use craft::ui::testing::Fixture;
use egui_kittest::TestRenderer as _;
use serde_json::json;
use vectorcraft_engine::Session;

use crate::{Services, VectorcraftApp};

/// An app with one document holding a line that needs every fix.
fn app_with_text() -> VectorcraftApp {
    let mut app = VectorcraftApp::new(Session::new(), Services::default());
    app.session.add_document(vectorcraft_doc::Document::new(612.0, 792.0), None);
    app.sync_views();
    app.run("text.create", json!({"x": 40, "y": 160, "text": "مدرسه  شركه ,جدا", "size": 36})).unwrap();
    app
}

/// Every type object's text, in paint order.
fn texts(app: &VectorcraftApp) -> Vec<String> {
    let Ok(st) = app.session.doc() else { return Vec::new() };
    let mut out = Vec::new();
    st.doc.walk(|n| {
        if let vectorcraft_doc::NodeKind::Text(t) = &n.kind {
            out.push(t.runs.iter().map(|r| r.text.as_str()).collect::<String>());
        }
    });
    out
}

#[test]
fn arabic_fixer_panel_previews_then_applies() {
    let app = Rc::new(RefCell::new(app_with_text()));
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
    app.borrow_mut().run("window.panel", json!({ "panel": "arabicFixer" })).unwrap();
    frames(&mut fixture, 4);

    // The switches are there: one for each rule the script had.
    let switches = fixture.by_role(Role::CHECK_BOX).len();
    assert!(switches >= 13, "the panel shows its switches, found {switches}");

    let button = |fixture: &Fixture, names: [&str; 2]| {
        let tree = fixture.tree();
        fixture
            .by_role(Role::BUTTON)
            .into_iter()
            .find(|t| names.iter().any(|n| tree.name_of(t.node) == Some(*n)))
            .unwrap_or_else(|| panic!("no {:?} button", names))
    };
    let dir = std::env::var("KASHEEDA_SHOT_DIR").ok();
    let _render = dir.as_ref().map(|_| crate::testing::render_lock());
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    let mut shoot = |fixture: &mut Fixture, name: &str| {
        let Some(dir) = dir.as_deref() else { return };
        let mut paint = fixture.take_paint().expect("paint");
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/{name}")).expect("save");
        println!("saved {name} {}x{}", img.width(), img.height());
    };
    shoot(&mut fixture, "arabic-fixer-panel.png");

    let before = texts(&app.borrow());
    let preview = button(&fixture, ["Preview the fix", "عاين الإصلاح"]);
    fixture.click(&preview);
    frames(&mut fixture, 4);
    let report = super::last_report(fixture.ctx()).expect("a report after Preview");
    assert!(report["changed"].as_u64().unwrap_or(0) >= 1, "the report says what would change: {report}");
    assert_eq!(report["applied"], false);
    assert_eq!(texts(&app.borrow()), before, "a preview changes nothing");
    shoot(&mut fixture, "arabic-fixer-preview.png");

    // The report the preview added grows the panel; the button is pressed on the piece of it still
    // on screen, as a person would press what they can see.
    let found = button(&fixture, ["Apply the fix", "طبّق الإصلاح"]);
    let apply = fixture.visible(&found).unwrap_or_else(|| panic!("the Apply button is off screen: {:?} in {:?}", found.rect, fixture.shown()));
    fixture.click(&apply);
    frames(&mut fixture, 4);
    let report = super::last_report(fixture.ctx()).expect("a report after Apply");
    assert_eq!(report["applied"], true, "the run the panel shows is the applying one (pressed {:?} of {:?}): {report}", apply.rect, found.rect);
    let after = texts(&app.borrow());
    assert_ne!(after, before, "Apply changes the text");
    // The panel's defaults: the doubled space and the space before the comma go; the word list's
    // taa marbuta is off until the user turns it on.
    assert_eq!(after.first().map(String::as_str), Some("مدرسه شركه,جدا"));
    shoot(&mut fixture, "arabic-fixer-applied.png");
}
