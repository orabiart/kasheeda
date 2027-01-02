//! The user's interface choices (brightness, accent, colour scheme) and how they select the root theme.

use craft::theme::{AppSizes, ColorToken, ModeChoice, Rgba, Size, ThemeDef, ThemeId};
use egui::{FontFamily, FontId};
use serde::{Deserialize, Serialize};
use std::sync::{Arc, LazyLock};
use vectorcraft_engine::Prefs;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Brightness {
    /// The default: the mode the system reports, followed while the app runs.
    #[default]
    System,
    Dark,
    /// Saved by older versions; read from their preferences files, no longer offered.
    MediumDark,
    /// Saved by older versions; read from their preferences files, no longer offered.
    MediumLight,
    /// The Modern scheme's clean light interface.
    Light,
}

impl Brightness {
    pub const ALL: [Brightness; 3] = [Brightness::System, Brightness::Light, Brightness::Dark];
    pub fn label(self) -> &'static str {
        match self {
            Brightness::System => "System",
            Brightness::Dark => "Dark",
            Brightness::MediumDark => "Medium Dark",
            Brightness::MediumLight => "Medium Light",
            Brightness::Light => "Light",
        }
    }
    pub fn id(self) -> &'static str {
        match self {
            Brightness::System => "system",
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

/// Whether the system is in its dark mode, as the host last reported it (`None`: no answer, which
/// reads as light). The app notes it every frame from what the window reports, so a system change
/// while Kasheeda runs is followed without a restart.
static SYSTEM_DARK: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

const OS_UNKNOWN: u8 = 0;
const OS_LIGHT: u8 = 1;
const OS_DARK: u8 = 2;

/// Records the system's mode for this frame; `None` when the host gives no answer.
pub fn note_system_dark(dark: Option<bool>) {
    let value = match dark {
        None => OS_UNKNOWN,
        Some(false) => OS_LIGHT,
        Some(true) => OS_DARK,
    };
    SYSTEM_DARK.store(value, std::sync::atomic::Ordering::Relaxed);
}

/// The system's mode as last noted, `None` when no host reported one.
pub fn system_dark() -> Option<bool> {
    match SYSTEM_DARK.load(std::sync::atomic::Ordering::Relaxed) {
        OS_LIGHT => Some(false),
        OS_DARK => Some(true),
        _ => None,
    }
}

/// A built-in theme's id; the ids are constants, so the fallback never shows.
fn theme_id(id: &str) -> ThemeId {
    ThemeId::parse(id).unwrap_or_else(|_| ThemeId::suite_default())
}

/// The root theme the saved interface preferences select: its id, its fixed mode (the four
/// brightness levels decide light or dark, never the system) and the accent seed. Classic keeps its
/// own blue and Modern's coral is in its theme files, so both return no seed there.
pub fn root_theme(prefs: &Prefs) -> (ThemeId, ModeChoice, Option<Rgba>) {
    let mut brightness = Brightness::parse(&prefs.ui_brightness).unwrap_or_default();
    let accent = Accent::parse(&prefs.ui_accent).unwrap_or_default();
    let scheme = Scheme::parse(&prefs.ui_color_scheme).unwrap_or_default();
    // System follows what the host reports, this frame, so the mode changes with the system's
    // setting without a restart. No answer reads as light, the interface Kasheeda ships.
    if brightness == Brightness::System {
        brightness = if system_dark().unwrap_or(false) { Brightness::Dark } else { Brightness::Light };
    }
    let dark = matches!(brightness, Brightness::Dark | Brightness::MediumDark);
    let mode = if dark { ModeChoice::Dark } else { ModeChoice::Light };
    match scheme {
        Scheme::Classic => {
            let id = match brightness {
                Brightness::MediumDark => "craft.artcraft",
                Brightness::MediumLight => "craft.pro-light-gray",
                // System is resolved to Light or Dark before either match.
                Brightness::Dark | Brightness::Light | Brightness::System => "craft.pro",
            };
            (theme_id(id), mode, None)
        }
        Scheme::Modern => {
            let id = match brightness {
                Brightness::Dark | Brightness::Light | Brightness::System => "craft.vectorcraft-modern",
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
        // A cool, very light grey, as Adobe XD draws its light interface: the window, the
        // panels and the top bar are one near-white grey, and the canvas around the page is a
        // step darker so the page stands out without a hard edge.
        (ColorToken::SurfaceBackground, 0xFAFAFA),
        (ColorToken::SurfacePanel, 0xFAFAFA),
        (ColorToken::SurfaceChrome, 0xFAFAFA),
        (ColorToken::SurfaceRaised, 0xFFFFFF),
        (ColorToken::SurfaceControl, 0xFFFFFF),
        (ColorToken::SurfaceSunken, 0xF0F0F0),
        (ColorToken::SurfaceCanvas, 0xF0F0F0),
        // The page itself is the brightest thing on screen: paper white.
        (ColorToken::SurfacePage, 0xFFFFFF),
        // Ink: near-black grey for body text, two greys below it that still carry their 4.5:1.
        (ColorToken::TextNormal, 0x2B2B2B),
        (ColorToken::TextMuted, 0x4E4E4E),
        (ColorToken::TextFaint, 0x5E5E5E),
        (ColorToken::TextDisabled, 0x969696),
        // Borders and dividers: one quiet hairline grey, no warm cast.
        (ColorToken::LineBorder, 0xE0E0E0),
        (ColorToken::LineDivider, 0xEDEDED),
        (ColorToken::LineControlEdge, 0xD9D9D9),
        (ColorToken::LineOutline, 0xC7C7C7),
        // The one colour in the interface: Kasheeda's orange, for what is on, chosen or focused,
        // and its wash behind a selected row.
        (ColorToken::AccentSolid, 0xFF5C33),
        // The brand orange stays as it is, so what sits on it is dark: #1A0A06 on FF5C33 reads at
        // 6.3:1, where white reads at 3.0:1 and would be large-text only.
        (ColorToken::TextOnAccent, 0x1A0A06),
        (ColorToken::StateHover, 0xECECEC),
        (ColorToken::StatePressed, 0xE0E0E0),
        (ColorToken::StateSelected, 0xFFE4DA),
        (ColorToken::TextOnSelected, 0x2B2B2B),
    ] {
        light.insert(token, rgb(hex));
    }
    // Kasheeda's dark interface: the same identity at night. Cool near-black greys, never pure
    // black, so a panel still reads as a surface and the window keeps its edges; the ink steps
    // down from near-white to a quiet grey; the same orange is the one colour the interface adds,
    // and the page stays paper white so the document looks the same in either mode.
    let dark = &mut def.pins.dark.colors;
    for (token, hex) in [
        (ColorToken::SurfaceBackground, 0x1E2124),
        (ColorToken::SurfacePanel, 0x1E2124),
        (ColorToken::SurfaceChrome, 0x23272B),
        (ColorToken::SurfaceRaised, 0x262A2E),
        (ColorToken::SurfaceControl, 0x2A2F34),
        (ColorToken::SurfaceSunken, 0x17191C),
        // The work area around the page steps darker than the panels, as the light theme's does.
        (ColorToken::SurfaceCanvas, 0x17191C),
        // The page is the document: paper white in either mode.
        (ColorToken::SurfacePage, 0xFFFFFF),
        (ColorToken::TextNormal, 0xE6E8EA),
        (ColorToken::TextMuted, 0xB4B9BE),
        (ColorToken::TextFaint, 0x9AA0A6),
        (ColorToken::TextDisabled, 0x6B7178),
        (ColorToken::LineBorder, 0x34393F),
        (ColorToken::LineDivider, 0x2A2E33),
        (ColorToken::LineControlEdge, 0x3C4249),
        (ColorToken::LineOutline, 0x4A5158),
        (ColorToken::AccentSolid, 0xFF5C33),
        // Dark on the brand orange reads at 6.3:1; white would read at 3.0:1.
        (ColorToken::TextOnAccent, 0x1A0A06),
        (ColorToken::StateHover, 0x2C3238),
        (ColorToken::StatePressed, 0x343B42),
        // A selected row is the orange's own wash over a dark panel, not a light one.
        (ColorToken::StateSelected, 0x4A2A20),
        (ColorToken::TextOnSelected, 0xFFD9CC),
    ] {
        dark.insert(token, rgb(hex));
    }
    Some(Arc::new(def))
}

/// The app's sizes over the framework's size sets (`sizes.json`): push buttons have the app's 4-point corners
/// where the sets give pills, the Home title is 24-point on a 29-point line (its nominal 26 points on 32 at the 92%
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
        "radius.button": 4,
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
        "radius.control": 6,
        "radius.surface": 8,
        "radius.window": 10,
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
        "radius.control": 5,
        "radius.surface": 8,
        "radius.window": 10,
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

    /// Brightness System takes the mode the host reports this frame, and no answer reads as
    /// light; a saved Light or Dark keeps its own answer whatever the system says.
    #[test]
    fn the_system_brightness_takes_the_reported_mode() {
        let with = |brightness: &str| Prefs { ui_brightness: brightness.to_owned(), ..Prefs::default() };
        note_system_dark(Some(true));
        assert_eq!(root_theme(&with("system")).1, ModeChoice::Dark, "the system in dark mode");
        note_system_dark(Some(false));
        assert_eq!(root_theme(&with("system")).1, ModeChoice::Light, "the system in light mode");
        note_system_dark(None);
        assert_eq!(root_theme(&with("system")).1, ModeChoice::Light, "no answer reads as light");
        note_system_dark(Some(true));
        assert_eq!(root_theme(&with("light")).1, ModeChoice::Light, "Light ignores the system");
        assert_eq!(root_theme(&with("dark")).1, ModeChoice::Dark, "Dark ignores the system");
        note_system_dark(None);
    }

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
        // Off-white, not white, and cool or neutral: the background and the panels sit a shade
        // under white with no warm cast.
        for (what, v) in [("background", c.surface.background), ("panel", c.surface.panel), ("chrome", c.surface.chrome)] {
            assert!(relative_luminance(v) < 0.99, "{what} is not pure white: {v:?}");
            assert!(v.0[2] >= v.0[0], "{what} is cool or neutral, its blue at least its red: {v:?}");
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

// The user's own themes: a `Themes` folder next to the preferences holding `.katheme` files, and the
// preference that names the one in use. A theme is a device setting — `.katheme` is how it moves to
// another machine, never the document.

/// Where the user's theme files are, set by the app at startup (`Themes` beside the preferences).
static THEMES_DIR: std::sync::OnceLock<Option<std::path::PathBuf>> = std::sync::OnceLock::new();

/// The last theme read, with the stem and modification time it was read at.
static USER_THEME: std::sync::Mutex<Option<(String, Option<std::time::SystemTime>, Arc<ThemeDef>)>> = std::sync::Mutex::new(None);

/// Point the theme reader at `dir`, the `Themes` folder beside the preferences.
pub fn set_themes_dir(dir: Option<std::path::PathBuf>) {
    let _ = THEMES_DIR.set(dir);
}

/// The folder the user's themes live in, when the app gave one.
pub fn themes_dir() -> Option<&'static std::path::Path> {
    THEMES_DIR.get().and_then(|dir| dir.as_deref())
}

/// The theme the preferences name, read from `Themes/<ui_theme>.katheme`; `None` for the built-in
/// look, a name with no file, or a file that does not validate. A broken file never changes the
/// interface silently: it leaves the built-in look, which is what `None` gives.
pub fn user_theme(prefs: &Prefs) -> Option<Arc<ThemeDef>> {
    let stem = prefs.ui_theme.trim().to_owned();
    if stem.is_empty() || stem.contains(['/', '\\']) {
        return None;
    }
    let dir = themes_dir()?;
    let path = dir.join(format!("{stem}.katheme"));
    let modified = std::fs::metadata(&path).ok().and_then(|m| m.modified().ok());
    if let Ok(cached) = USER_THEME.lock()
        && let Some((cached_stem, cached_at, def)) = cached.as_ref()
        && *cached_stem == stem
        && *cached_at == modified
    {
        return Some(Arc::clone(def));
    }
    let bytes = std::fs::read(&path).ok()?;
    let file = craft::theme::format::parse(&bytes).ok()?;
    let def = Arc::new(file.theme);
    if let Ok(mut cached) = USER_THEME.lock() {
        *cached = Some((stem, modified, Arc::clone(&def)));
    }
    Some(def)
}

/// Writes the three themes the appearance page starts from into the `Themes` folder, once: the cool
/// light this app ships (the default), a warm light, and the suite's neutral one. A file that is
/// already there is left as the user may have changed it.
pub fn write_theme_presets() {
    let Some(dir) = themes_dir() else { return };
    if std::fs::create_dir_all(dir).is_err() {
        return;
    }
    let modern = theme_id("craft.vectorcraft-modern");
    let base: ThemeDef = match kasheeda_theme(&modern) {
        Some(def) => (*def).clone(),
        None => match craft::theme::builtins().iter().find(|t| t.id == modern) {
            Some(built_in) => built_in.clone(),
            None => return,
        },
    };
    let mut presets = vec![("kasheeda-cool".to_owned(), "كشيدة فاتح بارد".to_owned(), base.clone())];
    // The dark preset carries the theme's own dark seeds in its light mode, so choosing it keeps the
    // interface dark whatever Interface Brightness says.
    let mut dark = base.clone();
    let Ok(dark_id) = craft::theme::ThemeId::parse_user("kasheeda.dark") else { return };
    dark.id = dark_id;
    dark.name = "كشيدة غامق".to_owned();
    dark.seeds = base.seeds_for(craft::theme::Mode::Dark);
    presets.push(("kasheeda-dark".to_owned(), "كشيدة غامق".to_owned(), dark));
    let mut warm = base;
    let Ok(warm_id) = craft::theme::ThemeId::parse_user("kasheeda.warm") else { return };
    warm.id = warm_id;
    warm.name = "كشيدة دافئ".to_owned();
    warm.seeds.neutral = warm_neutral();
    presets.push(("kasheeda-warm".to_owned(), "كشيدة دافئ".to_owned(), warm));
    for (stem, _, def) in presets {
        let path = dir.join(format!("{stem}.katheme"));
        if path.exists() {
            continue;
        }
        let Ok(file) = craft::theme::format::to_file(&def) else { continue };
        let Ok(text) = craft::theme::format::write(&file) else { continue };
        let _ = std::fs::write(path, text);
    }
}

/// A warm grey seed: the same lightness as the cool one, a few degrees toward orange.
fn warm_neutral() -> Rgba {
    Rgba::rgb(0x8f, 0x86, 0x7d)
}

#[cfg(test)]
mod user_theme_tests {
    use super::*;

    /// The `Themes` folder beside the preferences: the three presets are written once, the chosen
    /// theme loads, and a missing or broken file leaves the built-in look rather than half a theme.
    #[test]
    fn the_users_theme_loads_from_the_themes_folder() {
        let dir = std::env::temp_dir().join(format!("kasheeda-themes-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        set_themes_dir(Some(dir.clone()));
        write_theme_presets();
        let mut names: Vec<String> = std::fs::read_dir(&dir).unwrap().map(|e| e.unwrap().file_name().to_string_lossy().into_owned()).collect();
        names.sort();
        assert_eq!(names, ["kasheeda-cool.katheme", "kasheeda-dark.katheme", "kasheeda-warm.katheme"]);
        let mut prefs = Prefs::default();
        assert!(user_theme(&prefs).is_none(), "no theme chosen is the built-in look");
        prefs.ui_theme = "kasheeda-cool".to_owned();
        let cool = user_theme(&prefs).expect("the chosen theme loads");
        assert!(cool.name.contains("كشيدة"), "{}", cool.name);
        prefs.ui_theme = "kasheeda-warm".to_owned();
        let warm = user_theme(&prefs).expect("the warm theme loads");
        assert_ne!(warm.seeds.neutral, cool.seeds.neutral, "the warm preset is a different grey");
        prefs.ui_theme = "missing".to_owned();
        assert!(user_theme(&prefs).is_none(), "a name with no file is the built-in look");
        std::fs::write(dir.join("broken.katheme"), b"{ this is not a theme").unwrap();
        prefs.ui_theme = "broken".to_owned();
        assert!(user_theme(&prefs).is_none(), "a broken file is the built-in look");
        prefs.ui_theme = "../escape".to_owned();
        assert!(user_theme(&prefs).is_none(), "a theme name is a file stem, never a path");
        let _ = std::fs::remove_dir_all(&dir);
    }
}
