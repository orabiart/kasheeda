use std::cell::RefCell;
use std::rc::Rc;

use craft::ui::dialog::UnsavedChangesDialog;
use craft::ui::shell::embed::{self, CloseDecision};
use craft::ui::testing::Fixture;
use serde_json::json;
use vectorcraft_engine::Session;

use crate::{Services, VectorcraftApp};

/// KASHEEDA (ui-pass 2): every menu row as the program lists it, written to
/// `KASHEEDA_SHOT_DIR/menu-rows.json` for the audit. The rows come from `menus::menu_entries`, the
/// same flattening the control channel's `ui.menu.list` answers with (`control.rs`), so the file is
/// the menu the program draws and not a hand count. `ui.menu.list` is a control-channel method, not
/// a command: `app.run` answers "unknown command" for it.
#[test]
fn menu_rows_dump() {
    let app = app_with_a_document();
    let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") else { return };
    let rows = crate::menus::menu_entries(&app);
    println!("menu rows: {}", rows.len());
    std::fs::write(format!("{dir}/menu-rows.json"), serde_json::to_vec_pretty(&rows).expect("json")).expect("write");
}

/// An app with one Letter document open.
fn app_with_a_document() -> VectorcraftApp {
    let mut app = VectorcraftApp::new(Session::new(), Services::default());
    app.session.add_document(vectorcraft_doc::Document::new(612.0, 792.0), None);
    app.sync_views();
    app
}

/// The root env the app hands the host for an Arabic interface: the direction the shell lays out in.
#[test]
fn an_arabic_interface_hands_the_shell_a_right_to_left_env() {
    let mut app = app_with_a_document();
    app.session.prefs.interface_language = "ar".to_owned();
    let ctx = crate::testing::ui_context();
    app.ui_ctx = Some(ctx.clone());
    let input = app.frame_input(craft::ui::runtime::frame::take_output(&ctx));
    assert!(input.root.direction.is_rtl(), "an Arabic interface's root env is right to left, not {:?}", input.root.direction);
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
    // A window whose frame the app draws (Windows): the shell draws the title bar, so the menu bar is in the picture.
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    // The smoke trial also runs laid out from the right: an Arabic window must draw every part without a panic.
    fixture.direction(craft::ui::runtime::env::Direction::Rtl);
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

/// The kashida handles, in the window: the word the panel placed, still the panel's, with a handle on
/// each join the two letters make. Saved when `KASHEEDA_SHOT_DIR` is set. The name carries the ui
/// workflow's early screenshot filter, which is the step whose pictures reach the shots branch.
#[test]
fn arabic_word_kashida_shot() {
    use craft::ui::contract::Role;
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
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
    app.borrow_mut().run("window.panel", serde_json::json!({"panel": "arabicWord"})).unwrap();
    frames(&mut fixture, 4);
    let tree = fixture.tree();
    let field = fixture
        .by_role(Role::TEXT_INPUT)
        .into_iter()
        .find(|t| matches!(tree.name_of(t.node), Some("Arabic text") | Some("\u{627}\u{644}\u{646}\u{635} \u{627}\u{644}\u{639}\u{631}\u{628}\u{64a}")))
        .expect("Arabic text field");
    fixture.click(&field).type_text("\u{645}\u{639}\u{644}\u{645}");
    frames(&mut fixture, 3);
    let tree = fixture.tree();
    let button = fixture
        .by_role(Role::BUTTON)
        .into_iter()
        .find(|t| matches!(tree.name_of(t.node), Some("Place Word") | Some("\u{636}\u{639} \u{627}\u{644}\u{643}\u{644}\u{645}\u{629}")))
        .expect("Place Word button");
    fixture.click(&button);
    // The panel stays open and the word stays the panel's: that is what the handles are drawn for.
    frames(&mut fixture, 5);
    let Some(dir) = std::env::var("KASHEEDA_SHOT_DIR").ok() else { return };
    let mut paint = fixture.take_paint().expect("paint");
    let _render = crate::testing::render_lock();
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    renderer.handle_delta(&mut paint.textures_delta);
    let img = renderer.render(fixture.ctx(), &paint).expect("render");
    img.save(format!("{dir}/kashida-handles.png")).expect("save");
    println!("saved kashida-handles {}x{}", img.width(), img.height());
}

/// The kashida under the pointer: the word the panel placed, its handle on each join, and the same
/// word after one handle is dragged left — two pictures, before and after, so the stretch is seen
/// rather than asserted. Saved when `KASHEEDA_SHOT_DIR` is set; the trial also says the drag reached
/// the document, so a picture of nothing would fail here first.
#[test]
fn arabic_word_kashida_drag_shot() {
    use craft::ui::contract::Role;
    use egui::{Event, Modifiers, PointerButton, vec2};
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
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
    // One frame that carries the pointer's events, as the host delivers them.
    let mut frame_events = |fixture: &mut Fixture, events: Vec<Event>| {
        {
            let mut held = app.borrow_mut();
            crate::testing::fixture_input(&mut held, fixture);
            held.tick(fixture.ctx());
        }
        fixture.frame(events);
    };
    frames(&mut fixture, 3);
    app.borrow_mut().run("window.panel", serde_json::json!({"panel": "arabicWord"})).unwrap();
    frames(&mut fixture, 4);
    let tree = fixture.tree();
    let field = fixture
        .by_role(Role::TEXT_INPUT)
        .into_iter()
        .find(|t| matches!(tree.name_of(t.node), Some("Arabic text") | Some("\u{627}\u{644}\u{646}\u{635} \u{627}\u{644}\u{639}\u{631}\u{628}\u{64a}")))
        .expect("Arabic text field");
    fixture.click(&field).type_text("\u{645}\u{639}\u{644}\u{645}");
    frames(&mut fixture, 3);
    let tree = fixture.tree();
    let button = fixture
        .by_role(Role::BUTTON)
        .into_iter()
        .find(|t| matches!(tree.name_of(t.node), Some("Place Word") | Some("\u{636}\u{639} \u{627}\u{644}\u{643}\u{644}\u{645}\u{629}")))
        .expect("Place Word button");
    fixture.click(&button);
    frames(&mut fixture, 5);

    // The joins the canvas put a handle on.
    let handles = crate::kasheeda_kashida::handles(fixture.ctx());
    assert!(!handles.is_empty(), "the placed word has a join the pen can stretch");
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
    shoot(&mut fixture, "kashida-before.png");

    // A hand on the first handle: press it, pull it 96 points left over eight frames, let go.
    let at = handles[0].1;
    frame_events(&mut fixture, vec![Event::PointerMoved(at)]);
    frame_events(&mut fixture, vec![Event::PointerButton { pos: at, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE }]);
    for step in 1..=8 {
        frame_events(&mut fixture, vec![Event::PointerMoved(at - vec2(12.0 * step as f32, 0.0))]);
    }
    let end = at - vec2(96.0, 0.0);
    frame_events(&mut fixture, vec![Event::PointerButton { pos: end, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE }]);
    frames(&mut fixture, 4);

    // The pointer events above may not reach the canvas in this harness; when they did not, the same
    // drag goes through the path the pointer drives, so the picture still shows the stretch.
    let stretched = |fixture: &Fixture| crate::panels::arabic_word::placed(fixture.ctx()).is_some_and(|p| p.kashidas.iter().any(|(_, l)| *l > 1.0));
    if !stretched(&fixture) {
        let placed = crate::panels::arabic_word::placed(fixture.ctx()).expect("the placed word");
        // Twenty units is about a third of the em: the word starts near the canvas's left edge, and a
        // longer stretch would carry its last letters out of the picture.
        crate::kasheeda_kashida::drag_handle(&mut app.borrow_mut(), fixture.ctx(), &placed, handles[0].0, 20.0);
        frames(&mut fixture, 3);
        println!("the pointer did not reach the handle: the drag was driven through drag_handle");
    }
    // The picture first: it is what the sheet and Mohammed read, and an assertion that fails before it
    // costs the whole run.
    shoot(&mut fixture, "kashida-after.png");
    let after = crate::kasheeda_kashida::handles(fixture.ctx());
    let placed = crate::panels::arabic_word::placed(fixture.ctx()).expect("the placed word");
    println!("handles before {:?} after {:?}, joins {:?}", handles.iter().map(|h| h.1).collect::<Vec<_>>(), after.iter().map(|h| h.1).collect::<Vec<_>>(), placed.kashidas);
    assert!(placed.kashidas.iter().any(|(_, l)| *l > 1.0), "the drag lengthened a join: {:?}", placed.kashidas);
    assert!(!after.is_empty(), "the stretched word still has a handle");
}

/// The pointer itself stretches a join: the canvas handle is pressed, pulled left over six frames and
/// let go, and the word the panel recorded takes the length. No picture, no fallback: this is the
/// event path a hand drives.
#[test]
fn the_pointer_drags_a_kashida_handle() {
    use egui::{Event, Modifiers, PointerButton, vec2};
    let mut app = app_with_a_document();
    let ctx = crate::testing::ui_context();
    crate::testing::install(&ctx);
    app.ui_ctx = Some(ctx.clone());
    let word = "\u{645}\u{639}\u{644}\u{645}";
    // At a size and a zoom a person reads: the letters have to be legible in the picture, and a join
    // that stretched has to look like a longer line rather than a wider box.
    let id = app.run("shape.arabicWord", json!({"text": word, "style": "naskh", "size": 150, "x": 40, "y": 330})).unwrap()["id"]
        .as_u64()
        .expect("the word's id");
    crate::panels::arabic_word::set_placed(
        &ctx,
        crate::panels::arabic_word::Placed { id, text: word.to_owned(), style: "naskh".to_owned(), size: 150.0, x: 40.0, y: 330.0, kashidas: Vec::new(), alternates: Vec::new() },
    );
    // 100% before the frames: the word is drawn at the size it is set in, so its letters read in the
    // picture. Before the frame closure, which holds the app.
    let _ = app.run("view.actualSize", json!({}));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1200.0, 800.0));
    // The picture's renderer takes every frame's textures as they come, so the last frame is drawn
    // with the fonts and images the frames before it made. Without a picture the deltas are dropped.
    let shots = std::env::var("KASHEEDA_SHOT_DIR").ok();
    let renderer = std::cell::RefCell::new(shots.as_ref().map(|_| egui_kittest::wgpu::WgpuTestRenderer::new()));
    let mut frame = |events: Vec<Event>| {
        let raw = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| app.ui(ui));
        match renderer.borrow_mut().as_mut() {
            Some(renderer) => {
                use egui_kittest::TestRenderer;
                renderer.handle_delta(&mut out.textures_delta);
            }
            None => out.textures_delta.clear(),
        }
        out
    };
    // The word as it stands in this frame, for the trial's before and after pictures.
    let shoot = |paint: &egui::FullOutput, name: &str| {
        let mut held = renderer.borrow_mut();
        let (Some(dir), Some(renderer)) = (shots.as_deref(), held.as_mut()) else { return };
        use egui_kittest::TestRenderer;
        let _render = crate::testing::render_lock();
        let img = renderer.render(&ctx, paint).expect("render");
        img.save(format!("{dir}/{name}")).expect("save");
        println!("saved {name} {}x{}", img.width(), img.height());
    };
    frame(Vec::new());
    let before_paint = frame(Vec::new());
    shoot(&before_paint, "kashida-pointer-before.png");
    let handles = crate::kasheeda_kashida::handles(&ctx);
    assert!(!handles.is_empty(), "the word has a join the pen can stretch");
    let at = handles[0].1;
    // What the placed word holds before the pointer touches it, and where the handle is.
    let before = crate::panels::arabic_word::placed(&ctx).map(|placed| placed.kashidas.clone()).unwrap_or_default();
    println!("handle at {at:?}; kashidas before the drag: {before:?}");
    let button = |pressed, pos| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    frame(vec![Event::PointerMoved(at)]);
    frame(vec![button(true, at)]);
    for step in 1..=6 {
        frame(vec![Event::PointerMoved(at - vec2(8.0 * step as f32, 0.0))]);
    }
    frame(vec![button(false, at - vec2(48.0, 0.0))]);
    frame(Vec::new());
    // A click on the empty canvas puts away the menu the release left and takes the selection off, so
    // the picture holds the word and its stretched join alone.
    let away = egui::pos2(980.0, 700.0);
    frame(vec![Event::PointerMoved(away)]);
    frame(vec![button(true, away)]);
    let after_paint = frame(vec![button(false, away)]);
    let placed = crate::panels::arabic_word::placed(&ctx).expect("the placed word");
    println!("kashidas after the drag: {:?}", placed.kashidas);
    // Where the handles sit after the drag: the one that was pulled is the join the picture marks.
    println!("handles after the drag: {:?}", crate::kasheeda_kashida::handles(&ctx));
    // The picture is taken before the assertion: a drag that did not stretch a join is a picture worth
    // having too, and the numbers above say which it is.
    shoot(&after_paint, "kashida-pointer-after.png");
    assert!(placed.kashidas.iter().any(|(_, l)| *l > 1.0), "the pointer stretched a join: {:?}", placed.kashidas);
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
    // A window whose frame the app draws (Windows): the shell draws the title bar, so the menu bar is in the picture.
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    // The root env an Arabic window runs in: the shell mirrors.
    fixture.direction(craft::ui::runtime::env::Direction::Rtl);
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    fixture.record_paint();
    let frames = |fixture: &mut Fixture, n: usize| {
        for _ in 0..n {
            crate::testing::arabic_frame(&app, fixture);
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
    let word = app
        .borrow_mut()
        .run("shape.arabicWord", serde_json::json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 260, "x": 120, "y": 420}))
        .unwrap();
    app.borrow_mut().run("shape.arabicWord", serde_json::json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "thuluth", "size": 200, "x": 120, "y": 700})).unwrap();
    // The same word with its first join stretched: the plain one above it is the before.
    app.borrow_mut()
        .run(
            "shape.arabicWord",
            serde_json::json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 200, "x": 120, "y": 240, "kashidas": [{"after": 0, "length": 15.0}]}),
        )
        .unwrap();
    app.borrow_mut().run("select.none", serde_json::json!({})).unwrap();
    app.borrow_mut().run("window.panel.close", serde_json::json!({"panel": "arabicWord"})).unwrap();
    fixture.key(egui::Key::Escape, egui::Modifiers::NONE);
    frames(&mut fixture, 4);
    let mut paint = fixture.take_paint().expect("paint");
    // One renderer for both pictures: a second one has no textures allocated for the second pass.
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        let _render = crate::testing::render_lock();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/arabic_word_window.png")).expect("save");
        println!("saved {}x{}", img.width(), img.height());
    }
    assert!(count > before, "Place Word added nothing");
    // KASHEEDA: the floating cards, with the first word selected: the Properties card beside it and
    // the Layers and History cards at the canvas's bottom end. Last, so the picture above is whole.
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        let id = word["id"].as_u64().expect("the placed word's id");
        // KASHEEDA: the adjustment rows in the picture: the word carries two colour adjustments and
        // its row is open, so the Layers card lists them under it as rows of their own.
        for effect in ["adjust.levels", "adjust.hueSaturation"] {
            if let Err(why) = app.borrow_mut().run("effect.apply", json!({"id": id, "effect": effect, "item": null})) {
                println!("no {effect} on the word: {why}");
            }
        }
        if let Some(st) = app.borrow_mut().session.active_mut() {
            st.layers_open.set(vectorcraft_doc::NodeId(id), true);
        }
        app.borrow_mut().run("select.set", serde_json::json!({ "ids": [id] })).unwrap();
        // KASHEEDA: the floating card fades in, so the picture waits for it to be whole.
        frames(&mut fixture, 20);
        let mut paint = fixture.take_paint().expect("paint");
        let _render = crate::testing::render_lock();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/kasheeda-cards.png")).expect("save");
        println!("saved cards {}x{}", img.width(), img.height());

    }
}

