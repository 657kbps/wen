use gpui::{Context, SharedString, Window, div, prelude::*, px};

use crate::app::{Route, WenApp};
use crate::components::inline_create::render_inline_create;
use crate::components::page_shell::{PageShellConfig, render_page_shell};
use crate::models::APP_VERSION;

pub fn render_home(
    app: &mut WenApp,
    window: &mut Window,
    cx: &mut Context<WenApp>,
) -> impl IntoElement {
    let theme = app.theme(window);
    let t = app.messages();
    let ui_font = app.ui_font();
    let ui_font_size = app.settings.ui_font_size;

    let title_el = div()
        .flex()
        .flex_row()
        .items_baseline()
        .gap(px(8.0))
        .child("文")
        .child(
            div()
                .text_size(px(12.0))
                .font_weight(gpui::FontWeight::NORMAL)
                .text_color(theme.text_muted)
                .child(format!("v{APP_VERSION}")),
        )
        .into_any_element();

    let right_el = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(16.0))
        .child(
            div()
                .id("home-stats-btn")
                .cursor_pointer()
                .text_size(px(ui_font_size * 0.9))
                .text_color(theme.text_muted)
                .hover(move |s| s.text_color(theme.text_primary))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.navigate(Route::Stats, window, cx);
                }))
                .child(t.common_stats()),
        )
        .child(
            div()
                .id("home-settings-btn")
                .cursor_pointer()
                .text_size(px(ui_font_size * 0.9))
                .text_color(theme.text_muted)
                .hover(move |s| s.text_color(theme.text_primary))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.navigate(Route::AppSettings, window, cx);
                }))
                .child(t.common_settings()),
        )
        .child(
            div()
                .id("home-create-btn")
                .cursor_pointer()
                .text_size(px(ui_font_size * 0.9))
                .text_color(theme.text_muted)
                .hover(move |s| s.text_color(theme.text_primary))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.start_home_create(window, cx);
                }))
                .child(t.common_create()),
        )
        .into_any_element();

    let mut body = div().flex().flex_col().flex_1().w_full();

    if app.home_creating {
        let input = app.inline_create_input.clone();
        body = body.child(render_inline_create(
            input,
            theme,
            t,
            ui_font.clone(),
            ui_font_size,
            cx,
            |this, cx| {
                let name = this.inline_create_input.read(cx).value().trim().to_string();
                this.home_creating = false;
                this.prompt_create_book(name, cx);
            },
            |this, cx| {
                this.home_creating = false;
                cx.notify();
            },
        ));
    }

    if app.books.is_empty() && !app.home_creating {
        body = body.child(
            div().flex().flex_1().items_center().justify_center().child(
                div()
                    .id("home-empty-create")
                    .cursor_pointer()
                    .text_size(px(ui_font_size * 0.9))
                    .text_color(theme.text_muted)
                    .hover(move |s| s.text_color(theme.text_primary))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.start_home_create(window, cx);
                    }))
                    .child(t.home_new_book_empty()),
            ),
        );
    } else {
        let total = app.books.len();
        let list_items = app.books.iter().enumerate().map(|(idx, book)| {
            let book_id = book.id.clone();
            let book_name = book.name.clone();
            let is_last = idx + 1 == total;
            div()
                .id(SharedString::from(format!("book-item-{book_id}")))
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .py(px(14.0))
                .when(!is_last, |el| el.border_b_1().border_color(theme.border))
                .cursor_pointer()
                .text_size(px(ui_font_size))
                .text_color(theme.text_primary)
                .hover(|s| s.opacity(0.7))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.open_book(&book_id, window, cx);
                }))
                .child(book_name)
        });
        body = body.child(div().flex().flex_col().w_full().children(list_items));
    }

    let scroll_handle = app.scrollbar.scroll_handle.clone();
    let rail = app.render_scrollbar_rail(theme, window, cx);

    render_page_shell(
        PageShellConfig {
            title: Some(title_el),
            has_back: false,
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
        |_, _, _| {},
        |_, _, _| {},
    )
}
