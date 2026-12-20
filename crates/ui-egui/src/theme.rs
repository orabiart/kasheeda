//! The user's interface choices (brightness, accent, colour scheme) and how they select the root theme.

use craft::theme::{AppSizes, ColorToken, ModeChoice, Rgba, Size, ThemeDef, ThemeId};
use egui::{FontFamily, FontId};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, LazyLock};
use vectorcraft_engine::Prefs;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Brightness {
    Dark,
    MediumDark,
    MediumLight,
    /// The default: the Modern scheme's clean light interface.
    #[default]
    Light,
}

impl Brightness {
    pub const ALL: [Brightness; 4] = [Brightness::Dark, Brightness::MediumDark, Brightness::MediumLight, Brightness::Light];
    pub fn label(self) -> &'static str {
        match self {
            Brightness::Dark => "Dark",
            Brightness::MediumDark => "Medium Dark",
            Brightness::MediumLight => "Medium Light",
            Brightness::Light => "Light",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Brightness::Dark => "dark",
            Brightness::MediumDark => "mediumDark",
            Brightness::MediumLight => "mediumLight",
            Brightness::Light => "light",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|b| b.id().eq_ignore_ascii_case(s) || b.label().eq_ignore_ascii_case(s))
    }
}

/// User Interface › Accent Color: the one colour for what is on, chosen or focused. Coral, the
/// default, is the app icon's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Accent {
    #[default]
    Coral,
    Blue,
    Violet,
    Green,
    Amber,
    Pink,
}

impl Accent {
    pub const ALL: [Accent; 6] = [Accent::Coral, Accent::Blue, Accent::Violet, Accent::Green, Accent::Amber, Accent::Pink];
    pub fn id(self) -> &'static str {
        match self {
            Accent::Coral => "coral",
            Accent::Blue => "blue",
            Accent::Violet => "violet",
            Accent::Green => "green",
            Accent::Amber => "amber",
            Accent::Pink => "pink",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|a| a.id().eq_ignore_ascii_case(s))
    }
    /// The accent's seed colour (`0xRRGGBB`) on dark panels and on light ones.
    fn seed_hex(self, dark: bool) -> u32 {
        match (self, dark) {
            (Accent::Coral, true) => 0xf06a52,
            (Accent::Coral, false) => 0xd9472f,
            (Accent::Blue, true) => 0x5b96ff,
            (Accent::Blue, false) => 0x2563eb,
            (Accent::Violet, true) => 0xa98bff,
            (Accent::Violet, false) => 0x7146dc,
            (Accent::Green, true) => 0x3fcf8e,
            (Accent::Green, false) => 0x16955a,
            (Accent::Amber, true) => 0xf5b544,
            (Accent::Amber, false) => 0xb06d06,
            (Accent::Pink, true) => 0xf36aa3,
            (Accent::Pink, false) => 0xcc3672,
        }
    }
}

/// User Interface › Color Scheme: Modern (the default: slate greys and the chosen accent) or
/// Classic (the neutral greys and blue accent of earlier versions). Both keep the same layout,
/// cards and corners; only the colours differ.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Scheme {
    #[default]
    Modern,
    Classic,
}

impl Scheme {
    pub const ALL: [Scheme; 2] = [Scheme::Modern, Scheme::Classic];
    pub fn id(self) -> &'static str {
        match self {
            Scheme::Modern => "modern",
            Scheme::Classic => "classic",
        }
    }
    pub fn parse(s: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|c| c.id().eq_ignore_ascii_case(s))
    }
}

/// User Interface › Interface Density: how much room the interface gives its rows, targets, labels
/// and gaps. `comfortable` takes the framework's roomier set with Kasheeda's own metrics over it
/// ([`SIZES`]); anything else reads as `compact`, the reference app's dense set, which is what the
/// interface shipped with.
pub fn density(prefs: &Prefs) -> Size {
    if prefs.ui_density.trim().eq_ignore_ascii_case("comfortable") { Size::Comfortable } else { Size::Compact }
}