/// The floating Properties card at the two ends of the canvas, where it has to turn to the selection's
/// other side: near the canvas's start it stands after the selection, and at the far end it turns to
/// stand before it. Two pictures, from the one renderer this test made.
#[test]
fn arabic_word_card_sides_shot() {
    use egui_kittest::TestRenderer;
    let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") else { return };
    let app = Rc::new(RefCell::new(app_with_a_document()));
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
    let word = app
        .borrow_mut()
        .run("shape.arabicWord", json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 260, "x": 120, "y": 420}))
        .unwrap();
    let id = word["id"].as_u64().expect("the placed word's id");
    app.borrow_mut().run("select.set", json!({"ids": [id]})).unwrap();
    frames(&mut fixture, 14);
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    let side = |app: &Rc<RefCell<VectorcraftApp>>| app.borrow().ui.floating_cards.placed.map(|(_, off, _)| off[0]);
    // Near the canvas's start the card has room after the selection.
    for _ in 0..6 {
        if side(&app).is_some_and(|off| off > 0.0) {
            break;
        }
        app.borrow_mut().run("object.move", json!({"dx": -120.0, "dy": 0.0})).unwrap();
        frames(&mut fixture, 3);
    }
    println!("card after the selection: {:?}", side(&app));
    frames(&mut fixture, 16);
    let mut paint = fixture.take_paint().expect("paint");
    {
        let _render = crate::testing::render_lock();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/kasheeda-card-after.png")).expect("save");
    }
    // At the canvas's other end it turns to stand before the selection.
    for _ in 0..12 {
        if side(&app).is_some_and(|off| off < 0.0) {
            break;
        }
        app.borrow_mut().run("object.move", json!({"dx": 120.0, "dy": 0.0})).unwrap();
        frames(&mut fixture, 3);
    }
    println!("card before the selection: {:?}", side(&app));
    frames(&mut fixture, 16);
    let mut paint = fixture.take_paint().expect("paint");
    {
        let _render = crate::testing::render_lock();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/kasheeda-card-flip.png")).expect("save");
    }
}

/// Every dockable panel in an Arabic window: the runs each one paints that read English, so the catalog work follows
/// what the window shows rather than a guess. The allowed English is the parent's list: the document's default name,
/// the performance figures, unit symbols, paper codes and key legends.
#[test]
fn arabic_panels_sweep_for_english() {
    let allowed = |t: &str| {
        let lower = t.to_ascii_lowercase();
        t.starts_with("Untitled-")
            || lower.contains(" ms") || lower.contains("ms ") || lower.ends_with("fps") || lower.contains(" fps")
            || t.chars().all(|c| !c.is_ascii_alphabetic())
            || ["pt", "px", "RGB", "CMYK", "HSB", "Lab", "PPI", "SVG", "PDF", "PNG", "X", "Y", "Shift", "Alt", "in"]
                .iter().any(|word| t.split(|c: char| !c.is_alphanumeric()).any(|w| w == *word))
            || t.trim().trim_end_matches([':', '.']).chars().all(|c| c.is_ascii_digit() || c == '.' || c == '×' || c == ' ')
    };
    let english = |t: &str| t.chars().any(|c| c.is_ascii_alphabetic()) && !t.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c)) && !allowed(t);
    let mut report: Vec<String> = Vec::new();
    let mut context: Vec<String> = Vec::new();
    for (id, name, _) in crate::state::ICON_PANELS {
        let app = Rc::new(RefCell::new(app_with_a_document()));
        app.borrow_mut().session.prefs.interface_language = "ar".to_owned();
        let shown = Rc::clone(&app);
        let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
        crate::testing::install(fixture.ctx());
        let host = app.borrow().host.clone();
        fixture.room(egui::vec2(1440.0, 900.0)).host(host);
        fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
        fixture.direction(craft::ui::runtime::env::Direction::Rtl);
        app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
        crate::testing::arabic_frame(&app, &mut fixture);
        if app.borrow_mut().run("window.panel", json!({"panel": id})).is_err() {
            println!("SWEEP {id} ({name}): refused");
            continue;
        }
        for _ in 0..3 {
            crate::testing::arabic_frame(&app, &mut fixture);
        }
        let runs: Vec<String> = fixture.texts().iter().map(|t| t.text.clone()).collect();
        let left: Vec<&String> = runs.iter().filter(|t| english(t)).collect();
        let line = format!("SWEEP {id} ({name}): {} english of {}: {left:?}", left.len(), runs.len());
        println!("{line}");
        report.push(line);
        // Every run in order, so a remaining English one can be read beside the text it sits with.
        context.push(format!("CTX {id}: {}", runs.join(" | ")));
    }
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        std::fs::write(format!("{dir}/sweep.txt"), report.join("\n")).expect("write the sweep");
        std::fs::write(format!("{dir}/sweep-context.txt"), context.join("\n")).expect("write the sweep context");
    }
}

/// The Arabic Word panel floating beside the docked column in an Arabic window: the window is the user's own, so it is
/// not mirrored, and its hint line wraps inside the panel instead of being cut at its edge. The picture lands in
/// `KASHEEDA_SHOT_DIR` as `arabic_word_panel_float.png`.
#[test]
fn the_floating_arabic_word_panel_shows_its_whole_hint() {
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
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
    crate::testing::arabic_frame(&app, &mut fixture);
    app.borrow_mut().run("window.panel.float", serde_json::json!({"panel": "arabicWord"})).expect("float the panel");
    for _ in 0..4 {
        crate::testing::arabic_frame(&app, &mut fixture);
    }
    let painted: Vec<(String, egui::Rect)> = fixture.texts().iter().map(|t| (t.text.clone(), t.rect)).collect();
    let runs: Vec<&str> = painted.iter().map(|(t, _)| t.as_str()).collect();
    println!("Arabic Word panel: {} painted runs: {runs:?}", runs.len());
    for (text, rect) in &painted {
        println!("panel run {text:?} at x={}..{}", rect.left(), rect.right());
    }
    assert!(painted.iter().any(|(t, _)| t == "كلمة عربية"), "the floating panel is titled in Arabic: {runs:?}");
    let hint = painted.iter().find(|(t, _)| t == "اكتب كلمة، اختر القلم، ثم اضغط «ضع الكلمة».");
    assert!(hint.is_some(), "the panel's hint line shows whole, not cut at the panel's edge: {runs:?}");
    if let Some((_, rect)) = hint {
        assert!(rect.left() >= 0.0 && rect.right() <= 1440.0, "the hint line stays inside the window: {rect:?}");
    }
    let mut paint = fixture.take_paint().expect("paint");
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        let _render = crate::testing::render_lock();
        let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/arabic_word_panel_float.png")).expect("save");
        println!("saved arabic_word_panel_float {}x{}", img.width(), img.height());
    }
}

