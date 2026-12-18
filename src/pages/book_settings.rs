use gpui::{Context, TextAlign, Window, div, prelude::*, px};

use crate::app::{Route, WenApp};
use crate::components::page_shell::{PageShellConfig, render_page_shell};

pub fn render_book_settings(
    app: &mut WenApp,
    book_id: &str,
    window: &mut Window,
    cx: &mut Context<WenApp>,
) -> impl IntoElement {
    let theme = app.theme(window);
    let t = app.messages();
    let ui_font = app.ui_font();
    let ui_font_size = app.settings.ui_font_size;
    let book_id_back = book_id.to_string();
    let book_id_path = book_id.to_string();

    let right_el = div()
        .id("book-settings-delete-btn")
        .cursor_pointer()
        .text_size(px(ui_font_size * 0.9))
        .text_color(theme.text_muted)
        .hover(move |s| s.text_color(theme.danger))
        .on_click(cx.listener(|this, _, window, cx| {
            this.open_delete_book_dialog(window, cx);
        }))
        .child(t.book_settings_delete_book())
        .into_any_element();

    app.book_name_input.update(cx, |inp, _| {
        inp.set_text_align(TextAlign::Right);
        inp.apply_style(
            ui_font.clone(),
            px(ui_font_size),
            px(ui_font_size * 1.5),
            theme.text_primary,
            theme.text_muted,
            theme.selection_bg(),
        );
    });

    let name_input = app.book_name_input.clone();
    let current_path = app.current_book_path.clone();

    let body = div()
        .flex()
        .flex_col()
        .w_full()
        // Name row
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .py(px(16.0))
                .border_b_1()
                .border_color(theme.border)
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(ui_font_size))
                        .child(t.book_settings_name()),
                )
                .child(div().flex_1().min_w_0().py(px(4.0)).child(name_input)),
        )
        // Save path row
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .py(px(16.0))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_size(px(ui_font_size))
                        .child(t.book_settings_save_path()),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .gap(px(10.0))
                        .flex_1()
                        .min_w_0()
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_size(px(14.0))
                                .text_color(theme.text_muted)
                                .child(current_path),
                        )
                        .child(
                            div()
                                .id("book-settings-change-path")
                                .flex_shrink_0()
                                .cursor_pointer()
                                .text_size(px(ui_font_size))
                                .text_color(theme.text_primary)
                                .hover(|s| s.opacity(0.7))
                                .on_click(cx.listener(move |this, _, _window, cx| {
                                    this.prompt_change_book_path(&book_id_path, cx);
                                }))
                                .child(t.book_settings_change_path()),
                        ),
                ),
        );

    let scroll_handle = app.scrollbar.scroll_handle.clone();
    let rail = app.render_scrollbar_rail(theme, window, cx);

    let shell = render_page_shell(
        PageShellConfig {
            title: Some(div().child(t.book_settings_title()).into_any_element()),
            has_back: true,
            right: Some(right_el),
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
        move |this, window, cx| {
            this.save_book_name(&book_id_back, cx);
            this.navigate(
                Route::Chapters {
                    book_id: book_id_back.clone(),
                },
                window,
                cx,
            );
        },
        |_, _, _| {},
    );

    div().relative().size_full().child(shell)
}
