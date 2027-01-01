//! What makes the window Pressa's: the open book in the title bar.

use crate::look::Accent;
pub use crate::skin::{
    ACCENT, ACCENT_DIM, ACCENT_DIM_HOVER, ACCENT_FILL, ACCENT_FILL_HOVER, ACCENT_TEXT,
};
use crate::skin::{Ink, ON_ACCENT, polygon};
use gpui_kit::{Bounds, Pixels, Window, fill, point, px};

/// The tile of the icon, whatever accent the user has chosen.
const TILE: Ink = Ink::Hex(Accent::Blue.shades().fill);

/// The icon of the program in small, with the measures of assets/icon.svg (on 512).
pub fn mark(b: Bounds<Pixels>, window: &mut Window) {
    window.paint_quad(fill(b, crate::skin::col(TILE)).corner_radii(px(4.0)));
    let (c, k) = (b.center(), b.size.width / 480.0);
    let at = |x: f32, y: f32| c + point(k * (x - 256.0), k * (y - 256.0));
    polygon(
        window,
        &[
            at(110.0, 148.0),
            at(250.0, 175.0),
            at(250.0, 396.0),
            at(110.0, 369.0),
        ],
        ON_ACCENT,
    );
    polygon(
        window,
        &[
            at(262.0, 175.0),
            at(402.0, 148.0),
            at(402.0, 369.0),
            at(262.0, 396.0),
        ],
        ON_ACCENT,
    );
}
