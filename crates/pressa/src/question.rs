//! The question asked before a run is stopped by Esc or by closing the window. The safe answer comes first, and it is
//! also what Esc and a click outside mean.

use crate::app::{Confirm, Pressa};
use crate::icons::Glyph;
use crate::skin::{self, Kind, LINE, MUTED, PANEL, T_BODY, T_TITLE, TEXT, col, u};
use crate::strings as s;
use crate::widgets;
use gpui_kit::component::FocusTrapElement as _;
use gpui_kit::prelude::*;
use gpui_kit::{App, Context, Role, WeakEntity, Window, div};
use std::path::PathBuf;

impl Pressa {
    pub fn question(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<impl IntoElement + use<>> {
        let (title, body, yes) = match self.confirm? {
            Confirm::Stop => (s::STOP_TITLE, s::STOP_BODY, s::STOP),
            Confirm::Close => (s::CLOSE_TITLE, s::CLOSE_BODY, s::STOP_AND_CLOSE),
        };
        let keep = widgets::button("keep", s::KEEP_OPTIMIZING, Kind::Primary, true, window, cx)
            .on_click(cx.listener(|app, _, window, cx| app.close_question(window, cx)));
        let stop = widgets::button("stop", (Glyph::Square, yes), Kind::Danger, true, window, cx)
            .on_click(cx.listener(|app, _, window, cx| app.stop_from_question(window, cx)));
        // It lies over the whole window, so it takes the files dropped meanwhile in its place: around the box and on it.
        let take = |me: WeakEntity<Pressa>| {
            move |files: Vec<PathBuf>, _: &mut Window, cx: &mut App| {
                me.update(cx, |app, cx| app.add(files, cx)).ok();
            }
        };
        let asked = skin::drop_zone(div().id("question"), take(cx.weak_entity()))
            .role(Role::AlertDialog)
            .aria_label(title)
            .aria_description(body)
            .occlude()
            .flex()
            .flex_col()
            .w(u(414.0))
            .p(u(6.0))
            .rounded(u(10.0))
            .border_1()
            .border_color(col(LINE))
            .bg(col(PANEL))
            .shadow_lg()
            .child(skin::text(title, T_TITLE, TEXT))
            .child(skin::text(body, T_BODY, MUTED).mt(u(12.0)))
            .child(div().flex().gap(u(8.0)).mt(u(20.0)).child(keep).child(stop))
            // The Tab key goes round inside the question.
            .focus_trap("question", &self.question_focus);
        let behind = skin::drop_zone(div().id("behind-question"), take(cx.weak_entity()));
        Some(
            behind
                .absolute()
                .inset_0()
                .occlude()
                .flex()
                .items_center()
                .justify_center()
                .bg(col(0x000000).opacity(0.39))
                .on_click(cx.listener(|app, _, window, cx| app.close_question(window, cx)))
                .child(asked),
        )
    }
}
