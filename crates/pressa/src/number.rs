//! A number in a box. Dragging it sideways changes it; a click or the Tab key opens it for typing, where the up and
//! down arrows step it. What is typed counts at once, held inside the range.

use crate::brand::ACCENT_TEXT;
use crate::skin::{self, EDGE, FIELD, HOVER, MUTED, T_BODY, TEXT, col, u};
use crate::widgets;
use gpui_kit::component::input::{Escape, Input, InputEvent, InputState};
use gpui_kit::prelude::*;
use gpui_kit::{
    App, Context, DragMoveEvent, Empty, Entity, EntityId, EventEmitter, FocusHandle, KeyBinding,
    MouseButton, MouseDownEvent, Pixels, Role, Subscription, Window, div, px,
};
use std::ops::RangeInclusive;

gpui_kit::actions!(number, [StepUp, StepDown]);

const CONTEXT: &str = "PressaNumber";

pub fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("up", StepUp, Some(CONTEXT)),
        KeyBinding::new("down", StepDown, Some(CONTEXT)),
    ]);
}

pub struct NumberField {
    /// What a screen reader calls it.
    label: &'static str,
    /// Shown after the number while it is not being typed.
    unit: &'static str,
    value: u32,
    range: RangeInclusive<u32>,
    /// How much a pixel of dragging is worth.
    speed: f32,
    pub enabled: bool,
    typing: bool,
    /// The box takes the focus back when Enter ends the typing: that must not open it again.
    settled: bool,
    /// Where the box was grabbed, and the number it had.
    grabbed: Option<(Pixels, u32)>,
    focus: FocusHandle,
    text: Entity<InputState>,
    _heard: [Subscription; 2],
}

/// The number was changed by hand.
pub struct Changed(pub u32);

impl EventEmitter<Changed> for NumberField {}

/// What is dragged: the box itself, so nothing is drawn under the pointer.
struct Grab(EntityId);

impl Render for Grab {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        Empty
    }
}

