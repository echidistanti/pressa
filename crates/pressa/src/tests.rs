//! The window driven without a screen: the names a screen reader meets, what the keyboard reaches and does, and the
//! question before a run is stopped.

use crate::app::{self, Confirm, Pressa};
use crate::job::{Run, State};
use crate::look::{Accent, Mode};
use crate::settings::{Settings, Size};
use crate::strings as s;
use cbz_tools_optimizer_core::OutputFormat;
use gpui_kit::base::Root;
use gpui_kit::prelude::*;
use gpui_kit::test::{ElementSnapshot, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{
    AnyWindowHandle, App, ClipboardItem, ElementId, Entity, Role, TestAppContext, Window, px, size,
};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

/// The window and the one who uses it. Each gesture is an update of its own, because what follows from it (an event
/// between two controls, the focus arriving, a scroll) happens when the update ends.
struct Stage<'a> {
    cx: &'a mut TestAppContext,
    window: AnyWindowHandle,
    app: Entity<Pressa>,
}

impl<'a> Stage<'a> {
    fn new(cx: &'a mut TestAppContext, set: Settings, files: Vec<PathBuf>) -> Stage<'a> {
        cx.update(|cx| {
            gpui_kit::init(cx);
            crate::skin::apply(Mode::Dark, Accent::default(), 1.0, cx);
            app::bind_keys(cx);
        });
        let mut app = None;
        let window = cx.open_window(size(px(1060.0), px(720.0)), |window, cx| {
            let view = cx.new(|cx| Pressa::new(set, files, window, cx));
            app = Some(view.clone());
            Root::new(view, window, cx)
        });
        let mut stage = Stage {
            cx,
            window: window.into(),
            app: app.expect("the window was built"),
        };
        // Focus arrives only in a window that is in front.
        stage.window(|window, _| window.activate_window());
        stage.settle();
        stage
    }

    fn window<R>(&mut self, act: impl FnOnce(&mut Window, &mut App) -> R) -> R {
        let out = self
            .cx
            .update_window(self.window, |_, window, cx| act(window, cx))
            .unwrap();
        self.cx.run_until_parked();
        out
    }

    /// Draws until nothing moves any more: a control that hands the focus on needs a second frame.
    fn settle(&mut self) {
        for _ in 0..3 {
            self.window(|window, cx| window.render_frame(cx));
        }
    }

    fn press(&mut self, key: &str) {
        self.window(|window, cx| window.press(key, cx));
        self.settle();
    }

    fn input(&mut self, text: &str) {
        self.window(|window, cx| window.input(text, cx));
        self.settle();
    }

    fn click(&mut self, id: impl Into<ElementId>) {
        self.window(|window, cx| window.click(id, cx));
        self.settle();
    }

    fn copy(&mut self, text: String) {
        self.window(|_, cx| cx.write_to_clipboard(ClipboardItem::new_string(text)));
    }

    /// Asks something of the state of the window.
    fn ask<R>(&mut self, about: impl FnOnce(&Pressa) -> R) -> R {
        let app = self.app.clone();
        self.window(|_, cx| about(app.read(cx)))
    }

    fn change(&mut self, act: impl FnOnce(&mut Pressa)) {
        let app = self.app.clone();
        self.window(|_, cx| {
            app.update(cx, |app, cx| {
                act(app);
                cx.notify();
            })
        });
        self.settle();
    }

    fn may_close(&mut self) -> bool {
        let app = self.app.clone();
        let may = self.window(|window, cx| app.update(cx, |app, cx| app.may_close(window, cx)));
        self.settle();
        may
    }

    /// The control the keyboard is on.
    fn focused(&mut self) -> Option<ElementSnapshot> {
        self.window(|window, _| {
            window
                .elements()
                .into_iter()
                .find(|e| is_control(e) && e.try_focused() == Ok(Some(true)))
        })
    }

    /// The name of the control the keyboard goes to with one more Tab.
    fn next(&mut self) -> String {
        self.press("tab");
        let here = self.focused();
        here.and_then(|e| e.label().map(str::to_owned))
            .unwrap_or_else(|| "nothing".into())
    }

    /// Presses Tab until the control with this name has the keyboard.
    fn tab_to(&mut self, name: &str) -> ElementSnapshot {
        let mut met = Vec::new();
        for _ in 0..60 {
            let here = self.next();
            if here == name {
                return self.focused().unwrap();
            }
            met.push(here);
        }
        panic!("Tab never reached {name:?}, only {met:?}");
    }
}

/// Empty files with the names of comics, enough to stand in the list.
fn comics(folder: &str, names: &[&str]) -> Vec<PathBuf> {
    let dir = std::env::temp_dir().join(format!("pressa-test-{folder}"));
    std::fs::create_dir_all(&dir).unwrap();
    names
        .iter()
        .map(|name| {
            let path = dir.join(name);
            std::fs::write(&path, b"x").unwrap();
            path
        })
        .collect()
}

/// The keys of a shortcut with Ctrl, or Cmd on macOS.
fn main_key(key: &str) -> String {
    let main = if cfg!(target_os = "macos") {
        "cmd"
    } else {
        "ctrl"
    };
    format!("{main}-{key}")
}

fn is_control(e: &ElementSnapshot) -> bool {
    matches!(
        e.role(),
        Some(
            Role::Button
                | Role::RadioButton
                | Role::CheckBox
                | Role::Slider
                | Role::SpinButton
                | Role::TextInput
        )
    )
}

#[gpui_kit::test]
fn every_control_has_a_name_for_a_screen_reader(cx: &mut TestAppContext) {
    let set = Settings {
        size: Size::Custom,
        format: OutputFormat::WebpLossy,
        customize_open: true,
        ..Default::default()
    };
    let mut stage = Stage::new(cx, set, comics("names", &["Volume 1.cbz"]));
    stage.change(|app| app.notice = Some(s::not_supported(2)));
    let found: Vec<(Role, String)> = stage.window(|window, _| {
        window
            .elements()
            .iter()
            .filter(|e| is_control(e))
            .map(|e| (e.role().unwrap(), e.label().unwrap_or_default().to_owned()))
            .collect()
    });
    for (role, want) in [
        (Role::Button, s::ADD_FILES),
        (Role::Button, s::ADD_FOLDER),
        (Role::Button, s::DISMISS),
        (Role::Button, s::REMOVE),
        (Role::RadioButton, "Kindle, 1264 × 1680"),
        (Role::RadioButton, "iPad, 2048 × 1536"),
        (Role::SpinButton, s::WIDTH),
        (Role::SpinButton, s::HEIGHT),
        (Role::RadioButton, "WebP"),
        (Role::CheckBox, s::WEBP_LOSSLESS),
        (Role::Slider, s::QUALITY),
        (Role::SpinButton, s::QUALITY),
        (Role::Button, s::CUSTOMIZE),
        (Role::RadioButton, s::NEXT_TO_ORIGINALS),
        (Role::Button, s::CHOOSE),
        (Role::Button, "Resize Filter: Sharp (Catmull-Rom)"),
        (Role::CheckBox, s::ANIM_KEYFRAMES),
        (Role::Button, s::RESET),
        (Role::Button, s::OPTIMIZE),
    ] {
        assert!(
            found.iter().any(|(r, n)| *r == role && n == want),
            "no {role:?} named {want:?}, found {found:?}"
        );
    }
    assert!(
        found.iter().all(|(_, n)| !n.is_empty()),
        "a control without a name: {found:?}"
    );
}

#[gpui_kit::test]
fn tab_goes_through_the_files_then_the_settings_then_the_action(cx: &mut TestAppContext) {
    let set = Settings {
        customize_open: true,
        ..Default::default()
    };
    let mut stage = Stage::new(cx, set, comics("tab", &["Volume 1.cbz"]));
    for name in [
        s::ADD_FILES,
        s::ADD_FOLDER,
        s::REMOVE,
        "iPad, 2048 × 1536",
        "Original, No resizing",
        "JPEG",
        s::KEEP,
        s::QUALITY,
        s::CUSTOMIZE,
        s::ENDING,
    ] {
        stage.tab_to(name);
    }
    let reset = stage.tab_to(s::RESET);
    let bottom = f32::from(reset.bounds().bottom());
    assert!(
        (48.0..=648.0).contains(&bottom),
        "the settings scroll to what Tab reaches, not to {bottom}"
    );
    for name in s::LOOKS {
        assert_eq!(stage.next(), name);
    }
    stage.tab_to(s::OPTIMIZE);
    assert_eq!(stage.next(), s::ADD_FILES, "and round again");
}

#[gpui_kit::test]
fn a_run_is_never_stopped_without_asking(cx: &mut TestAppContext) {
    let files = comics("ask", &["Volume 1.cbz", "Volume 2.cbz"]);
    let mut stage = Stage::new(cx, Settings::default(), files);
    assert!(stage.may_close(), "nothing is running yet");
    let cancel = Arc::new(AtomicBool::new(false));
    let flag = cancel.clone();
    stage.change(|app| {
        app.items[0].state = State::Working { done: 1, total: 4 };
        app.run = Some(Run {
            cancel: flag,
            keys: app.items.iter().map(|i| i.key.clone()).collect(),
        });
    });
    assert!(
        stage.window(|window, _| window.try_find_by_label(s::REMOVE).is_none()),
        "a file in a run stays in the list"
    );
    stage.press("escape");
    assert_eq!(stage.ask(|app| app.confirm), Some(Confirm::Stop));
    stage.press("escape");
    assert_eq!(
        stage.ask(|app| app.confirm),
        None,
        "a second Esc keeps going"
    );
    assert!(!cancel.load(Ordering::Acquire));

    assert!(!stage.may_close());
    assert_eq!(stage.ask(|app| app.confirm), Some(Confirm::Close));
    // The safe answer is the first the keyboard meets, and the keyboard stays inside the question.
    assert_eq!(stage.next(), s::KEEP_OPTIMIZING);
    assert_eq!(stage.next(), s::STOP_AND_CLOSE);
    assert_eq!(stage.next(), s::KEEP_OPTIMIZING);
    stage.click("stop");
    assert_eq!(stage.ask(|app| app.confirm), None);
    assert!(cancel.load(Ordering::Acquire));
    assert!(
        stage.ask(|app| app.running()),
        "it goes on until the core returns"
    );
}

#[gpui_kit::test]
fn paths_are_pasted_in_the_list_and_text_in_the_field(cx: &mut TestAppContext) {
    let set = Settings {
        customize_open: true,
        ..Default::default()
    };
    let files = comics("paste", &["Volume 1.cbz", "notes.txt"]);
    let mut stage = Stage::new(cx, set, Vec::new());
    stage.copy(format!(
        "\"{}\"\n{}",
        files[0].display(),
        files[1].display()
    ));
    stage.press(&main_key("v"));
    assert_eq!(stage.ask(|app| app.items.len()), 1);
    assert_eq!(
        stage.ask(|app| app.notice.clone()),
        Some(s::not_supported(1))
    );

    stage.tab_to(s::ENDING);
    stage.copy("_small".into());
    stage.press("end");
    stage.press(&main_key("v"));
    assert_eq!(stage.ask(|app| app.set.suffix.clone()), "_new_small");
    assert_eq!(stage.ask(|app| app.items.len()), 1);
}

#[gpui_kit::test]
fn a_number_is_typed_stepped_and_kept(cx: &mut TestAppContext) {
    let set = Settings {
        size: Size::Custom,
        ..Default::default()
    };
    let mut stage = Stage::new(cx, set, Vec::new());
    let field = stage.tab_to(s::WIDTH);
    assert_eq!(
        field.role(),
        Some(Role::TextInput),
        "Tab opens it for typing"
    );
    stage.input("1200");
    assert_eq!(stage.ask(|app| app.set.custom_width), 1200);
    stage.press("up");
    assert_eq!(stage.ask(|app| app.set.custom_width), 1201);
    stage.press("enter");
    let field = stage.focused().expect("the box keeps the keyboard");
    assert_eq!(field.role(), Some(Role::SpinButton));
    assert_eq!(field.numeric_value(), Some(1201.0));
    let height = stage.tab_to(s::HEIGHT);
    assert_eq!(height.role(), Some(Role::TextInput));
}

#[gpui_kit::test]
fn the_settings_answer_to_clicks_and_keys(cx: &mut TestAppContext) {
    let mut stage = Stage::new(cx, Settings::default(), Vec::new());
    stage.click(("size", 3usize));
    assert_eq!(stage.ask(|app| app.set.size), Size::Kindle);
    stage.click(("format", 1usize));
    assert_eq!(
        stage.ask(|app| app.set.format.clone()),
        OutputFormat::WebpLossy
    );
    stage.click("lossless");
    assert_eq!(stage.ask(|app| app.set.format.clone()), OutputFormat::Webp);
    stage.click("lossless");
    assert_eq!(
        stage.ask(|app| app.set.format.clone()),
        OutputFormat::WebpLossy
    );

    let slider = stage.tab_to(s::QUALITY);
    assert_eq!(slider.role(), Some(Role::Slider));
    stage.press("left");
    assert_eq!(stage.ask(|app| app.set.quality), 84);
    stage.press("home");
    assert_eq!(stage.ask(|app| app.set.quality), 1);

    stage.press(&main_key("="));
    assert_eq!(stage.ask(|app| app.set.zoom), 1.1);
    stage.press(&main_key("0"));
    assert_eq!(stage.ask(|app| app.set.zoom), 1.0);
}

#[gpui_kit::test]
fn finished_files_leave_the_list_together(cx: &mut TestAppContext) {
    let files = comics("clear", &["a.cbz", "b.cbz", "c.cbz"]);
    let mut stage = Stage::new(cx, Settings::default(), files);
    stage.change(|app| {
        app.items[0].state = State::Skipped;
        app.items[2].state = State::Stopped;
    });
    stage.click("clear");
    assert_eq!(stage.ask(|app| app.items.len()), 2);
    assert!(
        stage.window(|window, _| window.try_find("clear").is_none()),
        "nothing left to clear"
    );
    stage.click(("remove", 0usize));
    let left = stage.ask(|app| app.items[0].path.clone());
    assert!(left.ends_with("c.cbz"));
    assert!(stage.ask(|app| app.can_optimize()));
}

#[gpui_kit::test]
fn the_look_is_chosen_with_the_keyboard_and_a_reset_leaves_it(cx: &mut TestAppContext) {
    let set = Settings {
        customize_open: true,
        mode: Mode::Dark,
        ..Default::default()
    };
    let mut stage = Stage::new(cx, set, Vec::new());
    stage.tab_to("Light");
    stage.press("enter");
    assert_eq!(stage.ask(|app| app.set.mode), Mode::Light);
    assert!(!crate::skin::is_dark());
    // Past "Dark", the sixth of the colours.
    stage.tab_to("Dark");
    for _ in 0..6 {
        stage.press("tab");
    }
    stage.press("enter");
    assert_eq!(stage.ask(|app| app.set.accent), Accent::Green);
    stage.tab_to(s::RESET);
    stage.press("enter");
    assert_eq!(
        stage.ask(|app| (app.set.mode, app.set.accent)),
        (Mode::Light, Accent::Green)
    );
}
