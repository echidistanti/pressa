//! The controls of this window, with its own measures: buttons, size cards, segments, boxes to tick, lists to choose
//! from. Colours, text sizes and what the apps of the family share come from `skin.rs`. Icons are drawn with shapes, so
//! they do not depend on which glyphs a font has; those beside the words of a button come from `icons.rs`.

use crate::brand::{
    ACCENT, ACCENT_DIM, ACCENT_DIM_HOVER, ACCENT_FILL, ACCENT_FILL_HOVER, ACCENT_TEXT,
};
use crate::skin::{
    self, CARD, DANGER, DANGER_DIM, DANGER_DIM_HOVER, EDGE, FIELD, Face, HOVER, Ink, Kind, LINE,
    MUTED, ON_ACCENT, T_BODY, T_CAPTION, T_SMALL, TEXT, col, u,
};
use gpui_kit::base::Button;
use gpui_kit::component::{
    Disableable as _,
    button::{Button as MenuButton, ButtonVariants as _},
    h_flex,
    menu::{DropdownMenu as _, PopupMenuItem},
    tooltip::Tooltip,
    v_flex,
};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, AnyView, App, ClickEvent, Div, ElementId, ExternalPaths, Pixels, Point, Role,
    SharedString, Window, canvas, div, point, px, transparent_black,
};
use std::rc::Rc;

/// The number of pixels at 100% that `u` measures, for what is drawn on a canvas.
fn scale(window: &Window) -> f32 {
    f32::from(window.rem_size()) / 16.0
}

/// What every control starts from: a name and a role for a screen reader, a stop of the Tab key, a click also from
/// Enter and Space, and the outline that shows where the keyboard is, a little outside it. The library scrolls to it
/// when the Tab key reaches it. A control that is off keeps its look: whoever turns off a group dims the whole group.
pub fn control(
    id: impl Into<ElementId>,
    role: Role,
    name: impl Into<SharedString>,
    enabled: bool,
    round: f32,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let id = id.into();
    let focus = window
        .use_keyed_state(id.clone(), cx, |_, cx| cx.focus_handle())
        .read(cx)
        .clone();
    // A ring belongs to the keyboard: after a click it would only be noise.
    let ring = enabled && focus.is_focused(window) && window.last_input_was_keyboard();
    Button::new(id)
        .role(role)
        .accessibility_label(name)
        .disabled(!enabled)
        .track_focus(&focus)
        .relative()
        .line_height(skin::line_height(cx))
        .when(enabled, |b| b.cursor_pointer())
        .when(ring, |b| b.child(focus_ring(round)))
}

/// The outline of a control the keyboard has reached, 2 pixels thick and 2 pixels away from it.
pub fn focus_ring(round: f32) -> Div {
    div()
        .absolute()
        .inset(px(-4.0))
        .rounded(px(round + 4.0))
        .border_2()
        .border_color(col(ACCENT_TEXT))
}

pub fn tip(text: impl Into<SharedString>) -> impl Fn(&mut Window, &mut App) -> AnyView + 'static {
    let text = text.into();
    move |window, cx| {
        Tooltip::new(text.clone())
            .text_size(u(T_BODY))
            .build(window, cx)
    }
}

/// A rounded button. `size` is the text size, so the main action can be bigger.
pub fn pill(
    id: impl Into<ElementId>,
    face: impl Into<Face>,
    kind: Kind,
    size: f32,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let face: Face = face.into();
    let (ink, fill, hover) = match kind {
        Kind::Primary => (ON_ACCENT, col(ACCENT_FILL), ACCENT_FILL_HOVER),
        Kind::Soft => (TEXT, col(FIELD), HOVER),
        Kind::Ghost => (MUTED, transparent_black(), FIELD),
        Kind::Danger => (DANGER, col(DANGER_DIM), DANGER_DIM_HOVER),
    };
    let edge = if kind == Kind::Danger { 1.0 } else { 0.0 };
    // GPUI cuts a part of a pixel off a padding, so the two of them are whole numbers.
    let above = (size * 0.5).round();
    let below = size.ceil() - above;
    control(
        id,
        Role::Button,
        face.text.clone(),
        enabled,
        995.0,
        window,
        cx,
    )
    .flex_shrink_0()
    .px(u(size * 0.95 - edge))
    .pt(u(above - edge))
    .pb(u(below - edge))
    .rounded_full()
    .when(kind == Kind::Danger, |b| {
        b.border_1().border_color(col(DANGER))
    })
    .bg(if enabled { fill } else { fill.opacity(0.45) })
    .text_size(u(size))
    .text_color(col(ink).opacity(if enabled { 1.0 } else { 0.5 }))
    .whitespace_nowrap()
    .hover(move |s| {
        let s = s.bg(col(hover));
        if kind == Kind::Ghost {
            s.text_color(col(TEXT))
        } else {
            s
        }
    })
    .active(move |s| s.bg(col(hover).opacity(0.85)))
    .child(face.draw(size))
}

