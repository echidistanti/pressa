//! The settings, on the right of the window: size, format, quality and what waits under Customize.

use crate::app::Pressa;
use crate::brand::ACCENT_TEXT;
use crate::icons::Glyph;
use crate::job;
use crate::look::Mode;
use crate::number::{Changed, NumberField};
use crate::settings::{Settings, Size};
use crate::skin::{
    self, EDGE, FIELD, HOVER, Kind, LINE, PANEL, T_BODY, T_CAPTION, TEXT, WRITE, col, u,
};
use crate::strings as s;
use crate::widgets::{self, section, tip};
use cbz_tools_optimizer_core::{
    AnimatedWebpResizeFilter, OutputFormat, OverwriteMode, ResizeFilter,
};
use gpui_kit::base::{Slider, SliderIndicator, SliderTrack};
use gpui_kit::component::{
    input::{Copy, Cut, Input, InputEvent, InputState, Paste},
    scroll::ScrollableElement as _,
    slider::{SliderEvent, SliderState},
    v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, Div, Entity, FocusHandle, Focusable as _, ScrollHandle, SharedString,
    Subscription, Window, div, px, relative,
};

const SIDE_WIDTH: f32 = 360.0;
/// The room of the quality slider: the panel less its margins and the box with the number.
const SLIDER_WIDTH: f32 = 262.0;
/// Half of the slider's handle, which stops inside the ends of the track.
const HANDLE: f32 = 9.0;

/// The controls that keep a state of their own: a text being typed, a slider being dragged.
pub struct Controls {
    quality: Entity<SliderState>,
    quality_focus: FocusHandle,
    quality_box: Entity<NumberField>,
    width: Entity<NumberField>,
    height: Entity<NumberField>,
    ending: Entity<InputState>,
    scroll: ScrollHandle,
    _heard: Vec<Subscription>,
}

impl Controls {
    pub fn new(set: &Settings, window: &mut Window, cx: &mut Context<Pressa>) -> Controls {
        let quality = cx.new(|_| {
            SliderState::new()
                .min(1.0)
                .max(100.0)
                .step(1.0)
                .default_value(f32::from(set.quality))
        });
        let quality_box = cx.new(|cx| {
            // A pixel is worth here what it is worth on the slider beside it.
            let speed = 99.0 / (SLIDER_WIDTH - 2.0 * HANDLE);
            NumberField::new(
                s::QUALITY,
                "",
                set.quality.into(),
                1..=100,
                speed,
                window,
                cx,
            )
        });
        let mut size = |label, value, cx: &mut Context<Pressa>| {
            cx.new(|cx| NumberField::new(label, " px", value, 1..=65535, 1.0, window, cx))
        };
        let width = size(s::WIDTH, set.custom_width, cx);
        let height = size(s::HEIGHT, set.custom_height, cx);
        let ending = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("_new")
                .default_value(set.suffix.clone())
        });
        let heard = vec![
            cx.subscribe_in(
                &quality,
                window,
                |app, _, event: &SliderEvent, _window, cx| {
                    if let SliderEvent::Change(value) = event {
                        app.set.quality = value.end().round() as u8;
                        let quality = app.set.quality.into();
                        app.controls
                            .quality_box
                            .update(cx, |field, cx| field.set(quality, cx));
                        app.changed(cx);
                    }
                },
            ),
            cx.subscribe_in(
                &quality_box,
                window,
                |app, _, Changed(value): &Changed, window, cx| {
                    app.set.quality = *value as u8;
                    let value = *value as f32;
                    app.controls
                        .quality
                        .update(cx, |slider, cx| slider.set_value(value, window, cx));
                    app.changed(cx);
                },
            ),
            cx.subscribe(&width, |app, _, Changed(value): &Changed, cx| {
                app.set.custom_width = *value;
                app.changed(cx);
            }),
            cx.subscribe(&height, |app, _, Changed(value): &Changed, cx| {
                app.set.custom_height = *value;
                app.changed(cx);
            }),
            cx.subscribe(&ending, |app, ending, event: &InputEvent, cx| {
                if let InputEvent::Change = event {
                    app.set.suffix = ending.read(cx).value().to_string();
                    app.changed(cx);
                }
            }),
        ];
        Controls {
            quality,
            quality_focus: cx.focus_handle(),
            quality_box,
            width,
            height,
            ending,
            scroll: ScrollHandle::new(),
            _heard: heard,
        }
    }
}

