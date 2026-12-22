//! The window: the list of files on the left, the settings on the right, the action at the bottom.

use crate::job::{self, Item, Msg, Run, State};
use crate::settings::{Settings, Size};
use crate::strings as s;
use crate::ui::{self, Kind};
use cbz_tools_optimizer_core::{
    AnimatedWebpResizeFilter, OutputFormat, OverwriteMode, ResizeFilter, format_elapsed,
    format_size,
};
use eframe::egui::{
    self, Align, Frame, Key, KeyboardShortcut, Layout, Margin, Modifiers, Rect, RichText, Stroke,
    Ui, UiBuilder, vec2,
};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::Instant;

const SIDE_WIDTH: f32 = 360.0;
const ZOOM: std::ops::RangeInclusive<f32> = 0.8..=2.0;

pub struct App {
    ctx: egui::Context,
    set: Settings,
    saved: Settings,
    items: Vec<Item>,
    run: Option<Run>,
    started: Instant,
    last: Option<Totals>,
    notice: Option<String>,
    /// The window was asked to close during a run: it closes once the run has stopped.
    quit: bool,
    /// A question open over the window before a run is stopped.
    confirm: Option<Confirm>,
    /// Height of what the bottom bar holds, and of its text on the left, as last drawn: the bar is sized before its
    /// content is added, so it takes the height of the frame before.
    bar_inner: f32,
    status_h: f32,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

/// Why a run might stop: Esc was pressed, or the window was asked to close.
#[derive(Clone, Copy, PartialEq)]
enum Confirm {
    Stop,
    Close,
}

/// What the last run did, for the bottom bar.
struct Totals {
    files: usize,
    before: u64,
    after: u64,
    secs: u64,
}

#[cfg(target_os = "linux")]
fn env_set(name: &str) -> bool {
    std::env::var_os(name).is_some_and(|v| !v.is_empty())
}

#[cfg(target_os = "linux")]
pub fn x11_wanted() -> bool {
    env_set("PRESSA_X11") && env_set("DISPLAY")
}

/// Whether files dropped on the window reach it: always, except under native Wayland (see main.rs).
fn drops_work() -> bool {
    #[cfg(target_os = "linux")]
    return x11_wanted() || !(env_set("WAYLAND_DISPLAY") || env_set("WAYLAND_SOCKET"));
    #[cfg(not(target_os = "linux"))]
    true
}

impl App {
    pub fn new(ctx: &egui::Context, open: Vec<PathBuf>) -> App {
        let set = Settings::load();
        ctx.set_zoom_factor(set.zoom.clamp(*ZOOM.start(), *ZOOM.end()));
        let (tx, rx) = channel();
        let mut app = App {
            ctx: ctx.clone(),
            saved: set.clone(),
            set,
            items: Vec::new(),
            run: None,
            started: Instant::now(),
            last: None,
            notice: None,
            quit: false,
            confirm: None,
            bar_inner: 34.0,
            status_h: 0.0,
            tx,
            rx,
        };
        if !open.is_empty() {
            app.add(open);
        }
        app
    }

    fn add(&mut self, paths: Vec<PathBuf>) {
        // shortcut: folders are walked on the window's thread; fine for a library on a local disk, move it to
        // the dialog's thread if slow network folders become a case.
        let refused = job::add(&mut self.items, paths, &self.set.suffix);
        self.notice = (refused > 0).then(|| s::not_supported(refused));
    }

    fn pump(&mut self) {
        while let Ok(msg) = self.rx.try_recv() {
            match msg {
                Msg::Add(paths) => self.add(paths),
                Msg::OutDir(dir) => self.set.out_dir = Some(dir),
                Msg::Progress(ev) => {
                    job::apply(&mut self.items, ev);
                }
                Msg::Finished => {
                    if self.quit {
                        self.ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    if let Some(run) = self.run.take() {
                        job::close_run(&mut self.items, &run);
                        let done = self
                            .items
                            .iter()
                            .filter(|i| run.keys.contains(&i.key))
                            .filter_map(|i| match i.state {
                                State::Done { before, after, .. } => Some((before, after)),
                                _ => None,
                            });
                        let (files, before, after) =
                            done.fold((0, 0, 0), |(n, b, a), (x, y)| (n + 1, b + x, a + y));
                        self.last = (files > 0).then(|| Totals {
                            files,
                            before,
                            after,
                            secs: self.started.elapsed().as_secs(),
                        });
                    }
                }
            }
        }
    }

    /// Files that a run would take: everything not already done or skipped.
    fn pending(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|i| !i.state.finished())
    }

    fn can_optimize(&self) -> bool {
        self.run.is_none() && self.set.problem().is_none() && self.pending().next().is_some()
    }

