use std::time::{Duration, Instant};

use gpui::{
    AnyElement, Bounds, Context, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent, Pixels,
    ScrollHandle, Task, Window, div, point, prelude::*, px,
};

use crate::theme::ThemeColors;

const MIN_THUMB: f32 = 32.0;
const HIDE_DELAY_MS: u64 = 1000;
const FADE_MS: f32 = 200.0;
const RAIL_WIDTH: f32 = 12.0;

struct DragState {
    start_y: Pixels,
    start_scroll_top: Pixels,
    max_scroll: Pixels,
    track_travel: Pixels,
}

/// Floating overlay scrollbar matching src/components/OverlayScrollbar.tsx.
/// Shows on scroll or rail hover, fades out over 200ms after 1000ms idle.
pub struct OverlayScrollbarState {
    pub scroll_handle: ScrollHandle,
    visible: bool,
    opacity_from: f32,
    opacity_to: f32,
    opacity_anim_start: Instant,
    hovering_rail: bool,
    hovering_thumb: bool,
    drag: Option<DragState>,
    hide_timer: Option<Task<()>>,
    rail_bounds: Bounds<Pixels>,
}

impl Default for OverlayScrollbarState {
    fn default() -> Self {
        Self::new()
    }
}

impl OverlayScrollbarState {
    pub fn new() -> Self {
        Self {
            scroll_handle: ScrollHandle::new(),
            visible: false,
            opacity_from: 0.0,
            opacity_to: 0.0,
            opacity_anim_start: Instant::now() - Duration::from_secs(1),
            hovering_rail: false,
            hovering_thumb: false,
            drag: None,
            hide_timer: None,
            rail_bounds: Bounds::default(),
        }
    }

    pub fn scroll_top(&self) -> f32 {
        f32::from((-self.scroll_handle.offset().y).max(px(0.0)))
    }

    pub fn set_scroll_top(&self, top: f32) {
        let max_y = f32::from(self.scroll_handle.max_offset().y).max(0.0);
        let clamped = top.clamp(0.0, max_y);
        let offset = self.scroll_handle.offset();
        self.scroll_handle.set_offset(point(offset.x, px(-clamped)));
    }

    /// Set scroll offset without clamping against stale `max_offset` from a previous page.
    pub fn set_initial_scroll_top(&self, top: f32) {
        let offset = self.scroll_handle.offset();
        self.scroll_handle
            .set_offset(point(offset.x, px(-top.max(0.0))));
    }

    pub fn max_scroll(&self) -> f32 {
        f32::from(self.scroll_handle.max_offset().y).max(0.0)
    }

    pub fn viewport_height(&self) -> f32 {
        f32::from(self.scroll_handle.bounds().size.height).max(0.0)
    }

    pub fn current_opacity(&self) -> f32 {
        let elapsed = self.opacity_anim_start.elapsed().as_secs_f32() * 1000.0;
        let t = (elapsed / FADE_MS).clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        self.opacity_from + (self.opacity_to - self.opacity_from) * eased
    }

    fn set_visible(&mut self, next: bool) {
        if self.visible == next {
            return;
        }
        let current = self.current_opacity();
        self.visible = next;
        self.opacity_from = current;
        self.opacity_to = if next { 1.0 } else { 0.0 };
        self.opacity_anim_start = Instant::now();
    }

