use chrono::{Datelike, Duration, Local};
use std::collections::HashMap;

use gpui::{Context, Hsla, SharedString, Window, div, prelude::*, px};

use crate::i18n::LocaleMessages;
use crate::theme::ThemeColors;

const WEEKS: i64 = 53;
const DAYS_PER_WEEK: i64 = 7;

struct HeatmapTooltip {
    text: String,
    font: SharedString,
    font_size: f32,
    bg: Hsla,
    border: Hsla,
    fg: Hsla,
}

impl Render for HeatmapTooltip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(px(8.0))
            .py(px(4.0))
            .rounded(px(4.0))
            .bg(self.bg)
            .border_1()
            .border_color(self.border)
            .shadow_sm()
            .font_family(self.font.clone())
            .text_size(px(self.font_size))
            .text_color(self.fg)
            .child(self.text.clone())
    }
}

fn get_level(count: u64, max: u64) -> usize {
    if count == 0 || max == 0 {
        return 0;
    }
    let ratio = count as f64 / max as f64;
    if ratio < 0.25 {
        1
    } else if ratio < 0.5 {
        2
    } else if ratio < 0.75 {
        3
    } else {
        4
    }
}

/// 53x7 writing activity heatmap matching src/components/Heatmap.tsx exactly.
pub fn render_heatmap(
    days: &HashMap<String, u64>,
    theme: ThemeColors,
    t: LocaleMessages,
    ui_font: SharedString,
    ui_font_size: f32,
) -> impl IntoElement {
    let today = Local::now().date_naive();
    let total_days = WEEKS * DAYS_PER_WEEK;
    let mut start = today - Duration::days(total_days - 1);
    let day_of_week = start.weekday().num_days_from_sunday() as i64;
    start -= Duration::days(day_of_week);

    let mut cells: Vec<(String, u64)> = Vec::new();
    let mut max_count = 0u64;

    for i in 0..(total_days + day_of_week) {
        let d = start + Duration::days(i);
        if d > today {
            break;
        }
        let key = d.format("%Y-%m-%d").to_string();
        let count = days.get(&key).copied().unwrap_or(0);
        if count > max_count {
            max_count = count;
        }
        cells.push((key, count));
    }

    let mut weeks = Vec::new();
    for chunk in cells.chunks(DAYS_PER_WEEK as usize) {
        weeks.push(chunk.to_vec());
    }

    let tooltip_font_size = (ui_font_size * 0.78).max(11.0);

    div().id("heatmap-scroll").overflow_x_scroll().child(
        div()
            .flex()
            .flex_row()
            .gap(px(3.0))
            .children(weeks.into_iter().enumerate().map(move |(wi, week)| {
                let font_w = ui_font.clone();
                div()
                    .id(("heatmap-week", wi))
                    .flex()
                    .flex_col()
                    .gap(px(3.0))
                    .children(week.into_iter().map(move |(date, count)| {
                        let level = get_level(count, max_count);
                        let tooltip_text = t.heatmap_day_tooltip(&date, count);
                        let font = font_w.clone();
                        div()
                            .id(SharedString::from(format!("hm-{date}")))
                            .w(px(11.0))
                            .h(px(11.0))
                            .rounded(px(2.0))
                            .bg(theme.heatmap[level])
                            .tooltip(move |_window, cx| {
                                cx.new(|_| HeatmapTooltip {
                                    text: tooltip_text.clone(),
                                    font: font.clone(),
                                    font_size: tooltip_font_size,
                                    bg: theme.paper_from,
                                    border: theme.border,
                                    fg: theme.text_primary,
                                })
                                .into()
                            })
                    }))
            })),
    )
}