/// A button for the usual size of text.
pub fn button(
    id: impl Into<ElementId>,
    face: impl Into<Face>,
    kind: Kind,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    pill(id, face, kind, T_BODY, enabled, window, cx)
}

/// The title of a group of settings.
pub fn section(title: &'static str) -> Div {
    skin::text(title, T_BODY, TEXT)
}

/// A rounded box for one block of the window; `edge` draws its outline.
pub fn card(edge: Option<Ink>) -> Div {
    v_flex()
        .w_full()
        .gap(u(6.0))
        .p(u(12.0))
        .rounded(u(12.0))
        .bg(col(CARD))
        .when_some(edge, |card, color| card.border_1().border_color(col(color)))
}

/// A round "x" to close or remove something. `label` is what a screen reader says and what the tooltip shows.
pub fn close(
    id: impl Into<ElementId>,
    label: &'static str,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    control(id, Role::Button, label, true, 14.0, window, cx)
        .flex_shrink_0()
        .size(u(28.0))
        .rounded_full()
        .text_color(col(MUTED))
        .hover(|s| s.bg(col(FIELD)).text_color(col(TEXT)))
        .tooltip(tip(label))
        .on_click(on_click)
        .child(
            canvas(
                |_, _, _| (),
                |b, _, window, _| {
                    let (c, d) = (b.center(), px(4.5 * scale(window)));
                    let ink = window.text_style().color;
                    skin::stroke(window, &[c + point(-d, -d), c + point(d, d)], 1.6, ink);
                    skin::stroke(window, &[c + point(-d, d), c + point(d, -d)], 1.6, ink);
                },
            )
            .size_full(),
        )
}