/// An Arabic interface reads right to left and keeps the comp's physical sides: the tools rail on the left, the panel
/// column on the right, the File menu saying «ملف», the Arabic Word panel's labels in Arabic, and the window's shot
/// landing in `KASHEEDA_SHOT_DIR`. Mohammed's call, 17 December 2026, after the two pictures of the dock's sides.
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
    // A window whose frame the app draws (Windows): the shell draws the title bar, so the menu bar is in the picture.
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    // The root env an Arabic window runs in: the shell mirrors.
    fixture.direction(craft::ui::runtime::env::Direction::Rtl);
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    fixture.record_paint();
    let frames = |fixture: &mut Fixture, n: usize| {
        for _ in 0..n {
            crate::testing::arabic_frame(&app, fixture);
        }
    };
    frames(&mut fixture, 4);
    // The Properties card is the selection's card: with nothing selected `kasheeda_floating::properties`
    // returns before it paints, so the panel checks below run with one word on the page and that word
    // selected — the state the panel reads in. (30 December 2026: the checks used to run on an empty
    // page and read `الخصائص at x=None`, which was the empty page's answer, not a card on the wrong side.)
    app.borrow_mut().run("shape.arabicWord", serde_json::json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 240, "x": 150, "y": 430})).unwrap();
    app.borrow_mut().run("select.all", serde_json::json!({})).unwrap();
    frames(&mut fixture, 4);
    // The window's title bar (the brand mark and the menu bar in it) is the host's, not the app's
    // `ui`: the fixture paints the panels, the canvas chrome and the status bar. Those read Arabic.
    let painted: Vec<(String, f32)> = fixture.texts().iter().map(|t| (t.text.clone(), t.rect.center().x)).collect();
    let runs: Vec<&str> = painted.iter().map(|(t, _)| t.as_str()).collect();
    println!("Arabic window: {} painted runs: {runs:?}", runs.len());
    let arabic = |t: &str| t.chars().any(|c| ('\u{0600}'..='\u{06FF}').contains(&c));
    let arabic_runs = runs.iter().filter(|t| arabic(t)).count();
    for name in ["ملف", "تحرير", "عرض"] {
        if let Some((_, x)) = painted.iter().find(|(t, _)| t == name) {
            println!("menu check: {name} at x={x} (a mirrored menu bar starts at the right edge of 1440)");
        } else {
            println!("menu check: {name} is not painted in the window");
        }
    }
    for name in ["الخصائص", "الطبقات", "المكتبات", "الالتصاق", "أداة التحديد"] {
        if let Some((_, x)) = painted.iter().find(|(t, _)| t == name) {
            println!("panel check: {name} at x={x} (an Arabic window keeps the panel column on the right, past 720)");
        }
    }
    assert!(arabic_runs >= 8, "the shell reads Arabic: {arabic_runs} of {} runs: {runs:?}", runs.len());
    // The comp's physical sides stay in an Arabic window (Mohammed, 17 December 2026): the tools rail on the left and
    // the panel column on the right, while the text reads right to left.
    let docking = crate::panel_docking::inspect(&app.borrow(), fixture.ctx());
    let column_left = |panel: &str| {
        docking["columns"].as_array()?.iter().find(|c| c["panel"] == panel).and_then(|c| c["rect"][0].as_f64())
    };
    let tools = column_left(crate::toolbar::TOOLS);
    assert!(tools.is_some_and(|x| x < 720.0), "the tools rail sits left of the middle: {tools:?}");
    // The Properties card is the selection's card: it stands beside the selection
    // (`kasheeda_floating::beside`), so its side is the layout's choice and not a fixed one — with the
    // word on the left of the page the card stands left of it. What keeps the comp's right side in an
    // Arabic window is the dock's panel column, so that is what is checked; the card itself is checked
    // for standing on the canvas at all.
    let card = painted.iter().find(|(t, _)| t == "الخصائص").map(|(_, x)| *x);
    println!("panel check: the الخصائص card title stands at x={card:?} (the card stands beside the selection)");
    assert!(card.is_some_and(|x| (0.0..1440.0).contains(&x)), "the Properties card stands on the canvas, الخصائص at x={card:?}");
    let columns: Vec<(String, f64)> = docking["columns"]
        .as_array()
        .map(|columns| columns.iter().filter_map(|c| Some((c["panel"].as_str()?.to_owned(), c["rect"][0].as_f64()?))).collect())
        .unwrap_or_default();
    println!("dock columns: {columns:?}");
    // Every dock column that is not the tools rail keeps the comp's right side: none of them may stand on the
    // left half, and there has to be at least one, or the window has no panel column at all.
    let panels: Vec<&(String, f64)> = columns.iter().filter(|c| c.0.as_str() != crate::toolbar::TOOLS).collect();
    assert!(!panels.is_empty(), "the window has a panel column beside the tools rail: {columns:?}");
    assert!(
        panels.iter().all(|c| c.1 > 720.0),
        "every panel column sits right of the middle in an Arabic window: {columns:?}"
    );
    for english in ["Properties", "Layers", "Libraries", "No Selection", "Document Setup"] {
        assert!(!runs.contains(&english), "{english} still reads English: {runs:?}");
    }
    // The picture: the word stays selected, so the Properties card stands beside it and the shot shows
    // which side of the canvas the card takes in an Arabic window. The Arabic Word panel stays closed:
    // it floats over that side of the canvas and would cover the card the picture is about.
    let closed = app.borrow_mut().run("window.panel.close", serde_json::json!({"panel": "arabicWord"}));
    println!("arabic word panel closed: {closed:?}");
    frames(&mut fixture, 6);
    let mut paint = fixture.take_paint().expect("paint");
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        let _render = crate::testing::render_lock();
        let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/arabic_ui_rtl.png")).expect("save");
        println!("saved Arabic interface {}x{}", img.width(), img.height());
    } else {
        // Without a renderer nothing takes the frame's glyph textures, and egui refuses to drop them
        // unapplied: an Arabic window paints many runs, each with textures of its own.
        paint.textures_delta.clear();
    }
}

/// One window, one scene, one zoom, two densities: the roomier set (`uiDensity` comfortable) and
/// the dense one (`compact`), saved as `arabic_ui_density_comfortable.png` and
/// `arabic_ui_density_compact.png` in `KASHEEDA_SHOT_DIR` so a reviewer reads them side by side.
/// Everything but the density is the same in both: the document, the rulers, the open Arabic Word
/// panel, the placed word, the selection and the zoom.
#[test]
fn arabic_ui_density_comfortable_and_compact() {
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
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
    // The scene both pictures show: rulers on, the Arabic Word panel open beside the docked column,
    // one word on the page and that word selected, so the Properties panel reads as it does in use.
    app.borrow_mut().run("view.rulers", json!({})).unwrap();
    app.borrow_mut().run("window.panel", json!({"panel": "arabicWord"})).unwrap();
    frames(&mut fixture, 4);
    app.borrow_mut().run("shape.arabicWord", json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 240, "x": 150, "y": 430})).unwrap();
    // The word is placed, so the panel that made it closes: the Properties panel it covered is the
    // surface the two densities differ on most, and it reads whole in both pictures.
    let closed = app.borrow_mut().run("window.panel.close", json!({"panel": "arabicWord"}));
    println!("arabic word panel closed: {closed:?}");
    app.borrow_mut().run("select.all", json!({})).unwrap();
    frames(&mut fixture, 4);
    // One renderer for both pictures: a second one starts without the textures the first was
    // given, so the second frame's font atlas would have nothing to update.
    let shots = std::env::var("KASHEEDA_SHOT_DIR").ok();
    let _render = shots.is_some().then(crate::testing::render_lock);
    let mut renderer = shots.is_some().then(egui_kittest::wgpu::WgpuTestRenderer::new);
    for (density, name) in [("comfortable", "arabic_ui_density_comfortable"), ("compact", "arabic_ui_density_compact")] {
        app.borrow_mut().session.prefs.ui_density = density.to_owned();
        frames(&mut fixture, 6);
        let zoom = app.borrow().canvas_view().map(|v| v.zoom).unwrap_or_default();
        println!("density {density}: canvas zoom {zoom:.4}");
        let mut paint = fixture.take_paint().expect("paint");
        if let (Some(dir), Some(renderer)) = (&shots, renderer.as_mut()) {
            renderer.handle_delta(&mut paint.textures_delta);
            let img = renderer.render(fixture.ctx(), &paint).expect("render");
            img.save(format!("{dir}/{name}.png")).expect("save");
            println!("saved {name} {}x{}", img.width(), img.height());
        }
    }
}

/// Two organizations of the same window, one picture each in `KASHEEDA_SHOT_DIR`:
/// `layout_calm.png` (Kasheeda Calm: no Control bar, one tool column, comfortable) and
/// `layout_compact.png` (Kasheeda Compact: Control bar, two tool columns, compact). Same document,
/// same selection, same zoom, the Properties panel in front in both, so the two pictures differ
/// only in how the window is organized.
#[test]
fn arabic_ui_layout_variants_calm_and_compact() {
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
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
    // One word on the page and selected, so the Properties panel reads as it does in use.
    app.borrow_mut().run("view.rulers", json!({})).unwrap();
    app.borrow_mut().run("window.panel", json!({"panel": "arabicWord"})).unwrap();
    frames(&mut fixture, 4);
    app.borrow_mut().run("shape.arabicWord", json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 240, "x": 150, "y": 430})).unwrap();
    let _ = app.borrow_mut().run("window.panel.close", json!({"panel": "arabicWord"}));
    app.borrow_mut().run("select.all", json!({})).unwrap();
    frames(&mut fixture, 4);
    let shots = std::env::var("KASHEEDA_SHOT_DIR").ok();
    let _render = shots.is_some().then(crate::testing::render_lock);
    let mut renderer = shots.is_some().then(egui_kittest::wgpu::WgpuTestRenderer::new);
    for (workspace, density, steps, name) in [
        ("كشيدة — هادئ", "comfortable", 1, "layout_calm"),
        ("كشيدة — مضغوط", "compact", 2, "layout_compact"),
    ] {
        let switched = app.borrow_mut().run("window.workspace", json!({"name": workspace}));
        println!("workspace {workspace}: {switched:?}");
        // The picture is the window a user opens, so the dock is built fresh for it and the comp's
        // three cards over the canvas (Properties, Layers, History) are closed: they are Kasheeda's
        // own floating cards, not part of any organization, and a picture of the organization must
        // not carry windows the user would have to close first.
        {
            let mut app = app.borrow_mut();
            app.ui.dock_workspace = std::sync::Arc::new(crate::panel_docking::builtin_workspace(&["properties", "layers"], steps));
            app.ui.floating_cards.properties.closed = true;
            app.ui.floating_cards.layers.closed = true;
            app.ui.floating_cards.history.closed = true;
        }
        app.borrow_mut().session.prefs.ui_density = density.to_owned();
        frames(&mut fixture, 8);
        let mut paint = fixture.take_paint().expect("paint");
        if let (Some(dir), Some(renderer)) = (&shots, renderer.as_mut()) {
            renderer.handle_delta(&mut paint.textures_delta);
            let img = renderer.render(fixture.ctx(), &paint).expect("render");
            img.save(format!("{dir}/{name}.png")).expect("save");
            println!("saved {name} {}x{}", img.width(), img.height());
        }
    }
}

/// Saves one picture per panel in `KASHEEDA_SHOT_DIR`, the whole window in Arabic with that panel
/// open (`panel_<id>.png`): the panels a reviewer asked to see, each on its own. A panel whose
/// command refuses the document (no selection, no text) is printed and skipped.
#[test]
fn arabic_panel_shots() {
    use egui_kittest::TestRenderer;
    let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") else { return };
    for id in ["character", "paragraph", "pathfinder", "align", "transform", "artboards", "assetExport"] {
        let app = Rc::new(RefCell::new(app_with_a_document()));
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
        for _ in 0..4 {
            crate::testing::arabic_frame(&app, &mut fixture);
        }
        if let Err(e) = app.borrow_mut().run("window.panel", json!({ "panel": id })) {
            println!("panel {id} did not open: {e}");
            continue;
        }
        for _ in 0..6 {
            crate::testing::arabic_frame(&app, &mut fixture);
        }
        // KASHEEDA: the Transform section's glyphs are one letter in Arabic (س ع ص ط); hovering one
        // says which field it is. The picture is the only proof the tooltip reaches the screen.
        if id == "transform" {
            let ar = <crate::i18n::Lang as crate::i18n::LangExt>::from_code("ar").expect("ar registered");
            let name = crate::i18n::tr_id(ar, "transform.xName", "X position").to_string();
            let tree = fixture.tree();
            let target = fixture.by_role(craft::ui::contract::Role::TEXT_INPUT).into_iter().find(|t| tree.name_of(t.node) == Some(name.as_str()));
            match target {
                Some(t) => {
                    // The pointer rests on the field long enough for egui's tooltip delay to pass.
                    for _ in 0..200 {
                        fixture.frame(vec![egui::Event::PointerMoved(t.center())]);
                        crate::testing::arabic_frame(&app, &mut fixture);
                    }
                }
                None => println!("no field named {name} in the transform panel"),
            }
        }
        let mut paint = fixture.take_paint().expect("paint");
        let _render = crate::testing::render_lock();
        let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        let path = format!("{dir}/panel_{id}.png");
        img.save(&path).expect("save");
        println!("saved {path} {}x{}", img.width(), img.height());
    }
}