    fn optimize(&mut self) {
        if !self.can_optimize() {
            return;
        }
        let mut paths = Vec::new();
        for item in self.items.iter_mut().filter(|i| !i.state.finished()) {
            if self.set.replaces_original(&item.path) {
                item.state = State::Failed(s::REPLACES_ORIGINAL.into());
            } else {
                item.state = State::Waiting;
                paths.push(item.path.clone());
            }
        }
        if paths.is_empty() {
            return;
        }
        self.set.save();
        self.saved = self.set.clone();
        self.last = None;
        self.notice = None;
        self.started = Instant::now();
        self.run = Some(job::start(
            paths,
            self.set.to_config(),
            self.tx.clone(),
            self.ctx.clone(),
        ));
    }

    fn stop(&mut self) {
        if let Some(run) = &self.run {
            run.stop();
        }
    }

    /// The system's file dialog, on its own thread so the window keeps drawing while it is open.
    fn dialog(&self, pick: impl FnOnce() -> Option<Msg> + Send + 'static) {
        let (tx, ctx) = (self.tx.clone(), self.ctx.clone());
        std::thread::spawn(move || {
            if let Some(msg) = pick() {
                let _ = tx.send(msg);
                ctx.request_repaint();
            }
        });
    }

    fn pick_files(&self) {
        self.dialog(|| {
            // Both cases: on Linux the filter of the file dialog tells letters apart.
            let ext = [
                "cbz", "zip", "cbr", "rar", "epub", "CBZ", "ZIP", "CBR", "RAR", "EPUB",
            ];
            rfd::FileDialog::new()
                .set_title(s::PICK_FILES)
                .add_filter(s::ARCHIVES, &ext)
                .pick_files()
                .map(Msg::Add)
        });
    }

    fn pick_folder(&self) {
        self.dialog(|| {
            rfd::FileDialog::new()
                .set_title(s::PICK_FOLDER)
                .pick_folder()
                .map(|d| Msg::Add(vec![d]))
        });
    }

    fn pick_out_dir(&self) {
        let start = self.set.out_dir.clone();
        self.dialog(move || {
            let mut d = rfd::FileDialog::new().set_title(s::PICK_OUT_DIR);
            if let Some(dir) = start.filter(|d| d.is_dir()) {
                d = d.set_directory(dir);
            }
            d.pick_folder().map(Msg::OutDir)
        });
    }

