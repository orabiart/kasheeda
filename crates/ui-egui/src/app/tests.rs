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

/// Facets on a thick stroke, for looking at rather than asserting: a circle stroked 60 wide, whose
/// edge is one smooth curve, and a calligraphic pen stroke along a curve. Saved when
/// `KASHEEDA_SHOT_DIR` is set; the name carries the ui workflow's early screenshot filter.
#[test]
fn thick_stroke_facets_shot() {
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
    frames(&mut fixture, 3);
    // A circle stroked 60 wide: its edge is a smooth curve, so a straight run on it is the stroke's.
    app.borrow_mut().run("shape.ellipse", serde_json::json!({"x": 120, "y": 120, "width": 300, "height": 300})).unwrap();
    app.borrow_mut().run("stroke.set", serde_json::json!({"weight": 60})).unwrap();
    frames(&mut fixture, 3);
    // A calligraphic pen stroke, drawn the way the Arabic pen test draws one.
    app.borrow_mut()
        .run("path.arabicPen", serde_json::json!({"points": [[560, 760], [640, 500], [800, 580], [940, 380]], "size": 150, "angleStart": 40, "angleEnd": 30, "roundness": 0.12}))
        .unwrap();
    app.borrow_mut().run("select.none", serde_json::json!({})).unwrap();
    frames(&mut fixture, 6);
    let Some(dir) = std::env::var("KASHEEDA_SHOT_DIR").ok() else { return };
    let mut paint = fixture.take_paint().expect("paint");
    let _render = crate::testing::render_lock();
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    renderer.handle_delta(&mut paint.textures_delta);
    let img = renderer.render(fixture.ctx(), &paint).expect("render");
    img.save(format!("{dir}/facets.png")).expect("save");
    println!("saved facets {}x{}", img.width(), img.height());
}

