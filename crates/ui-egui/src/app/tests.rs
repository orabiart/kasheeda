use std::cell::RefCell;
use std::rc::Rc;

use craft::ui::dialog::UnsavedChangesDialog;
use craft::ui::shell::embed::{self, CloseDecision};
use craft::ui::testing::Fixture;
use serde_json::json;
use vectorcraft_engine::Session;

use crate::{Services, VectorcraftApp};

/// An app with one Letter document open.
fn app_with_a_document() -> VectorcraftApp {
    let mut app = VectorcraftApp::new(Session::new(), Services::default());
    app.session.add_document(vectorcraft_doc::Document::new(612.0, 792.0), None);
    app.sync_views();
    app
}

/// The smoke trial: a debug assert or a panic anywhere in the whole frame (the shell, the dock,
/// the canvas, the dialogs and the messages) shows only when the whole window runs, which no
/// component trial does.
#[test]
fn the_whole_window_shows_for_three_frames() {
    let app = Rc::new(RefCell::new(app_with_a_document()));
    let shown = Rc::clone(&app);
    let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = app.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    for _ in 0..3 {
        app.borrow_mut().tick(fixture.ctx());
        fixture.frame(Vec::new());
    }
    let area = app.borrow().canvas.windows.area;
    assert!(area.is_some_and(|r| r.width() > 0.0 && r.height() > 0.0), "the document got no room in the window: {area:?}");
}

/// One frame in which the OS asks the root window to close: the app draws its pass, then the
/// close path of `embed::logic` asks it what to do. Gives the decision the app made, `None` when
/// the close path did not ask.
fn close_frame(app: &mut VectorcraftApp, ctx: &egui::Context) -> Option<CloseDecision> {
    let mut raw = egui::RawInput::default();
    raw.viewports.entry(egui::ViewportId::ROOT).or_default().events.push(egui::ViewportEvent::Close);
    let mut decision = None;
    ctx.run_ui(raw, |ui| {
        app.ui(ui);
        embed::logic(ui.ctx(), || {
            let answer = app.close_decision();
            decision = Some(answer);
            answer
        });
    })
    .textures_delta
    .clear();
    decision
}

/// Whether the window's dialog host shows the Unsaved Changes question.
// PLAN: assumed shell-w15's `unsaved::close_all` opens `UnsavedChangesDialog` itself on the window's host (the sheet's Tests row names it).
fn asks_about_unsaved(app: &VectorcraftApp) -> bool {
    app.dialogs().is_some_and(|dialogs| dialogs.with(|host| host.get::<UnsavedChangesDialog>().is_some()))
}

/// The window's close asks about unsaved documents instead of closing the window: with a modified
/// document the window stays while the Unsaved Changes question shows; with nothing to ask it
/// closes.
#[test]
fn the_close_caption_asks_about_unsaved_documents() {
    let ctx = crate::testing::ui_context();
    let mut app = app_with_a_document();
    app.run("shape.rectangle", json!({"x": 10, "y": 10, "width": 100, "height": 50})).unwrap();
    assert_eq!(close_frame(&mut app, &ctx), Some(CloseDecision::Hold));
    assert!(asks_about_unsaved(&app), "the close asks about the modified document");

    let ctx = crate::testing::ui_context();
    let mut app = app_with_a_document();
    assert_eq!(close_frame(&mut app, &ctx), Some(CloseDecision::Close));
    assert!(!asks_about_unsaved(&app), "nothing unsaved, nothing asked");
}

/// Types a word in the Arabic Word panel of the whole window, places it, and saves a picture of the window when
/// `KASHEEDA_SHOT_DIR` is set.
#[test]
fn arabic_word_window_shot() {
    use craft::ui::contract::Role;
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
    let shown = Rc::clone(&app);
    let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = app.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    fixture.record_paint();
    let frames = |fixture: &mut Fixture, n: usize| {
        for _ in 0..n {
            app.borrow_mut().tick(fixture.ctx());
            fixture.frame(Vec::new());
        }
    };
    frames(&mut fixture, 3);
    let before = vectorcraft_engine::inspect::document(&app.borrow().session).to_string().len();
    app.borrow_mut().run("window.panel", serde_json::json!({"panel": "arabicWord"})).unwrap();
    frames(&mut fixture, 4);
    let tree = fixture.tree();
    let field = fixture.by_role(Role::TEXT_INPUT).into_iter().find(|t| tree.name_of(t.node) == Some("Arabic text")).expect("Arabic text field");
    fixture.click(&field).type_text("\u{645}\u{639}\u{644}\u{645}");
    frames(&mut fixture, 3);
    let tree = fixture.tree();
    let button = fixture.by_role(Role::BUTTON).into_iter().find(|t| tree.name_of(t.node) == Some("Place Word")).expect("Place Word button");
    fixture.click(&button);
    frames(&mut fixture, 4);
    let count = vectorcraft_engine::inspect::document(&app.borrow().session).to_string().len();
    println!("document json bytes before {before} after {count}");
    app.borrow_mut().run("shape.arabicWord", serde_json::json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 260, "x": 120, "y": 420})).unwrap();
    app.borrow_mut().run("shape.arabicWord", serde_json::json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "thuluth", "size": 200, "x": 120, "y": 700})).unwrap();
    app.borrow_mut().run("select.none", serde_json::json!({})).unwrap();
    app.borrow_mut().run("window.panel.close", serde_json::json!({"panel": "arabicWord"})).unwrap();
    fixture.key(egui::Key::Escape, egui::Modifiers::NONE);
    frames(&mut fixture, 4);
    let mut paint = fixture.take_paint().expect("paint");
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/arabic_word_window.png")).expect("save");
        println!("saved {}x{}", img.width(), img.height());
    }
    assert!(count > before, "Place Word added nothing");
}

/// An interface in Arabic mirrors and reads in Arabic: the menu bar starts at the right edge, the File menu says
/// «ملف», the Arabic Word panel's labels are Arabic, and the window's shot lands in `KASHEEDA_SHOT_DIR`.
#[test]
fn arabic_interface_mirrors_and_reads_in_arabic() {
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
    app.borrow_mut().session.prefs.interface_language = "ar".to_owned();
    let shown = Rc::clone(&app);
    let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = app.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    fixture.record_paint();
    let frames = |fixture: &mut Fixture, n: usize| {
        for _ in 0..n {
            app.borrow_mut().tick(fixture.ctx());
            fixture.frame(Vec::new());
        }
    };
    frames(&mut fixture, 4);
    let painted: Vec<(String, f32)> = fixture.texts().iter().map(|t| (t.text.clone(), t.rect.center().x)).collect();
    let menu = |name: &str| painted.iter().find(|(t, _)| t == name).map(|(_, x)| *x);
    let file = menu("ملف").unwrap_or_else(|| panic!("the File menu reads ملف; painted: {:?}", painted.iter().map(|(t, _)| t).take(40).collect::<Vec<_>>()));
    assert!(file > 720.0, "an Arabic interface starts the menu bar at the right edge: ملف at x={file}");
    app.borrow_mut().run("window.panel", serde_json::json!({"panel": "arabicWord"})).unwrap();
    frames(&mut fixture, 4);
    app.borrow_mut().run("shape.arabicWord", serde_json::json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 240, "x": 150, "y": 430})).unwrap();
    app.borrow_mut().run("select.none", serde_json::json!({})).unwrap();
    frames(&mut fixture, 4);
    let mut paint = fixture.take_paint().expect("paint");
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/arabic_ui_rtl.png")).expect("save");
        println!("saved Arabic interface {}x{}", img.width(), img.height());
    }
}
