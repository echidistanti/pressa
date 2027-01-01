//! The list of files, on the left of the window, and what stands in its place while it is empty.

use crate::app::Pressa;
use crate::brand::ACCENT_TEXT;
use crate::icons::Glyph;
use crate::job::{Item, State};
use crate::skin::{
    self, BG, DANGER, Ink, Kind, MUTED, SUCCESS, T_BODY, T_CAPTION, T_HEADING, T_TITLE, TEXT, WARN,
    col, u,
};
use crate::strings as s;
use crate::widgets::{self, tip};
use cbz_tools_optimizer_core::format_size;
use gpui_kit::base::SelectableText;
use gpui_kit::component::{h_flex, scroll::ScrollableElement as _};
use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, Div, Window, div, list, relative};

impl Pressa {
    pub fn files_panel(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let empty = self.items.is_empty();
        div()
            .relative()
            .flex()
            .flex_col()
            .flex_1()
            .min_w_0()
            .h_full()
            .p(u(16.0))
            .bg(col(BG))
            .when(!empty, |panel| panel.child(self.header(window, cx)))
            .children(self.notice(window, cx))
            .child(if empty {
                self.empty_state(window, cx).into_any_element()
            } else {
                let rows =
                    cx.processor(|app: &mut Pressa, n: usize, window, cx| app.row(n, window, cx));
                div()
                    .relative()
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(list(self.rows.clone(), rows).size_full())
                    .vertical_scrollbar(&self.rows)
                    .into_any_element()
            })
            .child(skin::drop_cover(s::DROP_HERE))
    }

    fn header(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let total: u64 = self.items.iter().map(|i| i.bytes).sum();
        let count = format!(
            "{} · {}",
            s::files_count(self.items.len()),
            format_size(total)
        );
        let clear = !self.running() && self.items.iter().any(|i| i.state.finished());
        // In the order they are read in, which is the one the Tab key follows.
        let clear = clear.then(|| {
            widgets::button(
                "clear",
                (Glyph::ListX, s::CLEAR_FINISHED),
                Kind::Ghost,
                true,
                window,
                cx,
            )
            .on_click(cx.listener(|app, _, _, cx| app.clear_finished(cx)))
        });
        let files = widgets::button(
            "add-files",
            (Glyph::FilePlus, s::ADD_FILES),
            Kind::Soft,
            true,
            window,
            cx,
        )
        .tooltip(tip(s::ADD_FILES_TIP))
        .on_click(cx.listener(|app, _, _, cx| app.pick_files(cx)));
        let folder = widgets::button(
            "add-folder",
            (Glyph::FolderPlus, s::ADD_FOLDER),
            Kind::Soft,
            true,
            window,
            cx,
        )
        .tooltip(tip(s::ADD_FOLDER_TIP))
        .on_click(cx.listener(|app, _, _, cx| app.pick_folder(cx)));
        div()
            .flex()
            .flex_none()
            // In a window made as narrow as it goes, the buttons that do not fit move to a second line.
            .flex_wrap()
            .items_start()
            .w_full()
            .gap(u(8.0))
            .mb(u(16.0))
            .child(
                h_flex()
                    .flex_1()
                    .min_w(u(90.0))
                    .h(u(30.0))
                    .gap(u(8.0))
                    .child(skin::text(s::FILES, T_TITLE, TEXT).flex_none())
                    .child(skin::muted(count).min_w_0().truncate()),
            )
            .children(clear)
            .child(files)
            .child(folder)
    }

