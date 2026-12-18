use gpui::{Context, Window, div, prelude::*, px};

use crate::app::{Route, WenApp};
use crate::components::page_shell::{PageShellConfig, render_page_shell};

// Exact CSS spacing: .editor-chapter-title { margin-top: 8rem; margin-bottom: 4rem; font-size: 1.5rem; line-height: 1.5; }
const TITLE_MARGIN_TOP: f32 = 128.0;
const TITLE_MARGIN_BOTTOM: f32 = 64.0;
const TITLE_FONT_SIZE: f32 = 24.0;
const TITLE_LINE_HEIGHT: f32 = 36.0;

pub fn render_chapter_editor(
    app: &mut WenApp,
    book_id: &str,
    _chapter_id: &str,
    window: &mut Window,
    cx: &mut Context<WenApp>,
) -> impl IntoElement {
    let theme = app.theme(window);
    let t = app.messages();
    let ui_font = app.ui_font();
    let editor_font = app.editor_font();
    let ui_font_size = app.settings.ui_font_size;
    let is_fullscreen = window.is_fullscreen();
    let book_id_back = book_id.to_string();

    // Compute whether chapter title is ~90% scrolled out of view.
    let scroll_top = app.scrollbar.scroll_top();
    let visible_bottom = (TITLE_MARGIN_TOP + TITLE_LINE_HEIGHT - scroll_top).max(0.0);
    let visible_fraction = (visible_bottom / TITLE_LINE_HEIGHT).clamp(0.0, 1.0);
    let title_out_of_view = visible_fraction < 0.1;

    let display_label = if title_out_of_view {
        let trimmed = app.editor_title_text.trim();
        if trimmed.is_empty() {
            t.common_untitled_chapter().to_string()
        } else {
            trimmed.to_string()
        }
    } else {
        t.common_back().to_string()
    };

    app.header_title_fade.update(cx, |fade, cx| {
        fade.sync_value_silent(display_label, cx);
    });

    if app.is_chrome_animating() {
        window.request_animation_frame();
    }
    let chrome_opacity = app.chrome_opacity();

    let title_el = app
        .header_title_fade
        .read(cx)
        .render_label(window)
        .into_any_element();

    let fs_label = if is_fullscreen {
        t.editor_exit_fullscreen()
    } else {
        t.editor_fullscreen()
    };

    let right_el = div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(16.0))
        .child(
            div()
                .text_size(px(14.0))
                .text_color(theme.text_muted)
                .child(t.editor_word_count(app.editor_word_count)),
        )
        .child(
            div()
                .id("editor-fullscreen-btn")
                .text_size(px(ui_font_size * 0.9))
                .text_color(theme.text_muted)
                .when(chrome_opacity > 0.05, |el| {
                    el.cursor_pointer()
                        .hover(move |s| s.text_color(theme.text_primary))
                        .on_click(|_, window, _cx| {
                            window.toggle_fullscreen();
                        })
                })
                .child(fs_label),
        )
        .into_any_element();

    // Update title input & editor typography dynamically.
    app.editor_title_input.update(cx, |inp, cx| {
        inp.set_placeholder(t.editor_title_placeholder(), cx);
        inp.apply_style(
            editor_font.clone(),
            px(TITLE_FONT_SIZE),
            px(TITLE_LINE_HEIGHT),
            theme.text_primary,
            theme.text_muted,
            theme.selection_bg(),
        );
    });

    let titlebar_h = if is_fullscreen {
        0.0
    } else {
        crate::components::title_bar::TITLEBAR_HEIGHT
    };
    let vp_h = (f32::from(window.viewport_size().height) - titlebar_h - 48.0 - 64.0).max(160.0);

    app.editor.update(cx, |ed, _| {
        ed.apply_style(
            editor_font.clone(),
            app.settings.editor_font_size,
            app.settings.line_height,
            app.settings.paragraph_spacing,
            vp_h,
            theme.text_primary,
            theme.selection_bg(),
        );
    });

    let title_input = app.editor_title_input.clone();
    let editor = app.editor.clone();

    let body = div()
        .flex()
        .flex_col()
        .flex_1()
        .w_full()
        .child(
            div()
                .mt(px(TITLE_MARGIN_TOP))
                .mb(px(TITLE_MARGIN_BOTTOM))
                .w_full()
                .child(title_input),
        )
        .child(editor);

    let scroll_handle = app.scrollbar.scroll_handle.clone();
    let rail = app.render_scrollbar_rail(theme, window, cx);

    let shell = render_page_shell(
        PageShellConfig {
            title: Some(title_el),
            has_back: true,
            right: Some(right_el),
            flush_header_bottom: true,
            chrome_opacity,
            fade_edges: true,
            scroll_handle,
            scrollbar_rail: rail,
        },
        body,
        theme,
        ui_font,
        cx,
        WenApp::scrollbar_mut,
        move |this, window, cx| {
            this.navigate(
                Route::Chapters {
                    book_id: book_id_back.clone(),
                },
                window,
                cx,
            );
        },
        |this, _window, cx| {
            this.bump_header_chrome(cx);
        },
    );

    // Track mouse movement on editor page to reveal header chrome.
    div()
        .size_full()
        .on_mouse_move(cx.listener(|this, _, _window, cx| {
            this.bump_header_chrome(cx);
        }))
        .child(shell)
}

pub const EDITOR_CONTENT_TOP_OFFSET: f32 =
    TITLE_MARGIN_TOP + TITLE_LINE_HEIGHT + TITLE_MARGIN_BOTTOM;
