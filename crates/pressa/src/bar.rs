//! The bar at the bottom: what is happening on the left, the one action on the right.

use crate::app::Pressa;
use crate::icons::Glyph;
use crate::job::{Item, Run, State};
use crate::skin::{self, DANGER, Kind, LINE, PANEL, T_BODY, TEXT, col, u};
use crate::strings as s;
use crate::widgets::{self, tip};
use cbz_tools_optimizer_core::{format_elapsed, format_size};
use gpui_kit::component::v_flex;
use gpui_kit::prelude::*;
use gpui_kit::{Context, Div, Window, div};

impl Pressa {
    pub fn action_bar(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> impl IntoElement + use<> {
        let running = self.running();
        let stopping = self.run.as_ref().is_some_and(Run::stopping);
        let (face, kind, about, enabled) = if running {
            let label = if stopping { s::STOPPING } else { s::STOP };
            ((Glyph::Square, label), Kind::Soft, s::STOP_TIP, !stopping)
        } else {
            (
                (Glyph::Shrink, s::OPTIMIZE),
                Kind::Primary,
                s::OPTIMIZE_TIP,
                self.can_optimize(),
            )
        };
        let action = widgets::pill("action", face, kind, 15.0, enabled, window, cx)
            .when(enabled, |b| b.tooltip(tip(about)))
            .on_click(cx.listener(move |app, _, window, cx| {
                if running {
                    app.stop(cx);
                } else {
                    app.optimize(window, cx);
                }
            }));
        div()
            .flex()
            .flex_none()
            .items_center()
            .w_full()
            .gap(u(12.0))
            .px(u(16.0))
            .pt(u(11.0))
            .pb(u(12.0))
            .border_t_1()
            .border_color(col(LINE))
            .bg(col(PANEL))
            .child(self.status().flex_1().min_w_0())
            .child(
                div()
                    .flex_none()
                    .when(!enabled, |d| d.opacity(0.5))
                    .child(action),
            )
    }

    fn status(&self) -> Div {
        let line = v_flex().gap(u(6.0));
        if let Some(run) = &self.run {
            let mine: Vec<&Item> = self
                .items
                .iter()
                .filter(|i| run.keys.contains(&i.key))
                .collect();
            let (over, part) = progress(&mine);
            line.child(skin::text(s::working(over, mine.len()), T_BODY, TEXT))
                .child(widgets::bar(part))
                .child(skin::muted(format_elapsed(
                    self.started.elapsed().as_secs(),
                )))
        } else if let Some(problem) = self.set.problem() {
            line.child(skin::text(problem, T_BODY, DANGER))
        } else if let Some(t) = &self.last {
            let said = s::finished(
                t.files,
                &format_size(t.before),
                &format_size(t.after),
                saved(t.before, t.after),
            );
            line.child(skin::text(said, T_BODY, TEXT))
                .child(skin::muted(format_elapsed(t.secs)))
        } else {
            let (n, bytes) = self
                .pending()
                .fold((0, 0), |(n, bytes), i| (n + 1, bytes + i.bytes));
            line.when(n > 0, |line| {
                let said = format!("{} · {}", s::files_count(n), format_size(bytes));
                line.child(skin::text(said, T_BODY, TEXT))
            })
        }
    }
}

/// How many files of a run are over, and how much of the whole run is done, from 0 to 1.
fn progress(mine: &[&Item]) -> (usize, f32) {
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
    (over, part / mine.len().max(1) as f32)
}

/// How much smaller the files came out, in percent; less than zero when they grew.
fn saved(before: u64, after: u64) -> i64 {
    if before == 0 {
        0
    } else {
        100 - (after as i128 * 100 / before as i128) as i64
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_bar_counts_files_over_and_pages_done() {
        let with = |state| {
            let mut item = Item::new("/nowhere/a.cbz".into());
            item.state = state;
            item
        };
        let items = [
            with(State::Skipped),
            with(State::Failed("broken".into())),
            with(State::Working {
                done: 10,
                total: 40,
            }),
            with(State::Waiting),
        ];
        let mine: Vec<&Item> = items.iter().collect();
        assert_eq!(progress(&mine), (2, 2.25 / 4.0));
        assert_eq!(progress(&[]), (0, 0.0));
    }

    #[test]
    fn what_was_saved_can_be_less_than_nothing() {
        assert_eq!(saved(1000, 60), 94);
        assert_eq!(saved(1000, 1050), -5);
        assert_eq!(saved(0, 10), 0);
    }
}
