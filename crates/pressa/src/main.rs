#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod bar;
mod brand;
mod files;
mod icons;
mod job;
mod look;
mod number;
mod options;
mod question;
mod settings;
mod skin;
mod strings;
#[cfg(test)]
mod tests;
mod widgets;

use gpui_kit::prelude::*;
use gpui_kit::{App, Decorations, QuitMode, TextRenderingMode, px, size};
use std::sync::Arc;

pub const MIN_SIZE: [f32; 2] = [820.0, 560.0];
const START_SIZE: [f32; 2] = [1060.0, 720.0];

fn main() {
    // Files and folders given on the command line, as when the system opens them with this program.
    let open: Vec<std::path::PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    gpui_kit::application()
        .with_assets(icons::AppAssets)
        .with_quit_mode(QuitMode::LastWindowClosed)
        .run(move |cx: &mut App| {
            gpui_kit::init(cx);
            let mut set = settings::Settings::load();
            set.zoom = app::zoom_in_range(set.zoom);
            skin::apply(set.mode, set.accent, set.zoom, cx);
            skin::use_system_font(cx);
            // Grey edges on the letters, not coloured ones, as this window has always had.
            cx.set_text_rendering_mode(TextRenderingMode::Grayscale);
            app::bind_keys(cx);
            let mut options =
                skin::window_options("pressa", strings::APP_NAME, START_SIZE, MIN_SIZE, cx);
            options.icon = image::load_from_memory_with_format(
                include_bytes!("../assets/icon-128.png"),
                image::ImageFormat::Png,
            )
            .ok()
            .map(|img| Arc::new(img.to_rgba8()));
            gpui_kit::open_window(options, cx, move |window, cx| {
                // An X11 desktop without a compositor draws the frame itself and no shadow: the room for it is given back.
                if cfg!(target_os = "linux")
                    && matches!(window.window_decorations(), Decorations::Server)
                {
                    window.resize(size(px(START_SIZE[0]), px(START_SIZE[1])));
                }
                cx.new(|cx| app::Pressa::new(set, open, window, cx))
            })
            .detach_and_log_err(cx);
            cx.activate(true);
        });
}