/// A segmented control: one track split in equal parts, the chosen one filled. Each part is a radio button for a
/// screen reader and a stop of the Tab key.
pub fn segmented(
    id: &'static str,
    labels: &[&'static str],
    selected: usize,
    enabled: bool,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
    window: &mut Window,
    cx: &mut App,
) -> Div {
    let on_pick = Rc::new(on_pick);
    let parts: Vec<Div> = labels
        .iter()
        .enumerate()
        .map(|(n, &label)| {
            let on = n == selected;
            let pick = on_pick.clone();
            let ink = col(if on { ACCENT_TEXT } else { TEXT });
            let part = control((id, n), Role::RadioButton, label, enabled, 7.0, window, cx)
                .aria_selected(on)
                .size_full()
                .rounded(u(7.0))
                .border_1()
                .border_color(if on { col(ACCENT) } else { transparent_black() })
                .when(on, |b| b.bg(col(ACCENT_DIM)))
                .when(!on, |b| b.hover(|s| s.bg(col(HOVER))))
                .text_color(if enabled { ink } else { ink.opacity(0.5) })
                .on_click(move |_, window, cx| pick(n, window, cx))
                .child(label);
            div().flex_1().h_full().p(u(2.0)).child(part)
        })
        .collect();
    div()
        .flex()
        .w_full()
        .h(u(32.0))
        .rounded(u(9.0))
        .bg(col(FIELD))
        .children(parts)
}

/// Two cards and the gap between them fill the panel.
const CARD_WIDTH: f32 = 159.0;

/// A preset to pick: its name and one line on what it makes. The chosen one has an outline.
pub fn preset_card(
    id: impl Into<ElementId>,
    name: &'static str,
    detail: String,
    selected: bool,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let (fill, hover) = if selected {
        (ACCENT_DIM, ACCENT_DIM_HOVER)
    } else {
        (FIELD, HOVER)
    };
    // The outline is always there, unseen when the card is not the chosen one, so nothing moves.
    let edge = if selected {
        col(ACCENT)
    } else {
        transparent_black()
    };
    control(
        id,
        Role::RadioButton,
        format!("{name}, {detail}"),
        enabled,
        10.0,
        window,
        cx,
    )
    .aria_selected(selected)
    .group("preset")
    .flex_col()
    .items_start()
    .flex_none()
    .w(u(CARD_WIDTH))
    .px(u(11.0))
    .pt(u(8.0))
    .pb(u(9.0))
    .gap(u(1.0))
    .rounded(u(10.0))
    .border(px(1.5))
    .border_color(edge)
    .bg(col(fill))
    .hover(move |s| s.bg(col(hover)))
    .child(
        skin::text(name, T_BODY, if selected { ACCENT_TEXT } else { TEXT })
            .w_full()
            .truncate(),
    )
    .child(
        skin::text(detail, T_SMALL, MUTED)
            .w_full()
            .truncate()
            // On the hovered fill the grey detail would fall under the contrast text needs.
            .when(enabled && !selected, |d| {
                d.group_hover("preset", |s| s.text_color(col(TEXT)))
            }),
    )
}

/// A full-width row that opens and closes part of the window: a triangle, the name and, while it is closed, a grey
/// line saying what is inside.
pub fn disclosure(
    id: impl Into<ElementId>,
    label: &'static str,
    detail: String,
    open: bool,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    control(id, Role::Button, label, enabled, 8.0, window, cx)
        .aria_expanded(open)
        .w_full()
        .h(u(34.0))
        .px(u(10.0))
        .justify_start()
        .rounded(u(8.0))
        .hover(|s| s.bg(col(FIELD)))
        .child(skin::chevron(open))
        .child(skin::text(label, T_BODY, TEXT).flex_shrink_0().ml(u(10.0)))
        .when(!open, |b| {
            b.child(
                skin::text(detail, T_CAPTION, MUTED)
                    .flex_1()
                    .min_w_0()
                    .ml(u(14.0))
                    .truncate(),
            )
        })
}

/// A box to tick with its label.
pub fn check(
    id: impl Into<ElementId>,
    label: &'static str,
    on: bool,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    let mark = canvas(
        |_, _, _| (),
        move |b, _, window, _| {
            if on {
                let k = scale(window);
                let at = |x: f32, y: f32| b.center() + point(px(x * k), px(y * k));
                skin::line(
                    window,
                    &[at(-4.0, 0.0), at(0.0, 4.0), at(4.0, -4.0)],
                    1.2,
                    TEXT,
                );
            }
        },
    );
    let mark = mark_box(enabled)
        .size(u(14.0))
        .rounded(u(4.0))
        .child(mark.size_full());
    choice(id, Role::CheckBox, label, on, mark, enabled, window, cx)
}

/// One of a few answers of which only one holds.
pub fn radio(
    id: impl Into<ElementId>,
    label: &'static str,
    on: bool,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    // A pixel wider than the box on every side, without moving the label.
    let mark = mark_box(enabled)
        .size(u(16.0))
        .m(u(-1.0))
        .rounded_full()
        .when(on, |m| {
            m.child(div().size(u(6.0)).rounded_full().bg(col(TEXT)))
        });
    choice(id, Role::RadioButton, label, on, mark, enabled, window, cx)
}

fn mark_box(enabled: bool) -> Div {
    div()
        .flex()
        .flex_none()
        .items_center()
        .justify_center()
        .border_1()
        .border_color(col(EDGE))
        .bg(col(FIELD))
        .when(enabled, |m| {
            m.group_hover("choice", |s| s.bg(col(HOVER)).border_color(col(MUTED)))
        })
}

#[allow(clippy::too_many_arguments)]
fn choice(
    id: impl Into<ElementId>,
    role: Role,
    label: &'static str,
    on: bool,
    mark: Div,
    enabled: bool,
    window: &mut Window,
    cx: &mut App,
) -> Button {
    control(id, role, label, enabled, 4.0, window, cx)
        .aria_toggled(on.into())
        .group("choice")
        .self_start()
        .max_w_full()
        .min_h(u(30.0))
        .justify_start()
        .gap(u(4.0))
        .child(mark)
        .child(skin::text(label, T_BODY, TEXT).min_w_0())
}

/// A field that opens a list to choose from. `options` are the labels, `selected` the one in use.
pub fn combo(
    id: &'static str,
    name: &'static str,
    options: Vec<SharedString>,
    selected: usize,
    enabled: bool,
    on_pick: impl Fn(usize, &mut Window, &mut App) + 'static,
) -> AnyElement {
    let on_pick = Rc::new(on_pick);
    let current = options.get(selected).cloned().unwrap_or_default();
    let arrow = canvas(
        |_, _, _| (),
        |b, _, window, _| {
            let k = scale(window);
            let at = |x: f32, y: f32| b.center() + point(px(x * k), px(y * k));
            skin::polygon(window, &[at(-5.0, -3.0), at(5.0, -3.0), at(0.0, 3.0)], TEXT);
        },
    );
    MenuButton::new(id)
        .accessibility_label(format!("{name}: {current}"))
        .secondary()
        .w_full()
        .h(u(32.0))
        .px(u(11.0))
        .border_1()
        .border_color(col(EDGE))
        .bg(col(FIELD))
        .text_color(col(TEXT))
        .line_height(gpui_kit::relative(1.4))
        .disabled(!enabled)
        .child(
            h_flex()
                .w_full()
                .gap(u(8.0))
                .child(
                    skin::text(current, T_BODY, TEXT)
                        .flex_1()
                        .min_w_0()
                        .text_left()
                        .truncate(),
                )
                .child(arrow.flex_none().w(u(14.0)).h(u(8.0))),
        )
        .dropdown_menu(move |menu, window, _| {
            // As wide as the field it opens from.
            let menu = menu
                .min_w(px(326.0 * scale(window)))
                .max_h(px(360.0))
                .scrollable(true);
            options.iter().enumerate().fold(menu, |menu, (n, label)| {
                let pick = on_pick.clone();
                menu.item(
                    PopupMenuItem::new(label.clone())
                        .checked(n == selected)
                        .on_click(move |_, window, cx| pick(n, window, cx)),
                )
            })
        })
        .into_any_element()
}

/// A squeezed balloon in outline under an arrow pressing on it, for the empty list. It lights up while files are held
/// over the window.
pub fn empty_icon() -> Div {
    let drawing = canvas(
        |_, _, _| (),
        |b, _, window, _| {
            let ink = window.text_style().color;
            let k = scale(window);
            let c = b.center() + point(px(0.0), px(14.0 * k));
            let at = |x: f32, y: f32| c + point(px(x * k), px(y * k));
            skin::stroke(window, &balloon(c, 34.0 * k, 17.0 * k), 2.5, ink);
            let top = point(c.x, b.top() + px(2.0 * k));
            let tip = at(0.0, -23.0);
            skin::stroke(window, &[top, tip], 2.5, ink);
            skin::stroke(window, &[at(-7.0, -30.0), tip, at(7.0, -30.0)], 2.5, ink);
        },
    );
    div()
        .w(u(88.0))
        .h(u(80.0))
        .text_color(col(EDGE))
        // GPUI looks at the style for the group only on an element that listens to something itself.
        .drag_over::<ExternalPaths>(|s, _, _, _| s)
        .group_drag_over::<ExternalPaths>("drop-files", |s| s.text_color(col(ACCENT_TEXT)))
        .child(drawing.size_full())
}

/// The outline of a comic speech balloon around `c`: an ellipse with radii `rx` and `ry` and a tail at the bottom left.
fn balloon(c: Point<Pixels>, rx: f32, ry: f32) -> Vec<Point<Pixels>> {
    let at = |x: f32, y: f32| c + point(px(x), px(y));
    let mut points: Vec<_> = (0..=40)
        .map(|k| {
            let a = k as f32 / 40.0 * std::f32::consts::TAU;
            at(rx * a.cos(), ry * a.sin())
        })
        .collect();
    // The tail replaces a stretch of the lower left of the ellipse.
    let tail = [
        at(-rx * 0.15, ry * 0.98),
        at(-rx * 0.62, ry * 1.75),
        at(-rx * 0.55, ry * 0.85),
    ];
    points.splice(10..14, tail);
    points
}

/// Thin progress bar.
pub fn bar(fraction: f32) -> Div {
    div()
        .w_full()
        .h(u(6.0))
        .rounded(u(3.0))
        .bg(col(LINE))
        .when(fraction > 0.0, |track| {
            track.child(
                div()
                    .h_full()
                    .min_w(u(6.0))
                    .w(gpui_kit::relative(fraction.min(1.0)))
                    .rounded(u(3.0))
                    .bg(col(ACCENT)),
            )
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_balloon_is_closed_and_has_its_tail() {
        let points = balloon(point(px(100.0), px(100.0)), 34.0, 17.0);
        assert_eq!(
            points.len(),
            40,
            "41 points of the ellipse, 4 of them replaced by 3"
        );
        let (first, last) = (points[0], points[points.len() - 1]);
        assert!(
            f32::from(first.x - last.x).abs() < 0.01 && f32::from(first.y - last.y).abs() < 0.01
        );
        let lowest = points.iter().map(|p| f32::from(p.y)).fold(0.0, f32::max);
        assert!(
            (lowest - 129.75).abs() < 0.01,
            "the tip of the tail, {lowest}"
        );
    }
}