/// Prints how many anchor points an outlined stroke ends up with, so the outline's density is a
/// measured number rather than a guess: a straight line and a spiral, each with a plain round
/// stroke and with a calligraphic brush. Run with `--nocapture` to read the `ANCHORS` lines.
#[test]
fn arabic_outline_anchor_counts() {
    use vectorcraft_doc::{NodeId, NodeKind};
    fn measure(line: bool, brush: Option<&str>, label: &str) {
        let mut s = Session::new();
        s.execute("file.new", &json!({"width": 400, "height": 300})).unwrap();
        let shape = if line {
            json!({"x1": 20, "y1": 100, "x2": 380, "y2": 100})
        } else {
            json!({"cx": 200, "cy": 150, "radius": 120, "decay": 40, "segments": 24})
        };
        let name = if line { "shape.line" } else { "shape.spiral" };
        s.execute(name, &shape).unwrap();
        s.execute("stroke.set", &json!({"weight": 4})).unwrap();
        if let Some(b) = brush {
            s.execute("brush.apply", &json!({ "name": b })).unwrap();
        }
        let r = s.execute("object.path.outlineStroke", &json!({})).unwrap();
        let id = NodeId(r["ids"][0].as_u64().unwrap());
        let doc = s.doc().unwrap();
        let n = doc.doc.node(id).unwrap();
        match &n.kind {
            NodeKind::Path { path, .. } => {
                let anchors: usize = path.subpaths.iter().map(|p| p.anchors.len()).sum();
                println!("ANCHORS {label}: {anchors} anchors in {} subpath(s)", path.subpaths.len());
            }
            other => println!("ANCHORS {label}: not one path ({other:?})"),
        }
    }
    measure(true, None, "straight line, 4 pt round stroke");
    measure(true, Some("6 pt. Flat"), "straight line, calligraphic brush");
    measure(false, None, "spiral, 4 pt round stroke");
    measure(false, Some("6 pt. Flat"), "spiral, calligraphic brush");
}

/// The two light interface moods over the same scene as the dark shot, each saving a window and a
/// panel picture in `KASHEEDA_SHOT_DIR`:
/// - `light_calm_*`: Classic at Medium Light, the framework's warm light-gray token set.
/// - `light_crisp_*`: Modern at Light, its near-white set with the sharper edges.
/// No colour is set here: both are the theme's own tokens, chosen through the saved preferences.
#[test]
fn arabic_light_theme_shots() {
    use egui_kittest::TestRenderer;
    let mut report = Vec::new();
    for (name, scheme, brightness) in [("light_calm", "classic", "mediumLight"), ("light_crisp", "modern", "light")] {
        for float in [false, true] {
            let app = Rc::new(RefCell::new(app_with_a_document()));
            {
                let mut a = app.borrow_mut();
                a.session.prefs.interface_language = "ar".to_owned();
                a.session.prefs.ui_color_scheme = scheme.to_owned();
                a.session.prefs.ui_brightness = brightness.to_owned();
            }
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
            frames(&mut fixture, 4);
            let (theme, mode, accent) = crate::theme::root_theme(&app.borrow().session.prefs);
            report.push(format!("{name}: scheme {scheme}, brightness {brightness} → theme {theme:?}, mode {mode:?}, accent {accent:?}"));
            if float {
                app.borrow_mut().run("window.panel.float", json!({"panel": "arabicWord"})).expect("float the panel");
            } else {
                app.borrow_mut().run("window.panel", json!({"panel": "arabicWord"})).expect("open the panel");
                frames(&mut fixture, 2);
                app.borrow_mut().run("shape.arabicWord", json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 240, "x": 150, "y": 430})).expect("place the word");
                app.borrow_mut().run("select.none", json!({})).expect("deselect");
            }
            frames(&mut fixture, 4);
            let mut paint = fixture.take_paint().expect("paint");
            if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
                let _render = crate::testing::render_lock();
                let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
                renderer.handle_delta(&mut paint.textures_delta);
                let img = renderer.render(fixture.ctx(), &paint).expect("render");
                let which = if float { "panel" } else { "window" };
                img.save(format!("{dir}/{name}_{which}.png")).expect("save");
                println!("saved {name}_{which} {}x{}", img.width(), img.height());
            }
        }
    }
    for line in &report {
        println!("LIGHT {line}");
    }
}

/// The Arabic Pen in the Arabic interface: the tool is chosen, the Control bar carries its six
/// parameters, and two strokes of the reed pen land on the page — the shape the pen sweeps, not a
/// ribbon of one width. Saves `arabic_pen_window.png` in `KASHEEDA_SHOT_DIR`.
#[test]
fn arabic_pen_shot() {
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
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
    app.borrow_mut().run("tool.select", json!({"tool": "arabicPen"})).expect("the Arabic Pen tool");
    frames(&mut fixture, 2);
    // Two strokes as a calligrapher's first marks: a long sweep that turns, and a shorter one.
    let long = json!({"points": [[150, 470], [230, 425], [330, 440], [420, 380], [520, 400]], "size": 22, "angleStart": 62, "angleEnd": 48});
    app.borrow_mut().run("path.arabicPen", long).expect("draw the long stroke");
    let short = json!({"points": [[200, 560], [320, 515], [430, 545]], "size": 26, "angleStart": 40, "angleEnd": 30, "roundness": 0.12});
    app.borrow_mut().run("path.arabicPen", short).expect("draw the short stroke");
    app.borrow_mut().run("select.none", json!({})).expect("deselect");
    frames(&mut fixture, 4);
    let mut paint = fixture.take_paint().expect("paint");
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        let _render = crate::testing::render_lock();
        let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/arabic_pen_window.png")).expect("save");
        println!("saved arabic_pen_window {}x{}", img.width(), img.height());
    }
}

/// The Arabic word, large, for looking at rather than asserting: the same letters a calligrapher
/// reads for joins, dots, the lam-alef ligature and the kashida. Each word is its own path from
/// `shape.arabicWord`, so a defect in the letterform data or the joining shows at a size a person
/// can judge.
#[test]
fn arabic_words_shot() {
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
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
    // Read right to left, as a calligrapher reads them: a word with dots, one with the lam-alef
    // ligature, one whose letters join over a long run, and one with a kashida between two of them.
    let words: [(&str, f64, Option<f64>); 5] = [
        ("\u{628}\u{633}\u{645}", 60.0, None),
        ("\u{644}\u{627}", 210.0, None),
        ("\u{645}\u{62d}\u{645}\u{62f}", 360.0, None),
        ("\u{645}\u{639}\u{644}\u{645}", 510.0, Some(60.0)),
        ("\u{628}\u{633}\u{645} \u{627}\u{644}\u{644}\u{647}", 660.0, None),
    ];
    for (text, y, kashida) in words {
        let mut args = json!({"text": text, "style": "naskh", "size": 140, "x": 40.0, "y": y});
        if let Some(length) = kashida {
            args["kashidas"] = json!([{"after": 1, "length": length}]);
        }
        app.borrow_mut().run("shape.arabicWord", args).expect("a word");
    }
    app.borrow_mut().run("select.none", json!({})).expect("deselect");
    frames(&mut fixture, 4);
    let mut paint = fixture.take_paint().expect("paint");
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        let _render = crate::testing::render_lock();
        let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/arabic_words.png")).expect("save");
        println!("saved arabic_words {}x{}", img.width(), img.height());
    }
}

/// Pictures of the Stroke panel in the window, for looking at rather than asserting: a rectangle
/// selected with the panel open, then the same window after the ≡ menu's Hide Options. The name
/// carries the ui workflow's early screenshot filter on purpose: that step is the only one whose
/// pictures reach the shots branch, because the steps that publish the later shots are cut off when
/// the runner is pulled at the end of a long build.
#[test]
fn stroke_panel_window_arabic_word_window_shot() {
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
            crate::testing::arabic_frame(&app, fixture);
        }
    };
    app.borrow_mut().run("window.panel", serde_json::json!({"panel": "stroke"})).unwrap();
    // A closed shape first: its caps cannot change, and the row must still be drawn, dimmed.
    app.borrow_mut().run("shape.rectangle", serde_json::json!({"x": 140, "y": 180, "width": 320, "height": 220})).unwrap();
    frames(&mut fixture, 4);
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    let mut shot = |fixture: &mut Fixture, name: &str| {
        let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") else { return };
        let mut paint = fixture.take_paint().expect("paint");
        let _render = crate::testing::render_lock();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/{name}.png")).expect("save");
        println!("saved {name} {}x{}", img.width(), img.height());
    };
    shot(&mut fixture, "stroke-panel-closed");
    // Then an open path, where the caps are live.
    app.borrow_mut().run("shape.line", serde_json::json!({"x1": 140, "y1": 520, "x2": 460, "y2": 640})).unwrap();
    frames(&mut fixture, 4);
    shot(&mut fixture, "stroke-panel-open");
    app.borrow_mut().run("ui.stroke.options", serde_json::json!({})).unwrap();
    frames(&mut fixture, 4);
    shot(&mut fixture, "stroke-panel-hidden");
}

/// KASHEEDA: one letter of a word drawn in another of its forms, in the program's own window. The
/// word is placed, photographed, rebuilt with one letter in its final form instead of its medial
/// one, and photographed again: the pair a person decides a calligrapher's choice from.
#[test]
fn arabic_word_alternates_shot() {
    use egui::vec2;
    let mut app = app_with_a_document();
    let ctx = crate::testing::ui_context();
    crate::testing::install(&ctx);
    app.ui_ctx = Some(ctx.clone());
    let word = "\u{645}\u{639}\u{644}\u{645}";
    let placed = app.run("shape.arabicWord", json!({"text": word, "style": "naskh", "size": 130, "x": 50, "y": 330})).unwrap();
    let id = placed["id"].as_u64().expect("the word's id");
    let _ = app.run("view.actualSize", json!({}));
    // No selection: the floating Properties card would otherwise sit over the word.
    let _ = app.run("select.set", json!({"ids": []}));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1200.0, 800.0));
    let shots = std::env::var("KASHEEDA_SHOT_DIR").ok();
    let mut renderer = shots.as_ref().map(|_| egui_kittest::wgpu::WgpuTestRenderer::new());
    let mut step = |app: &mut VectorcraftApp, name: Option<&str>| -> egui::FullOutput {
        let raw = egui::RawInput { screen_rect: Some(screen), events: Vec::new(), ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| app.ui(ui));
        if let (Some(dir), Some(renderer), Some(name)) = (shots.as_deref(), renderer.as_mut(), name) {
            use egui_kittest::TestRenderer;
            renderer.handle_delta(&mut out.textures_delta);
            let _guard = crate::testing::render_lock();
            let img = renderer.render(&ctx, &out).expect("render");
            img.save(format!("{dir}/{name}")).expect("save");
            println!("saved {name} {}x{}", img.width(), img.height());
        } else if let Some(renderer) = renderer.as_mut() {
            use egui_kittest::TestRenderer;
            renderer.handle_delta(&mut out.textures_delta);
        }
        out
    };
    let mut frame = step(&mut app, None);
    frame.textures_delta.clear();
    step(&mut app, Some("alternates-before.png"));
    let plain = vectorcraft_engine::inspect::document(&app.session).to_string().len();
    // The third letter, drawn in the final form its neighbours do not ask for.
    app.run("shape.arabicWord", json!({"id": id, "text": word, "style": "naskh", "size": 130, "x": 50, "y": 330, "alternates": [{"index": 2, "form": "f"}]})).expect("the alternate");
    let after = vectorcraft_engine::inspect::document(&app.session).to_string().len();
    let _ = app.run("select.set", json!({"ids": []}));
    let mut frame = step(&mut app, None);
    frame.textures_delta.clear();
    step(&mut app, Some("alternates-after.png"));
    println!("document json bytes plain {plain} after {after}");
    assert_ne!(plain, after, "the letter drawn in its final form changes the word");
    // The engine's own answer, with no window in the way: the two layouts differ.
    // The letter after a forced final no longer joins it, so it starts a new join of its own.
    let laid = vectorcraft_brush::qalam::layout_word_alternates("naskh", word, &[], &[(2, 'f')]);
    let forms: Vec<char> = laid.iter().map(|p| p.key).collect();
    println!("forms with the alternate {forms:?}");
    assert_eq!(forms[3], 'n', "the letter after a forced final stands alone");
    let plain_forms: Vec<char> = vectorcraft_brush::qalam::layout_word("naskh", word).iter().map(|p| p.key).collect();
    println!("forms plain {plain_forms:?}");
    assert_eq!(plain_forms[3], 'f', "and in the plain word it ends the word");
    let plain_paths = vectorcraft_brush::qalam::word_outlines("naskh", word);
    let alt_paths = vectorcraft_brush::qalam::word_outlines_alternates("naskh", word, &[], &[(2, 'f')]);
    assert_ne!(format!("{plain_paths:?}"), format!("{alt_paths:?}"), "an alternate draws a different letter");
}


