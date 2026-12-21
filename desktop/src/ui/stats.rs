use std::collections::HashMap;

use gpui::{div, prelude::*, px, AnyView, Context, FontWeight, SharedString, Window};
use pomodoru::dates::{format_minutes, year_grid, Day, MONTHS};
use pomodoru::model::StatsDay;

use crate::theme::*;
use crate::ui::main_view::MainView;
use crate::ui::widgets::*;

const CELL: f32 = 12.;
const GAP: f32 = 3.;
const WEEKDAY_GUTTER: f32 = 32.;

impl MainView {
    pub fn render_stats(&mut self, cx: &mut Context<Self>) -> impl IntoElement {
        let app = self.app.read(cx);
        let year = app.stats_year;
        let filter = app.stats_project.clone();
        let projects: Vec<(String, String)> = app
            .active_projects()
            .map(|p| (p.id.clone(), p.name.clone()))
            .collect();
        let stats = app.current_stats().cloned();
        let signed_in = app.signed_in();
        let today = Day::today();

        let filters = div()
            .flex()
            .flex_wrap()
            .gap(px(8.))
            .child(pill("filter-all", "All projects", filter.is_none()).on_click(cx.listener(
                |this, _, _, cx| this.app.update(cx, |app, cx| app.set_stats_project(None, cx)),
            )))
            .children(projects.into_iter().map(|(id, name)| {
                let selected = filter.as_deref() == Some(id.as_str());
                pill(SharedString::from(format!("filter-{id}")), name, selected).on_click(
                    cx.listener(move |this, _, _, cx| {
                        let id = id.clone();
                        this.app
                            .update(cx, |app, cx| app.set_stats_project(Some(id), cx))
                    }),
                )
            }));

        let by_date: HashMap<String, StatsDay> = stats
            .as_ref()
            .map(|s| s.days.iter().map(|d| (d.date.clone(), d.clone())).collect())
            .unwrap_or_default();

        let tiles = match &stats {
            Some(s) => div()
                .flex()
                .gap(px(16.))
                .child(tile("Focused this year", format_minutes(s.total_minutes)))
                .child(tile("Current streak", days(s.current_streak)))
                .child(tile("Longest streak", days(s.longest_streak)))
                .child(tile(
                    "Targets hit this month",
                    format!("{} / {}", s.month.hit_days, s.month.scheduled_days),
                )),
            None => div().child(muted(if signed_in {
                "Loading stats…"
            } else {
                "Sign in on the Settings screen to see your stats."
            })),
        };

        div()
            .flex()
            .flex_col()
            .gap(px(24.))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(6.))
                    .child(eyebrow(format!("Stats · {year}")))
                    .child(page_title("Your focus, day by day")),
            )
            .children(self.sync_banner(cx))
            .child(filters)
            .child(tiles)
            .child(
                card()
                    .p(px(28.))
                    .child(
                        div()
                            .id("heatmap-scroll")
                            .overflow_x_scroll()
                            .flex()
                            .flex_col()
                            .gap(px(16.))
                            .child(heatmap(year, today, &by_date))
                            .child(legend()),
                    ),
            )
    }
}

fn days(n: u32) -> String {
    format!("{n} day{}", if n == 1 { "" } else { "s" })
}

fn tile(title: &'static str, value: String) -> impl IntoElement {
    card()
        .flex_1()
        .min_w_0()
        .p(px(24.))
        .flex()
        .flex_col()
        .gap(px(8.))
        .child(label(title))
        .child(
            div()
                .font_family(FONT_DISPLAY)
                .text_size(TEXT_HEADING_LG)
                .text_color(ink())
                .child(value),
        )
}