/// A built-in theme's id; the ids are constants, so the fallback never shows.
fn theme_id(id: &str) -> ThemeId {
    ThemeId::parse(id).unwrap_or_else(|_| ThemeId::suite_default())
}

/// The root theme the saved interface preferences select: its id, its fixed mode (the four
/// brightness levels decide light or dark, never the system) and the accent seed. Classic keeps its
/// own blue and Modern's coral is in its theme files, so both return no seed there.
pub fn root_theme(prefs: &Prefs) -> (ThemeId, ModeChoice, Option<Rgba>) {
    let brightness = Brightness::parse(&prefs.ui_brightness).unwrap_or_default();
    let accent = Accent::parse(&prefs.ui_accent).unwrap_or_default();
    let scheme = Scheme::parse(&prefs.ui_color_scheme).unwrap_or_default();
    let dark = matches!(brightness, Brightness::Dark | Brightness::MediumDark);
    let mode = if dark { ModeChoice::Dark } else { ModeChoice::Light };
    match scheme {
        Scheme::Classic => {
            let id = match brightness {
                Brightness::MediumDark => "craft.artcraft",
                Brightness::MediumLight => "craft.pro-light-gray",
                Brightness::Dark | Brightness::Light => "craft.pro",
            };
            (theme_id(id), mode, None)
        }
        Scheme::Modern => {
            let id = match brightness {
                Brightness::Dark | Brightness::Light => "craft.vectorcraft-modern",
                Brightness::MediumDark | Brightness::MediumLight => "craft.vectorcraft-modern-medium",
            };
            let seed = (accent != Accent::Coral).then(|| {
                let h = accent.seed_hex(dark);
                Rgba::rgb((h >> 16) as u8, (h >> 8) as u8, h as u8)
            });
            (theme_id(id), mode, seed)
        }
    }
}

/// Kasheeda's light interface: the Modern scheme's light mode with cool, very light greys (Adobe
/// XD's light interface is the reference), near-black body text and quiet hairline borders, with
/// Kasheeda's orange as the only colour the interface adds. This is the built-in theme with its light-mode
/// colours pinned, not a new set of tokens; the contrast minimums still hold, and
/// `the_kasheeda_light_theme_eases_the_eye_and_keeps_its_contrast` resolves the result and checks
/// every pair.
pub fn kasheeda_theme(id: &ThemeId) -> Option<Arc<ThemeDef>> {
    // The Modern scheme's two light themes are the app's own; Classic keeps its colours.
    if !id.as_str().starts_with("craft.vectorcraft-modern") {
        return None;
    }
    let base = craft::theme::builtins().iter().find(|t| t.id.as_str() == id.as_str())?;
    let mut def = base.clone();
    let light = &mut def.pins.light.colors;
    let rgb = |hex: u32| Rgba::rgb((hex >> 16) as u8, (hex >> 8) as u8, hex as u8);
    for (token, hex) in [
        // The reference interface Mohammed sent: white cards on a soft tinted ground. The rail,
        // the panels and the cards are paper white; the ground behind them (and around the page)
        // is a very light green-grey, so a card reads as a card without a heavy border.
        (ColorToken::SurfaceBackground, 0xF1F5F2),
        (ColorToken::SurfacePanel, 0xFFFFFF),
        (ColorToken::SurfaceChrome, 0xFFFFFF),
        (ColorToken::SurfaceRaised, 0xFFFFFF),
        (ColorToken::SurfaceControl, 0xF3F5F7),
        (ColorToken::SurfaceSunken, 0xEEF1F3),
        (ColorToken::SurfaceCanvas, 0xF1F5F2),
        // The page itself is the brightest thing on screen: paper white.
        (ColorToken::SurfacePage, 0xFFFFFF),
        // Ink: near-black grey for body text, two greys below it that still carry their 4.5:1.
        (ColorToken::TextNormal, 0x14171C),
        (ColorToken::TextMuted, 0x4B5563),
        (ColorToken::TextFaint, 0x5A6472),
        (ColorToken::TextDisabled, 0x8A94A0),
        // Borders and dividers: one quiet hairline grey, no warm cast.
        (ColorToken::LineBorder, 0xECEEF1),
        (ColorToken::LineDivider, 0xF2F4F6),
        (ColorToken::LineControlEdge, 0xE6E9ED),
        (ColorToken::LineOutline, 0xD9DEE4),
        // The one colour in the interface: Kasheeda's orange, deep enough to carry white type on a
        // primary button (#C2410C with white reads 5.2:1), for what is on, chosen or focused.
        (ColorToken::AccentSolid, 0xC2410C),
        // The reference's primary button is a dark fill with white on it; the orange goes deep
        // enough for that (white on #C2410C reads 5.2:1) and the light #FF5C33 stays the mark's.
        (ColorToken::TextOnAccent, 0xFFFFFF),
        (ColorToken::StateHover, 0xF2F4F6),
        (ColorToken::StatePressed, 0xE8EBEE),
        // KASHEEDA: a selected row is the ink row, as the rail's selected tool is: near-black with
        // white on it (15.9:1), not the warm wash it had.
        (ColorToken::StateSelected, 0x14171C),
        (ColorToken::TextOnSelected, 0xFFFFFF),
    ] {
        light.insert(token, rgb(hex));
    }
    Some(Arc::new(def))
}