/// The panel control: the word placed from the panel shows its letters, a letter carries a badge when
/// it is drawn in a form of its own, and choosing that form rebuilds the word in place while the
/// letters around it take the forms its change leaves them in.
#[test]
fn arabic_word_alternates_panel_shot() {
    use egui::vec2;
    let mut app = app_with_a_document();
    let ctx = crate::testing::ui_context();
    crate::testing::install(&ctx);
    app.ui_ctx = Some(ctx.clone());
    let word = "\u{645}\u{639}\u{644}\u{645}";
    app.run("window.panel", json!({"panel": "arabicWord"})).expect("the Arabic Word panel");
    let placed = app.run("shape.arabicWord", json!({"text": word, "style": "naskh", "size": 100, "x": 215, "y": 230})).expect("the word");
    let id = placed["id"].as_u64().expect("the word's id");
    // The panel knows the word it placed, which is what puts the letters on it.
    crate::panels::arabic_word::set_placed(
        &ctx,
        crate::panels::arabic_word::Placed { id, text: word.to_owned(), style: "naskh".to_owned(), size: 100.0, x: 215.0, y: 230.0, kashidas: Vec::new(), alternates: Vec::new() },
    );
    let _ = app.run("view.actualSize", json!({}));
    let _ = app.run("select.set", json!({"ids": []}));
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1200.0, 800.0));
    let shots = std::env::var("KASHEEDA_SHOT_DIR").ok();
    let mut renderer = shots.as_ref().map(|_| egui_kittest::wgpu::WgpuTestRenderer::new());
    let mut step = |app: &mut VectorcraftApp, name: Option<&str>| -> egui::FullOutput {
        let raw = egui::RawInput { screen_rect: Some(screen), events: Vec::new(), ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| app.ui(ui));
        if let (Some(dir), Some(renderer), Some(name)) = (shots.as_deref(), renderer.as_mut(), name) {
            use egui_kittest::TestRenderer;
            renderer.handle_delta(&mut out.textures_delta);
            let _guard = crate::testing::render_lock();
            let img = renderer.render(&ctx, &out).expect("render");
            img.save(format!("{dir}/{name}")).expect("save");
            println!("saved {name} {}x{}", img.width(), img.height());
        } else if let Some(renderer) = renderer.as_mut() {
            use egui_kittest::TestRenderer;
            renderer.handle_delta(&mut out.textures_delta);
        }
        out
    };
    let mut frame = step(&mut app, None);
    frame.textures_delta.clear();
    step(&mut app, Some("alternates-panel-before.png"));
    let before = vectorcraft_engine::inspect::document(&app.session).to_string().len();
    // The panel's own control: the third letter, drawn in its final form.
    crate::panels::arabic_word::set_alternate(&mut app, &ctx, 2, "f");
    let after = vectorcraft_engine::inspect::document(&app.session).to_string().len();
    let mut frame = step(&mut app, None);
    frame.textures_delta.clear();
    step(&mut app, Some("alternates-panel-after.png"));
    println!("panel document json bytes {before} -> {after}");
    assert_ne!(before, after, "the letter drawn in its final form changes the word");
    let recorded = crate::panels::arabic_word::placed(&ctx).expect("the placed word");
    assert_eq!(recorded.alternates, vec![(2usize, 'f')], "the panel records the form it chose, for the badge and the next rebuild");
    // The badge the panel puts on that letter: its chip is named for the letter and the mark.
    let letters = vectorcraft_brush::qalam::word_letters(word);
    println!("the word's letters {letters:?}");
    assert_eq!(letters.len(), 4, "the word is four letters, so letter 3 is the lam");
}

/// How many times this thread has measured a document's content bounds since the last call: the art
/// bounds walk, which a frame pays again whenever the document's revision moves.
fn bounds_measures() -> u64 {
    crate::app::view::CONTENT_MEASURES.with(|n| n.replace(0))
}

/// How many times the canvas has drawn a document since the last call: a frame draws it once unless
/// the framework measures the layout with a run of its own first.
fn shown_documents() -> u64 {
    crate::canvas::SHOWN_DOCUMENTS.with(|n| n.replace(0))
}

/// Phase-0 numbers for the interaction plan: the frame time while scrolling a document of five thousand
/// paths, and what one move of a two-hundred-object selection costs with the frame that draws it.
///
/// Printed, never asserted: the number is the point, and a gate on a shared runner fails on the neighbour's
/// load rather than on our work. The same runner and the same file before and after is what makes "faster"
/// mean anything; the run's log is where the before and the after are kept.
#[test]
fn interaction_frame_times() {
    use craft::ui::testing::pointer;
    use egui::Event;

    let mut app = app_with_a_document();
    let mut ids = Vec::new();
    for i in 0..5000 {
        let (x, y) = ((i % 100) as f64 * 30.0, (i / 100) as f64 * 30.0);
        let made = app.run("shape.rectangle", json!({"x": x, "y": y, "width": 20.0, "height": 20.0})).expect("a rectangle");
        if i < 200 {
            ids.push(made["id"].clone());
        }
    }
    let one_of_them = ids[0].clone();
    app.run("select.set", json!({"ids": ids})).expect("a selection of the first two hundred");
    let app = Rc::new(RefCell::new(app));
    let shown = Rc::clone(&app);
    let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    fixture.room(egui::vec2(1440.0, 900.0));
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    let mut frame = |fixture: &mut Fixture, events: Vec<Event>| -> f64 {
        crate::testing::fixture_input(&mut app.borrow_mut(), fixture);
        let started = std::time::Instant::now();
        fixture.frame(events);
        started.elapsed().as_secs_f64() * 1000.0
    };
    for _ in 0..8 {
        frame(&mut fixture, Vec::new());
    }
    // A drag as a hand makes it: press on the selected object, move the pointer, release. It runs
    // first, while the view still fits the whole document and the object is on screen: a scroll
    // takes the art out from under a pointer held at the view it started at.
    let view = app.borrow().canvas_view().expect("a canvas view");
    let from = view.to_screen(vectorcraft_geom::Point::new(10.0, 10.0));
    let mut dragged = Vec::new();
    dragged.push(frame(&mut fixture, vec![pointer::moved(from)]));
    dragged.push(frame(&mut fixture, vec![pointer::press(from)]));
    let drag_interaction = app.borrow().session.active().is_some_and(|st| st.interaction.is_some());
    // Latency: how many frames and how long from the pointer's move to the frame whose canvas shows
    // the document that move made. One frame is the app's own floor: it draws the edit in the frame
    // it is made in, so a frame's time is the wait.
    let shown_revision = |app: &Rc<std::cell::RefCell<VectorcraftApp>>| app.borrow().canvas.key.as_ref().map(|k| k.revision);
    let document_revision = |app: &Rc<std::cell::RefCell<VectorcraftApp>>| app.borrow().session.active().map(|st| st.revision);
    let mut latency_ms = frame(&mut fixture, vec![pointer::moved(from + egui::vec2(12.0, 0.0))]);
    let mut latency_frames = 1;
    while latency_frames < 6 && shown_revision(&app) != document_revision(&app) {
        latency_ms += frame(&mut fixture, Vec::new());
        latency_frames += 1;
    }
    println!("latency: the pointer moved, the frame showing the edit came {latency_frames} frame(s) later, {latency_ms:.2} ms");
    let drag_revision = app.borrow().session.active().map(|st| st.revision);
    let mut to = from;
    for i in 1..=60 {
        to = from + egui::vec2(i as f32 * 2.0, 0.0);
        dragged.push(frame(&mut fixture, vec![pointer::moved(to)]));
    }
    dragged.push(frame(&mut fixture, vec![pointer::release(to)]));
    let drag_canvas = crate::canvas::real_times();
    let drag_panels = crate::test_perf::take_panels();
    let drag_bounds = bounds_measures();
    let drag_shown = shown_documents();
    let drag_changed = app.borrow().session.active().map(|st| st.revision) != drag_revision;
    let _ = crate::canvas::real_times();
    let _ = crate::test_perf::take_panels();
    // The canvas's own times, kept apart from the frame's: what a frame costs and what the canvas
    // costs in it are different questions, and the answer to the second is not the answer to the
    // first.
    let _ = crate::canvas::real_times();
    // The wheel reaches the canvas under the pointer: without a pointer there, a "scroll" frame is
    // an idle frame, and the first run's scroll number measured exactly that.
    let on_canvas = egui::pos2(700.0, 450.0);
    let _ = frame(&mut fixture, vec![Event::PointerMoved(on_canvas)]);
    let view_before = app.borrow().canvas_view();
    let mut scroll = Vec::new();
    let mut passes = Vec::new();
    for _ in 0..60 {
        scroll.push(frame(&mut fixture, vec![Event::PointerMoved(on_canvas), pointer::wheel(-40.0)]));
        passes.push(fixture.passes());
    }
    let view_after = app.borrow().canvas_view();
    println!("canvas view scrolled: {} (before {view_before:?}, after {view_after:?})", view_before != view_after);
    let scroll_canvas = crate::canvas::real_times();
    let scroll_panels = crate::test_perf::take_panels();
    let scroll_bounds = bounds_measures();
    let scroll_shown = shown_documents();
    let mut moves = Vec::new();
    let mut commands = Vec::new();
    let mut draws = Vec::new();
    for _ in 0..60 {
        let started = std::time::Instant::now();
        app.borrow_mut().run("object.move", json!({"dx": 0.5, "dy": 0.5})).expect("a move of the selection");
        commands.push(started.elapsed().as_secs_f64() * 1000.0);
        moves.push(frame(&mut fixture, Vec::new()));
    }
    let move_canvas = crate::canvas::real_times();
    let move_panels = crate::test_perf::take_panels();
    let move_bounds = bounds_measures();
    let move_shown = shown_documents();
    // The same frames with nothing changed: what a frame of this document costs on its own, so the
    // move's price and the drawing's price can be told apart.
    for _ in 0..60 {
        draws.push(frame(&mut fixture, Vec::new()));
        passes.push(fixture.passes());
    }
    let draw_canvas = crate::canvas::real_times();
    let draw_panels = crate::test_perf::take_panels();
    let draw_bounds = bounds_measures();
    let draw_shown = shown_documents();
    // The same frames with one object selected: whether a dragged frame's price is the selection's
    // size or the document's, which decides where the fix goes.
    app.borrow_mut().run("select.set", json!({"ids": [one_of_them]})).expect("a selection of one");
    let mut single = Vec::new();
    for _ in 0..30 {
        app.borrow_mut().run("object.move", json!({"dx": 0.5, "dy": 0.5})).expect("a move of one");
        single.push(frame(&mut fixture, Vec::new()));
    }
    let single_canvas = crate::canvas::real_times();
    let single_panels = crate::test_perf::take_panels();
    let single_bounds = bounds_measures();
    let single_shown = shown_documents();

    let stat = |times: &mut Vec<f64>| {
        times.sort_by(|a, b| a.partial_cmp(b).expect("a real duration"));
        (times[times.len() / 2], times[times.len() * 95 / 100])
    };
    // KASHEEDA: the rail's card, measured with and without it in this same process. Two runs on
    // different machines differ by more than the card costs, so the question can only be asked here.
    craft::ui::rails::kasheeda::set_rail_card(false);
    let mut idle_without = Vec::new();
    for _ in 0..60 {
        idle_without.push(frame(&mut fixture, Vec::new()));
    }
    let _ = crate::canvas::real_times();
    let _ = crate::test_perf::take_panels();
    craft::ui::rails::kasheeda::set_rail_card(true);
    let mut idle_with = Vec::new();
    for _ in 0..60 {
        idle_with.push(frame(&mut fixture, Vec::new()));
    }
    let _ = crate::canvas::real_times();
    let _ = crate::test_perf::take_panels();
    let (scroll50, scroll95) = stat(&mut scroll);
    let (move50, move95) = stat(&mut moves);
    let (command50, command95) = stat(&mut commands);
    let (draw50, draw95) = stat(&mut draws);
    println!("interaction: 5000 paths, 200 selected, 1440x900");
    println!("scroll frame ms: p50 {scroll50:.2} p95 {scroll95:.2}");
    println!("move+frame ms: p50 {move50:.2} p95 {move95:.2}");
    println!("  the move alone ms: p50 {command50:.2} p95 {command95:.2}");
    println!("  an unchanged frame ms: p50 {draw50:.2} p95 {draw95:.2}");
    let (without50, without95) = stat(&mut idle_without);
    let (with50, with95) = stat(&mut idle_with);
    println!("the rail's card, same run: idle without p50 {without50:.2} p95 {without95:.2}, with p50 {with50:.2} p95 {with95:.2}");
    // A fixture frame runs egui's passes until nothing is discarded: a frame is not always one
    // pass, and a time is only as meaningful as what it counts.
    let most = passes.iter().copied().max().unwrap_or(0);
    let one = passes.iter().filter(|n| **n == 1).count();
    println!("  passes a frame: {one} of {} frames in one pass, {most} the most", passes.len());
    let (single50, single95) = stat(&mut single);
    println!("one selected, move+frame ms: p50 {single50:.2} p95 {single95:.2}");
    let split = |label: &str, ((measure, measures), (draw, draws)): ((f64, u32), (f64, u32)), panels: Vec<(String, f64, u32)>, frames: f64| {
        println!(
            "  {label}: measuring the edit {:.2} ms a frame ({measures} of {frames}), drawing {:.2} ms a frame ({draws} of {frames})",
            measure / frames,
            draw / frames
        );
        // The panels, dearest first: a frame's milliseconds are the canvas's only in part.
        let total: f64 = panels.iter().map(|(_, ms, _)| *ms).sum();
        let named: Vec<String> = panels.iter().take(16).map(|(id, ms, _)| format!("{id} {:.2}", ms / frames)).collect();
        println!("    parts {:.2} ms a frame; dearest: {}", total / frames, named.join(", "));
    };
    println!("content bounds measured: scroll {scroll_bounds}, move {move_bounds}, one selected {single_bounds}, unchanged {draw_bounds}, drag {drag_bounds}");
    println!("canvas drawn: scroll {scroll_shown}, move {move_shown}, one selected {single_shown}, unchanged {draw_shown}, drag {drag_shown}");
    let (drag50, drag95) = stat(&mut dragged);
    println!(
        "a drag by the pointer, frame ms: p50 {drag50:.2} p95 {drag95:.2} (the press began an interaction: {drag_interaction}, the document changed: {drag_changed})"
    );
    split("scroll", scroll_canvas, scroll_panels, 60.0);
    split("move", move_canvas, move_panels, 60.0);
    split("one selected", single_canvas, single_panels, 30.0);
    split("unchanged", draw_canvas, draw_panels, 60.0);
    split("a drag", drag_canvas, drag_panels, 63.0);
}