    fn notice(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Div> {
        let note = self.notice.clone()?;
        let dismiss = cx.listener(|app, _, _, cx| {
            app.notice = None;
            cx.notify();
        });
        Some(
            widgets::card(Some(WARN)).flex_none().mb(u(16.0)).child(
                // The text first and the button that closes it after, as they are read.
                div()
                    .flex()
                    .items_start()
                    .gap(u(8.0))
                    .child(skin::text(note, T_BODY, TEXT).flex_1().min_w_0().pt(u(4.0)))
                    .child(widgets::close("dismiss", s::DISMISS, dismiss, window, cx)),
            ),
        )
    }

    fn empty_state(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Div {
        let files = widgets::pill(
            "first-files",
            (Glyph::FilePlus, s::ADD_FILES),
            Kind::Primary,
            15.0,
            true,
            window,
            cx,
        )
        .tooltip(tip(s::ADD_FILES_TIP))
        .on_click(cx.listener(|app, _, _, cx| app.pick_files(cx)));
        let folder = widgets::pill(
            "first-folder",
            (Glyph::FolderPlus, s::ADD_FOLDER),
            Kind::Soft,
            15.0,
            true,
            window,
            cx,
        )
        .tooltip(tip(s::ADD_FOLDER_TIP))
        .on_click(cx.listener(|app, _, _, cx| app.pick_folder(cx)));
        div()
            .flex()
            .flex_col()
            .items_center()
            .flex_1()
            .min_h_0()
            .w_full()
            // Half of the height less 150, and never less than 12.
            .child(
                div()
                    .flex_none()
                    .h(relative(0.5))
                    .min_h(u(162.0))
                    .mb(u(-150.0)),
            )
            .child(widgets::empty_icon().flex_none())
            .child(skin::text(s::EMPTY_TITLE, T_HEADING, TEXT).mt(u(20.0)))
            .child(
                skin::text(s::EMPTY_BODY, T_BODY, MUTED)
                    .w_full()
                    .text_center()
                    .mt(u(12.0)),
            )
            .child(
                div()
                    .flex()
                    .gap(u(8.0))
                    .mt(u(22.0))
                    .child(files)
                    .child(folder),
            )
            .child(
                skin::muted(s::EMPTY_PASTE_DROP)
                    .w_full()
                    .text_center()
                    .mt(u(20.0)),
            )
    }

    /// One file of the list.
    fn row(&mut self, n: usize, window: &mut Window, cx: &mut Context<Self>) -> AnyElement {
        let running = self.running();
        // The list can ask for a row that went away in this same frame.
        let Some(item) = self.items.get(n) else {
            return div().into_any_element();
        };
        let name = item
            .path
            .file_name()
            .map(|n| n.to_string_lossy().into_owned())
            .unwrap_or_else(|| item.key.clone());
        let (status, status_color) = status(item, running);
        let (detail, detail_color) = detail(item);
        let failed = matches!(item.state, State::Failed(_));
        let working = match item.state {
            State::Working { done, total } => Some(done as f32 / total.max(1) as f32),
            _ => None,
        };
        let key = item.key.clone();
        // Name, state, remove button: in the order they are read, the name taking what is left.
        let head = h_flex()
            .w_full()
            .h(u(30.0))
            .gap(u(8.0))
            .child(
                skin::text(name, T_BODY, TEXT)
                    .id(("name", n))
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .tooltip(tip(key)),
            )
            .child(skin::text(status, T_BODY, status_color).flex_none())
            .when(!running, |head| {
                let remove = cx.listener(move |app, _, _, cx| app.remove(n, cx));
                head.child(widgets::close(("remove", n), s::REMOVE, remove, window, cx))
            });
        // The reason a file failed is there whole and can be selected, to copy it; the rest is one line, cut if it is long.
        let line = if failed {
            div()
                .text_size(u(T_CAPTION))
                .text_color(col(detail_color))
                .w_full()
                .child(SelectableText::new(("reason", n), detail).in_paint_order())
                .into_any_element()
        } else {
            let whole = detail.clone();
            let line = skin::text(detail, T_CAPTION, detail_color);
            skin::whole_on_hover(line, ("detail", n), whole, T_CAPTION)
                .w_full()
                .truncate()
                .into_any_element()
        };
        let card = widgets::card(None)
            .child(head)
            .child(line)
            .children(working.map(|part| widgets::bar(part).mt(u(4.0))));
        div().w_full().pb(u(12.0)).child(card).into_any_element()
    }
}

/// What stands at the right of a file's name, and its colour.
fn status(item: &Item, running: bool) -> (String, Ink) {
    match &item.state {
        State::Waiting if running => (s::WAITING.to_owned(), MUTED),
        State::Waiting => (format_size(item.bytes), MUTED),
        State::Working { done, total } => (s::pages(*done, *total), ACCENT_TEXT),
        State::Done { before, after, .. } if after <= before => (
            format!(
                "−{}%",
                100 - (*after as u128 * 100 / (*before).max(1) as u128)
            ),
            SUCCESS,
        ),
        State::Done { before, after, .. } => (
            format!(
                "+{}%",
                (*after as u128 * 100 / (*before).max(1) as u128) - 100
            ),
            WARN,
        ),
        State::Skipped => (s::SKIPPED.to_owned(), WARN),
        State::Failed(_) => (s::FAILED.to_owned(), DANGER),
        State::Stopped => (s::STOPPED.to_owned(), MUTED),
    }
}

/// The line under a file's name, and its colour.
fn detail(item: &Item) -> (String, Ink) {
    match &item.state {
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
            MUTED,
        ),
        State::Skipped => (s::SKIPPED_DETAIL.to_owned(), MUTED),
        State::Failed(msg) => (msg.clone(), TEXT),
        _ => (
            item.path
                .parent()
                .map(|p| p.display().to_string())
                .unwrap_or_default(),
            MUTED,
        ),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    fn item(state: State) -> Item {
        Item {
            path: PathBuf::from("/comics/Volume 1.cbz"),
            key: "/comics/Volume 1.cbz".into(),
            bytes: 2048,
            state,
        }
    }

    #[test]
    fn a_row_says_how_much_was_saved_or_lost() {
        let done = |before, after| {
            item(State::Done {
                before,
                after,
                output: PathBuf::from("/comics/Volume 1_new.cbz"),
            })
        };
        assert_eq!(status(&done(1000, 60), false), ("−94%".into(), SUCCESS));
        assert_eq!(status(&done(1000, 1000), false), ("−0%".into(), SUCCESS));
        assert_eq!(status(&done(1000, 1150), false), ("+15%".into(), WARN));
        assert!(detail(&done(1000, 60)).0.ends_with(" · Volume 1_new.cbz"));
    }

    #[test]
    fn a_row_waits_only_during_a_run() {
        assert_eq!(status(&item(State::Waiting), true).0, s::WAITING);
        assert_eq!(status(&item(State::Waiting), false).0, format_size(2048));
        assert_eq!(detail(&item(State::Waiting)).0, "/comics");
        assert_eq!(
            detail(&item(State::Failed("broken".into()))),
            ("broken".into(), TEXT)
        );
    }
}
