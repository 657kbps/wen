use gpui::{Context, Window, div, prelude::*, px};

use crate::app::{Route, WenApp};
use crate::components::heatmap::render_heatmap;
use crate::components::page_shell::{PageShellConfig, render_page_shell};
use crate::storage::format_number;

pub fn render_stats(
    app: &mut WenApp,
    window: &mut Window,
    cx: &mut Context<WenApp>,
) -> impl IntoElement {
    let theme = app.theme(window);
    let t = app.messages();
    let ui_font = app.ui_font();
    let ui_font_size = app.settings.ui_font_size;

    let body = div()
        .flex()
        .flex_col()
        .w_full()
        .gap(px(32.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(24.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(theme.text_muted)
                                .child(t.stats_saved_words()),
                        )
                        .child(
                            div()
                                .mt(px(4.0))
                                .text_size(px(30.0))
                                .font_weight(gpui::FontWeight::LIGHT)
                                .text_color(theme.text_primary)
                                .child(format_number(app.stats.saved_words)),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(theme.text_muted)
                                .child(t.stats_input_words()),
                        )
                        .child(
                            div()
                                .mt(px(4.0))
                                .text_size(px(30.0))
                                .font_weight(gpui::FontWeight::LIGHT)
                                .text_color(theme.text_primary)
                                .child(format_number(app.stats.total_words)),
                        ),
                ),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .child(
                    div()
                        .mb(px(16.0))
                        .text_size(px(14.0))
                        .text_color(theme.text_muted)
                        .child(t.stats_last_year()),
                )
                .child(render_heatmap(
                    &app.stats.days,
                    theme,
                    t,
                    ui_font.clone(),
                    ui_font_size,
                )),
        );

    let scroll_handle = app.scrollbar.scroll_handle.clone();
    let rail = app.render_scrollbar_rail(theme, window, cx);

    render_page_shell(
        PageShellConfig {
            title: Some(div().child(t.stats_title()).into_any_element()),
            has_back: true,
            right: None,
            flush_header_bottom: false,
            chrome_opacity: 1.0,
            fade_edges: false,
            scroll_handle,
            scrollbar_rail: rail,
        },
        body,
        theme,
        ui_font,
        cx,
        WenApp::scrollbar_mut,
        |this, window, cx| {
            this.navigate(Route::Home, window, cx);
        },
        |_, _, _| {},
    )
}