    pub fn start_auto_hide_task<V: 'static>(
        &mut self,
        cx: &mut Context<V>,
        get_state: fn(&mut V) -> &mut OverlayScrollbarState,
    ) {
        self.set_visible(true);
        if self.hovering_rail || self.drag.is_some() {
            self.hide_timer = None;
            return;
        }
        self.hide_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(HIDE_DELAY_MS))
                .await;
            let _ = this.update(cx, |view, cx| {
                let state = get_state(view);
                if !state.hovering_rail && state.drag.is_none() {
                    state.set_visible(false);
                    state.hide_timer = None;
                    cx.notify();
                }
            });
        }));
    }

    pub fn is_animating(&self) -> bool {
        self.opacity_anim_start.elapsed().as_secs_f32() * 1000.0 < FADE_MS
    }

    pub fn metrics(&self) -> Option<(f32, f32, f32, f32)> {
        let client_h = self.viewport_height();
        let max_scroll = self.max_scroll();
        if max_scroll <= 1.0 || client_h <= 0.0 {
            return None;
        }
        let scroll_h = client_h + max_scroll;
        let thumb_h = MIN_THUMB.max((client_h / scroll_h) * client_h);
        let track_travel = (client_h - thumb_h).max(0.0);
        let scroll_top = self.scroll_top().clamp(0.0, max_scroll);
        let thumb_top = if max_scroll > 0.0 {
            (scroll_top / max_scroll) * track_travel
        } else {
            0.0
        };
        Some((client_h, thumb_h, thumb_top, max_scroll))
    }

    pub fn on_rail_hover<V: 'static>(
        &mut self,
        hovered: bool,
        cx: &mut Context<V>,
        get_state: fn(&mut V) -> &mut OverlayScrollbarState,
    ) {
        if self.drag.is_some() && !hovered {
            return;
        }
        self.hovering_rail = hovered;
        if hovered {
            if self.metrics().is_some() {
                self.set_visible(true);
                self.hide_timer = None;
                cx.notify();
            }
        } else {
            self.start_auto_hide_task(cx, get_state);
            cx.notify();
        }
    }

    pub fn on_thumb_hover<V: 'static>(&mut self, hovered: bool, cx: &mut Context<V>) {
        if self.hovering_thumb != hovered {
            self.hovering_thumb = hovered;
            cx.notify();
        }
    }

    pub fn on_rail_mouse_down(&mut self, event: &MouseDownEvent) -> bool {
        let Some((client_h, thumb_h, _, max_scroll)) = self.metrics() else {
            return false;
        };
        let track_travel = (client_h - thumb_h).max(0.0);
        if track_travel <= 0.0 || max_scroll <= 0.0 {
            return false;
        }
        let rel_y = f32::from(event.position.y - self.rail_bounds.top());
        let target_thumb_top = (rel_y - thumb_h / 2.0).clamp(0.0, track_travel);
        let scroll_top = (target_thumb_top / track_travel) * max_scroll;
        self.set_scroll_top(scroll_top);
        true
    }

    pub fn on_thumb_mouse_down(&mut self, event: &MouseDownEvent) -> bool {
        let Some((client_h, thumb_h, _, max_scroll)) = self.metrics() else {
            return false;
        };
        let track_travel = (client_h - thumb_h).max(0.0);
        self.drag = Some(DragState {
            start_y: event.position.y,
            start_scroll_top: px(self.scroll_top()),
            max_scroll: px(max_scroll),
            track_travel: px(track_travel),
        });
        self.hovering_rail = true;
        self.set_visible(true);
        self.hide_timer = None;
        true
    }

    pub fn on_drag_move(&mut self, event: &MouseMoveEvent) -> bool {
        let Some(drag) = &self.drag else {
            return false;
        };
        let track = f32::from(drag.track_travel);
        if track <= 0.0 {
            return false;
        }
        let delta_y = f32::from(event.position.y - drag.start_y);
        let next =
            f32::from(drag.start_scroll_top) + (delta_y / track) * f32::from(drag.max_scroll);
        self.set_scroll_top(next);
        true
    }

    pub fn on_drag_end<V: 'static>(
        &mut self,
        _event: &MouseUpEvent,
        cx: &mut Context<V>,
        get_state: fn(&mut V) -> &mut OverlayScrollbarState,
    ) {
        if self.drag.take().is_some() {
            if !self.hovering_rail {
                self.start_auto_hide_task(cx, get_state);
            }
            cx.notify();
        }
    }

    pub fn render_rail<V: 'static>(
        &mut self,
        theme: ThemeColors,
        window: &mut Window,
        cx: &mut Context<V>,
        get_state: fn(&mut V) -> &mut OverlayScrollbarState,
        on_user_scroll: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
    ) -> Option<AnyElement> {
        let (_client_h, thumb_h, thumb_top, _max_scroll) = self.metrics()?;
        self.rail_bounds = self.scroll_handle.bounds();

        if self.is_animating() {
            window.request_animation_frame();
        }

        let opacity = self.current_opacity();
        let active_thumb = self.hovering_thumb || self.drag.is_some();
        let thumb_bg = if active_thumb {
            theme.scrollbar_thumb_hover()
        } else {
            theme.scrollbar_thumb()
        };

        let on_user_scroll_rail = std::rc::Rc::new(on_user_scroll);
        let on_user_scroll_thumb = on_user_scroll_rail.clone();

        Some(
            div()
                .id("overlay-scrollbar-rail")
                .absolute()
                .top_0()
                .right_0()
                .bottom_0()
                .w(px(RAIL_WIDTH))
                .opacity(opacity)
                .on_hover(cx.listener(move |view, hovered: &bool, _window, cx| {
                    get_state(view).on_rail_hover(*hovered, cx, get_state);
                }))
                .on_mouse_down(
                    MouseButton::Left,
                    cx.listener(move |view, event: &MouseDownEvent, window, cx| {
                        if get_state(view).on_rail_mouse_down(event) {
                            get_state(view).start_auto_hide_task(cx, get_state);
                            on_user_scroll_rail(view, window, cx);
                            cx.notify();
                        }
                    }),
                )
                .child(
                    div()
                        .id("overlay-scrollbar-thumb")
                        .absolute()
                        .left(px(4.0))
                        .right(px(4.0))
                        .top(px(thumb_top))
                        .h(px(thumb_h))
                        .rounded_full()
                        .bg(thumb_bg)
                        .on_hover(cx.listener(move |view, hovered: &bool, _window, cx| {
                            get_state(view).on_thumb_hover(*hovered, cx);
                        }))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(move |view, event: &MouseDownEvent, window, cx| {
                                cx.stop_propagation();
                                if get_state(view).on_thumb_mouse_down(event) {
                                    on_user_scroll_thumb(view, window, cx);
                                    cx.notify();
                                }
                            }),
                        ),
                )
                .into_any_element(),
        )
    }
}