/// The app's sizes over the framework's size sets (`sizes.json`): one soft radius scale for both densities
/// (push buttons are pills, fields and small controls 10, menus and docked panels 12, windows 14), the Home title is
/// 24-point on a 29-point line (its nominal 26 points on 32 at the 92%
/// the body type below is set at) with a 36-point call to action, 28-point New and Open with 16
/// points beside their labels and 24-point link rows. Home's margin and the gaps between its title, actions, sections,
/// headings and links are the framework's page tokens, which follow its spacing scale (`space.gap.*`). The compact set
/// takes the reference app's metrics:
/// 26-point fields and spinners, 24-point push buttons, 10 points inside panels, 5 between rows, 16-point glyphs in
/// icon buttons, 5-point control corners, 8-point menus and 10-point windows, 33-point panel tabs, 310-point dock
/// columns with 14-point column bars and 38-point icon columns, 29-point menu rows, and dialogs 22 points inside their
/// edge with 28-point buttons at least 72 points wide.
/// Its type is the size the reference app draws: it set Inter at 92% of its nominal 13-point body, 12.5-point labels
/// and 11.5-point captions, so they read at 12, 11.5 and 10.5 points, on the rows those nominal sizes gave.
const SIZES: &[u8] = br#"{
    "all": {
        "radius.button": "full",
        "radius.control": 12,
        "radius.surface": 20,
        "radius.window": 20,
        "radius.panel": 20,
        "typography.display.size": 24,
        "typography.display.line_height": 29,
        "size.page.action": 36,
        "size.page.button": 28,
        "size.page.button_side": 16,
        "size.page.link": 24
    },
    "comfortable": {
        "size.icon.lg": 26,
        "stroke.icon": 0.058,
        "size.rail.width": 46,
        "size.rail.button": 34,
        "size.bar.column": 16,
        "size.bar.tab": 34,
        "size.bar.tab_large": 42,
        "size.bar.status": 30,
        "size.panel_header": 36,
        "size.dock.column": 320,
        "size.control.md": 30,
        "size.button": 28,
        "size.row.menu": 32,
        "size.length.field.md": 180,
        "size.length.field.sm": 160,
        "size.length.number.md": 80,
        "size.length.number.sm": 66,
        "size.length.short": 104,
        "size.plot.width": 250,
        "size.plot.height": 160,
        "size.dialog.button": 76,
        "size.dialog.button_height": 30,
        "size.hit.target": 10,
        "size.hit.slop": 4,
        "space.pad.regular": 12,
        "space.gap.row": 6,
        "space.gap.stack": 8,
        "space.gap.section": 16,
        "typography.body.size": 13,
        "typography.body.line_height": 19,
        "typography.body_strong.size": 13,
        "typography.body_strong.line_height": 19,
        "typography.label.size": 12.5,
        "typography.label.line_height": 18,
        "typography.caption.size": 11.5,
        "typography.caption.line_height": 16
    },
    "compact": {
        "size.control.md": 26,
        "size.button": 24,
        "size.icon.glyph_md": 16,
        "size.icon.lg": 24,
        "size.rail.width": 38,
        "size.dock.column": 310,
        "size.bar.column": 14,
        "size.panel_header": 33,
        "size.bar.tab": 35,
        "size.bar.tab_large": 44,
        "space.pad.regular": 10,
        "space.gap.row": 5,
        "size.dialog.button": 72,
        "size.dialog.button_height": 28,
        "size.row.menu": 29,
        "stroke.icon": 0.065,
        "space.pad.dialog": 22,
        "typography.body.size": 12,
        "typography.body.line_height": 17,
        "typography.body_strong.size": 12,
        "typography.body_strong.line_height": 17,
        "typography.label.size": 11.5,
        "typography.label.line_height": 17,
        "typography.caption.size": 10.5,
        "typography.caption.line_height": 15
    }
}"#;

