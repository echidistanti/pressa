//! The window: the list of files on the left, the settings on the right, the action at the bottom. Here is what it
//! holds and what it does; the three regions are drawn in `files.rs`, `options.rs` and `bar.rs`, and the question asked
//! before a run is stopped in `question.rs`.

use crate::job::{self, Item, Msg, Run, State};
use crate::options::Controls;
use crate::settings::Settings;
use crate::skin::{self, col, u};
use crate::strings as s;
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, FocusHandle, KeyBinding, ListAlignment, ListState, Menu, MenuItem, Task, Window,
    div, px,
};
use std::path::PathBuf;
use std::sync::mpsc::{Receiver, Sender, channel};
use std::time::{Duration, Instant};

const ZOOM: std::ops::RangeInclusive<f32> = 0.8..=2.0;

gpui_kit::actions!(
    pressa,
    [
        AddFiles, AddFolder, PastePaths, Optimize, Cancel, ZoomIn, ZoomOut, ZoomReset, Quit, Hide,
        HideOthers, ShowAll
    ]
);

pub struct Pressa {
    pub set: Settings,
    saved: Settings,
    /// The write of the settings waiting for them to stop moving.
    save_soon: Option<Task<()>>,
    /// The controls of the settings that keep a state of their own.
    pub controls: Controls,
    pub items: Vec<Item>,
    /// The rows as the list draws them: their heights and how far they are scrolled.
    pub rows: ListState,
    pub run: Option<Run>,
    /// Reads what the run sends; there is one only during a run.
    watch: Option<Task<()>>,
    pub started: Instant,
    /// The seconds the bottom bar last showed.
    shown_secs: u64,
    pub last: Option<Totals>,
    pub notice: Option<String>,
    /// The window was asked to close during a run: it closes once the run has stopped.
    quit: bool,
    /// A question open over the window before a run is stopped.
    pub confirm: Option<Confirm>,
    /// Where the keyboard is when no control has it, so the shortcuts always have somewhere to arrive.
    focus: FocusHandle,
    pub question_focus: FocusHandle,
    /// What had the focus before the question opened.
    before_question: Option<FocusHandle>,
    tx: Sender<Msg>,
    rx: Receiver<Msg>,
}

/// Why a run might stop: Esc was pressed, or the window was asked to close.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Confirm {
    Stop,
    Close,
}

/// What the last run did, for the bottom bar.
pub struct Totals {
    pub files: usize,
    pub before: u64,
    pub after: u64,
    pub secs: u64,
}

pub fn zoom_in_range(zoom: f32) -> f32 {
    zoom.clamp(*ZOOM.start(), *ZOOM.end())
}

/// The shortcuts of the window, with Ctrl, or Cmd on macOS. A text field that has the focus keeps the keys it uses
/// itself, such as Ctrl+V, because its own bindings are nearer to the focus.
pub fn bind_keys(cx: &mut App) {
    use gpui_kit::component::input::{Copy, Cut, Paste};
    macro_rules! key {
        ($keys:literal, $action:expr, $place:expr) => {{
            let keys = if cfg!(target_os = "macos") {
                concat!("cmd-", $keys)
            } else {
                concat!("ctrl-", $keys)
            };
            KeyBinding::new(keys, $action, Some($place))
        }};
    }
    cx.bind_keys([
        key!("o", AddFiles, "Pressa"),
        key!("shift-o", AddFolder, "Pressa"),
        key!("v", PastePaths, "Pressa"),
        key!("enter", Optimize, "Pressa"),
        // A text field has a use of its own for this one, so it is taken from there too.
        key!("enter", Optimize, "Input"),
        KeyBinding::new("escape", Cancel, Some("Pressa")),
        key!("=", ZoomIn, "Pressa"),
        key!("shift-=", ZoomIn, "Pressa"),
        key!("+", ZoomIn, "Pressa"),
        key!("add", ZoomIn, "Pressa"),
        key!("-", ZoomOut, "Pressa"),
        key!("subtract", ZoomOut, "Pressa"),
        key!("0", ZoomReset, "Pressa"),
        // The library binds these already, and after them the old ones with Insert and Delete: its menus show whichever
        // comes last.
        key!("x", Cut, "Input"),
        key!("c", Copy, "Input"),
        key!("v", Paste, "Input"),
    ]);
    crate::number::bind_keys(cx);
    if cfg!(target_os = "macos") {
        // The menu every Mac program has, with the keys that go with it.
        cx.bind_keys([
            KeyBinding::new("cmd-q", Quit, None),
            KeyBinding::new("cmd-h", Hide, None),
            KeyBinding::new("alt-cmd-h", HideOthers, None),
        ]);
        cx.on_action(|_: &Hide, cx| cx.hide());
        cx.on_action(|_: &HideOthers, cx| cx.hide_other_apps());
        cx.on_action(|_: &ShowAll, cx| cx.unhide_other_apps());
        cx.set_menus([Menu::new(s::APP_NAME).items([
            MenuItem::action(s::MENU_HIDE, Hide),
            MenuItem::action(s::MENU_HIDE_OTHERS, HideOthers),
            MenuItem::action(s::MENU_SHOW_ALL, ShowAll),
            MenuItem::separator(),
            MenuItem::action(s::MENU_QUIT, Quit),
        ])]);
    }
}