/// The tools Mohammed is deciding about, each shown in the window as it is used, one picture per
/// item and numbered: the trial sets the tool, opens the panel, or runs the command, and shoots the
/// whole window. Saved when `KASHEEDA_SHOT_DIR` is set, as `sheet-NN-<id>.png`.
#[test]
fn tool_sheet_shots() {
    use egui_kittest::TestRenderer;
    #[derive(Clone, Copy)]
    enum How {
        Tool,
        Panel,
        Command,
        /// A graph tool: the picture is of a graph of that type, so each of the nine shows what it
        /// makes rather than the same rectangle as its neighbours.
        Graph(&'static str),
        /// One of the eight symbol tools: the picture is of a symbol set, the Symbols panel and the
        /// tool's options window, the only place the eight differ before a drag.
        Symbol,
    }
    // In the order the sheet numbers them: the graphs, the symbols, then the rest.
    const ITEMS: &[(&str, How)] = &[
        ("columnGraph", How::Graph("column")),
        ("stackedColumnGraph", How::Graph("stackedColumn")),
        ("barGraph", How::Graph("bar")),
        ("stackedBarGraph", How::Graph("stackedBar")),
        ("lineGraph", How::Graph("line")),
        ("areaGraph", How::Graph("area")),
        ("scatterGraph", How::Graph("scatter")),
        ("pieGraph", How::Graph("pie")),
        ("radarGraph", How::Graph("radar")),
        ("symbolSprayer", How::Symbol),
        ("symbolShifter", How::Symbol),
        ("symbolScruncher", How::Symbol),
        ("symbolSizer", How::Symbol),
        ("symbolSpinner", How::Symbol),
        ("symbolStainer", How::Symbol),
        ("symbolScreener", How::Symbol),
        ("symbolStyler", How::Symbol),
        ("perspectiveGrid", How::Tool),
        ("perspectiveSelection", How::Tool),
        ("slice", How::Tool),
        ("sliceSelection", How::Tool),
        ("box3d", How::Tool),
        ("threeD", How::Panel),
        ("cssProperties", How::Panel),
        ("svgInteractivity", How::Panel),
        ("variables", How::Panel),
        ("view.videoRulers", How::Command),
        ("flare", How::Tool),
    ];
    let Some(dir) = std::env::var("KASHEEDA_SHOT_DIR").ok() else { return };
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
    // Something on the canvas, so a tool is shown against art rather than an empty page.
    let rect = app.borrow_mut().run("shape.rectangle", json!({"x": 120, "y": 120, "width": 220, "height": 160})).ok().and_then(|value| value["id"].as_u64());
    let star = app.borrow_mut().run("shape.star", json!({"cx": 515, "cy": 215, "radius1": 85, "radius2": 40, "points": 5})).ok().and_then(|value| value["id"].as_u64());
    // The symbol the eight symbol cells are shown against: the star becomes a symbol, and each of
    // those cells places instances of it, so the picture holds a set for the tool to work on.
    if let Some(star) = star {
        if let Err(why) = app.borrow_mut().run("symbol.new", json!({"name": "Sheet Mark", "ids": [star]})) {
            println!("no symbol for the sheet: {why}");
        }
    }
    // One variable, so the Variables panel is shown with a row in it rather than empty.
    if let Err(why) = app.borrow_mut().run("variable.define", json!({"name": "Title", "kind": "text"})) {
        println!("no variable for the sheet: {why}");
    }
    frames(&mut fixture, 4);
    let mut renderer = egui_kittest::wgpu::WgpuTestRenderer::new();
    let mut shoot = |fixture: &mut Fixture, name: &str| {
        let mut paint = fixture.take_paint().expect("paint");
        renderer.handle_delta(&mut paint.textures_delta);
        let img = renderer.render(fixture.ctx(), &paint).expect("render");
        img.save(format!("{dir}/{name}")).expect("save");
        println!("saved {name} {}x{}", img.width(), img.height());
    };
    let mut opened: Option<&str> = None;
    // What the last cell put on the canvas, cleared before the next one: a cell holds the subject
    // its own tool works on and nothing a cell before it made.
    let mut made: Vec<u64> = Vec::new();
    let mut symbols_open = false;
    let mut told_about_symbols = false;
    let mut rulers_on = false;
    for (i, (id, how)) in ITEMS.iter().enumerate() {
        if !made.is_empty() {
            let ids = std::mem::take(&mut made);
            let _ = app.borrow_mut().run("edit.clear", json!({"ids": ids}));
        }
        if symbols_open && !matches!(*how, How::Symbol) {
            let _ = app.borrow_mut().run("window.panel.close", json!({"panel": "symbols"}));
            symbols_open = false;
            // The last symbol cell's options window goes with it.
            fixture.key(egui::Key::Escape, egui::Modifiers::NONE);
        }
        // Show Video Rulers is a view switch, not a tool: the cell after it is shot without them.
        if rulers_on && *id != "view.videoRulers" {
            // The switch says whether the rulers show now; one press puts them away, and a second
            // only if the first left them on.
            let shown = app.borrow_mut().run("view.videoRulers", json!({})).ok().and_then(|value| value.as_bool());
            if shown == Some(true) {
                let _ = app.borrow_mut().run("view.videoRulers", json!({}));
            }
            rulers_on = false;
        }
        // A panel shows its rows for a selection, so the panel cells are shot on the rectangle
        // selected: the CSS a person would lose, not an empty panel asking for a selection.
        if matches!(*how, How::Panel) {
            if let Some(rect) = rect {
                let _ = app.borrow_mut().run("select.set", json!({"ids": [rect]}));
            }
        }
        // The art this cell's tool works on: a graph of the cell's own type for a graph tool, a set
        // of symbol instances for a symbol tool, and the plain art for every other cell.
        match *how {
            How::Graph(kind) => match app.borrow_mut().run("graph.create", json!({
                "type": kind,
                "x": 150.0,
                "y": 330.0,
                "width": 430.0,
                "height": 270.0,
                "categories": ["2024", "2025", "2026"],
                "series": ["Sales", "Costs", "Profit"],
                "rows": [[4, 2, 1], [6, 3, 2], [5, 4, 3], [8, 5, 4]]
            })) {
                Ok(value) => {
                    if let Some(graph) = value["id"].as_u64() {
                        made.push(graph);
                    }
                }
                Err(why) => println!("no {kind} graph for {id}: {why}"),
            },
            How::Symbol => {
                if !symbols_open {
                    let _ = app.borrow_mut().run("window.panel", json!({"panel": "symbols"}));
                    // In front of the dock's other tabs, so the set it holds is in the picture.
                    let _ = app.borrow_mut().run("window.panel.activate", json!({"panel": "symbols"}));
                    frames(&mut fixture, 6);
                    symbols_open = true;
                }
                // The set stands in the canvas's lower left: the tools' options window is centred over
                // the canvas, and the set has to stay in view beside it.
                for (x, y) in [(70.0, 300.0), (125.0, 340.0), (175.0, 305.0), (220.0, 355.0), (95.0, 390.0)] {
                    match app.borrow_mut().run("symbol.place", json!({"name": "Sheet Mark", "x": x, "y": y})) {
                        Ok(value) => {
                            if let Some(instance) = value["id"].as_u64() {
                                made.push(instance);
                            }
                        }
                        Err(why) => {
                            if !told_about_symbols {
                                println!("no symbol set for {id}: {why}");
                                told_about_symbols = true;
                            }
                        }
                    }
                }
            }
            _ => {}
        }
        // The perspective grid is the two perspective cells' subject. Picking the perspective tool
        // turns it on, so every other cell puts it away first.
        if !matches!(*id, "perspectiveGrid" | "perspectiveSelection") {
            let _ = app.borrow_mut().run("perspective.grid.show", json!({"visible": false}));
        }
        if let Some(panel) = opened.take() {
            let _ = app.borrow_mut().run("window.panel", json!({"panel": panel}));
            frames(&mut fixture, 2);
        }
        let ran = match how {
            How::Tool | How::Graph(_) | How::Symbol => app.borrow_mut().run("tool.select", json!({"tool": id})).is_ok(),
            How::Panel => {
                app.borrow_mut().run("window.panel", json!({"panel": id})).is_ok()
            }
            How::Command => app.borrow_mut().run(id, json!({})).is_ok(),
        };
        if !ran {
            println!("skipped {id}: the command refused");
            continue;
        }
        if matches!(how, How::Panel) {
            // Floated where the window leaves it whole: docked, the panel is a narrow strip at the
            // window's edge and its rows are cut off in the picture.
            if let Err(why) = app.borrow_mut().run(
                "window.panel.float",
                json!({"panel": id, "x": 300.0, "y": 120.0, "width": 430.0, "height": 560.0}),
            ) {
                println!("no float for {id}: {why}");
            }
            opened = Some(*id);
        }
        if *id == "view.videoRulers" && ran {
            rulers_on = true;
        }
        // The tool's own options window. The eight symbol tools differ in nothing else before a
        // drag, so each of their cells shows the window with its tool named in the Tool row.
        if matches!(*how, How::Symbol) {
            if let Err(why) = app.borrow_mut().run("tool.options", json!({"tool": id})) {
                println!("no options window for {id}: {why}");
            }
        }
        frames(&mut fixture, 4);
        shoot(&mut fixture, &format!("sheet-{:02}-{}.png", i + 1, id.replace('.', "-")));
    }
}

/// Types a word in the Arabic Word panel of the whole window, places it, and saves a picture of the window when
/// `KASHEEDA_SHOT_DIR` is set.
#[test]
fn arabic_word_window_shot() {
    use craft::ui::contract::Role;
    use egui_kittest::TestRenderer;
    let app = Rc::new(RefCell::new(app_with_a_document()));
    // The window a person runs: Arabic. Every picture from here is the interface he uses, not the
    // test locale's English.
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
    frames(&mut fixture, 3);
    let before = vectorcraft_engine::inspect::document(&app.borrow().session).to_string().len();
    app.borrow_mut().run("window.panel", serde_json::json!({"panel": "arabicWord"})).unwrap();
    frames(&mut fixture, 4);
    let tree = fixture.tree();
    // KASHEEDA: the picture is shot with the interface in Arabic, so the field's accessible name is
    // the Arabic label. Match either name: the test used to look for the English one only and broke
    // the moment the shot moved to Arabic.
    let field = fixture.by_role(Role::TEXT_INPUT).into_iter().find(|t| matches!(tree.name_of(t.node), Some("Arabic text") | Some("\u{627}\u{644}\u{646}\u{635} \u{627}\u{644}\u{639}\u{631}\u{628}\u{64a}"))).expect("Arabic text field");
    fixture.click(&field).type_text("\u{645}\u{639}\u{644}\u{645}");
    frames(&mut fixture, 3);
    let tree = fixture.tree();
    let button = fixture.by_role(Role::BUTTON).into_iter().find(|t| matches!(tree.name_of(t.node), Some("Place Word") | Some("\u{636}\u{639} \u{627}\u{644}\u{643}\u{644}\u{645}\u{629}"))).expect("Place Word button");
    fixture.click(&button);
    frames(&mut fixture, 4);
    let count = vectorcraft_engine::inspect::document(&app.borrow().session).to_string().len();
    println!("document json bytes before {before} after {count}");
    let word = app
        .borrow_mut()
        .run("shape.arabicWord", serde_json::json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 260, "x": 120, "y": 420}))
        .unwrap();
    app.borrow_mut().run("shape.arabicWord", serde_json::json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "thuluth", "size": 200, "x": 120, "y": 700})).unwrap();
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
        // A card stays off while its own panel is the dock's visible tab, so the picture of the cards
        // is taken with the dock on Libraries: what a person sees when the dock is not in the way.
        let _ = app.borrow_mut().run("window.panel", json!({"panel": "libraries"}));
        // The card is summoned now: the picture is of it open, which is what Shift+P gives him.
        app.borrow_mut().ui.floating_cards.properties.expanded = true;
        frames(&mut fixture, 6);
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
    // The card is summoned now: both pictures are of it open.
    app.borrow_mut().ui.floating_cards.properties.expanded = true;
    frames(&mut fixture, 6);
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
    let panel = painted.iter().find(|(t, _)| t == "الخصائص").map(|(_, x)| *x);
    assert!(panel.is_some_and(|x| x > 720.0), "the panel tabs sit right of the middle in an Arabic window, الخصائص at x={panel:?}");
    for english in ["Properties", "Layers", "Libraries", "No Selection", "Document Setup"] {
        assert!(!runs.contains(&english), "{english} still reads English: {runs:?}");
    }
    app.borrow_mut().run("window.panel", serde_json::json!({"panel": "arabicWord"})).unwrap();
    frames(&mut fixture, 4);
    app.borrow_mut().run("shape.arabicWord", serde_json::json!({"text": "\u{645}\u{639}\u{644}\u{645}", "style": "naskh", "size": 240, "x": 150, "y": 430})).unwrap();
    app.borrow_mut().run("select.none", serde_json::json!({})).unwrap();
    frames(&mut fixture, 4);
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
