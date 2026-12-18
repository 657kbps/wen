use gpui::{Context, SharedString, Window, div, prelude::*, px};

use crate::app::{Route, WenApp};
use crate::components::inline_create::render_inline_create;
use crate::components::page_shell::{PageShellConfig, render_page_shell};

pub fn render_chapters(
    app: &mut WenApp,
    book_id: &str,
    window: &mut Window,
    cx: &mut Context<WenApp>,
) -> impl IntoElement {
    let theme = app.theme(window);
    let t = app.messages();
    let ui_font = app.ui_font();
    let ui_font_size = app.settings.ui_font_size;
    let book_id_owned = book_id.to_string();

    let book_title = if app.current_book_name.is_empty() {
        "…".to_string()
    } else {
        app.current_book_name.clone()
    };

    let chapter_count = app.chapters.len();
    let book_id_settings = book_id_owned.clone();

    let right_el = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(16.0))
        .child(
            div()
                .text_size(px(14.0))
                .text_color(theme.text_muted)
                .child(t.chapters_count(chapter_count)),
        )
        .child(
            div()
                .id("chapters-settings-btn")
                .cursor_pointer()
                .text_size(px(ui_font_size * 0.9))
                .text_color(theme.text_muted)
                .hover(move |s| s.text_color(theme.text_primary))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.navigate(
                        Route::BookSettings {
                            book_id: book_id_settings.clone(),
                        },
                        window,
                        cx,
                    );
                }))
                .child(t.common_settings()),
        )
        .child(
            div()
                .id("chapters-create-btn")
                .cursor_pointer()
                .text_size(px(ui_font_size * 0.9))
                .text_color(theme.text_muted)
                .hover(move |s| s.text_color(theme.text_primary))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.start_chapter_create(window, cx);
                }))
                .child(t.common_create()),
        )
        .into_any_element();

    let mut body = div().flex().flex_col().flex_1().w_full();

    if app.chapter_creating {
        let input = app.inline_create_input.clone();
        let bid = book_id_owned.clone();
        body = body.child(render_inline_create(
            input,
            theme,
            t,
            ui_font.clone(),
            ui_font_size,
            cx,
            move |this, cx| {
                let title = this.inline_create_input.read(cx).value().trim().to_string();
                this.chapter_creating = false;
                this.create_and_open_chapter(&bid, &title, cx);
            },
            |this, cx| {
                this.chapter_creating = false;
                cx.notify();
            },
        ));
    }

    if app.chapters.is_empty() && !app.chapter_creating {
        body = body.child(
            div().flex().flex_1().items_center().justify_center().child(
                div()
                    .id("chapters-empty-create")
                    .cursor_pointer()
                    .text_size(px(ui_font_size * 0.9))
                    .text_color(theme.text_muted)
                    .hover(move |s| s.text_color(theme.text_primary))
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.start_chapter_create(window, cx);
                    }))
                    .child(t.chapters_new_chapter_empty()),
            ),
        );
    } else {
        let total = app.chapters.len();
        let rows = app.chapters.iter().enumerate().map(|(idx, chapter)| {
            let cid = chapter.id.clone();
            let cid_hover = cid.clone();
            let cid_open = cid.clone();
            let cid_del = cid.clone();
            let title = chapter.title.clone();
            let word_count = chapter.word_count;
            let chapter_meta = chapter.clone();
            let bid = book_id_owned.clone();
            let is_last = idx + 1 == total;
            let is_hovered = app.hovered_chapter_id.as_deref() == Some(cid.as_str());

            div()
                .id(SharedString::from(format!("chapter-row-{cid}")))
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .py(px(14.0))
                .when(!is_last, |el| el.border_b_1().border_color(theme.border))
                .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                    if *hovered {
                        this.hovered_chapter_id = Some(cid_hover.clone());
                        cx.notify();
                    } else if this.hovered_chapter_id.as_deref() == Some(cid_hover.as_str()) {
                        this.hovered_chapter_id = None;
                        cx.notify();
                    }
                }))
                .child(
                    div()
                        .id(SharedString::from(format!("chapter-main-{cid_open}")))
                        .flex_1()
                        .min_w_0()
                        .cursor_pointer()
                        .text_size(px(ui_font_size))
                        .text_color(theme.text_primary)
                        .overflow_hidden()
                        .text_ellipsis()
                        .whitespace_nowrap()
                        .hover(|s| s.opacity(0.7))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.navigate(
                                Route::ChapterEditor {
                                    book_id: bid.clone(),
                                    chapter_id: cid_open.clone(),
                                },
                                window,
                                cx,
                            );
                        }))
                        .child(title),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .flex_shrink_0()
                        .child(
                            div()
                                .text_size(px(14.0))
                                .text_color(theme.text_muted)
                                .child(word_count.to_string()),
                        )
                        .when(is_hovered, |el| {
                            el.child(
                                div()
                                    .id(SharedString::from(format!("chapter-del-{cid_del}")))
                                    .cursor_pointer()
                                    .text_size(px(ui_font_size * 0.9))
                                    .text_color(theme.text_muted)
                                    .hover(move |s| s.text_color(theme.danger))
                                    .on_click(cx.listener(move |this, _, _window, cx| {
                                        this.pending_delete_chapter = Some(chapter_meta.clone());
                                        cx.notify();
                                    }))
                                    .child(t.common_delete()),
                            )
                        }),
                )
        });
        body = body.child(div().flex().flex_col().w_full().children(rows));
    }

    let scroll_handle = app.scrollbar.scroll_handle.clone();
    let rail = app.render_scrollbar_rail(theme, window, cx);

    let shell = render_page_shell(
        PageShellConfig {
            title: Some(div().child(book_title).into_any_element()),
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
        |this, window, cx| {
            this.navigate(Route::Home, window, cx);
        },
        |_, _, _| {},
    );

    div().relative().size_full().child(shell)
}
