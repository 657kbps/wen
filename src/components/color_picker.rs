use gpui::{
    Anchor, AnyElement, Bounds, Context, Element, ElementId, Entity, GlobalElementId, Hitbox,
    InspectorElementId, LayoutId, MouseButton, MouseDownEvent, MouseMoveEvent, Pixels, Style,
    Window, anchored, deferred, div, point, prelude::*, px, size,
};

use crate::components::text_input::{TextInput, TextInputEvent};
use crate::theme::{ThemeColors, hex_to_rgb, hsl_to_hex, rgb_to_hsl};

/// Interactive theme color swatch + popover picker matching `<input type="color">`.
/// The swatch is rendered inside its settings row; the popover is rendered via
/// `render_popover_overlay` in a top-level `deferred()` layer so it never clips behind sibling rows.
pub struct ColorPicker {
    pub open: bool,
    hex_input: Entity<TextInput>,
    hue: f32,
    saturation: f32,
    lightness: f32,
    dragging_hue: bool,
    dragging_sl: bool,
    swatch_bounds: Bounds<Pixels>,
    hue_bounds: Bounds<Pixels>,
    sl_bounds: Bounds<Pixels>,
}

pub enum ColorPickerEvent {
    Changed(String),
    ToggleRequested,
}

impl gpui::EventEmitter<ColorPickerEvent> for ColorPicker {}

impl ColorPicker {
    pub fn new(initial_hex: &str, cx: &mut Context<Self>) -> Self {
        let hex_input = cx.new(|cx| {
            let mut input = TextInput::new(cx, "#5c6b5a");
            input.set_value(initial_hex, cx);
            input
        });

        cx.subscribe(
            &hex_input,
            |this, _, event: &TextInputEvent, cx| match event {
                TextInputEvent::Changed(val) | TextInputEvent::Submit(val) => {
                    if let Some((r, g, b)) = hex_to_rgb(val) {
                        let (h, s, l) = rgb_to_hsl(r, g, b);
                        this.hue = h;
                        this.saturation = s;
                        this.lightness = l;
                        let normalized = format!("#{r:02x}{g:02x}{b:02x}");
                        cx.emit(ColorPickerEvent::Changed(normalized));
                    }
                }
                TextInputEvent::Cancel => {
                    this.open = false;
                    cx.notify();
                }
                _ => {}
            },
        )
        .detach();

        let (r, g, b) = hex_to_rgb(initial_hex).unwrap_or((92, 107, 90));
        let (hue, saturation, lightness) = rgb_to_hsl(r, g, b);

        Self {
            open: false,
            hex_input,
            hue,
            saturation,
            lightness,
            dragging_hue: false,
            dragging_sl: false,
            swatch_bounds: Bounds::default(),
            hue_bounds: Bounds::default(),
            sl_bounds: Bounds::default(),
        }
    }

    pub fn sync_hex(&mut self, hex: &str, cx: &mut Context<Self>) {
        if let Some((r, g, b)) = hex_to_rgb(hex) {
            let (h, s, l) = rgb_to_hsl(r, g, b);
            self.hue = h;
            self.saturation = s;
            self.lightness = l;
        }
        self.hex_input.update(cx, |input, cx| {
            input.set_value(hex, cx);
        });
    }

    pub fn toggle(&mut self, cx: &mut Context<Self>) {
        self.open = !self.open;
        cx.emit(ColorPickerEvent::ToggleRequested);
        cx.notify();
    }

    pub fn close(&mut self, cx: &mut Context<Self>) {
        if self.open {
            self.open = false;
            self.dragging_hue = false;
            self.dragging_sl = false;
            cx.notify();
        }
    }

    fn emit_current(&mut self, cx: &mut Context<Self>) {
        let hex = hsl_to_hex(self.hue, self.saturation, self.lightness);
        self.hex_input.update(cx, |input, cx| {
            input.set_value(&hex, cx);
        });
        cx.emit(ColorPickerEvent::Changed(hex));
        cx.notify();
    }

