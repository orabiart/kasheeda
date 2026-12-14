//! Kasheeda's brand mark: the app icon, drawn from the mark Mohammed drew as a vector
//! (`assets/app-icon/kasheeda-mark.svg`, orange #FF5C33, dark #1A0A06) and rasterized at 512 px on
//! its rounded tile: the orange one for a light interface, the dark one (a dark tile, the orange
//! disc, the white mark) for a dark one. Each is decoded once and shared by the app bar's `Picture`
//! and the About box, which upload and mipmap them themselves.

use std::sync::{Arc, OnceLock};

use egui::{Color32, ColorImage};

/// 512 px: the SVG's own paths rasterized, sharp at 44 pt on any display scale.
const LIGHT_PNG: &[u8] = include_bytes!("../../../assets/app-icon/kasheeda-tile-512.png");
/// The same mark on the dark tile, for a dark interface.
const DARK_PNG: &[u8] = include_bytes!("../../../assets/app-icon/kasheeda-tile-dark-512.png");

/// The key a `Picture` stores the brand mark's texture under.
pub(crate) const BRAND_KEY: u64 = 0x5643_4252_414e_4421;

/// The icon's pixels (one transparent pixel if it couldn't be decoded, which a test rules out).
fn decode(png: &[u8]) -> ColorImage {
    match craft_image_codecs::decode_as(craft_image_codecs::Format::Png, png) {
        Ok(img) => ColorImage::from_rgba_unmultiplied([img.width() as usize, img.height() as usize], &img.to_rgba8()),
        Err(_) => ColorImage::filled([1, 1], Color32::TRANSPARENT),
    }
}

/// The brand mark's image for a light (`dark: false`) or dark interface, decoded on first use.
pub(crate) fn image(dark: bool) -> Arc<ColorImage> {
    static LIGHT: OnceLock<Arc<ColorImage>> = OnceLock::new();
    static DARK: OnceLock<Arc<ColorImage>> = OnceLock::new();
    let (slot, png) = if dark { (&DARK, DARK_PNG) } else { (&LIGHT, LIGHT_PNG) };
    slot.get_or_init(|| Arc::new(decode(png))).clone()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A broken or replaced asset falls back to one transparent pixel, and the bar and About lose
    /// their mark.
    #[test]
    fn the_icon_is_not_the_transparent_fallback() {
        for dark in [false, true] {
            let img = image(dark);
            let [w, h] = img.size;
            assert!(w > 1 && h > 1, "{:?}", img.size);
            let centre = img.pixels[(h / 2) * w + w / 2].a();
            assert_eq!(centre, 255, "the centre is opaque");
            assert!(img.pixels[0].a() < centre, "the rounded corner is more transparent than the centre");
        }
    }

    /// The two tiles are the two the interface picks between: the orange one is orange at its
    /// centre, the dark one is not, and neither is the other's pixels.
    #[test]
    fn the_dark_tile_is_the_marks_dark_variant() {
        let light = image(false);
        let dark = image(true);
        let mid = |img: &ColorImage| {
            let [w, h] = img.size;
            img.pixels[(h / 2) * w + w / 2]
        };
        assert!(mid(&light) != mid(&dark), "the two tiles differ at their centre");
        assert!(light.pixels != dark.pixels, "the two tiles are not the same picture");
    }
}
