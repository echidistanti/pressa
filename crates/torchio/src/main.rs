#![cfg_attr(windows, windows_subsystem = "windows")]

mod app;
mod job;
mod settings;
mod strings;
mod ui;

pub const MIN_SIZE: [f32; 2] = [820.0, 560.0];
const START_SIZE: [f32; 2] = [1060.0, 720.0];

fn main() -> eframe::Result {
    // Files and folders given on the command line, as when the system opens them with this program.
    let open: Vec<std::path::PathBuf> = std::env::args_os().skip(1).map(Into::into).collect();
    let mut viewport = eframe::egui::ViewportBuilder::default()
        .with_app_id("torchio")
        .with_inner_size(START_SIZE)
        .with_min_inner_size(MIN_SIZE);
    // On macOS the window keeps the system's frame, its buttons, resizing and full screen included, with the title
    // bar made see-through: Torchio's dark bar shows under the buttons. Elsewhere Torchio draws the whole frame.
    viewport = if cfg!(target_os = "macos") {
        viewport
            .with_fullsize_content_view(true)
            .with_titlebar_shown(false)
            .with_title_shown(false)
    } else {
        viewport.with_decorations(false)
    };
    if let Ok(img) = image::load_from_memory_with_format(
        include_bytes!("../assets/icon-128.png"),
        image::ImageFormat::Png,
    ) {
        let img = img.to_rgba8();
        let (width, height) = img.dimensions();
        viewport = viewport.with_icon(eframe::egui::IconData {
            rgba: img.into_raw(),
            width,
            height,
        });
    }
    #[cfg_attr(not(target_os = "linux"), allow(unused_mut))]
    let mut options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };
    // Dropped files reach a window only through X11. Under Wayland that costs XWayland, which made Stiva's window
    // flash on COSMIC, so it is for whoever sets TORCHIO_X11=1; pasting paths works everywhere.
    #[cfg(target_os = "linux")]
    if app::x11_wanted() {
        use winit::platform::x11::EventLoopBuilderExtX11;
        options.event_loop_builder = Some(Box::new(|b| {
            b.with_x11();
        }));
    }
    eframe::run_native(
        strings::APP_NAME,
        options,
        Box::new(move |cc| {
            ui::fonts(&cc.egui_ctx);
            ui::apply(&cc.egui_ctx);
            Ok(Box::new(app::App::new(&cc.egui_ctx, open)))
        }),
    )
}