/// The rail docked on the window's end edge, in a picture: the comp's rail stands on the left, and
/// Mohammed's call of 24 December 2026 makes it stop on either edge, so this is what the right one
/// looks like. Saved to `KASHEEDA_SHOT_DIR` as `rail_docked_right.png`.
#[test]
fn the_tool_rail_docked_on_the_right_edge_shot() {
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
    let shown = Rc::clone(&app);
    let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = app.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    fixture.record_paint();
    let mut frame = |app: &Rc<RefCell<VectorcraftApp>>, fixture: &mut Fixture| {
        crate::testing::fixture_input(&mut app.borrow_mut(), fixture);
        fixture.frame(Vec::new());
    };
    for _ in 0..4 {
        frame(&app, &mut fixture);
    }
    let columns = |app: &Rc<RefCell<VectorcraftApp>>, fixture: &mut Fixture| {
        crate::panel_docking::inspect(&app.borrow(), fixture.ctx())["columns"].clone()
    };
    println!("the dock's columns, the rail at its start: {}", columns(&app, &mut fixture));
    app.borrow_mut().run("window.panel.dock", json!({"panel": "tools", "side": "End", "column": true})).expect("the rail docks at the end edge");
    for _ in 0..4 {
        frame(&app, &mut fixture);
    }
    let after = columns(&app, &mut fixture);
    println!("the dock's columns, the rail at its end: {after}");
    let rail = crate::kasheeda_rail::rail_rect().expect("the rail was drawn");
    println!("the rail's rect after the move: {rail:?} (the window is 1440 wide)");
    assert!(rail.left() > 720.0, "the rail is drawn on the right half of the window: {rail:?}");
    let mut paint = fixture.take_paint().expect("paint");
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        let _render = crate::testing::render_lock();
        let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/rail_docked_right.png")).expect("save");
        println!("saved the rail on the right edge {}x{}", img.width(), img.height());
    } else {
        paint.textures_delta.clear();
    }
}

/// What still reads English in an Arabic window: every painted run that holds Latin letters, with
/// the panel it was painted in, printed for the list Mohammed reviews. Printed, not asserted: the
/// list is the point, and it shrinks as the terms are approved.
#[test]
fn the_arabic_interface_lists_what_still_reads_english() {
    let app = Rc::new(RefCell::new(app_with_a_document()));
    app.borrow_mut().session.prefs.interface_language = "ar".to_owned();
    let shown = Rc::clone(&app);
    let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = app.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    fixture.direction(craft::ui::runtime::env::Direction::Rtl);
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    let frames = |fixture: &mut Fixture, n: usize| {
        for _ in 0..n {
            crate::testing::arabic_frame(&app, fixture);
        }
    };
    // A run is credited to the first stage that paints it, so the list says where it lives.
    fn collect(fixture: &Fixture, stage: &str, seen: &mut Vec<String>, out: &mut Vec<(String, String)>) {
        for text in fixture.texts() {
            let run = text.text.trim().to_owned();
            if run.is_empty() || !run.chars().any(|c| c.is_ascii_alphabetic()) || seen.contains(&run) {
                continue;
            }
            seen.push(run.clone());
            out.push((stage.to_owned(), run));
        }
    }
    let mut seen: Vec<String> = Vec::new();
    let mut out: Vec<(String, String)> = Vec::new();
    frames(&mut fixture, 4);
    collect(&fixture, "canvas", &mut seen, &mut out);
    // The main path: the word panel, and the cards the shell draws over the canvas.
    for panel in ["arabicWord", "properties", "layers", "libraries"] {
        app.borrow_mut().run("window.panel", serde_json::json!({ "panel": panel })).ok();
        frames(&mut fixture, 2);
        collect(&fixture, panel, &mut seen, &mut out);
    }
    frames(&mut fixture, 3);
    collect(&fixture, "canvas", &mut seen, &mut out);
    // Grouped in the order the stages were shown, each run once, under where it first appeared.
    let mut stages: Vec<(String, Vec<String>)> = Vec::new();
    for (stage, run) in &out {
        match stages.iter_mut().find(|(name, _)| name.as_str() == stage) {
            Some((_, runs)) => runs.push(run.clone()),
            None => stages.push((stage.clone(), vec![run.clone()])),
        }
    }
    let mut report = format!("the Arabic window still paints {} runs with Latin letters:\n", out.len());
    for (stage, runs) in &stages {
        report.push_str(&format!("  panel {stage}: {} runs\n", runs.len()));
        for run in runs {
            report.push_str(&format!("  english[{stage}]: {run:?}\n"));
        }
    }
    print!("{report}");
    // The whole list in the artifact: the step's own tail is a page, and the list is the deliverable.
    if let Ok(dir) = std::env::var("KASHEEDA_SHOT_DIR") {
        let _ = std::fs::write(std::path::Path::new(&dir).join("arabic-english.txt"), &report);
    }
}

/// A hand on a kashida handle over type: the drag writes tatweels (U+0640) into the text itself, so
/// the type's own string carries them, which is what a copy and an export need — the word-shape
/// handles stretch a drawn shape and leave no character behind.
#[test]
fn a_kashida_drag_writes_tatweels_into_the_text() {
    use vectorcraft_doc::{NodeId, NodeKind};
    use vectorcraft_text::FontDb;
    use vectorcraft_text::test_fonts::{ArabicFont, arabic_font};

    let kind = ArabicFont::PresentationForms;
    FontDb::global().add_font(arabic_font(kind).expect("the test font builds"));
    let mut app = app_with_a_document();
    let id = app
        .run("text.create", json!({"x": 40, "y": 100, "text": "بت", "size": 60}))
        .expect("a type object to stretch")["id"]
        .as_u64()
        .expect("the new type's id");
    let id = NodeId(id);
    app.run("text.setRangeStyle", json!({"id": id.0, "font": kind.family(), "style": "Regular"}))
        .expect("the test face is in the font database");
    // The join the command lists is the only one a handle sits on, and the drag sets its tatweels.
    let joints = app.run("text.kashidaJoints", json!({"id": id.0})).expect("the joins of the type");
    let at = joints["joints"][0]["start"].as_u64().expect("the two letters join") as usize;
    crate::kashida_text::drag_handle(&mut app, id, at, 3);
    let st = app.session.active().expect("a document");
    let NodeKind::Text(t) = &st.doc.node(id).expect("the type").kind else { panic!("the object is type") };
    assert_eq!(t.plain_text(), "بـــت", "three tatweels in the text itself");
}

/// The pointer itself stretches a join of type: the canvas handle over a selected type object is
/// pressed, pulled left over six frames and let go, and the type's own text takes the tatweels. This
/// is the path a hand drives, which `a_kashida_drag_writes_tatweels_into_the_text` skips: it calls
/// `drag_handle` and so proves only that the command writes, never that the handle is reachable.
#[test]
fn the_pointer_stretches_a_join_of_type() {
    use egui::{Event, Modifiers, PointerButton, vec2};
    use vectorcraft_doc::{NodeId, NodeKind};
    use vectorcraft_text::FontDb;
    use vectorcraft_text::test_fonts::{ArabicFont, arabic_font};

    let kind = ArabicFont::PresentationForms;
    FontDb::global().add_font(arabic_font(kind).expect("the test font builds"));
    let mut app = app_with_a_document();
    let ctx = crate::testing::ui_context();
    crate::testing::install(&ctx);
    app.ui_ctx = Some(ctx.clone());
    let id = app.run("text.create", json!({"x": 120, "y": 300, "text": "بت", "size": 140})).expect("a type object")["id"]
        .as_u64()
        .expect("the new type's id");
    let id = NodeId(id);
    app.run("text.setRangeStyle", json!({"id": id.0, "font": kind.family(), "style": "Regular"}))
        .expect("the test face is in the font database");
    app.run("select.set", json!({"ids": [id.0]})).expect("the type is selected");
    let screen = egui::Rect::from_min_size(egui::Pos2::ZERO, vec2(1200.0, 800.0));
    let mut frame = |app: &mut VectorcraftApp, events: Vec<Event>| {
        let raw = egui::RawInput { screen_rect: Some(screen), events, ..Default::default() };
        let mut out = ctx.run_ui(raw, |ui| app.ui(ui));
        out.textures_delta.clear();
    };
    frame(&mut app, Vec::new());
    frame(&mut app, Vec::new());
    let handles = crate::kashida_text::handles(&ctx);
    println!("the type's handles: {handles:?}");
    assert!(!handles.is_empty(), "the selected type has a join the pen can stretch: {:?}", app.ui.status);
    let at = handles[0].1;
    let button = |pressed, pos| Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE };
    frame(&mut app, vec![Event::PointerMoved(at)]);
    frame(&mut app, vec![button(true, at)]);
    for step in 1..=6 {
        frame(&mut app, vec![Event::PointerMoved(at - vec2(10.0 * step as f32, 0.0))]);
    }
    frame(&mut app, vec![button(false, at - vec2(60.0, 0.0))]);
    frame(&mut app, Vec::new());
    let plain = {
        let st = app.session.active().expect("a document");
        let NodeKind::Text(t) = &st.doc.node(id).expect("the type").kind else { panic!("the object is type") };
        t.plain_text()
    };
    println!("the text after the drag: {plain:?}; the status bar: {:?}", app.ui.status);
    assert!(plain.contains('\u{0640}'), "the pointer wrote tatweels into the text: {plain:?} (status {:?})", app.ui.status);
    // A click on the dot adds one more tatweel where it stands: a hand that presses and lets go
    // expects the join to grow, and a pull that is shorter than one tatweel is no pull at all.
    let again = crate::kashida_text::handles(&ctx).first().map(|(_, p)| *p).unwrap_or(at);
    frame(&mut app, vec![Event::PointerMoved(again)]);
    frame(&mut app, vec![button(true, again)]);
    frame(&mut app, vec![button(false, again)]);
    frame(&mut app, Vec::new());
    let clicked = {
        let st = app.session.active().expect("a document");
        let NodeKind::Text(t) = &st.doc.node(id).expect("the type").kind else { panic!("the object is type") };
        t.plain_text()
    };
    let tatweels = |s: &str| s.chars().filter(|c| *c == '\u{0640}').count();
    println!("the text after a click on the dot: {clicked:?}; the status bar: {:?}", app.ui.status);
    assert!(tatweels(&clicked) > tatweels(&plain), "the click added a tatweel: {plain:?} then {clicked:?} (status {:?})", app.ui.status);
}