impl NumberField {
    pub fn new(
        label: &'static str,
        unit: &'static str,
        value: u32,
        range: RangeInclusive<u32>,
        speed: f32,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> NumberField {
        let text = cx.new(|cx| InputState::new(window, cx).context_menu(false));
        let focus = cx.focus_handle();
        let heard = [
            cx.on_focus(&focus, window, |field, window, cx| {
                if !std::mem::take(&mut field.settled) && window.last_input_was_keyboard() {
                    field.open(window, cx);
                }
            }),
            cx.subscribe_in(
                &text,
                window,
                |field, text, event: &InputEvent, window, cx| match event {
                    InputEvent::Change => {
                        if let Some(n) = typed(&text.read(cx).value(), &field.range) {
                            field.put(n, cx);
                        }
                    }
                    InputEvent::PressEnter { .. } => field.settle(window, cx),
                    InputEvent::Blur => {
                        field.typing = false;
                        cx.notify();
                    }
                    InputEvent::Focus => {}
                },
            ),
        ];
        NumberField {
            label,
            unit,
            value: value.clamp(*range.start(), *range.end()),
            range,
            speed,
            enabled: true,
            typing: false,
            settled: false,
            grabbed: None,
            focus,
            text,
            _heard: heard,
        }
    }

    /// The number changed somewhere else.
    pub fn set(&mut self, value: u32, cx: &mut Context<Self>) {
        let value = value.clamp(*self.range.start(), *self.range.end());
        if self.value != value {
            self.value = value;
            cx.notify();
        }
    }

    fn put(&mut self, value: u32, cx: &mut Context<Self>) {
        if self.value != value {
            self.value = value;
            cx.emit(Changed(value));
            cx.notify();
        }
    }

    fn step(&mut self, by: i64, window: &mut Window, cx: &mut Context<Self>) {
        let value = (i64::from(self.value) + by)
            .clamp(i64::from(*self.range.start()), i64::from(*self.range.end()));
        self.put(value as u32, cx);
        self.show(window, cx);
    }

    /// Puts the number in the text, all of it selected.
    fn show(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let value = self.value.to_string();
        self.text.update(cx, |text, cx| {
            text.set_value(value, window, cx);
            text.select_all(window, cx);
        });
    }

    fn open(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.enabled && !self.typing {
            self.typing = true;
            self.show(window, cx);
            self.text.update(cx, |text, cx| text.focus(window, cx));
            cx.notify();
        }
    }

    fn settle(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.typing {
            self.typing = false;
            self.settled = true;
            self.focus.focus(window, cx);
            cx.notify();
        }
    }

    fn drag(&mut self, event: &DragMoveEvent<Grab>, cx: &mut Context<Self>) {
        if event.drag(cx).0 != cx.entity_id() {
            return;
        }
        if let Some((from, value)) = self.grabbed {
            // Shift makes it ten times finer.
            let fine = if event.event.modifiers.shift {
                0.1
            } else {
                1.0
            };
            let moved = f32::from(event.event.position.x - from) * self.speed * fine;
            self.put(dragged(value, moved, &self.range), cx);
        }
    }
}

/// The number in `text`, held inside `range`; nothing when it is not a number.
fn typed(text: &str, range: &RangeInclusive<u32>) -> Option<u32> {
    let n: u64 = text.trim().parse().ok()?;
    Some(n.clamp(u64::from(*range.start()), u64::from(*range.end())) as u32)
}

fn dragged(from: u32, by: f32, range: &RangeInclusive<u32>) -> u32 {
    let n = (from as f32 + by).round();
    n.clamp(*range.start() as f32, *range.end() as f32) as u32
}

impl Render for NumberField {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.typing &= self.enabled;
        if self.typing {
            let typed = self.text.read(cx).value();
            let input = Input::new(&self.text)
                .appearance(false)
                .aria_label(self.label)
                .px(px(0.0))
                .py(px(0.0))
                .text_size(u(T_BODY));
            return div()
                .key_context(CONTEXT)
                .on_action(cx.listener(|field, _: &StepUp, window, cx| field.step(1, window, cx)))
                .on_action(
                    cx.listener(|field, _: &StepDown, window, cx| field.step(-1, window, cx)),
                )
                .on_action(cx.listener(|field, _: &Escape, window, cx| field.settle(window, cx)))
                .relative()
                .flex()
                .items_center()
                .h(u(32.0))
                .min_w(u(40.0))
                .px(u(11.0))
                .rounded(u(9.0))
                .border_1()
                .border_color(col(ACCENT_TEXT))
                .bg(col(FIELD))
                // As wide as what is typed: the text is laid out here unseen, and the field lies over it.
                .child(skin::text(typed, T_BODY, TEXT).invisible())
                .child(
                    div()
                        .absolute()
                        .top_0()
                        .bottom_0()
                        .left(u(11.0))
                        .right(u(4.0))
                        .flex()
                        .items_center()
                        .child(Styled::h(input, u(28.0))),
                )
                .into_any_element();
        }
        let id = cx.entity_id();
        let here = self.focus.is_focused(window) && window.last_input_was_keyboard();
        widgets::control(
            ("number", id),
            Role::SpinButton,
            self.label,
            self.enabled,
            9.0,
            window,
            cx,
        )
        .track_focus(&self.focus)
        .aria_numeric_value(f64::from(self.value))
        .aria_min_numeric_value(f64::from(*self.range.start()))
        .aria_max_numeric_value(f64::from(*self.range.end()))
        .h(u(32.0))
        .min_w(u(40.0))
        .px(u(11.0))
        .rounded(u(9.0))
        .border_1()
        .border_color(col(if here { ACCENT_TEXT } else { EDGE }))
        .bg(col(FIELD))
        .whitespace_nowrap()
        .hover(|s| s.bg(col(HOVER)).border_color(col(MUTED)))
        .when(self.enabled, |b| {
            b.cursor_ew_resize()
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(|field, event: &MouseDownEvent, _, _| {
                        field.grabbed = Some((event.position.x, field.value));
                    }),
                )
                .on_click(cx.listener(|field, _, window, cx| field.open(window, cx)))
                .on_drag(Grab(id), |grab, _, _, cx| {
                    cx.stop_propagation();
                    let id = grab.0;
                    cx.new(|_| Grab(id))
                })
                .on_drag_move(
                    cx.listener(|field, event: &DragMoveEvent<Grab>, _, cx| field.drag(event, cx)),
                )
        })
        .child(skin::text(
            format!("{}{}", self.value, self.unit),
            T_BODY,
            TEXT,
        ))
        .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_typed_stays_in_the_range() {
        let range = 1..=65535;
        assert_eq!(typed(" 1200 ", &range), Some(1200));
        assert_eq!(typed("0", &range), Some(1));
        assert_eq!(typed("99999999999", &range), Some(65535));
        assert_eq!(typed("", &range), None);
        assert_eq!(typed("12a", &range), None);
    }

    #[test]
    fn dragging_stops_at_the_ends() {
        assert_eq!(dragged(85, 0.406 * 20.0, &(1..=100)), 93);
        assert_eq!(dragged(85, 400.0, &(1..=100)), 100);
        assert_eq!(dragged(10, -400.0, &(1..=65535)), 1);
        assert_eq!(dragged(1200, -3.0, &(1..=65535)), 1197);
    }
}