fn heatmap(year: i32, today: Day, by_date: &HashMap<String, StatsDay>) -> impl IntoElement {
    let grid = year_grid(year);
    let columns = grid.last().map(|c| c.column + 1).unwrap_or(53);
    let step = CELL + GAP;

    let month_labels = (1..=12u32).filter_map(|month| {
        let first = grid.iter().find(|c| c.date.month == month && c.date.day == 1)?;
        // Labels sit over the first full week of the month, like GitHub.
        let column = if first.row == 0 { first.column } else { first.column + 1 };
        Some(
            div()
                .absolute()
                .left(px(WEEKDAY_GUTTER + column as f32 * step))
                .top(px(0.))
                .text_size(px(11.))
                .text_color(stone())
                .child(MONTHS[month as usize - 1]),
        )
    });

    let weekday_labels = div()
        .w(px(WEEKDAY_GUTTER))
        .flex()
        .flex_col()
        .gap(px(GAP))
        .children(["", "Mon", "", "Wed", "", "Fri", ""].into_iter().map(|d| {
            div()
                .h(px(CELL))
                .text_size(px(10.))
                .line_height(px(CELL))
                .text_color(driftwood())
                .child(d)
        }));

    let mut columns_el: Vec<_> = (0..columns).map(|_| Vec::new()).collect();
    for cell in &grid {
        let iso = cell.date.iso();
        let future = cell.date > today;
        let day = by_date.get(&iso);
        let (fill, tip) = match (future, day) {
            (true, _) => (None, format!("No data yet for {iso}")),
            (false, Some(d)) => (Some(heat(d.level)), tooltip_text(d.minutes, &iso, d.target)),
            (false, None) => (Some(heat(0)), tooltip_text(0, &iso, 0)),
        };
        let is_today = cell.date == today;
        let tip: SharedString = tip.into();
        columns_el[cell.column as usize].push((
            cell.row,
            div()
                .id(SharedString::from(format!("day-{iso}")))
                .size(px(CELL))
                .rounded(px(3.))
                .map(|d| match fill {
                    Some(color) => d.bg(color),
                    None => d.border_1().border_color(mist()),
                })
                .when(is_today, |d| d.border_1().border_color(ink()))
                .hover(|s| s.border_1().border_color(ink()))
                .tooltip(move |_, cx| -> AnyView { cx.new(|_| Tooltip(tip.clone())).into() }),
        ));
    }

    let grid_el = div().flex().gap(px(GAP)).children(columns_el.into_iter().map(|cells| {
        let mut slots: Vec<Option<_>> = (0..7).map(|_| None).collect();
        for (row, el) in cells {
            slots[row as usize] = Some(el);
        }
        div().flex().flex_col().gap(px(GAP)).children(slots.into_iter().map(|slot| match slot {
            Some(el) => el.into_any_element(),
            None => div().size(px(CELL)).into_any_element(),
        }))
    }));

    div()
        .flex()
        .flex_col()
        .gap(px(6.))
        .child(div().relative().h(px(16.)).children(month_labels))
        .child(div().flex().child(weekday_labels).child(grid_el))
}

/// "Xh Ym on YYYY-MM-DD", the contract's tooltip copy.
fn tooltip_text(minutes: u32, iso: &str, target: u32) -> String {
    let h = minutes / 60;
    let m = minutes % 60;
    let mut text = format!("{h}h {m}m on {iso}");
    if target > 0 {
        text.push_str(&format!(" · target {}", format_minutes(target)));
    }
    text
}

fn legend() -> impl IntoElement {
    div()
        .flex()
        .items_center()
        .justify_end()
        .gap(px(4.))
        .text_size(px(11.))
        .text_color(stone())
        .child(div().pr(px(4.)).child("Less"))
        .children((0..=4).map(|level| div().size(px(CELL)).rounded(px(3.)).bg(heat(level))))
        .child(div().pl(px(4.)).child("More"))
}

pub struct Tooltip(SharedString);

impl Render for Tooltip {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .font_family(FONT_UI)
            .px(px(10.))
            .py(px(6.))
            .rounded(px(8.))
            .bg(ink())
            .text_color(paper())
            .text_size(TEXT_CAPTION)
            .font_weight(FontWeight::MEDIUM)
            .shadow(shadow_sm())
            .child(self.0.clone())
    }
}

#[cfg(test)]
mod tests {
    #[test]
    fn tooltip_copy() {
        assert_eq!(super::tooltip_text(95, "2026-03-04", 0), "1h 35m on 2026-03-04");
        assert_eq!(
            super::tooltip_text(0, "2026-03-04", 120),
            "0h 0m on 2026-03-04 · target 2h"
        );
    }
}