    fn apply_hue_at(&mut self, x: Pixels, cx: &mut Context<Self>) {
        let w = f32::from(self.hue_bounds.size.width).max(1.0);
        let pct = (f32::from(x - self.hue_bounds.left()) / w).clamp(0.0, 1.0);
        self.hue = pct * 360.0;
        self.emit_current(cx);
    }

    fn apply_sl_at(&mut self, x: Pixels, y: Pixels, cx: &mut Context<Self>) {
        let w = f32::from(self.sl_bounds.size.width).max(1.0);
        let h = f32::from(self.sl_bounds.size.height).max(1.0);
        self.saturation = (f32::from(x - self.sl_bounds.left()) / w).clamp(0.0, 1.0);
        self.lightness = 1.0 - (f32::from(y - self.sl_bounds.top()) / h).clamp(0.0, 1.0);
        self.emit_current(cx);
    }

    pub fn render_swatch(
        &mut self,
        current_hex: &str,
        theme: ThemeColors,
        ui_font: gpui::SharedString,
        ui_font_size: f32,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (r, g, b) = hex_to_rgb(current_hex).unwrap_or((92, 107, 90));
        let swatch_color: gpui::Hsla = gpui::Rgba {
            r: r as f32 / 255.0,
            g: g as f32 / 255.0,
            b: b as f32 / 255.0,
            a: 1.0,
        }
        .into();

        let picker_entity = cx.entity();

        div()
            .id("color-picker-root")
            .relative()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0))
            .child(
                div()
                    .id("color-picker-swatch")
                    .relative()
                    .w(px(36.0))
                    .h(px(28.0))
                    .rounded(px(4.0))
                    .border_1()
                    .border_color(if self.open {
                        theme.accent
                    } else {
                        theme.border
                    })
                    .bg(swatch_color)
                    .cursor_pointer()
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(|this, _, _window, cx| {
                        cx.stop_propagation();
                        this.toggle(cx);
                    }))
                    .child(BoundsTracker {
                        on_bounds: Box::new(move |bounds, cx| {
                            picker_entity.update(cx, |p, _| p.swatch_bounds = bounds);
                        }),
                    }),
            )
            .child(
                div()
                    .font_family(ui_font)
                    .text_size(px(ui_font_size * 0.875))
                    .text_color(theme.text_muted)
                    .child(current_hex.to_string()),
            )
    }

    pub fn render_popover_overlay(
        &mut self,
        theme: ThemeColors,
        ui_font: gpui::SharedString,
        ui_font_size: f32,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        if !self.open {
            return None;
        }

        self.hex_input.update(cx, |input, _| {
            input.apply_style(
                ui_font,
                px((ui_font_size * 0.875).max(12.0)),
                px(24.0),
                theme.text_primary,
                theme.text_muted,
                theme.selection_bg(),
            );
        });

        let presets = [
            "#5c6b5a", "#4a6fa5", "#8c6d53", "#6b5b7b", "#5c7678", "#945f5c",
        ];

        let picker_entity = cx.entity();
        let hue_segments = 24usize;
        let hue_bar_width = 196.0f32;
        let hue_pct = (self.hue / 360.0).clamp(0.0, 1.0);
        let sl_width = 196.0f32;
        let sl_height = 108.0f32;
        let cols = 28usize;
        let rows = 16usize;

        let sl_cells = (0..rows)
            .map(|ry| {
                let l = 1.0 - (ry as f32 + 0.5) / rows as f32;
                div()
                    .flex()
                    .flex_row()
                    .w_full()
                    .flex_1()
                    .children((0..cols).map(|cx_i| {
                        let s = (cx_i as f32 + 0.5) / cols as f32;
                        let (cr, cg, cb) = crate::theme::hsl_to_rgb(self.hue, s, l);
                        let cell_bg: gpui::Hsla = gpui::Rgba {
                            r: cr as f32 / 255.0,
                            g: cg as f32 / 255.0,
                            b: cb as f32 / 255.0,
                            a: 1.0,
                        }
                        .into();
                        div().flex_1().h_full().bg(cell_bg)
                    }))
            })
            .collect::<Vec<_>>();

        let anchor_pos = point(
            self.swatch_bounds.left(),
            self.swatch_bounds.bottom() + px(6.0),
        );

        Some(
            deferred(
                anchored()
                    .anchor(Anchor::TopLeft)
                    .position(anchor_pos)
                    .snap_to_window_with_margin(px(8.0))
                    .child(
                        div()
                            .id("color-picker-popover")
                            .w(px(220.0))
                            .p(px(12.0))
                            .flex()
                            .flex_col()
                            .gap(px(10.0))
                            .bg(theme.paper_from)
                            .border_1()
                            .border_color(theme.border)
                            .rounded(px(6.0))
                            .shadow(vec![gpui::BoxShadow {
                                color: theme.text_primary.opacity(0.12),
                                offset: point(px(0.0), px(8.0)),
                                blur_radius: px(24.0),
                                spread_radius: px(0.0),
                                inset: false,
                            }])
                            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                            .on_mouse_move(cx.listener(|this, e: &MouseMoveEvent, _window, cx| {
                                if this.dragging_hue {
                                    this.apply_hue_at(e.position.x, cx);
                                } else if this.dragging_sl {
                                    this.apply_sl_at(e.position.x, e.position.y, cx);
                                }
                            }))
                            .on_mouse_up(
                                MouseButton::Left,
                                cx.listener(|this, _, _window, _| {
                                    this.dragging_hue = false;
                                    this.dragging_sl = false;
                                }),
                            )
                            // Saturation / Lightness area (thumb placed outside overflow_hidden so edge picks aren't clipped)
                            .child(
                                div()
                                    .id("color-picker-sl")
                                    .relative()
                                    .w(px(sl_width))
                                    .h(px(sl_height))
                                    .cursor_pointer()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, e: &MouseDownEvent, _window, cx| {
                                            cx.stop_propagation();
                                            this.dragging_sl = true;
                                            this.apply_sl_at(e.position.x, e.position.y, cx);
                                        }),
                                    )
                                    .child(
                                        div()
                                            .relative()
                                            .w_full()
                                            .h_full()
                                            .rounded(px(4.0))
                                            .overflow_hidden()
                                            .border_1()
                                            .border_color(theme.border)
                                            .flex()
                                            .flex_col()
                                            .children(sl_cells)
                                            .child(BoundsTracker {
                                                on_bounds: Box::new({
                                                    let entity = picker_entity.clone();
                                                    move |bounds, cx| {
                                                        entity.update(cx, |p, _| {
                                                            p.sl_bounds = bounds
                                                        });
                                                    }
                                                }),
                                            }),
                                    )
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px((self.saturation * sl_width - 6.0)
                                                .clamp(-2.0, sl_width - 10.0)))
                                            .top(px(((1.0 - self.lightness) * sl_height - 6.0)
                                                .clamp(-2.0, sl_height - 10.0)))
                                            .w(px(12.0))
                                            .h(px(12.0))
                                            .rounded_full()
                                            .border_2()
                                            .border_color(gpui::white())
                                            .shadow_sm(),
                                    ),
                            )
                            // Hue slider (thumb placed outside overflow_hidden track so it is never clipped)
                            .child(
                                div()
                                    .id("color-picker-hue")
                                    .relative()
                                    .w(px(hue_bar_width))
                                    .h(px(14.0))
                                    .cursor_pointer()
                                    .flex()
                                    .items_center()
                                    .on_mouse_down(
                                        MouseButton::Left,
                                        cx.listener(|this, e: &MouseDownEvent, _window, cx| {
                                            cx.stop_propagation();
                                            this.dragging_hue = true;
                                            this.apply_hue_at(e.position.x, cx);
                                        }),
                                    )
                                    .child(
                                        div()
                                            .relative()
                                            .w_full()
                                            .h(px(12.0))
                                            .rounded_full()
                                            .overflow_hidden()
                                            .border_1()
                                            .border_color(theme.border)
                                            .flex()
                                            .flex_row()
                                            .children((0..hue_segments * 2).map(|i| {
                                                let h =
                                                    (i as f32 / (hue_segments * 2) as f32) * 360.0;
                                                let (hr, hg, hb) =
                                                    crate::theme::hsl_to_rgb(h, 0.72, 0.52);
                                                let bg: gpui::Hsla = gpui::Rgba {
                                                    r: hr as f32 / 255.0,
                                                    g: hg as f32 / 255.0,
                                                    b: hb as f32 / 255.0,
                                                    a: 1.0,
                                                }
                                                .into();
                                                div().flex_1().h_full().bg(bg)
                                            }))
                                            .child(BoundsTracker {
                                                on_bounds: Box::new({
                                                    let entity = picker_entity;
                                                    move |bounds, cx| {
                                                        entity.update(cx, |p, _| {
                                                            p.hue_bounds = bounds
                                                        });
                                                    }
                                                }),
                                            }),
                                    )
                                    .child(
                                        div()
                                            .absolute()
                                            .left(px((hue_pct * hue_bar_width - 7.0)
                                                .clamp(0.0, hue_bar_width - 14.0)))
                                            .top(px(0.0))
                                            .w(px(14.0))
                                            .h(px(14.0))
                                            .rounded_full()
                                            .border_2()
                                            .border_color(gpui::white())
                                            .shadow_sm(),
                                    ),
                            )
                            // Presets row
                            .child(div().flex().flex_row().justify_between().children(
                                presets.into_iter().map(|preset| {
                                    let (pr, pg, pb) = hex_to_rgb(preset).unwrap_or((92, 107, 90));
                                    let bg: gpui::Hsla = gpui::Rgba {
                                        r: pr as f32 / 255.0,
                                        g: pg as f32 / 255.0,
                                        b: pb as f32 / 255.0,
                                        a: 1.0,
                                    }
                                    .into();
                                    div()
                                        .id(gpui::SharedString::from(format!("preset-{preset}")))
                                        .w(px(22.0))
                                        .h(px(22.0))
                                        .rounded(px(4.0))
                                        .border_1()
                                        .border_color(theme.border)
                                        .bg(bg)
                                        .cursor_pointer()
                                        .on_click(cx.listener(move |this, _, _window, cx| {
                                            cx.stop_propagation();
                                            this.sync_hex(preset, cx);
                                            cx.emit(ColorPickerEvent::Changed(preset.to_string()));
                                            cx.notify();
                                        }))
                                }),
                            ))
                            // Hex input
                            .child(
                                div()
                                    .px(px(6.0))
                                    .py(px(2.0))
                                    .border_b_1()
                                    .border_color(theme.border)
                                    .child(self.hex_input.clone()),
                            ),
                    ),
            )
            .with_priority(10)
            .into_any_element(),
        )
    }
}

