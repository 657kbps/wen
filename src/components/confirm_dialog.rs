use gpui::{BoxShadow, Context, Entity, MouseButton, SharedString, div, point, prelude::*, px};

use crate::components::text_input::TextInput;
use crate::i18n::LocaleMessages;
use crate::theme::ThemeColors;

/// Modal confirmation dialog matching src/components/ConfirmDialog.tsx and .confirm-dialog CSS.
pub struct ConfirmDialogProps {
    pub title: SharedString,
    pub description: Option<SharedString>,
    pub confirm_label: SharedString,
    pub cancel_label: SharedString,
    pub require_text: Option<String>,
    pub require_text_label: Option<SharedString>,
    pub require_text_input: Option<Entity<TextInput>>,
    pub danger: bool,
    pub busy: bool,
    pub wide: bool,
    pub alert_only: bool,
    pub backdrop_radii: (f32, f32, f32, f32),
}

pub fn render_confirm_dialog<V: 'static>(
    props: ConfirmDialogProps,
    theme: ThemeColors,
    ui_font: SharedString,
    ui_font_size: f32,
    cx: &mut Context<V>,
    on_confirm: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_cancel: impl Fn(&mut V, &mut Context<V>) + 'static,
) -> impl IntoElement {
    let can_confirm = if let Some(ref required) = props.require_text {
        let typed = props
            .require_text_input
            .as_ref()
            .map(|e| e.read(cx).value().to_string())
            .unwrap_or_default();
        typed == *required
    } else {
        true
    };
    let confirm_enabled = can_confirm && !props.busy;
    let busy = props.busy;
    let t = LocaleMessages::new(crate::models::Locale::En);
    let _ = t;

    let max_width = if props.wide { 440.0 } else { 360.0 };
    let on_cancel_rc = std::rc::Rc::new(on_cancel);
    let on_cancel_backdrop = on_cancel_rc.clone();
    let on_cancel_btn = on_cancel_rc;

    let shadow = BoxShadow {
        color: theme.text_primary.opacity(0.12),
        offset: point(px(0.0), px(12.0)),
        blur_radius: px(40.0),
        spread_radius: px(0.0),
        inset: false,
    };

    let mut card = div()
        .id("confirm-dialog-card")
        .w_full()
        .max_w(px(max_width))
        .p(px(24.0))
        .bg(theme.paper_from)
        .border_1()
        .border_color(theme.border)
        .rounded(px(10.0))
        .shadow(vec![shadow])
        .flex()
        .flex_col()
        .font_family(ui_font.clone())
        .text_color(theme.text_primary)
        .on_mouse_down(MouseButton::Left, |_, _, cx| {
            cx.stop_propagation();
        })
        // Title
        .child(
            div()
                .text_size(px(ui_font_size * 1.05))
                .font_weight(gpui::FontWeight::SEMIBOLD)
                .child(props.title),
        );

    if let Some(desc) = props.description {
        card = card.child(
            div()
                .mt(px(10.0))
                .text_size(px(ui_font_size * 0.9))
                .line_height(px(ui_font_size * 0.9 * 1.5))
                .text_color(theme.dialog_desc())
                .child(desc),
        );
    }

    if let Some(required) = props.require_text
        && let Some(input_entity) = props.require_text_input
    {
        input_entity.update(cx, |input, _| {
            input.set_disabled(busy);
            input.apply_style(
                ui_font.clone(),
                px(ui_font_size * 0.85),
                px(ui_font_size * 1.4),
                theme.text_primary,
                theme.text_muted,
                theme.selection_bg(),
            );
        });

        let mut field = div()
            .mt(px(16.0))
            .flex()
            .flex_col()
            .gap(px(8.0))
            .text_size(px(ui_font_size * 0.85))
            .text_color(theme.dialog_desc());

        if let Some(label) = props.require_text_label {
            field = field.child(label);
        }

        field = field
            .child(
                div()
                    .text_color(theme.text_primary)
                    .font_weight(gpui::FontWeight::MEDIUM)
                    .child(format!("「{required}」")),
            )
            .child(
                div()
                    .w_full()
                    .py(px(8.0))
                    .border_b_1()
                    .border_color(theme.border)
                    .child(input_entity),
            );

        card = card.child(field);
    }

    let confirm_hover_color = if props.danger {
        theme.danger
    } else {
        theme.text_primary
    };

    let mut actions = div()
        .mt(px(20.0))
        .flex()
        .flex_row()
        .justify_end()
        .gap(px(16.0));

    if !props.alert_only {
        actions = actions.child(
            div()
                .id("confirm-dialog-cancel")
                .text_size(px(ui_font_size * 0.9))
                .text_color(theme.text_muted)
                .when(!busy, |el| {
                    el.cursor_pointer()
                        .hover(move |s| s.text_color(theme.text_primary))
                        .on_click(cx.listener(move |this, _, _window, cx| {
                            on_cancel_btn(this, cx);
                        }))
                })
                .when(busy, |el| el.opacity(0.4))
                .child(props.cancel_label),
        );
    }

    actions = actions.child(
        div()
            .id("confirm-dialog-ok")
            .text_size(px(ui_font_size * 0.9))
            .text_color(theme.text_muted)
            .when(confirm_enabled, |el| {
                el.cursor_pointer()
                    .hover(move |s| s.text_color(confirm_hover_color))
                    .on_click(cx.listener(move |this, _, _window, cx| {
                        on_confirm(this, cx);
                    }))
            })
            .when(!confirm_enabled, |el| el.opacity(0.4))
            .child(props.confirm_label),
    );

    card = card.child(actions);

    div()
        .id("confirm-dialog-backdrop")
        .absolute()
        .inset_0()
        .rounded_tl(px(props.backdrop_radii.0))
        .rounded_tr(px(props.backdrop_radii.1))
        .rounded_br(px(props.backdrop_radii.2))
        .rounded_bl(px(props.backdrop_radii.3))
        .flex()
        .items_center()
        .justify_center()
        .p(px(24.0))
        .bg(theme.dialog_backdrop())
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(move |this, _, _window, cx| {
                if !busy {
                    on_cancel_backdrop(this, cx);
                }
            }),
        )
        .child(card)
}