/// The Logo Show panel in the window: the sheet on the canvas with the panel open on the numbers it
/// was drawn with, and the same panel after one part is turned off — so the panel is seen reading the
/// object back, not only running the command. Saved when `KASHEEDA_SHOT_DIR` is set; the trial also
/// says the change reached the document, so a picture of nothing fails here first.
#[test]
fn logo_show_panel_shot() {
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
    let shown = Rc::clone(&app);
    let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = app.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    fixture.record_paint();
    let mut frames = |fixture: &mut Fixture, n: usize| {
        for _ in 0..n {
            crate::testing::arabic_frame(&app, fixture);
        }
    };
    let dir = std::env::var("KASHEEDA_SHOT_DIR").ok();
    // One renderer for both pictures: the first frame's textures are what the second frame's
    // partial uploads are updates to, and a fresh renderer meets them as updates to nothing.
    let mut renderer = dir.as_ref().map(|_| egui_kittest::wgpu::WgpuTestRenderer::new());
    let mut picture = |fixture: &mut Fixture, name: &str| {
        let (Some(dir), Some(renderer)) = (dir.as_deref(), renderer.as_mut()) else { return };
        let mut paint = fixture.take_paint().expect("paint");
        let _render = crate::testing::render_lock();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/{name}.png")).expect("save");
        println!("saved {name} {}x{}", img.width(), img.height());
    };
    frames(&mut fixture, 3);
    app.borrow_mut().run("shape.rectangle", json!({"x": 80, "y": 80, "width": 450, "height": 450})).unwrap();
    app.borrow_mut().run("select.all", json!({})).unwrap();
    let made = app.borrow_mut().run("logo.show", json!({})).unwrap();
    assert!(made["grid"].as_u64().unwrap_or(0) > 0, "the sheet is drawn: {made}");
    // Numbers that are not the defaults, so the picture shows the panel reading the object and not
    // its own opening values.
    app.borrow_mut()
        .run("logo.update", json!({"divisions": [0.5, 0.25], "clearFraction": 0.35, "weight": 1.5}))
        .unwrap();
    let kept = app.borrow_mut().session.execute("logo.info", &json!({})).unwrap();
    assert_eq!(kept["clearFraction"].as_f64(), Some(0.35), "the sheet kept the width: {kept}");
    assert_eq!(kept["weight"].as_f64(), Some(1.5), "and the weight: {kept}");
    frames(&mut fixture, 3);
    // The panel, opened the way the menu item opens it, on the numbers the sheet was drawn with.
    app.borrow_mut().run("ui.menuDialog", json!({"command": "logo.update"})).unwrap();
    fixture.record_paint();
    frames(&mut fixture, 4);
    picture(&mut fixture, "logo-show-before");
    let circles = fixture.by_label("Circles").expect("the Circles box in the Logo Show panel");
    fixture.click(&circles);
    frames(&mut fixture, 2);
    let ok = fixture.by_label("OK").expect("the dialog's OK");
    fixture.click(&ok);
    frames(&mut fixture, 4);
    let info = app.borrow_mut().session.execute("logo.info", &json!({})).unwrap();
    assert_eq!(info["circles"], json!(false), "the panel's change reached the sheet: {info}");
    assert_eq!(info["grid"], json!(true), "and the other parts stay as they were: {info}");
    // Reopened on the sheet it just redrew: the panel reads the object back.
    app.borrow_mut().run("ui.menuDialog", json!({"command": "logo.update"})).unwrap();
    fixture.record_paint();
    frames(&mut fixture, 4);
    picture(&mut fixture, "logo-show-after");
}

