//! The window driven without a screen: the names a screen reader meets, what the keyboard reaches and does, and the
//! question before a run is stopped.

use crate::app::{self, Confirm, Pressa};
use crate::job::{Run, State};
use crate::settings::{Settings, Size};
use crate::strings as s;
use cbz_tools_optimizer_core::OutputFormat;
use gpui_kit::base::Root;
use gpui_kit::prelude::*;
use gpui_kit::test::{ElementSnapshot, TestQueryExt as _, TestWindowExt as _};
use gpui_kit::{AnyWindowHandle, ClipboardItem, Entity, Role, TestAppContext, Window, px, size};
use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

fn open(
    cx: &mut TestAppContext,
    set: Settings,
    files: Vec<PathBuf>,
) -> (AnyWindowHandle, Entity<Pressa>) {
    cx.update(|cx| {
        gpui_kit::init(cx);
        crate::skin::apply(1.0, cx);
        app::bind_keys(cx);
    });
    let mut app = None;
    let window = cx.open_window(size(px(1060.0), px(720.0)), |window, cx| {
        let view = cx.new(|cx| Pressa::new(set, files, window, cx));
        app = Some(view.clone());
        Root::new(view, window, cx)
    });
    (window.into(), app.expect("the window was built"))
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

/// The control the keyboard is on.
fn focused(window: &Window) -> Option<ElementSnapshot> {
    window
        .elements()
        .into_iter()
        .find(|e| is_control(e) && e.try_focused() == Ok(Some(true)))
}

/// Presses Tab until the control with this name has the keyboard.
fn tab_to(name: &str, window: &mut Window, cx: &mut gpui_kit::App) -> ElementSnapshot {
    let mut met = Vec::new();
    for _ in 0..60 {
        window.press("tab", cx);
        window.render_frame(cx);
        let here = focused(window);
        let label = here.as_ref().and_then(|e| e.label()).unwrap_or("nothing");
        if label == name {
            return here.unwrap();
        }
        met.push(label.to_owned());
    }
    panic!("Tab never reached {name:?}, only {met:?}");
}

#[gpui_kit::test]
fn every_control_has_a_name_for_a_screen_reader(cx: &mut TestAppContext) {
    let set = Settings {
        size: Size::Custom,
        format: OutputFormat::WebpLossy,
        customize_open: true,
        ..Default::default()
    };
    let (window, app) = open(cx, set, comics("names", &["Volume 1.cbz"]));
    cx.update_window(window, |_, window, cx| {
        app.update(cx, |app, _| app.notice = Some(s::not_supported(2)));
        window.render_frame(cx);
        let found: Vec<(Role, String)> = window
            .elements()
            .iter()
            .filter(|e| is_control(e))
            .map(|e| (e.role().unwrap(), e.label().unwrap_or_default().to_owned()))
            .collect();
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
    })
    .unwrap();
}

#[gpui_kit::test]
fn tab_goes_through_the_files_then_the_settings_then_the_action(cx: &mut TestAppContext) {
    let set = Settings {
        customize_open: true,
        ..Default::default()
    };
    let (window, _) = open(cx, set, comics("tab", &["Volume 1.cbz"]));
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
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
            tab_to(name, window, cx);
        }
        let reset = tab_to(s::RESET, window, cx);
        assert!(reset.visible(), "the settings scroll to what Tab reaches");
        window.press("tab", cx);
        window.render_frame(cx);
        let last = focused(window).expect("a control has the keyboard");
        assert_eq!(last.label(), Some(s::OPTIMIZE));
        window.press("tab", cx);
        window.render_frame(cx);
        let first = focused(window).expect("a control has the keyboard");
        assert_eq!(first.label(), Some(s::ADD_FILES), "and round again");
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_run_is_never_stopped_without_asking(cx: &mut TestAppContext) {
    let (window, app) = open(
        cx,
        Settings::default(),
        comics("ask", &["Volume 1.cbz", "Volume 2.cbz"]),
    );
    let cancel = Arc::new(AtomicBool::new(false));
    cx.update_window(window, |_, window, cx| {
        app.update(cx, |app, cx| {
            assert!(app.may_close(window, cx), "nothing is running yet");
            app.items[0].state = State::Working { done: 1, total: 4 };
            app.run = Some(Run {
                cancel: cancel.clone(),
                keys: app.items.iter().map(|i| i.key.clone()).collect(),
            });
            cx.notify();
        });
        window.render_frame(cx);
        assert!(
            window.try_find_by_label(s::REMOVE).is_none(),
            "a file in a run stays in the list"
        );
        window.press("escape", cx);
        assert_eq!(app.read(cx).confirm, Some(Confirm::Stop));
        window.press("escape", cx);
        assert_eq!(app.read(cx).confirm, None, "a second Esc keeps going");
        assert!(!cancel.load(Ordering::Acquire));

        let closes = app.update(cx, |app, cx| app.may_close(window, cx));
        assert!(!closes);
        window.render_frame(cx);
        assert_eq!(app.read(cx).confirm, Some(Confirm::Close));
        // The safe answer is the first the keyboard meets, and the keyboard stays inside the question.
        for name in [s::KEEP_OPTIMIZING, s::STOP_AND_CLOSE, s::KEEP_OPTIMIZING] {
            window.press("tab", cx);
            window.render_frame(cx);
            let here = focused(window).expect("a button of the question");
            assert_eq!(here.label(), Some(name));
        }
        window.click("stop", cx);
        assert_eq!(app.read(cx).confirm, None);
        assert!(cancel.load(Ordering::Acquire));
        assert!(app.read(cx).running(), "it goes on until the core returns");
    })
    .unwrap();
}

#[gpui_kit::test]
fn paths_are_pasted_in_the_list_and_text_in_the_field(cx: &mut TestAppContext) {
    let set = Settings {
        customize_open: true,
        ..Default::default()
    };
    let (window, app) = open(cx, set, Vec::new());
    let files = comics("paste", &["Volume 1.cbz", "notes.txt"]);
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let text = format!("\"{}\"\n{}", files[0].display(), files[1].display());
        cx.write_to_clipboard(ClipboardItem::new_string(text));
        window.press(&main_key("v"), cx);
        assert_eq!(app.read(cx).items.len(), 1);
        assert_eq!(app.read(cx).notice, Some(s::not_supported(1)));

        tab_to(s::ENDING, window, cx);
        cx.write_to_clipboard(ClipboardItem::new_string("_small".into()));
        window.press("end", cx);
        window.press(&main_key("v"), cx);
        assert_eq!(app.read(cx).set.suffix, "_new_small");
        assert_eq!(app.read(cx).items.len(), 1);
    })
    .unwrap();
}