/// The app's sizes ([`SIZES`]) as one shared value: the token cache tells a change of sizes by its pointer, so a
/// new value each frame would resolve the tokens again each frame.
pub fn app_sizes() -> Arc<AppSizes> {
    static SHARED: LazyLock<Arc<AppSizes>> = LazyLock::new(|| Arc::new(AppSizes::parse_or_default(SIZES)));
    Arc::clone(&SHARED)
}

pub fn semibold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name(craft::ui::fonts::SEMIBOLD.into()))
}
pub fn mono(size: f32) -> FontId {
    FontId::monospace(size)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Preferences saves a brightness by its id, and old settings files hold its label, in any
    /// case; any other text is not a brightness.
    #[test]
    fn brightness_reads_saved_ids_and_old_labels() {
        assert_eq!(Brightness::MediumDark.id(), "mediumDark", "the id Preferences saves");
        assert_eq!(Brightness::parse("mediumDark"), Some(Brightness::MediumDark));
        assert_eq!(Brightness::parse("Medium Light"), Some(Brightness::MediumLight));
        assert_eq!(Brightness::parse("LIGHT"), Some(Brightness::Light));
        assert_eq!(Brightness::parse("medium"), None);
        assert_eq!(Brightness::parse(""), None);
    }

    /// The light interface Kasheeda ships eases the eye without giving up the contrast minimums: the
    /// surfaces are off-white rather than white, the ink a dark grey rather than near-black, and every
    /// text pair the theme resolves still reaches 4.5:1.
    #[test]
    fn the_kasheeda_light_theme_eases_the_eye_and_keeps_its_contrast() {
        use craft::theme::{Appearance, Contrast, Mode, Size, TextSize, contrast_ratio, relative_luminance};
        let id = theme_id("craft.vectorcraft-modern");
        let def = kasheeda_theme(&id).expect("the Modern light theme is Kasheeda's");
        let appearance = Appearance { mode: Mode::Light, contrast: Contrast::Standard, size: Size::Compact, text_size: TextSize::default(), reduced_motion: false };
        let resolved = craft::theme::resolve(&def, appearance, None);
        let c = resolved.tokens.color;
        // The ground is a soft tinted off-white, not white, and cool or neutral: the panels and the
        // rail are the white cards that sit on it, as the reference draws them.
        let ground = c.surface.background;
        assert!(relative_luminance(ground) < 0.99, "the ground is not pure white: {ground:?}");
        assert!(ground.0[2] >= ground.0[0], "the ground is cool or neutral, its blue at least its red: {ground:?}");
        for (what, v) in [("panel", c.surface.panel), ("chrome", c.surface.chrome)] {
            assert!(relative_luminance(v) >= relative_luminance(ground), "the {what} sits above the ground: {v:?}");
        }
        // Ink a dark grey, not black.
        assert!(relative_luminance(c.text.normal) > 0.005, "the body ink is a grey, not black: {:?}", c.text.normal);
        // Every text pair holds its 4.5:1.
        for (what, ink, ground) in [
            ("body on the background", c.text.normal, c.surface.background),
            ("body on a panel", c.text.normal, c.surface.panel),
            ("body on a control", c.text.normal, c.surface.control),
            ("muted on the background", c.text.muted, c.surface.background),
            ("muted on a panel", c.text.muted, c.surface.panel),
            ("faint on the background", c.text.faint, c.surface.background),
        ] {
            let ratio = contrast_ratio(ink, ground);
            assert!(ratio >= 4.5, "{what} reads at {ratio:.2}:1, under the 4.5:1 minimum");
        }
        assert!(resolved.warnings.is_empty(), "the theme resolves with no failed pair: {:?}", resolved.warnings);
    }

    /// A size `app_sizes` cannot read is only logged and dropped, which brings the pill buttons back unnoticed.
    #[test]
    fn the_app_sizes_are_read_whole() {
        assert!(AppSizes::parse(SIZES).is_ok_and(|sizes| !sizes.is_empty()));
    }

    /// The Home title (the display type) is set at the same scale as the compact body type, so it keeps the nominal
    /// 26-point title over a 13-point body proportion, and its line keeps the framework's display line proportion.
    #[test]
    fn the_home_title_is_scaled_with_the_body_type() {
        use craft::theme::Size;
        use craft::ui::runtime::env::{Env, RootEnv};
        use craft::ui::testing::Fixture;
        use std::cell::Cell;
        use std::rc::Rc;
        const NOMINAL_TITLE_OVER_BODY: f32 = 26.0 / 13.0;
        let typography = |sizes: Arc<AppSizes>| {
            let seen = Rc::new(Cell::new(None));
            let seen_in = Rc::clone(&seen);
            let mut fixture = Fixture::new(move |ui| {
                let t = Env::of(ui).tokens.tokens().typography;
                seen_in.set(Some((t.display, t.body)));
            });
            let mut root = RootEnv::new().density(Size::Compact);
            root.sizes = sizes;
            fixture.root(root);
            fixture.frame(vec![]);
            seen.get().expect("the fixture drew a frame")
        };
        let (display, body) = typography(app_sizes());
        let ratio = display.size / body.size;
        assert!((ratio - NOMINAL_TITLE_OVER_BODY).abs() < 0.05, "a {}-point title over a {}-point body", display.size, body.size);
        let (framework, _) = typography(Arc::new(AppSizes::default()));
        let (line, framework_line) = (display.line_height / display.size, framework.line_height / framework.size);
        assert!((line - framework_line).abs() < 0.05, "a {}-point line for a {}-point title", display.line_height, display.size);
    }

    /// Home's margin and gaps are the framework's page tokens: no size set gives them points of its own, so they follow
    /// the framework's spacing scale.
    #[test]
    fn home_spacing_follows_the_framework_tokens() {
        let sets: serde_json::Map<String, serde_json::Value> = serde_json::from_slice(SIZES).unwrap();
        for (set, sizes) in &sets {
            let keys = sizes.as_object().map(|o| o.keys().collect::<Vec<_>>()).unwrap_or_default();
            for key in keys {
                assert!(!key.starts_with("size.page.gap.") && key != "size.page.margin", "{set} sets {key}");
            }
        }
    }
}