impl Pressa {
    /// Shows in the controls that keep a state the settings as they are now, after something else changed them.
    fn refresh_controls(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let (c, set) = (&self.controls, &self.set);
        let quality = set.quality;
        c.quality.update(cx, |slider, cx| {
            slider.set_value(f32::from(quality), window, cx);
        });
        for (field, value) in [
            (&c.quality_box, quality.into()),
            (&c.width, set.custom_width),
            (&c.height, set.custom_height),
        ] {
            field.update(cx, |field, cx| field.set(value, cx));
        }
        let suffix = set.suffix.clone();
        c.ending
            .update(cx, |text, cx| text.set_value(suffix, window, cx));
    }

    /// Changes the settings from a control.
    fn choose(&mut self, change: impl FnOnce(&mut Settings), cx: &mut Context<Self>) {
        change(&mut self.set);
        self.changed(cx);
    }

    pub fn options_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let running = self.running();
        let settings = v_flex()
            .w_full()
            .gap(u(6.0))
            // During a run the settings are shown and cannot be touched.
            .when(running, |d| d.opacity(0.5))
            .children(self.size_and_format(!running, window, cx))
            .children(self.quality(!running, window, cx))
            .children(self.customize(!running, window, cx));
        let page = v_flex()
            .w_full()
            // The scroll bar floats over the content, so the content keeps a gutter for it.
            .pl(u(15.0))
            .pr(u(14.0))
            .when(running, |page| {
                page.child(
                    skin::text(s::SETTINGS_LOCKED, T_CAPTION, TEXT)
                        .w_full()
                        .mb(u(18.0)),
                )
            })
            .child(settings);
        div()
            .flex()
            .flex_col()
            .flex_none()
            .w(u(SIDE_WIDTH))
            .h_full()
            .py(u(14.0))
            .pr(u(4.0))
            .border_l_1()
            .border_color(col(LINE))
            .bg(col(PANEL))
            .child(
                div()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .relative()
                    .child(
                        div()
                            .id("settings")
                            .size_full()
                            .overflow_y_scroll()
                            .track_scroll(&self.controls.scroll)
                            .child(page),
                    )
                    .vertical_scrollbar(&self.controls.scroll),
            )
    }

    fn size_and_format(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let mut out = vec![
            section(s::SIZE).into_any_element(),
            // It fills the line to the last pixel: some of the gutter is for fonts a little wider.
            skin::muted(s::SIZE_HELP).mr(u(-10.0)).into_any_element(),
        ];
        let custom = (self.set.custom_width, self.set.custom_height);
        for (row, pair) in Size::ALL.chunks(2).enumerate() {
            let mut cards = div()
                .flex()
                .w_full()
                .gap(u(8.0))
                .when(row == 0, |d| d.mt(u(8.0)));
            for (n, &size) in pair.iter().enumerate() {
                let card = widgets::preset_card(
                    ("size", row * 2 + n),
                    size.name(),
                    size.detail(custom),
                    self.set.size == size,
                    enabled,
                    window,
                    cx,
                );
                cards = cards.child(card.on_click(cx.listener(move |app, _, _, cx| {
                    app.choose(|set| set.size = size, cx);
                })));
            }
            out.push(cards.into_any_element());
        }
        if self.set.size == Size::Custom {
            let (width, height) = (&self.controls.width, &self.controls.height);
            out.push(
                div()
                    .flex()
                    .items_center()
                    .gap(u(8.0))
                    .mt(u(4.0))
                    .child(skin::text(s::WIDTH, T_BODY, TEXT))
                    .child(number(width, enabled, cx))
                    .child(skin::text(s::HEIGHT, T_BODY, TEXT).ml(u(10.0)))
                    .child(number(height, enabled, cx))
                    .into_any_element(),
            );
        }

        out.push(section(s::FORMAT).mt(u(16.0)).into_any_element());
        // WebP is one segment: lossy, unless the Lossless box under it is ticked.
        const FORMATS: [OutputFormat; 5] = [
            OutputFormat::Jpeg,
            OutputFormat::WebpLossy,
            OutputFormat::Avif,
            OutputFormat::Png,
            OutputFormat::Original,
        ];
        let webp = matches!(
            self.set.format,
            OutputFormat::Webp | OutputFormat::WebpLossy
        );
        let chosen = if webp {
            1
        } else {
            FORMATS
                .iter()
                .position(|f| *f == self.set.format)
                .unwrap_or(0)
        };
        let me = cx.weak_entity();
        let segments = widgets::segmented(
            "format",
            &["JPEG", "WebP", "AVIF", "PNG", s::KEEP],
            chosen,
            enabled,
            move |n, _, cx| {
                if n != chosen {
                    me.update(cx, |app, cx| {
                        app.choose(|set| set.format = FORMATS[n].clone(), cx);
                    })
                    .ok();
                }
            },
            window,
            cx,
        );
        out.push(segments.mt(u(4.0)).into_any_element());
        if webp {
            let lossless = self.set.format == OutputFormat::Webp;
            let tick = widgets::check("lossless", s::WEBP_LOSSLESS, lossless, enabled, window, cx);
            out.push(
                tick.on_click(cx.listener(move |app, _, _, cx| {
                    let format = if lossless {
                        OutputFormat::WebpLossy
                    } else {
                        OutputFormat::Webp
                    };
                    app.choose(|set| set.format = format, cx);
                }))
                .into_any_element(),
            );
        }
        let about = match self.set.format {
            OutputFormat::Jpeg => s::FORMAT_JPEG,
            OutputFormat::Webp => s::FORMAT_WEBP,
            OutputFormat::WebpLossy => s::FORMAT_WEBP_LOSSY,
            OutputFormat::Avif => s::FORMAT_AVIF,
            OutputFormat::Png => s::FORMAT_PNG,
            OutputFormat::Original => s::FORMAT_ORIGINAL,
        };
        out.push(skin::muted(about).mt(u(2.0)).into_any_element());
        out
    }

    fn quality(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let applies = self.set.quality_applies();
        let about = if applies {
            s::QUALITY_HELP
        } else {
            match self.set.format {
                OutputFormat::Webp => s::QUALITY_OFF_WEBP,
                OutputFormat::Png => s::QUALITY_OFF_PNG,
                OutputFormat::Avif => s::QUALITY_OFF_AVIF,
                _ => s::QUALITY_OFF_KEEP,
            }
        };
        let on = enabled && applies;
        let row = div()
            .flex()
            .items_start()
            .gap(u(8.0))
            .when(!applies, |d| d.opacity(0.5))
            .child(self.slider(on, window))
            .child(number(&self.controls.quality_box, on, cx));
        vec![
            section(s::QUALITY).mt(u(16.0)).into_any_element(),
            row.into_any_element(),
            skin::muted(about).into_any_element(),
        ]
    }

    /// The slider alone: a track and an upright handle that stops inside its ends.
    fn slider(&self, enabled: bool, window: &Window) -> Slider {
        let state = &self.controls.quality;
        let part = f32::from(self.set.quality.clamp(1, 100) - 1) / 99.0;
        let focus = self.controls.quality_focus.clone().tab_stop(enabled);
        let keyboard = focus.is_focused(window) && window.last_input_was_keyboard();
        let handle = div()
            .absolute()
            .top_0()
            .left(relative(part))
            .ml(u(-HANDLE))
            .w(u(2.0 * HANDLE))
            .h(u(24.0))
            .rounded(u(HANDLE))
            .border(px(if keyboard { 2.0 } else { 1.0 }))
            .border_color(col(if keyboard { ACCENT_TEXT } else { TEXT }))
            .bg(col(FIELD))
            .when(enabled, |h| h.group_hover("slider", |s| s.bg(col(HOVER))));
        let rail = div()
            .absolute()
            .left_0()
            .right_0()
            .top(u(11.0))
            .h(u(8.0))
            .rounded(u(4.0))
            .bg(col(FIELD));
        Slider::new(state)
            .accessibility_label(s::QUALITY)
            .disabled(!enabled)
            .track_focus(&focus)
            .flex_none()
            .w(u(SLIDER_WIDTH))
            .h(u(30.0))
            .child(
                SliderTrack::new(state)
                    .disabled(!enabled)
                    .group("slider")
                    .relative()
                    .flex()
                    .items_center()
                    .size_full()
                    .when(enabled, |t| t.cursor_pointer())
                    .child(rail)
                    .child(
                        SliderIndicator::new(state)
                            .relative()
                            .flex_1()
                            .h(u(24.0))
                            .mx(u(HANDLE))
                            .child(handle),
                    ),
            )
    }

    fn customize(
        &mut self,
        enabled: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let set = self.set.clone();
        let summary = format!(
            "{} · {}",
            if set.out_dir.is_some() {
                s::ANOTHER_FOLDER.trim_end_matches(':')
            } else {
                s::NEXT_TO_ORIGINALS
            },
            exists_label(&set.on_exists)
        );
        let open = set.customize_open;
        let head = widgets::disclosure(
            "customize",
            s::CUSTOMIZE,
            summary,
            open,
            enabled,
            window,
            cx,
        )
        .mt(u(14.0))
        .on_click(cx.listener(move |app, _, _, cx| {
            app.choose(|set| set.customize_open = !open, cx);
        }));
        let mut out = vec![head.into_any_element()];
        if !open {
            return out;
        }

        out.push(section(s::SAVE_TO).mt(u(6.0)).into_any_element());
        let elsewhere = set.out_dir.is_some();
        let beside = widgets::radio(
            "beside",
            s::NEXT_TO_ORIGINALS,
            !elsewhere,
            enabled,
            window,
            cx,
        );
        out.push(
            beside
                .on_click(cx.listener(|app, _, _, cx| {
                    app.choose(|set| set.out_dir = None, cx);
                }))
                .into_any_element(),
        );
        let another = widgets::radio(
            "elsewhere",
            s::ANOTHER_FOLDER,
            elsewhere,
            enabled,
            window,
            cx,
        )
        .on_click(cx.listener(move |app, _, _, cx| {
            if !elsewhere {
                app.pick_out_dir(cx);
            }
        }));
        let choose = widgets::button(
            "choose",
            (Glyph::FolderPen, s::CHOOSE),
            Kind::Soft,
            enabled,
            window,
            cx,
        )
        .on_click(cx.listener(|app, _, _, cx| app.pick_out_dir(cx)));
        out.push(
            div()
                .flex()
                .items_start()
                .gap(u(8.0))
                .child(another)
                .child(choose)
                .into_any_element(),
        );
        if let Some(dir) = &set.out_dir {
            let dir = dir.display().to_string();
            out.push(
                skin::muted(dir.clone())
                    .id("out-dir")
                    .w_full()
                    .truncate()
                    .tooltip(tip(dir))
                    .into_any_element(),
            );
        }

        out.push(section(s::ENDING).mt(u(12.0)).into_any_element());
        out.push(self.ending(enabled, window, cx).into_any_element());
        out.push(skin::muted(s::ending_example(&set.suffix)).into_any_element());

        out.push(section(s::IF_EXISTS).mt(u(12.0)).into_any_element());
        out.push(self.combo(
            "exists",
            s::IF_EXISTS,
            &named(&EXISTS, exists_label),
            &set.on_exists,
            enabled,
            |set, mode| set.on_exists = mode,
            cx,
        ));

        // With the original size nothing is resized, so the two filters have nothing to do.
        let resizes = set.size != Size::Original;
        out.push(section(s::FILTER).mt(u(12.0)).into_any_element());
        let filters = self.combo(
            "filter",
            s::FILTER,
            &named(&FILTERS, filter_label),
            &set.filter,
            enabled && resizes,
            |set, f| set.filter = f,
            cx,
        );
        out.push(dimmed(!resizes, filters));

        out.push(section(s::THREADS).mt(u(12.0)).into_any_element());
        let mut threads: Vec<(usize, SharedString)> =
            vec![(0, s::threads_auto(job::auto_threads()).into())];
        threads.extend((1..=job::cores()).map(|n| (n, n.to_string().into())));
        out.push(self.combo(
            "threads",
            s::THREADS,
            &threads,
            &set.threads,
            enabled,
            |set, n| set.threads = n,
            cx,
        ));

        out.push(section(s::ANIMATED).mt(u(12.0)).into_any_element());
        out.push(skin::muted(s::ANIMATED_NOTE).into_any_element());
        let filters = self.combo(
            "anim_filter",
            s::ANIMATED,
            &named(&ANIM_FILTERS, anim_filter_label),
            &set.anim_filter,
            enabled && resizes,
            |set, f| set.anim_filter = f,
            cx,
        );
        out.push(dimmed(!resizes, filters));
        let smaller = widgets::check(
            "anim_smaller",
            s::ANIM_KEEP_SMALLER,
            set.anim_keep_smaller,
            enabled,
            window,
            cx,
        );
        out.push(
            smaller
                .on_click(cx.listener(|app, _, _, cx| {
                    app.choose(|set| set.anim_keep_smaller = !set.anim_keep_smaller, cx);
                }))
                .into_any_element(),
        );
        let keyframes = widgets::check(
            "anim_keyframes",
            s::ANIM_KEYFRAMES,
            set.anim_keyframes,
            enabled,
            window,
            cx,
        );
        out.push(
            keyframes
                .on_click(cx.listener(|app, _, _, cx| {
                    app.choose(|set| set.anim_keyframes = !set.anim_keyframes, cx);
                }))
                .into_any_element(),
        );

        let reset = widgets::button(
            "reset",
            (Glyph::RotateCcw, s::RESET),
            Kind::Ghost,
            enabled,
            window,
            cx,
        )
        .self_start()
        .mt(u(14.0))
        .mb(u(14.0))
        .on_click(cx.listener(|app, _, window, cx| {
            app.choose(
                |set| {
                    *set = Settings {
                        zoom: set.zoom,
                        mode: set.mode,
                        accent: set.accent,
                        customize_open: true,
                        ..Default::default()
                    };
                },
                cx,
            );
            app.refresh_controls(window, cx);
        }));
        out.push(reset.into_any_element());

        // How the window looks, which no run depends on: a reset leaves it, and it can be changed at any time.
        out.push(section(s::LOOK).into_any_element());
        let me = cx.weak_entity();
        let looks = widgets::segmented(
            "look",
            &s::LOOKS,
            Mode::ALL.iter().position(|m| *m == set.mode).unwrap_or(0),
            true,
            move |n, _, cx| {
                me.update(cx, |app, cx| {
                    app.set.mode = Mode::ALL[n];
                    app.dress(cx);
                    app.changed(cx);
                })
                .ok();
            },
            window,
            cx,
        );
        out.push(looks.mt(u(4.0)).into_any_element());
        out.push(section(s::TINT).mt(u(12.0)).into_any_element());
        let me = cx.weak_entity();
        let tints = skin::swatches("tint", s::TINTS, set.accent, move |accent, _, cx| {
            me.update(cx, |app, cx| {
                app.set.accent = accent;
                app.dress(cx);
                app.changed(cx);
            })
            .ok();
        });
        out.push(tints.mb(u(14.0)).into_any_element());
        out
    }

    /// The field for what is added to the names of the new files.
    fn ending(&self, enabled: bool, window: &Window, cx: &Context<Self>) -> Div {
        let state = &self.controls.ending;
        let typing = state.focus_handle(cx).is_focused(window);
        let input = Input::new(state)
            .appearance(false)
            .disabled(!enabled)
            .aria_label(s::ENDING)
            .px(px(0.0))
            .py(px(0.0))
            .text_size(u(T_BODY))
            .text_color(col(TEXT))
            // The right-click menu, with the same three things as ever.
            .context_menu(|menu, _, _| {
                let [cut, copy, paste] = s::EDIT_MENU;
                menu.menu(cut, Box::new(Cut))
                    .menu(copy, Box::new(Copy))
                    .menu(paste, Box::new(Paste))
            });
        div()
            .flex()
            .items_center()
            .w_full()
            .h(u(32.0))
            .px(u(11.0))
            .rounded(u(9.0))
            .border_1()
            .border_color(col(if typing { ACCENT_TEXT } else { EDGE }))
            .bg(col(WRITE))
            .child(Styled::h(input, u(28.0)))
    }

    #[allow(clippy::too_many_arguments)]
    fn combo<T: Clone + PartialEq + 'static>(
        &self,
        id: &'static str,
        name: &'static str,
        options: &[(T, SharedString)],
        current: &T,
        enabled: bool,
        put: fn(&mut Settings, T),
        cx: &Context<Self>,
    ) -> AnyElement {
        let me = cx.weak_entity();
        let values: Vec<T> = options.iter().map(|(value, _)| value.clone()).collect();
        let selected = values.iter().position(|v| v == current).unwrap_or(0);
        widgets::combo(
            id,
            name,
            options.iter().map(|(_, label)| label.clone()).collect(),
            selected,
            enabled,
            move |n, _, cx| {
                let value = values[n].clone();
                me.update(cx, |app, cx| app.choose(|set| put(set, value), cx))
                    .ok();
            },
        )
    }
}

