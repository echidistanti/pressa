#![cfg_attr(windows, windows_subsystem = "windows")]
//! Temporary: a sampler of the shared controls, to see them before the window is built on them.

mod brand;
mod skin;

use gpui_kit::component::{
    Disableable as _, TitleBar, h_flex, scroll::ScrollableElement as _, v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, SharedString, Window, div, px};
use skin::{Kind, u};

struct Sampler {
    n: usize,
    open: bool,
    files: Vec<std::path::PathBuf>,
}

impl Render for Sampler {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let labels = skin::TitleLabels {
            minimize: "Minimize".into(),
            maximize: "Maximize".into(),
            restore: "Restore".into(),
            close: "Close".into(),
        };
        let bar: TitleBar =
            skin::title_bar("Pressa", labels, window, |window, _| window.remove_window());
        let set = |this: gpui_kit::WeakEntity<Self>| {
            move |n: usize, _: &mut Window, cx: &mut App| {
                this.update(cx, |s, cx| {
                    s.n = n;
                    cx.notify();
                })
                .ok();
            }
        };
        let me = cx.entity().downgrade();
        let body = v_flex()
            .flex_1()
            .min_h_0()
            .p(u(16.0))
            .gap(u(12.0))
            .child(
                h_flex()
                    .gap(u(8.0))
                    .child(skin::pill("a", "Add Files…", Kind::Primary, 15.0, cx).tooltip("Tip"))
                    .child(skin::pill("b", "Add Folder…", Kind::Soft, 15.0, cx))
                    .child(skin::button("c", "Clear", Kind::Ghost, cx))
                    .child(skin::button("d", "Stop", Kind::Danger, cx))
                    .child(skin::button("e", "Off", Kind::Primary, cx).disabled(true))
                    .child(skin::chip("Done", skin::SUCCESS))
                    .child(skin::close("x", "Remove", |_, _, _| {})),
            )
            .child(skin::segmented(
                "seg",
                &["JPEG", "WebP", "AVIF"],
                self.n,
                true,
                set(me.clone()),
            ))
            .child(h_flex().gap(u(8.0)).children((0..2).map(|n| {
                let mark = (n == 1).then(|| SharedString::from("modified"));
                skin::choice_card(
                    ("card", n),
                    "Kindle",
                    "1264 × 1680",
                    self.n == n,
                    true,
                    mark,
                )
                .flex_1()
                .on_click(cx.listener(move |s, _, _, cx| {
                    s.n = n;
                    cx.notify();
                }))
            })))
            .child(
                skin::tab_strip()
                    .child(skin::tab("t0", "File", self.n == 0, 0, 15.0))
                    .child(skin::tab("t1", "Queue", self.n != 0, 3, 15.0)),
            )
            .child(
                skin::disclosure("dis", "Customize", "Next to the originals", self.open, true)
                    .on_click(cx.listener(|s, _, _, cx| {
                        s.open = !s.open;
                        cx.notify();
                    })),
            )
            .child(skin::combo(
                "combo",
                "Filter",
                vec!["One".into(), "Two".into()],
                self.n.min(1),
                true,
                set(me),
            ))
            .child(skin::bar("bar", Some(0.4), brand::ACCENT, cx))
            .child(skin::bar("busy", None, brand::ACCENT, cx))
            .child(
                skin::card(Some(skin::WARN))
                    .child(skin::section("Files"))
                    .child(skin::muted(format!(
                        "{} dropped, {} copied",
                        self.files.len(),
                        skin::clipboard_files(cx).len()
                    )))
                    .children(
                        self.files
                            .iter()
                            .map(|f| skin::muted(f.display().to_string())),
                    ),
            );
        let me = cx.entity().downgrade();
        skin::drop_target(
            div()
                .id("root")
                .size_full()
                .flex()
                .flex_col()
                .child(bar)
                .child(body.overflow_y_scrollbar()),
            "Drop to add",
            move |files, _, cx| {
                me.update(cx, |s, cx| {
                    s.files.extend(files);
                    cx.notify();
                })
                .ok();
            },
        )
    }
}

fn main() {
    gpui_kit::application()
        .with_assets(gpui_kit::assets::Assets)
        .run(|cx| {
            gpui_kit::init(cx);
            skin::apply(1.0, cx);
            let options =
                skin::window_options("pressa", "Pressa", [1060.0, 720.0], [820.0, 560.0], cx);
            gpui_kit::open_window(options, cx, |_, cx| {
                cx.new(|_| Sampler {
                    n: 0,
                    open: false,
                    files: Vec::new(),
                })
            })
            .detach_and_log_err(cx);
            cx.activate(true);
            let _ = px(0.0);
        });
}