impl Pressa {
    pub fn new(
        set: Settings,
        open: Vec<PathBuf>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Pressa {
        let (tx, rx) = channel();
        cx.observe_window_appearance(window, |app: &mut Self, _, cx| app.dress(cx))
            .detach();
        let mut app = Pressa {
            saved: set.clone(),
            save_soon: None,
            controls: Controls::new(&set, window, cx),
            set,
            items: Vec::new(),
            rows: ListState::new(0, ListAlignment::Top, px(400.0)).measure_all(),
            run: None,
            watch: None,
            started: Instant::now(),
            shown_secs: 0,
            last: None,
            notice: None,
            quit: false,
            confirm: None,
            focus: cx.focus_handle(),
            question_focus: cx.focus_handle(),
            before_question: None,
            tx,
            rx,
        };
        if !open.is_empty() {
            app.add(open, cx);
        }
        app.focus.focus(window, cx);

        // Closing mid-run would kill the core before it removes its work file, leaving a hidden partial file next to
        // the comics. The window asks first; on yes it stops, and closes when the core has returned.
        let me = cx.weak_entity();
        window.on_window_should_close(cx, move |window, cx| {
            me.update(cx, |app, cx| app.may_close(window, cx))
                .unwrap_or(true)
        });
        if cfg!(target_os = "macos") {
            let (me, handle) = (cx.weak_entity(), window.window_handle());
            App::on_action(cx, move |_: &Quit, cx| {
                let me = me.clone();
                // The action can arrive while the window is being updated, so it waits for that to end.
                cx.defer(move |cx| {
                    let go = handle
                        .update(cx, |_, window, cx| {
                            me.update(cx, |app, cx| app.may_close(window, cx))
                                .unwrap_or(true)
                        })
                        .unwrap_or(true);
                    if go {
                        cx.quit();
                    }
                });
            });
        }
        app
    }

    pub fn running(&self) -> bool {
        self.run.is_some()
    }

    pub fn add(&mut self, paths: Vec<PathBuf>, cx: &mut Context<Self>) {
        // shortcut: folders are walked on the window's thread; fine for a library on a local disk, move it to
        // the background if slow network folders become a case.
        let old = self.items.len();
        let refused = job::add(&mut self.items, paths, &self.set.suffix);
        self.rows.splice(old..old, self.items.len() - old);
        self.notice = (refused > 0).then(|| s::not_supported(refused));
        cx.notify();
    }

    pub fn remove(&mut self, n: usize, cx: &mut Context<Self>) {
        if n < self.items.len() && !self.running() {
            self.items.remove(n);
            self.rows.splice(n..n + 1, 0);
            cx.notify();
        }
    }

    pub fn clear_finished(&mut self, cx: &mut Context<Self>) {
        self.items.retain(|i| !i.state.finished());
        self.rows.reset(self.items.len());
        cx.notify();
    }

    /// Takes what the run has sent. Called ten times a second during a run.
    fn pump(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let before: Vec<_> = self
            .items
            .iter()
            .map(|i| std::mem::discriminant(&i.state))
            .collect();
        let (mut news, mut over) = (false, false);
        while let Ok(msg) = self.rx.try_recv() {
            news = true;
            match msg {
                Msg::Progress(ev) => {
                    job::apply(&mut self.items, ev);
                }
                Msg::Finished => over = true,
            }
        }
        if over && let Some(run) = self.run.take() {
            self.finish(&run, window, cx);
        }
        // A row changes height with its state: the progress bar comes and goes, and a reason can take more lines.
        for (n, old) in before.iter().enumerate() {
            if *old != std::mem::discriminant(&self.items[n].state) {
                self.rows.remeasure_items(n..n + 1);
            }
        }
        let secs = self.started.elapsed().as_secs();
        if news || secs != self.shown_secs {
            self.shown_secs = secs;
            cx.notify();
        }
    }

    /// The core returned.
    fn finish(&mut self, run: &Run, window: &mut Window, cx: &mut Context<Self>) {
        job::close_run(&mut self.items, run);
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
        // The run ended while the question was open: nothing is left to stop.
        let asked = self.confirm;
        self.close_question(window, cx);
        if self.quit || asked == Some(Confirm::Close) {
            self.save_now();
            window.remove_window();
        }
    }

    /// Files that a run would take: everything not already done or skipped.
    pub fn pending(&self) -> impl Iterator<Item = &Item> {
        self.items.iter().filter(|i| !i.state.finished())
    }

    pub fn can_optimize(&self) -> bool {
        self.run.is_none() && self.set.problem().is_none() && self.pending().next().is_some()
    }

    pub fn optimize(&mut self, window: &mut Window, cx: &mut Context<Self>) {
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
        self.rows.remeasure();
        cx.notify();
        if paths.is_empty() {
            return;
        }
        self.save_now();
        self.last = None;
        self.notice = None;
        self.started = Instant::now();
        self.shown_secs = 0;
        self.run = Some(job::start(paths, self.set.to_config(), self.tx.clone()));
        self.watch = Some(cx.spawn_in(window, async move |app, cx| {
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(100))
                    .await;
                let goes_on = app.update_in(cx, |app, window, cx| {
                    app.pump(window, cx);
                    app.running()
                });
                if !matches!(goes_on, Ok(true)) {
                    break;
                }
            }
        }));
    }

    pub fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(run) = &self.run {
            run.stop();
            cx.notify();
        }
    }

    // ---- closing, and the question before it ----

    /// Whether the window can close at once. During a run it can't: it asks, and closes by itself later.
    pub fn may_close(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        if self.run.is_none() {
            self.save_now();
            return true;
        }
        if !self.quit {
            self.ask(Confirm::Close, window, cx);
        }
        false
    }

    fn ask(&mut self, what: Confirm, window: &mut Window, cx: &mut Context<Self>) {
        if self.confirm.is_none() {
            self.before_question = window.focused(cx);
            self.question_focus.focus(window, cx);
        }
        self.confirm = Some(what);
        cx.notify();
    }

    pub fn close_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.confirm.take().is_some() {
            let back = self.before_question.take();
            back.unwrap_or_else(|| self.focus.clone()).focus(window, cx);
            cx.notify();
        }
    }

    /// The answer that stops the run.
    pub fn stop_from_question(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.confirm == Some(Confirm::Close) {
            self.quit = true;
        }
        self.close_question(window, cx);
        self.stop(cx);
    }

    /// Esc answers an open question with the safe answer. During a run it asks before stopping: a key pressed to close
    /// a tooltip or a menu should not end the work. Otherwise it is left to whoever else wants it.
    fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.confirm.is_some() {
            self.close_question(window, cx);
        } else if self.run.as_ref().is_some_and(|run| !run.stopping()) {
            self.ask(Confirm::Stop, window, cx);
        } else if self.run.is_none() {
            cx.propagate();
        }
    }

    // ---- ways in ----

    /// Shows a dialog of the system and goes on with its answer; the window keeps drawing meanwhile. Asked from the
    /// main thread, which is where macOS wants it.
    fn dialog<T: 'static>(
        &self,
        asked: impl Future<Output = Option<T>> + 'static,
        then: impl FnOnce(&mut Self, T, &mut Context<Self>) + 'static,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |app, cx| {
            if let Some(answer) = asked.await {
                app.update(cx, |app, cx| then(app, answer, cx)).ok();
            }
        })
        .detach();
    }

    pub fn pick_files(&mut self, cx: &mut Context<Self>) {
        // Both cases: on Linux the filter of the file dialog tells letters apart.
        let ext = [
            "cbz", "zip", "cbr", "rar", "epub", "CBZ", "ZIP", "CBR", "RAR", "EPUB",
        ];
        let asked = rfd::AsyncFileDialog::new()
            .set_title(s::PICK_FILES)
            .add_filter(s::ARCHIVES, &ext)
            .pick_files();
        self.dialog(
            asked,
            |app, files, cx| {
                app.add(files.iter().map(|f| f.path().to_path_buf()).collect(), cx);
            },
            cx,
        );
    }

    pub fn pick_folder(&mut self, cx: &mut Context<Self>) {
        let asked = rfd::AsyncFileDialog::new()
            .set_title(s::PICK_FOLDER)
            .pick_folder();
        self.dialog(
            asked,
            |app, dir, cx| app.add(vec![dir.path().to_path_buf()], cx),
            cx,
        );
    }

    pub fn pick_out_dir(&mut self, cx: &mut Context<Self>) {
        let mut d = rfd::AsyncFileDialog::new().set_title(s::PICK_OUT_DIR);
        if let Some(dir) = self.set.out_dir.as_ref().filter(|d| d.is_dir()) {
            d = d.set_directory(dir);
        }
        self.dialog(
            d.pick_folder(),
            |app, dir, cx| {
                app.set.out_dir = Some(dir.path().to_path_buf());
                app.changed(cx);
            },
            cx,
        );
    }

    /// Files copied in a file manager, or paths copied as text.
    fn paste(&mut self, cx: &mut Context<Self>) {
        let mut paths = skin::clipboard_files(cx);
        if paths.is_empty() {
            let text = cx.read_from_clipboard().and_then(|item| item.text());
            paths = job::pasted_paths(&text.unwrap_or_default());
        }
        if !paths.is_empty() {
            self.add(paths, cx);
        }
    }

    // ---- settings ----

    /// Called after every change of a setting. The file is written once they stop moving: not at every step of a
    /// slider being dragged.
    pub fn changed(&mut self, cx: &mut Context<Self>) {
        cx.notify();
        self.save_soon = Some(cx.spawn(async move |app, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(400))
                .await;
            app.update(cx, |app, _| app.save_now()).ok();
        }));
    }

    fn save_now(&mut self) {
        if self.set != self.saved {
            // The tests change settings too, and they must not touch the ones of whoever runs them.
            if !cfg!(test) {
                self.set.save();
            }
            self.saved = self.set.clone();
        }
    }

    /// Puts the colours and the size on: after a choice, or when the system changes its appearance.
    pub fn dress(&self, cx: &mut Context<Self>) {
        skin::apply(self.set.mode, self.set.accent, self.set.zoom, cx);
        cx.notify();
    }

    fn zoom_to(&mut self, zoom: f32, cx: &mut Context<Self>) {
        // Steps of 10%, without the crumbs that adding tenths leaves.
        let zoom = zoom_in_range((zoom * 10.0).round() / 10.0);
        if zoom != self.set.zoom {
            self.set.zoom = zoom;
            self.dress(cx);
            self.rows.remeasure();
            self.changed(cx);
        }
    }
}

