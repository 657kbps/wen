use gpui::{
    AnyElement, Context, MouseButton, MouseMoveEvent, MouseUpEvent, ScrollHandle, SharedString,
    div, linear_color_stop, linear_gradient, prelude::*, px, svg,
};

use crate::assets::ICON_ARROW_LEFT;
use crate::components::overlay_scrollbar::OverlayScrollbarState;
use crate::theme::ThemeColors;

pub const MAX_PAGE_WIDTH: f32 = 896.0; // Tailwind max-w-4xl
pub const PAGE_PADDING_X: f32 = 24.0; // Tailwind px-6
pub const PAGE_HEADER_PADDING_Y: f32 = 16.0;
pub const PAGE_HEADER_CONTENT_HEIGHT: f32 = 32.0;

pub struct PageShellConfig {
    pub title: Option<AnyElement>,
    pub has_back: bool,
    pub right: Option<AnyElement>,
    pub flush_header_bottom: bool,
    pub chrome_opacity: f32,
    pub fade_edges: bool,
    pub scroll_handle: ScrollHandle,
    pub scrollbar_rail: Option<AnyElement>,
}

/// Shared centered page layout matching src/components/PageShell.tsx exactly.
pub fn render_page_shell<V: 'static>(
    config: PageShellConfig,
    children: impl IntoElement,
    theme: ThemeColors,
    ui_font: SharedString,
    cx: &mut Context<V>,
    get_scrollbar: fn(&mut V) -> &mut OverlayScrollbarState,
    on_back: impl Fn(&mut V, &mut gpui::Window, &mut Context<V>) + 'static,
    on_user_scroll: impl Fn(&mut V, &mut gpui::Window, &mut Context<V>) + 'static,
) -> AnyElement {
    let header_pb = if config.flush_header_bottom {
        0.0
    } else {
        PAGE_HEADER_PADDING_Y
    };
    let header_min_h = PAGE_HEADER_PADDING_Y + PAGE_HEADER_CONTENT_HEIGHT + header_pb;

    let mut left_group = div()
        .flex()
        .flex_row()
        .h(px(PAGE_HEADER_CONTENT_HEIGHT))
        .min_w_0()
        .flex_1()
        .items_center()
        .gap(px(12.0))
        .opacity(config.chrome_opacity);

    if config.has_back {
        let mut back_btn = div()
            .id("page-back-btn")
            .flex()
            .flex_row()
            .max_w_full()
            .min_w_0()
            .items_center()
            .gap(px(12.0))
            .text_color(theme.text_primary)
            .when(config.chrome_opacity > 0.05, |el| {
                el.cursor_pointer()
                    .hover(|s| s.opacity(0.7))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        on_back(this, window, cx);
                    }))
            })
            .child(
                svg()
                    .path(ICON_ARROW_LEFT)
                    .size(px(16.0))
                    .flex_shrink_0()
                    .text_color(theme.text_primary),
            );

        if let Some(title) = config.title {
            back_btn = back_btn.child(
                div()
                    .min_w_0()
                    .overflow_hidden()
                    .text_ellipsis()
                    .whitespace_nowrap()
                    .text_size(px(18.0))
                    .line_height(px(28.0))
                    .child(title),
            );
        }

        left_group = left_group.child(back_btn);
    } else if let Some(title) = config.title {
        left_group = left_group.child(
            div()
                .flex()
                .flex_row()
                .min_w_0()
                .flex_1()
                .items_baseline()
                .gap(px(8.0))
                .text_size(px(18.0))
                .line_height(px(28.0))
                .text_color(theme.text_primary)
                .child(title),
        );
    }

    let mut header = div()
        .flex()
        .flex_row()
        .flex_shrink_0()
        .items_start()
        .justify_between()
        .min_h(px(header_min_h))
        .pt(px(PAGE_HEADER_PADDING_Y))
        .pb(px(header_pb))
        .w_full()
        .child(left_group);

    if let Some(right) = config.right {
        header = header.child(
            div()
                .flex()
                .flex_row()
                .h(px(PAGE_HEADER_CONTENT_HEIGHT))
                .flex_shrink_0()
                .items_center()
                .gap(px(16.0))
                .opacity(config.chrome_opacity)
                .child(right),
        );
    }

    let main_pb = if config.fade_edges { 64.0 } else { 24.0 };
    let paper_transparent = theme.paper_from.opacity(0.0);

    let mut scroll_shell = div().relative().size_full().min_h_0().child(
        div()
            .id("page-scroll-viewport")
            .size_full()
            .min_h_0()
            .overflow_y_scroll()
            .track_scroll(&config.scroll_handle)
            .on_scroll(cx.listener(move |this, _, window, cx| {
                get_scrollbar(this).start_auto_hide_task(cx, get_scrollbar);
                on_user_scroll(this, window, cx);
                cx.notify();
            }))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .min_h_full()
                    .w_full()
                    .max_w(px(MAX_PAGE_WIDTH))
                    .mx_auto()
                    .px(px(PAGE_PADDING_X))
                    .child(children),
            ),
    );

    if config.fade_edges {
        scroll_shell = scroll_shell
            .child(
                div()
                    .absolute()
                    .top_0()
                    .left_0()
                    .right_0()
                    .h(px(32.0))
                    .bg(linear_gradient(
                        180.0,
                        linear_color_stop(theme.paper_from, 0.0),
                        linear_color_stop(paper_transparent, 1.0),
                    )),
            )
            .child(
                div()
                    .absolute()
                    .bottom_0()
                    .left_0()
                    .right_0()
                    .h(px(32.0))
                    .bg(linear_gradient(
                        0.0,
                        linear_color_stop(theme.paper_from, 0.0),
                        linear_color_stop(paper_transparent, 1.0),
                    )),
            );
    }

    if let Some(rail) = config.scrollbar_rail {
        scroll_shell = scroll_shell.child(rail);
    }

    div()
        .flex()
        .flex_col()
        .size_full()
        .font_family(ui_font)
        .text_color(theme.text_primary)
        .on_mouse_move(
            cx.listener(move |this, event: &MouseMoveEvent, _window, cx| {
                if get_scrollbar(this).on_drag_move(event) {
                    cx.notify();
                }
            }),
        )
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseUpEvent, _window, cx| {
                get_scrollbar(this).on_drag_end(event, cx, get_scrollbar);
            }),
        )
        .child(
            div()
                .w_full()
                .max_w(px(MAX_PAGE_WIDTH))
                .mx_auto()
                .px(px(PAGE_PADDING_X))
                .flex_shrink_0()
                .child(header),
        )
        .child(
            div()
                .flex()
                .flex_col()
                .flex_1()
                .min_h_0()
                .overflow_hidden()
                .pb(px(main_pb))
                .child(scroll_shell),
        )
        .into_any_element()
}