    fn shortcuts(&mut self, ctx: &egui::Context) {
        let typing = ctx.egui_wants_keyboard_input();
        let asking = self.confirm.is_some();
        // Esc is taken only while there is a run or a question; otherwise it is left to menus and fields.
        let esc_is_ours = asking || self.run.is_some();
        let (folder, files, go, esc, pasted) = ctx.input_mut(|i| {
            let folder = i.consume_shortcut(&KeyboardShortcut::new(
                Modifiers::COMMAND | Modifiers::SHIFT,
                Key::O,
            ));
            let files = i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::O));
            let go = i.consume_shortcut(&KeyboardShortcut::new(Modifiers::COMMAND, Key::Enter));
            let esc = esc_is_ours && i.consume_key(Modifiers::NONE, Key::Escape);
            let pasted: Vec<String> = i
                .events
                .iter()
                .filter_map(|e| {
                    if let egui::Event::Paste(t) = e {
                        Some(t.clone())
                    } else {
                        None
                    }
                })
                .collect();
            (folder, files, go, esc, pasted)
        });
        if esc {
            // Esc answers an open question with the safe answer. During a run it asks before stopping: a key
            // pressed to close a tooltip or a menu should not end the work.
            if asking {
                self.confirm = None;
            } else if !self.run.as_ref().is_some_and(Run::stopping) {
                self.confirm = Some(Confirm::Stop);
            }
        }
        if asking {
            return;
        }
        if folder {
            self.pick_folder();
        } else if files {
            self.pick_files();
        }
        if go {
            self.optimize();
        }
        // Text pasted into the ending field is for the field.
        if !typing {
            let paths: Vec<PathBuf> = pasted.iter().flat_map(|t| job::pasted_paths(t)).collect();
            if !paths.is_empty() {
                self.add(paths);
            }
        }
    }

    fn drops(&mut self, ctx: &egui::Context) {
        let dropped: Vec<PathBuf> = ctx.input(|i| {
            i.raw
                .dropped_files
                .iter()
                .map(|f| f.path().to_path_buf())
                .filter(|p| !p.as_os_str().is_empty())
                .collect()
        });
        if !dropped.is_empty() {
            self.add(dropped);
        }
    }

    /// Saves the settings once they stop moving: not at every step of a slider being dragged.
    fn remember(&mut self, ctx: &egui::Context) {
        self.set.zoom = ctx.zoom_factor();
        if self.set != self.saved && !ctx.input(|i| i.pointer.any_down()) {
            self.set.save();
            self.saved = self.set.clone();
        }
    }

    // ---- the list of files ----

    fn files_panel(&mut self, ui: &mut Ui) {
        let running = self.run.is_some();
        if !self.items.is_empty() {
            ui.horizontal(|ui| {
                ui.label(RichText::new(s::FILES).size(ui::T_TITLE).color(ui::TEXT));
                let total: u64 = self.items.iter().map(|i| i.bytes).sum();
                ui.label(ui::muted(format!(
                    "{} · {}",
                    s::files_count(self.items.len()),
                    format_size(total)
                )));
                // The buttons sit at the right but are added left to right, the order they are read in.
                let clear = !running && self.items.iter().any(|i| i.state.finished());
                let gap = ui.spacing().item_spacing.x;
                let mut width = ui::pill_width(ui, s::ADD_FILES, ui::T_BODY)
                    + gap
                    + ui::pill_width(ui, s::ADD_FOLDER, ui::T_BODY);
                if clear {
                    width += ui::pill_width(ui, s::CLEAR_FINISHED, ui::T_BODY) + gap;
                }
                ui::push_right(ui, width);
                if clear && ui::button(ui, s::CLEAR_FINISHED, Kind::Ghost).clicked() {
                    self.items.retain(|i| !i.state.finished());
                }
                if ui::button(ui, s::ADD_FILES, Kind::Soft)
                    .on_hover_text(s::ADD_FILES_TIP)
                    .clicked()
                {
                    self.pick_files();
                }
                if ui::button(ui, s::ADD_FOLDER, Kind::Soft)
                    .on_hover_text(s::ADD_FOLDER_TIP)
                    .clicked()
                {
                    self.pick_folder();
                }
            });
            ui.add_space(10.0);
        }
        if let Some(note) = self.notice.clone() {
            ui::card(ui, ui::CARD, Stroke::new(1.0, ui::WARN), |ui| {
                ui.horizontal_top(|ui| {
                    // The text first and the button that closes it after, as they are read.
                    let gap = ui.spacing().item_spacing.x;
                    let w = (ui.available_width() - ui::SMALL_BUTTON - gap).max(80.0);
                    ui.allocate_ui_with_layout(vec2(w, 0.0), Layout::top_down(Align::Min), |ui| {
                        ui.set_width(w);
                        let line = ui.text_style_height(&egui::TextStyle::Body);
                        ui.add_space(((ui::SMALL_BUTTON - line) / 2.0).max(0.0));
                        ui.add(egui::Label::new(RichText::new(note).color(ui::TEXT)).wrap());
                    });
                    if ui::close(ui, s::DISMISS)
                        .on_hover_text(s::DISMISS)
                        .clicked()
                    {
                        self.notice = None;
                    }
                });
            });
            ui.add_space(10.0);
        }
        if self.items.is_empty() {
            self.empty_state(ui);
        } else {
            let mut remove = None;
            egui::ScrollArea::vertical()
                .auto_shrink(false)
                .show(ui, |ui| {
                    for (n, item) in self.items.iter().enumerate() {
                        if row(ui, item, running) {
                            remove = Some(n);
                        }
                        ui.add_space(6.0);
                    }
                });
            if let Some(n) = remove {
                self.items.remove(n);
            }
        }
    }

    fn empty_state(&mut self, ui: &mut Ui) {
        let hot = ui.ctx().input(|i| !i.raw.hovered_files.is_empty());
        ui.vertical_centered(|ui| {
            ui.add_space((ui.available_height() * 0.5 - 150.0).max(12.0));
            ui::empty_icon(ui, hot);
            ui.add_space(14.0);
            ui.label(
                RichText::new(s::EMPTY_TITLE)
                    .size(ui::T_HEADING)
                    .color(ui::TEXT),
            );
            ui.add_space(6.0);
            ui.set_max_width(440.0);
            ui.label(RichText::new(s::EMPTY_BODY).color(ui::MUTED));
            ui.add_space(16.0);
            // Two buttons centred as a pair: their width is measured on the first frame and used from the next.
            let id = ui.scope_id().with("empty_buttons");
            let width: f32 = ui.data(|d| d.get_temp(id)).unwrap_or(0.0);
            ui.horizontal(|ui| {
                ui.add_space(((ui.available_width() - width) / 2.0).max(0.0));
                let start = ui.cursor().left();
                if ui::pill(ui, s::ADD_FILES, Kind::Primary, 15.0)
                    .on_hover_text(s::ADD_FILES_TIP)
                    .clicked()
                {
                    self.pick_files();
                }
                if ui::pill(ui, s::ADD_FOLDER, Kind::Soft, 15.0)
                    .on_hover_text(s::ADD_FOLDER_TIP)
                    .clicked()
                {
                    self.pick_folder();
                }
                let used = ui.cursor().left() - start - ui.spacing().item_spacing.x;
                if (used - width).abs() > 0.5 {
                    ui.data_mut(|d| d.insert_temp(id, used));
                    ui.ctx().request_repaint();
                }
            });
            ui.add_space(14.0);
            ui.label(ui::muted(if drops_work() {
                s::EMPTY_PASTE_DROP
            } else {
                s::EMPTY_PASTE
            }));
        });
    }

    // ---- the settings ----

    fn settings_panel(&mut self, ui: &mut Ui) {
        let running = self.run.is_some();
        if running {
            ui.label(
                RichText::new(s::SETTINGS_LOCKED)
                    .size(ui::T_CAPTION)
                    .color(ui::TEXT),
            );
            ui.add_space(12.0);
        }
        ui.add_enabled_ui(!running, |ui| {
            let set = &mut self.set;
            section(ui, s::SIZE);
            ui.label(ui::muted(s::SIZE_HELP));
            ui.add_space(8.0);
            let gap = ui.spacing().item_spacing.x;
            let width = ((ui.available_width() - gap) / 2.0).floor();
            for pair in Size::ALL.chunks(2) {
                ui.horizontal(|ui| {
                    for &size in pair {
                        let detail = size.detail((set.custom_width, set.custom_height));
                        if ui::preset_card(ui, width, size.name(), &detail, set.size == size)
                            .clicked()
                        {
                            set.size = size;
                        }
                    }
                });
            }
            if set.size == Size::Custom {
                ui.add_space(4.0);
                ui.horizontal(|ui| {
                    ui.label(s::WIDTH);
                    ui::keep_in_view(
                        &ui.add(
                            egui::DragValue::new(&mut set.custom_width)
                                .range(1..=65535)
                                .suffix(" px"),
                        ),
                    );
                    ui.add_space(10.0);
                    ui.label(s::HEIGHT);
                    ui::keep_in_view(
                        &ui.add(
                            egui::DragValue::new(&mut set.custom_height)
                                .range(1..=65535)
                                .suffix(" px"),
                        ),
                    );
                });
            }

            ui.add_space(16.0);
            section(ui, s::FORMAT);
            ui.add_space(4.0);
            // WebP is one segment: lossy, unless the Lossless box under it is ticked.
            let formats = [
                OutputFormat::Jpeg,
                OutputFormat::WebpLossy,
                OutputFormat::Avif,
                OutputFormat::Png,
                OutputFormat::Original,
            ];
            let webp = matches!(set.format, OutputFormat::Webp | OutputFormat::WebpLossy);
            let chosen = if webp {
                1
            } else {
                formats.iter().position(|f| *f == set.format).unwrap_or(0)
            };
            if let Some(n) = ui::segmented(ui, &["JPEG", "WebP", "AVIF", "PNG", s::KEEP], chosen) {
                if n != chosen {
                    set.format = formats[n].clone();
                }
            }
            if webp {
                let mut lossless = set.format == OutputFormat::Webp;
                let r = ui.checkbox(&mut lossless, s::WEBP_LOSSLESS);
                ui::keep_in_view(&r);
                if r.changed() {
                    set.format = if lossless {
                        OutputFormat::Webp
                    } else {
                        OutputFormat::WebpLossy
                    };
                }
            }
            ui.add_space(2.0);
            ui.label(ui::muted(match set.format {
                OutputFormat::Jpeg => s::FORMAT_JPEG,
                OutputFormat::Webp => s::FORMAT_WEBP,
                OutputFormat::WebpLossy => s::FORMAT_WEBP_LOSSY,
                OutputFormat::Avif => s::FORMAT_AVIF,
                OutputFormat::Png => s::FORMAT_PNG,
                OutputFormat::Original => s::FORMAT_ORIGINAL,
            }));

            ui.add_space(16.0);
            section(ui, s::QUALITY);
            let applies = set.quality_applies();
            ui.add_enabled_ui(applies, |ui| {
                ui.spacing_mut().slider_width = ui.available_width() - 64.0;
                ui::keep_in_view(&ui.add(egui::Slider::new(&mut set.quality, 1..=100)));
            });
            ui.label(ui::muted(if applies {
                s::QUALITY_HELP
            } else {
                match set.format {
                    OutputFormat::Webp => s::QUALITY_OFF_WEBP,
                    OutputFormat::Png => s::QUALITY_OFF_PNG,
                    OutputFormat::Avif => s::QUALITY_OFF_AVIF,
                    _ => s::QUALITY_OFF_KEEP,
                }
            }));

            ui.add_space(14.0);
            let summary = format!(
                "{} · {}",
                if set.out_dir.is_some() {
                    s::ANOTHER_FOLDER.trim_end_matches(':')
                } else {
                    s::NEXT_TO_ORIGINALS
                },
                exists_label(&set.on_exists)
            );
            if ui::disclosure(ui, s::CUSTOMIZE, &summary, set.customize_open).clicked() {
                set.customize_open = !set.customize_open;
            }
        });
        if self.set.customize_open {
            ui.add_enabled_ui(!running, |ui| self.customize(ui));
        }
    }

    fn customize(&mut self, ui: &mut Ui) {
        let mut choose = false;
        let set = &mut self.set;
        ui.add_space(6.0);
        section(ui, s::SAVE_TO);
        let next_to = ui.radio(set.out_dir.is_none(), s::NEXT_TO_ORIGINALS);
        ui::keep_in_view(&next_to);
        if next_to.clicked() {
            set.out_dir = None;
        }
        ui.horizontal(|ui| {
            let another = ui.radio(set.out_dir.is_some(), s::ANOTHER_FOLDER);
            ui::keep_in_view(&another);
            if another.clicked() && set.out_dir.is_none() {
                choose = true;
            }
            if ui::button(ui, s::CHOOSE, Kind::Soft).clicked() {
                choose = true;
            }
        });
        if let Some(dir) = &set.out_dir {
            ui.add(egui::Label::new(ui::muted(dir.display().to_string())).truncate())
                .on_hover_text(dir.display().to_string());
        }

        ui.add_space(12.0);
        section(ui, s::ENDING);
        let suffix = ui.add(
            egui::TextEdit::singleline(&mut set.suffix)
                .hint_text("_new")
                .desired_width(ui.available_width()),
        );
        ui::edit_menu(&suffix);
        ui::keep_in_view(&suffix);
        ui.label(ui::muted(s::ending_example(&set.suffix)));

        ui.add_space(12.0);
        section(ui, s::IF_EXISTS);
        combo(ui, "exists", exists_label(&set.on_exists), |ui| {
            for mode in [
                OverwriteMode::Skip,
                OverwriteMode::Overwrite,
                OverwriteMode::Rename,
            ] {
                let label = exists_label(&mode);
                ui.selectable_value(&mut set.on_exists, mode, label);
            }
        });

        ui.add_space(12.0);
        section(ui, s::FILTER);
        ui.add_enabled_ui(set.size != Size::Original, |ui| {
            combo(ui, "filter", filter_label(set.filter), |ui| {
                for f in [
                    ResizeFilter::CatmullRom,
                    ResizeFilter::Bilinear,
                    ResizeFilter::Lanczos3,
                ] {
                    ui.selectable_value(&mut set.filter, f, filter_label(f));
                }
            });
        });

        ui.add_space(12.0);
        section(ui, s::THREADS);
        let auto = s::threads_auto(job::auto_threads());
        let current = if set.threads == 0 {
            auto.clone()
        } else {
            set.threads.to_string()
        };
        combo(ui, "threads", &current, |ui| {
            ui.selectable_value(&mut set.threads, 0, auto);
            for n in 1..=job::cores() {
                ui.selectable_value(&mut set.threads, n, n.to_string());
            }
        });

        ui.add_space(12.0);
        section(ui, s::ANIMATED);
        ui.label(ui::muted(s::ANIMATED_NOTE));
        ui.add_enabled_ui(set.size != Size::Original, |ui| {
            combo(
                ui,
                "anim_filter",
                anim_filter_label(set.anim_filter),
                |ui| {
                    for f in [
                        AnimatedWebpResizeFilter::Bilinear,
                        AnimatedWebpResizeFilter::CatmullRom,
                        AnimatedWebpResizeFilter::Lanczos3,
                    ] {
                        ui.selectable_value(&mut set.anim_filter, f, anim_filter_label(f));
                    }
                },
            );
        });
        ui::keep_in_view(&ui.checkbox(&mut set.anim_keep_smaller, s::ANIM_KEEP_SMALLER));
        ui::keep_in_view(&ui.checkbox(&mut set.anim_keyframes, s::ANIM_KEYFRAMES));

        ui.add_space(14.0);
        if ui::button(ui, s::RESET, Kind::Ghost).clicked() {
            *set = Settings {
                zoom: set.zoom,
                customize_open: true,
                ..Default::default()
            };
        }
        ui.add_space(8.0);
        if choose {
            self.pick_out_dir();
        }
    }

    // ---- the bottom bar ----

    /// What is happening on the left, the one action on the right. Returns the height it took.
    fn action_bar(&mut self, ui: &mut Ui) -> f32 {
        const SIZE: f32 = 15.0;
        let running = self.run.is_some();
        let stopping = self.run.as_ref().is_some_and(Run::stopping);
        let (label, kind, tip, enabled) = if running {
            let label = if stopping { s::STOPPING } else { s::STOP };
            (label, Kind::Soft, s::STOP_TIP, !stopping)
        } else {
            (
                s::OPTIMIZE,
                Kind::Primary,
                s::OPTIMIZE_TIP,
                self.can_optimize(),
            )
        };
        let pill_w = ui::pill_width(ui, label, SIZE);
        let w = (ui.available_width() - pill_w - 12.0).max(80.0);
        // The text is given the height it had on the frame before, so the bar can centre it.
        let status = ui.allocate_ui_with_layout(
            vec2(w, self.status_h),
            Layout::top_down(Align::Min),
            |ui| {
                ui.set_width(w);
                self.status(ui);
            },
        );
        let text_h = status.response.rect.height();
        if (text_h - self.status_h).abs() > 0.5 {
            self.status_h = text_h;
            ui.ctx().request_repaint();
        }
        ui::push_right(ui, pill_w);
        let resp = ui.add_enabled_ui(enabled, |ui| {
            ui::pill(ui, label, kind, SIZE).on_hover_text(tip)
        });
        if resp.inner.clicked() {
            if running {
                self.stop();
            } else {
                self.optimize();
            }
        }
        text_h.max(resp.inner.rect.height())
    }

    /// The question asked before a run is stopped by Esc or by closing the window. The safe answer comes first.
    fn confirm_modal(&mut self, ctx: &egui::Context) {
        let Some(ask) = self.confirm else {
            return;
        };
        if self.run.is_none() {
            // The run ended while the question was open: nothing is left to stop.
            self.confirm = None;
            if ask == Confirm::Close {
                ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            }
            return;
        }
        let (title, body, yes) = match ask {
            Confirm::Stop => (s::STOP_TITLE, s::STOP_BODY, s::STOP),
            Confirm::Close => (s::CLOSE_TITLE, s::CLOSE_BODY, s::STOP_AND_CLOSE),
        };
        let (mut keep, mut stop) = (false, false);
        let modal = egui::Modal::new(egui::Id::NULL.with("confirm")).show(ctx, |ui| {
            ui.set_width(400.0);
            ui.label(
                RichText::new(title)
                    .size(ui::T_TITLE)
                    .strong()
                    .color(ui::TEXT),
            );
            ui.add_space(6.0);
            ui.add(egui::Label::new(RichText::new(body).color(ui::MUTED)).wrap());
            ui.add_space(14.0);
            ui.horizontal(|ui| {
                keep = ui::button(ui, s::KEEP_OPTIMIZING, Kind::Primary).clicked();
                stop = ui::button(ui, yes, Kind::Danger).clicked();
            });
        });
        if stop {
            self.confirm = None;
            self.stop();
            if ask == Confirm::Close {
                self.quit = true;
            }
        } else if keep || modal.should_close() {
            self.confirm = None;
        }
    }

    fn status(&self, ui: &mut Ui) {
        if let Some(run) = &self.run {
            let mine: Vec<&Item> = self
                .items
                .iter()
                .filter(|i| run.keys.contains(&i.key))
                .collect();
            let over = mine
                .iter()
                .filter(|i| !matches!(i.state, State::Waiting | State::Working { .. }))
                .count();
            let part: f32 = mine
                .iter()
                .map(|i| match i.state {
                    State::Waiting => 0.0,
                    State::Working { done, total } => done as f32 / total.max(1) as f32,
                    _ => 1.0,
                })
                .sum();
            ui.label(RichText::new(s::working(over, mine.len())).color(ui::TEXT));
            ui::bar(ui, Some(part / mine.len().max(1) as f32), ui::ACCENT);
            ui.label(ui::muted(format_elapsed(self.started.elapsed().as_secs())));
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs(1));
        } else if let Some(problem) = self.set.problem() {
            ui.add(egui::Label::new(RichText::new(problem).color(ui::DANGER)).wrap());
        } else if let Some(t) = &self.last {
            let saved = if t.before == 0 {
                0
            } else {
                100 - (t.after as i128 * 100 / t.before as i128) as i64
            };
            ui.label(
                RichText::new(s::finished(
                    t.files,
                    &format_size(t.before),
                    &format_size(t.after),
                    saved,
                ))
                .color(ui::TEXT),
            );
            ui.label(ui::muted(format_elapsed(t.secs)));
        } else {
            let pending: Vec<&Item> = self.pending().collect();
            let bytes: u64 = pending.iter().map(|i| i.bytes).sum();
            if !pending.is_empty() {
                ui.label(
                    RichText::new(format!(
                        "{} · {}",
                        s::files_count(pending.len()),
                        format_size(bytes)
                    ))
                    .color(ui::TEXT),
                );
            }
        }
    }
}