#[gpui_kit::test]
fn a_number_is_typed_stepped_and_kept(cx: &mut TestAppContext) {
    let set = Settings {
        size: Size::Custom,
        ..Default::default()
    };
    let (window, app) = open(cx, set, Vec::new());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        let field = tab_to(s::WIDTH, window, cx);
        assert_eq!(
            field.role(),
            Some(Role::TextInput),
            "Tab opens it for typing"
        );
        window.input("1200", cx);
        assert_eq!(app.read(cx).set.custom_width, 1200);
        window.press("up", cx);
        assert_eq!(app.read(cx).set.custom_width, 1201);
        window.press("enter", cx);
        window.render_frame(cx);
        let field = focused(window).expect("the box keeps the keyboard");
        assert_eq!(field.role(), Some(Role::SpinButton));
        assert_eq!(field.numeric_value(), Some(1201.0));
        let height = tab_to(s::HEIGHT, window, cx);
        assert_eq!(height.role(), Some(Role::TextInput));
    })
    .unwrap();
}

#[gpui_kit::test]
fn the_settings_answer_to_clicks_and_keys(cx: &mut TestAppContext) {
    let (window, app) = open(cx, Settings::default(), Vec::new());
    cx.update_window(window, |_, window, cx| {
        window.render_frame(cx);
        window.click(("size", 3usize), cx);
        assert_eq!(app.read(cx).set.size, Size::Kindle);
        window.click(("format", 1usize), cx);
        assert_eq!(app.read(cx).set.format, OutputFormat::WebpLossy);
        window.click("lossless", cx);
        assert_eq!(app.read(cx).set.format, OutputFormat::Webp);
        window.click("lossless", cx);
        assert_eq!(app.read(cx).set.format, OutputFormat::WebpLossy);

        let slider = tab_to(s::QUALITY, window, cx);
        assert_eq!(slider.role(), Some(Role::Slider));
        window.press("left", cx);
        assert_eq!(app.read(cx).set.quality, 84);
        window.press("home", cx);
        assert_eq!(app.read(cx).set.quality, 1);

        window.press(&main_key("="), cx);
        assert_eq!(app.read(cx).set.zoom, 1.1);
        window.press(&main_key("0"), cx);
        assert_eq!(app.read(cx).set.zoom, 1.0);
    })
    .unwrap();
}

#[gpui_kit::test]
fn finished_files_leave_the_list_together(cx: &mut TestAppContext) {
    let (window, app) = open(
        cx,
        Settings::default(),
        comics("clear", &["a.cbz", "b.cbz", "c.cbz"]),
    );
    cx.update_window(window, |_, window, cx| {
        app.update(cx, |app, cx| {
            app.items[0].state = State::Skipped;
            app.items[2].state = State::Stopped;
            cx.notify();
        });
        window.render_frame(cx);
        window.click("clear", cx);
        assert_eq!(app.read(cx).items.len(), 2);
        assert!(window.try_find("clear").is_none(), "nothing left to clear");
        window.click(("remove", 0usize), cx);
        let left = app.read(cx).items[0].path.clone();
        assert!(left.ends_with("c.cbz"));
        assert!(app.read(cx).can_optimize());
    })
    .unwrap();
}
