use gpui::{Bounds, Context, ElementId, MouseButton, MouseDownEvent, Pixels, div, prelude::*, px};

use crate::components::color_picker::BoundsTracker;
use crate::theme::ThemeColors;

pub const SLIDER_WIDTH: f32 = 140.0;
const TRACK_HEIGHT: f32 = 4.0;
const THUMB_SIZE: f32 = 14.0;

#[derive(Debug, Clone, Copy)]
pub struct SliderSpec {
    pub min: f32,
    pub max: f32,
    pub step: f32,
}

impl SliderSpec {
    pub fn snap(self, raw: f32) -> f32 {
        let clamped = raw.clamp(self.min, self.max);
        if self.step <= 0.0 {
            return clamped;
        }
        let steps = ((clamped - self.min) / self.step).round();
        let val = (self.min + steps * self.step).clamp(self.min, self.max);
        (val * 100.0).round() / 100.0
    }

    pub fn fraction(self, value: f32) -> f32 {
        if (self.max - self.min).abs() < f32::EPSILON {
            0.0
        } else {
            ((value - self.min) / (self.max - self.min)).clamp(0.0, 1.0)
        }
    }

    pub fn value_from_mouse_x(self, mouse_x: Pixels, bounds: Bounds<Pixels>) -> f32 {
        let usable = (f32::from(bounds.size.width) - THUMB_SIZE).max(1.0);
        let rel = f32::from(mouse_x - bounds.left()) - THUMB_SIZE / 2.0;
        let pct = (rel / usable).clamp(0.0, 1.0);
        self.snap(self.min + pct * (self.max - self.min))
    }
}

/// Custom range slider matching src/components/Slider.tsx and .ui-slider CSS.
pub fn render_slider<V: 'static>(
    id: impl Into<ElementId>,
    spec: SliderSpec,
    value: f32,
    hovered: bool,
    theme: ThemeColors,
    on_bounds: impl Fn(&mut V, Bounds<Pixels>) + 'static,
    on_drag_start: impl Fn(&mut V, Pixels, &mut Context<V>) + 'static,
    on_hover: impl Fn(&mut V, bool, &mut Context<V>) + 'static,
    cx: &mut Context<V>,
) -> impl IntoElement {
    let elem_id: ElementId = id.into();
    let pct = spec.fraction(value);
    let usable = SLIDER_WIDTH - THUMB_SIZE;
    let thumb_left = pct * usable;
    let fill_width = pct * SLIDER_WIDTH;
    let thumb_draw_size = if hovered {
        THUMB_SIZE * 1.08
    } else {
        THUMB_SIZE
    };
    let thumb_offset_y = (22.0 - thumb_draw_size) / 2.0;
    let thumb_offset_x = thumb_left - (thumb_draw_size - THUMB_SIZE) / 2.0;
    let thumb_bg = if hovered {
        theme.slider_thumb_hover_bg()
    } else {
        theme.paper_from
    };

    let weak = cx.weak_entity();

    div()
        .id(elem_id)
        .relative()
        .w(px(SLIDER_WIDTH))
        .h(px(22.0))
        .cursor_pointer()
        .on_hover(cx.listener(move |this, is_hovered: &bool, _window, cx| {
            on_hover(this, *is_hovered, cx);
        }))
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, event: &MouseDownEvent, _window, cx| {
                cx.stop_propagation();
                on_drag_start(this, event.position.x, cx);
            }),
        )
        .child(BoundsTracker {
            on_bounds: Box::new(move |bounds, cx| {
                let _ = weak.update(cx, |this, _| {
                    on_bounds(this, bounds);
                });
            }),
        })
        // Unfilled track
        .child(
            div()
                .absolute()
                .left_0()
                .right_0()
                .top(px((22.0 - TRACK_HEIGHT) / 2.0))
                .h(px(TRACK_HEIGHT))
                .rounded_full()
                .bg(theme.border),
        )
        // Filled track
        .child(
            div()
                .absolute()
                .left_0()
                .top(px((22.0 - TRACK_HEIGHT) / 2.0))
                .w(px(fill_width))
                .h(px(TRACK_HEIGHT))
                .rounded_full()
                .bg(theme.accent),
        )
        // Thumb
        .child(
            div()
                .absolute()
                .left(px(thumb_offset_x))
                .top(px(thumb_offset_y))
                .w(px(thumb_draw_size))
                .h(px(thumb_draw_size))
                .rounded_full()
                .bg(thumb_bg)
                .border_2()
                .border_color(theme.accent),
        )
}