/// One file of the list. Returns true when its remove button was pressed.
fn row(ui: &mut Ui, item: &Item, running: bool) -> bool {
    let mut remove = false;
    let name = item
        .path
        .file_name()
        .map(|n| n.to_string_lossy().into_owned())
        .unwrap_or_else(|| item.key.clone());
    let folder = item
        .path
        .parent()
        .map(|p| p.display().to_string())
        .unwrap_or_default();
    let (status, color) = match &item.state {
        State::Waiting if running => (s::WAITING.to_owned(), ui::MUTED),
        State::Waiting => (format_size(item.bytes), ui::MUTED),
        State::Working { done, total } => (s::pages(*done, *total), ui::ACCENT_TEXT),
        State::Done { before, after, .. } if after <= before => (
            format!(
                "−{}%",
                100 - (*after as u128 * 100 / (*before).max(1) as u128)
            ),
            ui::SUCCESS,
        ),
        State::Done { before, after, .. } => (
            format!(
                "+{}%",
                (*after as u128 * 100 / (*before).max(1) as u128) - 100
            ),
            ui::WARN,
        ),
        State::Skipped => (s::SKIPPED.to_owned(), ui::WARN),
        State::Failed(_) => (s::FAILED.to_owned(), ui::DANGER),
        State::Stopped => (s::STOPPED.to_owned(), ui::MUTED),
    };
    let (detail, detail_color) = match &item.state {
        State::Done {
            before,
            after,
            output,
        } => (
            format!(
                "{} → {} · {}",
                format_size(*before),
                format_size(*after),
                output
                    .file_name()
                    .map(|n| n.to_string_lossy().into_owned())
                    .unwrap_or_default()
            ),
            ui::MUTED,
        ),
        State::Skipped => (s::SKIPPED_DETAIL.to_owned(), ui::MUTED),
        State::Failed(msg) => (msg.clone(), ui::TEXT),
        _ => (folder.clone(), ui::MUTED),
    };
    ui::card(ui, ui::CARD, Stroke::NONE, |ui| {
        ui.horizontal(|ui| {
            // Name, state, remove button: added in the order they are read, the name taking what is left.
            let gap = ui.spacing().item_spacing.x;
            let tail =
                ui::label_width(ui, &status) + if running { 0.0 } else { gap + ui::SMALL_BUTTON };
            let name_w = (ui.available_width() - tail - gap).max(40.0);
            ui.allocate_ui_with_layout(
                vec2(name_w, ui::SMALL_BUTTON),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.set_width(name_w);
                    ui.add(egui::Label::new(RichText::new(&name).color(ui::TEXT)).truncate())
                        .on_hover_text(item.key.as_str());
                },
            );
            ui.label(RichText::new(status).color(color));
            if !running && ui::close(ui, s::REMOVE).on_hover_text(s::REMOVE).clicked() {
                remove = true;
            }
        });
        let failed = matches!(item.state, State::Failed(_));
        let label = egui::Label::new(
            RichText::new(detail)
                .size(ui::T_CAPTION)
                .color(detail_color),
        );
        ui.add(if failed {
            label.wrap()
        } else {
            label.truncate()
        });
        if let State::Working { done, total } = item.state {
            ui.add_space(4.0);
            ui::bar(ui, Some(done as f32 / total.max(1) as f32), ui::ACCENT);
        }
    });
    remove
}

