//! The Stillroom brand mark at the left of the title bar: the app icon (Jarvis's ring with mountains,
//! `assets/app-icon/`, see its README), where Photoshop shows its "Ps" tile. It is the icon's small
//! drawing, which the framework `Picture` rasterises at the exact pixels it is drawn at, so it is sharp
//! at any scale.

use craft::ui::display::Picture;

const ICON_SVG: &[u8] = include_bytes!("../../../../assets/app-icon/photocraft-small.svg");

/// The brand mark as a decorative picture: the empty label keeps a screen reader from announcing it.
pub(crate) fn mark() -> Picture<'static> {
    Picture::svg("", ICON_SVG)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_icon_is_a_square_drawing() {
        let svg = std::str::from_utf8(ICON_SVG).unwrap();
        assert!(svg.starts_with("<svg") && svg.contains(r#"viewBox="0 0 512 512""#));
    }
}