/// A number field as it is to be shown now.
fn number(
    field: &Entity<NumberField>,
    enabled: bool,
    cx: &mut Context<Pressa>,
) -> Entity<NumberField> {
    field.update(cx, |field, _| field.enabled = enabled);
    field.clone()
}

/// A control that has nothing to do is half as bright.
fn dimmed(off: bool, control: AnyElement) -> AnyElement {
    div()
        .w_full()
        .when(off, |d| d.opacity(0.5))
        .child(control)
        .into_any_element()
}

/// The answers of a list with the words for them.
fn named<T: Clone>(values: &[T], label: fn(&T) -> &'static str) -> Vec<(T, SharedString)> {
    values
        .iter()
        .map(|value| (value.clone(), label(value).into()))
        .collect()
}

const EXISTS: [OverwriteMode; 3] = [
    OverwriteMode::Skip,
    OverwriteMode::Overwrite,
    OverwriteMode::Rename,
];

const FILTERS: [ResizeFilter; 3] = [
    ResizeFilter::CatmullRom,
    ResizeFilter::Bilinear,
    ResizeFilter::Lanczos3,
];

const ANIM_FILTERS: [AnimatedWebpResizeFilter; 3] = [
    AnimatedWebpResizeFilter::Bilinear,
    AnimatedWebpResizeFilter::CatmullRom,
    AnimatedWebpResizeFilter::Lanczos3,
];

fn exists_label(mode: &OverwriteMode) -> &'static str {
    match mode {
        OverwriteMode::Skip => s::EXISTS_SKIP,
        OverwriteMode::Overwrite => s::EXISTS_REPLACE,
        OverwriteMode::Rename => s::EXISTS_KEEP_BOTH,
    }
}

fn filter_label(f: &ResizeFilter) -> &'static str {
    match f {
        ResizeFilter::CatmullRom => s::FILTER_CATMULL,
        ResizeFilter::Bilinear => s::FILTER_BILINEAR,
        ResizeFilter::Lanczos3 => s::FILTER_LANCZOS,
    }
}

fn anim_filter_label(f: &AnimatedWebpResizeFilter) -> &'static str {
    match f {
        AnimatedWebpResizeFilter::CatmullRom => s::FILTER_CATMULL,
        AnimatedWebpResizeFilter::Bilinear => s::FILTER_BILINEAR,
        AnimatedWebpResizeFilter::Lanczos3 => s::FILTER_LANCZOS,
    }
}