fn section(ui: &mut Ui, title: &str) {
    ui.label(
        RichText::new(title)
            .size(ui::T_BODY)
            .strong()
            .color(ui::TEXT),
    );
}

fn combo(ui: &mut Ui, id: &str, selected: &str, add: impl FnOnce(&mut Ui)) {
    let combo = egui::ComboBox::from_id_salt(id)
        .selected_text(selected)
        .width(ui.available_width())
        .show_ui(ui, add);
    ui::keep_in_view(&combo.response);
}

fn exists_label(mode: &OverwriteMode) -> &'static str {
    match mode {
        OverwriteMode::Skip => s::EXISTS_SKIP,
        OverwriteMode::Overwrite => s::EXISTS_REPLACE,
        OverwriteMode::Rename => s::EXISTS_KEEP_BOTH,
    }
}

fn filter_label(f: ResizeFilter) -> &'static str {
    match f {
        ResizeFilter::CatmullRom => s::FILTER_CATMULL,
        ResizeFilter::Bilinear => s::FILTER_BILINEAR,
        ResizeFilter::Lanczos3 => s::FILTER_LANCZOS,
    }
}

fn anim_filter_label(f: AnimatedWebpResizeFilter) -> &'static str {
    match f {
        AnimatedWebpResizeFilter::CatmullRom => s::FILTER_CATMULL,
        AnimatedWebpResizeFilter::Bilinear => s::FILTER_BILINEAR,
        AnimatedWebpResizeFilter::Lanczos3 => s::FILTER_LANCZOS,
    }
}

