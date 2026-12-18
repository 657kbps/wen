use std::ops::Range;
use std::rc::Rc;

use gpui::{
    Anchor, AnyElement, Bounds, BoxShadow, Context, ElementId, MouseButton, Pixels, SharedString,
    UniformListScrollHandle, Window, anchored, deferred, div, point, prelude::*, px, svg,
    uniform_list,
};

use crate::assets::ICON_CHEVRON_DOWN;
use crate::components::color_picker::BoundsTracker;
use crate::theme::ThemeColors;

pub const SELECT_ITEM_HEIGHT: f32 = 34.0;
pub const SELECT_MENU_MAX_HEIGHT: f32 = 240.0;
pub const SELECT_MENU_PADDING_Y: f32 = 4.0;
const SELECT_MENU_MIN_WIDTH: f32 = 160.0;
const SELECT_MENU_MAX_WIDTH: f32 = 360.0;
const SELECT_ITEM_PADDING_X: f32 = 12.0;

#[derive(Debug, Clone)]
pub struct SelectOption {
    pub label: SharedString,
    pub value: SharedString,
}

/// Trigger button for a custom dropdown select.
/// The menu itself is rendered via `render_select_menu_overlay` in a top-level
/// `deferred()` layer so it always paints above sibling rows and outside scroll clips.
pub fn render_select_trigger<V: 'static>(
    id: impl Into<ElementId>,
    value: &str,
    options: &[SelectOption],
    is_open: bool,
    theme: ThemeColors,
    ui_font: SharedString,
    ui_font_size: f32,
    cx: &mut Context<V>,
    on_bounds: impl Fn(&mut V, Bounds<Pixels>) + 'static,
    on_toggle: impl Fn(&mut V, &mut Context<V>) + 'static,
) -> impl IntoElement {
    let elem_id: ElementId = id.into();
    let selected_label = options
        .iter()
        .find(|o| o.value.as_ref() == value)
        .or_else(|| options.first())
        .map(|o| o.label.clone())
        .unwrap_or_else(|| SharedString::from(value.to_string()));

    let trigger_border = if is_open { theme.accent } else { theme.border };

    let trigger_hover_border = if is_open {
        theme.accent
    } else {
        theme.select_trigger_hover_border()
    };

    let weak = cx.weak_entity();

    div()
        .id(elem_id)
        .relative()
        .min_w(px(SELECT_MENU_MIN_WIDTH))
        .max_w(px(240.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .h(px(28.0))
        .px(px(10.0))
        .border_1()
        .border_color(trigger_border)
        .rounded(px(4.0))
        .bg(theme.select_trigger_bg())
        .cursor_pointer()
        .hover(move |s| {
            s.border_color(trigger_hover_border)
                .bg(theme.select_trigger_hover_bg())
        })
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        .on_click(cx.listener(move |this, _, _window, cx| {
            cx.stop_propagation();
            on_toggle(this, cx);
        }))
        .child(BoundsTracker {
            on_bounds: Box::new(move |bounds, cx| {
                let _ = weak.update(cx, |this, _| {
                    on_bounds(this, bounds);
                });
            }),
        })
        .child(
            div()
                .min_w_0()
                .flex_1()
                .truncate()
                .font_family(ui_font)
                .text_size(px(ui_font_size))
                .text_color(theme.text_primary)
                .child(selected_label),
        )
        .child(
            svg()
                .path(ICON_CHEVRON_DOWN)
                .size(px(ui_font_size * 1.1))
                .flex_shrink_0()
                .text_color(theme.text_muted),
        )
}

/// Topmost virtualized dropdown menu overlay using `deferred` + `anchored` + `uniform_list`.
/// Only visible rows are laid out, making 500+ font lists open instantaneously.
/// `menu_width` allows widening the menu (anchored to the trigger's right edge) so long
/// font family names fit cleanly without clipping.
pub fn render_select_menu_overlay<V: 'static>(
    id: impl Into<ElementId>,
    trigger_bounds: Bounds<Pixels>,
    current_value: String,
    options: Rc<Vec<SelectOption>>,
    menu_width: f32,
    scroll_handle: UniformListScrollHandle,
    theme: ThemeColors,
    ui_font: SharedString,
    ui_font_size: f32,
    window: &Window,
    cx: &mut Context<V>,
    on_select: impl Fn(&mut V, String, &mut Context<V>) + 'static,
) -> AnyElement {
    let elem_id: ElementId = id.into();
    let count = options.len();
    let content_h = (count as f32) * SELECT_ITEM_HEIGHT + SELECT_MENU_PADDING_Y * 2.0;
    let menu_h = content_h
        .min(SELECT_MENU_MAX_HEIGHT)
        .max(SELECT_ITEM_HEIGHT);
    let trigger_w = f32::from(trigger_bounds.size.width);
    let vp_w = f32::from(window.viewport_size().width);
    let max_allowed_w = (vp_w - 24.0)
        .min(SELECT_MENU_MAX_WIDTH)
        .max(SELECT_MENU_MIN_WIDTH);
    let menu_w = trigger_w
        .max(menu_width)
        .clamp(SELECT_MENU_MIN_WIDTH, max_allowed_w);

    // Flip upward if there isn't enough space below the trigger.
    let vp_h = f32::from(window.viewport_size().height);
    let space_below = vp_h - f32::from(trigger_bounds.bottom()) - 8.0;
    let open_upward = space_below < menu_h && f32::from(trigger_bounds.top()) > menu_h + 8.0;

    // Anchor to the trigger's right edge so a wider menu expands cleanly to the left
    // and stays aligned with right-side settings controls.
    let (anchor_corner, anchor_pos) = if open_upward {
        (
            Anchor::BottomRight,
            point(trigger_bounds.right(), trigger_bounds.top() - px(4.0)),
        )
    } else {
        (
            Anchor::TopRight,
            point(trigger_bounds.right(), trigger_bounds.bottom() + px(4.0)),
        )
    };

    let menu_shadow = BoxShadow {
        color: theme.text_primary.opacity(0.08),
        offset: point(px(0.0), px(8.0)),
        blur_radius: px(24.0),
        spread_radius: px(0.0),
        inset: false,
    };

    let weak = cx.weak_entity();
    let on_select_rc = Rc::new(on_select);
    let list_h = (menu_h - SELECT_MENU_PADDING_Y * 2.0).max(SELECT_ITEM_HEIGHT);

    let list = uniform_list(
        SharedString::from(format!("{elem_id:?}-virtual-list")),
        count,
        move |range: Range<usize>, _window, _cx| {
            let mut items = Vec::with_capacity(range.len());
            for i in range {
                let opt = &options[i];
                let is_selected = opt.value.as_ref() == current_value;
                let val = opt.value.to_string();
                let label = opt.label.clone();
                let font = ui_font.clone();
                let weak_item = weak.clone();
                let on_select_item = on_select_rc.clone();

                items.push(
                    div()
                        .id(SharedString::from(format!("sel-opt-{i}")))
                        .w_full()
                        .h(px(SELECT_ITEM_HEIGHT))
                        .px(px(SELECT_ITEM_PADDING_X))
                        .flex()
                        .items_center()
                        .overflow_hidden()
                        .cursor_pointer()
                        .font_family(font)
                        .text_size(px(ui_font_size))
                        .text_color(if is_selected {
                            theme.accent
                        } else {
                            theme.text_primary
                        })
                        .hover(move |s| s.bg(theme.select_option_hover_bg()))
                        .on_mouse_down(MouseButton::Left, |_, _, cx| {
                            cx.stop_propagation();
                        })
                        .on_click(move |_, _window, cx| {
                            cx.stop_propagation();
                            let _ = weak_item.update(cx, |this, cx| {
                                on_select_item(this, val.clone(), cx);
                            });
                        })
                        .child(div().w_full().min_w_0().truncate().child(label)),
                );
            }
            items
        },
    )
    .h(px(list_h))
    .w_full()
    .track_scroll(&scroll_handle);

    deferred(
        anchored()
            .anchor(anchor_corner)
            .position(anchor_pos)
            .snap_to_window_with_margin(px(8.0))
            .child(
                div()
                    .id(elem_id)
                    .w(px(menu_w))
                    .h(px(menu_h))
                    .py(px(SELECT_MENU_PADDING_Y))
                    .border_1()
                    .border_color(theme.border)
                    .rounded(px(4.0))
                    .bg(theme.paper_from)
                    .shadow(vec![menu_shadow])
                    .overflow_hidden()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| {
                        cx.stop_propagation();
                    })
                    .on_scroll(|_, _, cx| {
                        cx.stop_propagation();
                    })
                    .child(list),
            ),
    )
    .with_priority(10)
    .into_any_element()
}

/// Fast approximate width estimation for a dropdown menu so long font names fit cleanly
/// without running HarfBuzz shaping on 500+ strings.
pub fn estimate_menu_width(options: &[SelectOption], font_size: f32) -> f32 {
    let max_units = options
        .iter()
        .map(|o| {
            o.label
                .chars()
                .map(|c| {
                    if c.is_ascii() {
                        if c.is_ascii_uppercase() || c == 'm' || c == 'w' {
                            0.64
                        } else if c == 'i' || c == 'l' || c == ' ' || c == '.' || c == '-' {
                            0.30
                        } else {
                            0.52
                        }
                    } else {
                        1.0
                    }
                })
                .sum::<f32>()
        })
        .fold(0.0f32, f32::max);

    let estimated = max_units * font_size + SELECT_ITEM_PADDING_X * 2.0 + 18.0;
    estimated.clamp(SELECT_MENU_MIN_WIDTH, SELECT_MENU_MAX_WIDTH)
}