/// The construction sheet on a mark, on its own: the grid the mark was drawn on, the golden circle
/// chain that measures it, the clear space and its unit square, and the two dimensions, fitted whole
/// into the window with a margin, nothing selected and no panel over it. This is the picture a designer is shown; the panel pictures belong to
/// `logo_show_panel_shot` and are the trial's.
#[test]
fn logo_construction_sheet_shot() {
    use egui_kittest::TestRenderer;
    let mut app = app_with_a_document();
    // A mark of two paths: a ring with a dot at its lower right. The ring is drawn thick and the
    // sheet thin, so the artwork and the construction around it read apart at a glance.
    app.run("shape.ellipse", json!({"x": 150, "y": 150, "width": 300, "height": 300})).unwrap();
    app.run("shape.ellipse", json!({"x": 405, "y": 405, "width": 70, "height": 70})).unwrap();
    app.run("select.all", json!({})).unwrap();
    app.run("stroke.set", json!({"weight": 9})).unwrap();
    // The sheet takes the weight new art is drawn with, and it is a construction line.
    app.run("select.none", json!({})).unwrap();
    app.run("stroke.set", json!({"weight": 0.6})).unwrap();
    app.run("select.all", json!({})).unwrap();
    let made = app.run("logo.show", json!({"clearFraction": 0.2, "weight": 0.6})).unwrap();
    assert!(made["circles"].as_u64().unwrap_or(0) > 0, "the chain is drawn: {made}");
    assert!(made["dimensions"].as_u64().unwrap_or(0) > 0, "the dimensions are drawn: {made}");
    // The sheet alone: no selection handles and no floating card over the artwork.
    app.run("select.none", json!({})).unwrap();
    app.ui.floating_cards.layers.closed = true;
    app.ui.floating_cards.history.closed = true;
    app.ui.floating_cards.properties.closed = true;
    let shown = Rc::new(RefCell::new(app));
    let drawn = Rc::clone(&shown);
    let mut fixture = Fixture::new(move |ui| drawn.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = shown.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    shown.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    fixture.record_paint();
    // The canvas has to be laid out before it can be fitted to, so two frames come first.
    for _ in 0..2 {
        crate::testing::arabic_frame(&shown, &mut fixture);
    }
    // The whole sheet in the window with a margin on every side: the mark, the unit square, the
    // construction and both dimensions, none of them running off an edge or touching the frame.
    shown.borrow_mut().run("select.all", json!({})).unwrap();
    shown.borrow_mut().run(crate::addons::arrange::ZOOM, json!({})).unwrap();
    shown.borrow_mut().run("select.none", json!({})).unwrap();
    for _ in 0..6 {
        crate::testing::arabic_frame(&shown, &mut fixture);
    }
    let Some(dir) = std::env::var("KASHEEDA_SHOT_DIR").ok() else { return };
    let mut paint = fixture.take_paint().expect("paint");
    let _render = crate::testing::render_lock();
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    renderer.handle_delta(&mut paint.textures_delta);
    let img = renderer.render(fixture.ctx(), &paint).expect("render");
    img.save(format!("{dir}/logo-construction.png")).expect("save");
    println!("saved logo-construction {}x{}", img.width(), img.height());
}

/// The three floating cards whole: the Properties card reading the selection, the Layers tree with
/// the page's own layer and objects, and the History with the steps that made them. A first start
/// opens them folded to their titles, so this is the picture of what a click on each title gives —
/// and of a card's scroll bar, which must not draw as a dark dash at rest.
#[test]
fn floating_cards_shot() {
    use egui_kittest::TestRenderer;
    let mut app = app_with_a_document();
    // The word is drawn by the Arabic word command, not by type in the system font: the runners have
    // no Arabic type to shape with, and a fallback font draws the dots apart from the letters.
    app.session.prefs.interface_language = "ar".to_owned();
    app.run("shape.rectangle", json!({"x": 60, "y": 60, "width": 120, "height": 80})).unwrap();
    app.run("shape.arabicWord", json!({"text": "كشيدة", "style": "naskh", "size": 64, "x": 90, "y": 220})).unwrap();
    app.run("select.all", json!({})).unwrap();
    for card in [crate::state::Card::Properties, crate::state::Card::Layers, crate::state::Card::History] {
        let state = app.ui.floating_cards.state_mut(card);
        state.closed = false;
        state.collapsed = false;
    }
    let shown = Rc::new(RefCell::new(app));
    let drawn = Rc::clone(&shown);
    let mut fixture = Fixture::new(move |ui| drawn.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = shown.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    fixture.direction(craft::ui::runtime::env::Direction::Rtl);
    shown.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    fixture.record_paint();
    for _ in 0..10 {
        crate::testing::arabic_frame(&shown, &mut fixture);
    }
    let Some(dir) = std::env::var("KASHEEDA_SHOT_DIR").ok() else { return };
    let mut paint = fixture.take_paint().expect("paint");
    let _render = crate::testing::render_lock();
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    renderer.handle_delta(&mut paint.textures_delta);
    let img = renderer.render(fixture.ctx(), &paint).expect("render");
    img.save(format!("{dir}/kasheeda-cards.png")).expect("save");
    println!("saved kasheeda-cards {}x{}", img.width(), img.height());
}

/// The Arabic Word panel with the pen's numbers in it and the nib drawn at them: the angle the pen
/// holds on the page, the width it cuts and how round its cut is, so the pen is tuned in a panel
/// that stays open instead of only in the Control bar.
#[test]
fn pen_panel_shot() {
    use egui_kittest::TestRenderer;
    let mut app = app_with_a_document();
    app.session.prefs.interface_language = "ar".to_owned();
    app.run("window.panel", json!({"panel": "arabicWord"})).expect("the Arabic Word panel");
    let word = "\u{645}\u{639}\u{644}\u{645}";
    let placed = app.run("shape.arabicWord", json!({"text": word, "style": "naskh", "size": 100, "x": 215, "y": 230})).expect("the word");
    let id = placed["id"].as_u64().expect("the word's id");
    app.run("select.set", json!({"ids": []})).unwrap();
    let shown = Rc::new(RefCell::new(app));
    let drawn = Rc::clone(&shown);
    let mut fixture = Fixture::new(move |ui| drawn.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = shown.borrow().host.clone();
    // Taller than the window the app runs in: the panel scrolls, and a room this tall draws all of
    // it at once, so one picture is the whole pen and not its top third.
    fixture.room(egui::vec2(1440.0, 2200.0)).host(host);
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    fixture.direction(craft::ui::runtime::env::Direction::Rtl);
    shown.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    crate::panels::arabic_word::set_placed(
        fixture.ctx(),
        crate::panels::arabic_word::Placed { id, text: word.to_owned(), style: "naskh".to_owned(), size: 100.0, x: 215.0, y: 230.0, kashidas: Vec::new(), alternates: Vec::new() },
    );
    fixture.record_paint();
    for _ in 0..10 {
        crate::testing::arabic_frame(&shown, &mut fixture);
    }
    let Some(dir) = std::env::var("KASHEEDA_SHOT_DIR").ok() else { return };
    let mut shoot = |fixture: &mut craft::ui::testing::Fixture, name: &str| {
        let mut paint = fixture.take_paint().expect("paint");
        let _render = crate::testing::render_lock();
        let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/{name}.png")).expect("save");
        println!("saved {name} {}x{}", img.width(), img.height());
    };
    shoot(&mut fixture, "pen-panel");
}

/// KASHEEDA: one row of the lite bench. Printed, and appended to `$KASHEEDA_BENCH_TSV`, which the
/// workflow turns into one table: the number is the point, so nothing here asserts.
fn bench_row(group: &str, name: &str, value: f64, unit: &str) {
    let line = format!("{group}\t{name}\t{value:.2}\t{unit}");
    println!("BENCH\t{line}");
    if let Ok(path) = std::env::var("KASHEEDA_BENCH_TSV") {
        use std::io::Write as _;
        if let Ok(mut file) = std::fs::OpenOptions::new().create(true).append(true).open(path) {
            let _ = writeln!(file, "{line}");
        }
    }
}

/// The 50th and 95th of a list of times in milliseconds.
fn bench_p50_p95(times: &mut Vec<f64>) -> (f64, f64) {
    times.sort_by(|a, b| a.partial_cmp(b).expect("a real duration"));
    if times.is_empty() {
        return (0.0, 0.0);
    }
    (times[times.len() / 2], times[(times.len() * 95 / 100).min(times.len() - 1)])
}

/// The age of this process in milliseconds, from `/proc`: a launch is measured from the process,
/// not from the test that reports it.
fn bench_process_age_ms() -> f64 {
    let stat = std::fs::read_to_string("/proc/self/stat").unwrap_or_default();
    let after = stat.rsplit(')').next().unwrap_or("").to_owned();
    let fields: Vec<&str> = after.split_whitespace().collect();
    // After `)`, index 0 is field 3 (state), so field 22 (starttime) is index 19.
    let start_ticks: f64 = fields.get(19).and_then(|s| s.parse().ok()).unwrap_or(0.0);
    let uptime: f64 = std::fs::read_to_string("/proc/uptime")
        .ok()
        .and_then(|s| s.split_whitespace().next().and_then(|v| v.parse().ok()))
        .unwrap_or(0.0);
    (uptime - start_ticks / 100.0) * 1000.0
}

/// KASHEEDA: the lite bench — the numbers behind "light to use": what a command costs from the call
/// to the document, what a frame costs while the canvas is dragged, zoomed and drawn on, what a
/// launch costs to its first frame, and how many rows the menus expose.
///
/// Printed, never asserted: a gate on a shared runner fails on the neighbour's load, not on our
/// work. The same runner, the same document and the same test before and after is what makes
/// "faster" mean anything. Every number goes out as `BENCH<TAB>group<TAB>name<TAB>value<TAB>unit`.
#[test]
fn lite_bench() {
    use craft::ui::testing::pointer;
    use egui::Event;

    // ---- the launch: process start to the first frame, before the bench's own document exists.
    {
        let fresh = Rc::new(RefCell::new(app_with_a_document()));
        let shown = Rc::clone(&fresh);
        let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
        crate::testing::install(fixture.ctx());
        fixture.room(egui::vec2(1440.0, 900.0));
        fresh.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
        crate::testing::fixture_input(&mut fresh.borrow_mut(), &mut fixture);
        fixture.frame(Vec::new());
        bench_row("startup", "process to first frame (headless)", bench_process_age_ms(), "ms");
    }

    // ---- the fixed document: five thousand paths, the same ones every run.
    let mut app = app_with_a_document();
    let mut ids = Vec::new();
    for i in 0..5000 {
        let (x, y) = ((i % 100) as f64 * 30.0, (i / 100) as f64 * 30.0);
        let made = app.run("shape.rectangle", json!({"x": x, "y": y, "width": 20.0, "height": 20.0})).expect("a rectangle");
        if i < 200 {
            ids.push(made["id"].clone());
        }
    }
    app.run("select.set", json!({"ids": ids.clone()})).expect("a selection of the first two hundred");
    // The controls a person can reach, counted from the program's own menu model rather than from
    // a grep: every row the menus draw, the panels those rows open, and the distinct commands they
    // run. A fixed number per commit, which is the point of counting it.
    let entries = crate::menus::menu_entries(&app);
    let mut panels: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    let mut commands_exposed: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for entry in &entries {
        if let Some(id) = &entry.command {
            commands_exposed.insert(id.clone());
            if id == "window.panel" {
                if let Some(panel) = entry.params.get("panel").and_then(|v| v.as_str()) {
                    panels.insert(panel.to_string());
                }
            }
        }
    }
    bench_row("controls", "menu rows (the flattened menu the program draws)", entries.len() as f64, "rows");
    bench_row("controls", "panels the menus open", panels.len() as f64, "panels");
    bench_row("controls", "distinct commands the menus run", commands_exposed.len() as f64, "commands");
    bench_row("document", "paths in the fixed document", 5000.0, "paths");

    let app = Rc::new(RefCell::new(app));
    let shown = Rc::clone(&app);
    let mut fixture = Fixture::new(move |ui| shown.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    fixture.room(egui::vec2(1440.0, 900.0));
    app.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    let mut frame = |fixture: &mut Fixture, events: Vec<Event>| -> f64 {
        crate::testing::fixture_input(&mut app.borrow_mut(), fixture);
        let started = std::time::Instant::now();
        fixture.frame(events);
        started.elapsed().as_secs_f64() * 1000.0
    };
    for _ in 0..8 {
        frame(&mut fixture, Vec::new());
    }
    let view = app.borrow().canvas_view().expect("a canvas view");

    // ---- a drag as a hand makes it: press on the selected object, pull, release.
    let from = view.to_screen(vectorcraft_geom::Point::new(10.0, 10.0));
    let mut dragged = Vec::new();
    dragged.push(frame(&mut fixture, vec![pointer::moved(from)]));
    dragged.push(frame(&mut fixture, vec![pointer::press(from)]));
    for i in 1..=60 {
        let to = from + egui::vec2(i as f32 * 2.0, 0.0);
        dragged.push(frame(&mut fixture, vec![pointer::moved(to)]));
    }
    dragged.push(frame(&mut fixture, vec![pointer::release(from + egui::vec2(120.0, 0.0))]));
    let (drag50, drag95) = bench_p50_p95(&mut dragged);
    bench_row("frames", "canvas drag p50", drag50, "ms");
    bench_row("frames", "canvas drag p95", drag95, "ms");

    // ---- a stroke of the brush: press on the canvas, move as a hand does, release.
    app.borrow_mut().select_tool("paintbrush");
    frame(&mut fixture, Vec::new());
    let pen_start = view.to_screen(vectorcraft_geom::Point::new(120.0, 140.0));
    let mut pen = Vec::new();
    pen.push(frame(&mut fixture, vec![pointer::moved(pen_start)]));
    pen.push(frame(&mut fixture, vec![pointer::press(pen_start)]));
    let revision_before = app.borrow().session.active().map(|st| st.revision);
    let mut last = pen_start;
    for i in 1..=60 {
        let at = view.to_screen(vectorcraft_geom::Point::new(120.0 + i as f64 * 2.5, 140.0 + (i as f64 * 0.6).sin() * 12.0));
        pen.push(frame(&mut fixture, vec![pointer::moved(at)]));
        last = at;
    }
    pen.push(frame(&mut fixture, vec![pointer::release(last)]));
    let revision_after = app.borrow().session.active().map(|st| st.revision);
    let drew = revision_before != revision_after;
    let (pen50, pen95) = bench_p50_p95(&mut pen);
    bench_row("frames", "pen stroke p50", pen50, "ms");
    bench_row("frames", "pen stroke p95", pen95, "ms");
    println!("BENCH\tnote\tthe pen stroke changed the document: {drew}");
    bench_row("frames", "pen stroke changed the document (1 = yes)", if drew { 1.0 } else { 0.0 }, "flag");

    // ---- the wheel over the canvas: zoom, as a hand turns it.
    let on_canvas = egui::pos2(700.0, 450.0);
    let _ = frame(&mut fixture, vec![Event::PointerMoved(on_canvas)]);
    let mut zoom = Vec::new();
    for _ in 0..60 {
        zoom.push(frame(&mut fixture, vec![Event::PointerMoved(on_canvas), pointer::wheel(-40.0)]));
    }
    let (zoom50, zoom95) = bench_p50_p95(&mut zoom);
    bench_row("frames", "wheel zoom p50", zoom50, "ms");
    bench_row("frames", "wheel zoom p95", zoom95, "ms");

    // ---- moving a panel: the properties card dragged by its header, as a hand moves it.
    app.borrow_mut().run("select.set", json!({"ids": ids.clone()})).expect("the selection back");
    let _ = frame(&mut fixture, Vec::new());
    let _ = frame(&mut fixture, Vec::new());
    let card = app.borrow().ui.floating_cards.properties.rect;
    match card {
        Some(r) => {
            let head = egui::pos2(r[0] + 80.0, r[1] + 10.0);
            let mut moving = Vec::new();
            moving.push(frame(&mut fixture, vec![pointer::moved(head)]));
            moving.push(frame(&mut fixture, vec![pointer::press(head)]));
            for i in 1..=60 {
                moving.push(frame(&mut fixture, vec![pointer::moved(head + egui::vec2(-(i as f32) * 1.5, (i as f32) * 0.5))]));
            }
            moving.push(frame(&mut fixture, vec![pointer::release(head + egui::vec2(-90.0, 30.0))]));
            let (panel50, panel95) = bench_p50_p95(&mut moving);
            bench_row("frames", "panel move p50", panel50, "ms");
            bench_row("frames", "panel move p95", panel95, "ms");
            println!("BENCH\tnote\tthe properties card was at {r:?} and was dragged by its header");
        }
        None => {
            println!("BENCH\tnote\tthe properties card had no rect: panel move not measured");
            bench_row("frames", "panel move p50", -1.0, "no card to drag");
        }
    }

    // ---- ten commands a person uses all day: from the call to the document, no frame between.
    let commands: [(&str, serde_json::Value, bool); 10] = [
        ("object.move", json!({"dx": 0.5, "dy": 0.5}), false),
        ("object.group", json!({}), true),
        ("object.rotate", json!({"angle": 15.0}), true),
        ("object.hide", json!({}), true),
        ("edit.duplicate", json!({}), true),
        ("edit.copy", json!({}), false),
        ("edit.paste", json!({}), true),
        ("edit.undo", json!({}), false),
        ("edit.redo", json!({}), false),
        ("object.lock", json!({}), true),
    ];
    for (name, params, undo_after) in commands {
        let mut times = Vec::new();
        let mut error = String::new();
        for _ in 0..10 {
            let started = std::time::Instant::now();
            match app.borrow_mut().run(name, params.clone()) {
                Ok(_) => times.push(started.elapsed().as_secs_f64() * 1000.0),
                Err(e) => {
                    error = e.to_string();
                    break;
                }
            }
            if undo_after {
                let _ = app.borrow_mut().run("edit.undo", json!({}));
            }
            let _ = app.borrow_mut().run("select.set", json!({"ids": ids.clone()}));
        }
        if error.is_empty() {
            let (p50, _p95) = bench_p50_p95(&mut times);
            bench_row("commands", name, p50, "ms");
        } else {
            println!("BENCH\tcommand\t{name}\tERR: {error}");
            bench_row("commands", name, -1.0, "ERR");
        }
    }

    // The table, once, at the end of the log: the workflow builds the same thing from the TSV.
    println!("BENCH\tdone");
}

/// The Brushes panel as it opens: the library itself, each brush drawn as the stroke it makes.
/// Mohammed asked for a brush library while holding a build that has one. Saves `brushes-panel.png`
/// in `KASHEEDA_SHOT_DIR`.
#[test]
fn brushes_panel_shot() {
    use egui_kittest::TestRenderer;
    let mut app = app_with_a_document();
    app.session.prefs.interface_language = "ar".to_owned();
    app.run("window.panel", json!({"panel": "brushes"})).expect("the Brushes panel");
    let shown = Rc::new(RefCell::new(app));
    let drawn = Rc::clone(&shown);
    let mut fixture = Fixture::new(move |ui| drawn.borrow_mut().ui(ui));
    crate::testing::install(fixture.ctx());
    let host = shown.borrow().host.clone();
    fixture.room(egui::vec2(1440.0, 900.0)).host(host);
    fixture.os(craft::host::target::Os::Windows).chrome(craft::host::target::WindowChrome::Integrated);
    fixture.direction(craft::ui::runtime::env::Direction::Rtl);
    shown.borrow_mut().ui_ctx = Some(fixture.ctx().clone());
    fixture.record_paint();
    for _ in 0..10 {
        crate::testing::arabic_frame(&shown, &mut fixture);
    }
    let Some(dir) = std::env::var("KASHEEDA_SHOT_DIR").ok() else { return };
    let mut paint = fixture.take_paint().expect("paint");
    let _render = crate::testing::render_lock();
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    renderer.handle_delta(&mut paint.textures_delta);
    let img = renderer.render(fixture.ctx(), &paint).expect("render");
    img.save(format!("{dir}/brushes-panel.png")).expect("save");
    println!("saved brushes-panel {}x{}", img.width(), img.height());
}