impl eframe::App for App {
    fn ui(&mut self, ui: &mut Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        // Closing mid-run would kill the core before it removes its work file, leaving a hidden partial file
        // next to the comics. The window asks first; on yes it stops, and closes when the core has returned.
        if self.run.is_some() && ctx.input(|i| i.viewport().close_requested()) {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            if !self.quit {
                self.confirm = Some(Confirm::Close);
            }
        }
        self.pump();
        ui::track_input_mode(&ctx);
        self.shortcuts(&ctx);
        self.drops(&ctx);

        egui::Panel::top("title")
            .exact_size(ui::TITLE_HEIGHT)
            .frame(Frame::new().fill(ui::TITLE))
            .show_separator_line(false)
            .show(ui, |ui| {
                ui::title_bar(
                    ui,
                    s::APP_NAME,
                    ui::TitleLabels {
                        minimize: s::MINIMIZE,
                        maximize: s::MAXIMIZE,
                        restore: s::RESTORE,
                        close: s::CLOSE_WINDOW,
                    },
                )
            });
        // The bar and the settings panel only keep their room here. What they hold is added after the list of files,
        // because the Tab key follows the order things are added in: the files, then the settings, then the action,
        // the order they are read in.
        let bar = egui::Panel::bottom("actions")
            .exact_size(self.bar_inner + 24.0)
            .resizable(false)
            .frame(Frame::new().fill(ui::PANEL))
            .show(ui, |_| {})
            .response
            .rect;
        let side = egui::Panel::right("settings")
            .exact_size(SIDE_WIDTH)
            .resizable(false)
            .frame(Frame::new().fill(ui::PANEL))
            .show(ui, |_| {})
            .response
            .rect;
        let central = egui::CentralPanel::default()
            .frame(Frame::new().fill(ui::BG).inner_margin(Margin::same(16)))
            .show(ui, |ui| {
                self.files_panel(ui);
            });
        let mut side_ui = ui.new_child(
            UiBuilder::new()
                .id_salt("settings")
                .max_rect(Rect::from_min_max(
                    side.min + vec2(16.0, 14.0),
                    side.max - vec2(4.0, 14.0),
                ))
                .layout(Layout::top_down(Align::Min)),
        );
        // The scroll bar floats over the content, so the content keeps a gutter for it.
        egui::ScrollArea::vertical()
            .auto_shrink(false)
            .show(&mut side_ui, |ui| {
                Frame::new()
                    .inner_margin(Margin {
                        left: 0,
                        right: 14,
                        top: 0,
                        bottom: 0,
                    })
                    .show(ui, |ui| self.settings_panel(ui));
            });
        let mut bar_ui = ui.new_child(
            UiBuilder::new()
                .id_salt("actions")
                .max_rect(bar.shrink2(vec2(16.0, 12.0)))
                .layout(Layout::left_to_right(Align::Center)),
        );
        let used = self.action_bar(&mut bar_ui);
        if (used - self.bar_inner).abs() > 0.5 {
            self.bar_inner = used;
            ctx.request_repaint();
        }
        self.confirm_modal(&ctx);
        if ctx.input(|i| !i.raw.hovered_files.is_empty()) {
            let rect = central.response.rect.shrink(8.0);
            let p = ctx.layer_painter(egui::LayerId::new(
                egui::Order::Foreground,
                egui::Id::unique("drop"),
            ));
            p.rect(
                rect,
                14,
                ui::ACCENT_DIM.gamma_multiply(0.92),
                Stroke::new(2.0, ui::ACCENT),
                egui::StrokeKind::Inside,
            );
            p.text(
                rect.center(),
                egui::Align2::CENTER_CENTER,
                s::DROP_HERE,
                egui::FontId::proportional(ui::T_HEADING),
                ui::TEXT,
            );
        }
        // On macOS the system's frame draws the edge and does the resizing.
        if !cfg!(target_os = "macos") {
            ui::resize_edges(&ctx);
            ui::border(&ctx);
        }
        self.remember(&ctx);
    }
}
