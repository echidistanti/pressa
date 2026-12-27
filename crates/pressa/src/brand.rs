//! What makes the window Pressa's: an ink blue accent and the open book in the title bar.

use crate::skin::polygon;
use gpui_kit::{Bounds, Pixels, Window, fill, point, px};

/// Progress bar and outlines.
pub const ACCENT: u32 = 0x5b7fd6;
/// Fill of the main buttons and of the icon tile: white text on it reads at 5.8:1.
pub const ACCENT_FILL: u32 = 0x3d5fbf;
/// The same fill under the pointer; the text on it stays above 4.5:1.
pub const ACCENT_FILL_HOVER: u32 = 0x4769c9;
/// The accent as text or outline on a dark background: lighter, so it stays readable.
pub const ACCENT_TEXT: u32 = 0xa9bff2;
pub const ACCENT_DIM: u32 = 0x1f2a45;
/// A selected choice under the pointer: a step lighter than the dim accent.
pub const ACCENT_DIM_HOVER: u32 = 0x283658;

/// The icon of the program in small, with the measures of assets/icon.svg (on 512).
pub fn mark(b: Bounds<Pixels>, window: &mut Window) {
    window.paint_quad(fill(b, crate::skin::col(ACCENT_FILL)).corner_radii(px(4.0)));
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
        0xffffff,
    );
    polygon(
        window,
        &[
            at(262.0, 175.0),
            at(402.0, 148.0),
            at(402.0, 369.0),
            at(262.0, 396.0),
        ],
        0xffffff,
    );
}