impl Render for Pressa {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if window.focused(cx).is_none() {
            let focus = self.focus.clone();
            window.defer(cx, move |window, cx| {
                if window.focused(cx).is_none() {
                    focus.focus(window, cx);
                }
            });
        }
        let labels = skin::TitleLabels {
            minimize: s::MINIMIZE.into(),
            maximize: s::MAXIMIZE.into(),
            restore: s::RESTORE.into(),
            close: s::CLOSE_WINDOW.into(),
        };
        let me = cx.weak_entity();
        let title = skin::title_bar(s::APP_NAME, labels, window, move |window, cx| {
            let go = me.update(cx, |app, cx| app.may_close(window, cx));
            if go.unwrap_or(true) {
                window.remove_window();
            }
        });
        // While a question is open only its own keys work.
        let free = self.confirm.is_none();
        // The Tab key follows the order things are added in: the files, then the settings, then the action, which is
        // the order they are read in.
        let root = div()
            .id("pressa")
            .key_context("Pressa")
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .flex_col()
            .bg(col(skin::BG))
            .text_color(col(skin::TEXT))
            .text_size(u(skin::T_BODY))
            .line_height(skin::line_height(cx))
            .when(free, |root| {
                root.on_action(cx.listener(|app, _: &AddFiles, _, cx| app.pick_files(cx)))
                    .on_action(cx.listener(|app, _: &AddFolder, _, cx| app.pick_folder(cx)))
                    .on_action(cx.listener(|app, _: &PastePaths, _, cx| app.paste(cx)))
                    .on_action(
                        cx.listener(|app, _: &Optimize, window, cx| app.optimize(window, cx)),
                    )
            })
            .on_action(cx.listener(|app, _: &Cancel, window, cx| app.cancel(window, cx)))
            .on_action(cx.listener(|app, _: &ZoomIn, _, cx| app.zoom_to(app.set.zoom + 0.1, cx)))
            .on_action(cx.listener(|app, _: &ZoomOut, _, cx| app.zoom_to(app.set.zoom - 0.1, cx)))
            .on_action(cx.listener(|app, _: &ZoomReset, _, cx| app.zoom_to(1.0, cx)))
            .child(title)
            .child(
                div()
                    .flex()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(self.files_panel(window, cx))
                    .child(self.options_panel(window, cx)),
            )
            .child(self.action_bar(window, cx));
        let me = cx.weak_entity();
        skin::drop_zone(root, move |files, _, cx| {
            me.update(cx, |app, cx| app.add(files, cx)).ok();
        })
        .children(self.question(window, cx))
    }
}