impl Render for ColorPicker {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
    }
}

/// Invisible full-parent overlay element that reports its laid-out bounds.
pub struct BoundsTracker {
    pub on_bounds: Box<dyn Fn(Bounds<Pixels>, &mut gpui::App)>,
}

impl Element for BoundsTracker {
    type RequestLayoutState = ();
    type PrepaintState = Option<Hitbox>;

    fn id(&self) -> Option<ElementId> {
        None
    }

    fn source_location(&self) -> Option<&'static core::panic::Location<'static>> {
        None
    }

    fn request_layout(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        window: &mut Window,
        cx: &mut gpui::App,
    ) -> (LayoutId, Self::RequestLayoutState) {
        let mut style = Style::default();
        style.position = gpui::Position::Absolute;
        style.inset = gpui::Edges::all(px(0.0).into());
        style.size = size(gpui::relative(1.0).into(), gpui::relative(1.0).into());
        (window.request_layout(style, [], cx), ())
    }

    fn prepaint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _window: &mut Window,
        cx: &mut gpui::App,
    ) -> Self::PrepaintState {
        (self.on_bounds)(bounds, cx);
        None
    }

    fn paint(
        &mut self,
        _global_id: Option<&GlobalElementId>,
        _inspector_id: Option<&InspectorElementId>,
        _bounds: Bounds<Pixels>,
        _request_layout: &mut Self::RequestLayoutState,
        _prepaint: &mut Self::PrepaintState,
        _window: &mut Window,
        _cx: &mut gpui::App,
    ) {
    }
}
