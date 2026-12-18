use gpui::{Context, Entity, SharedString, div, prelude::*, px};

use crate::components::text_input::TextInput;
use crate::i18n::LocaleMessages;
use crate::theme::ThemeColors;

/// Inline creation row matching src/components/InlineCreate.tsx.
pub fn render_inline_create<V: 'static>(
    input: Entity<TextInput>,
    theme: ThemeColors,
    t: LocaleMessages,
    ui_font: SharedString,
    ui_font_size: f32,
    cx: &mut Context<V>,
    on_submit: impl Fn(&mut V, &mut Context<V>) + 'static,
    on_cancel: impl Fn(&mut V, &mut Context<V>) + 'static,
) -> impl IntoElement {
    input.update(cx, |inp, _| {
        inp.apply_style(
            ui_font.clone(),
            px(ui_font_size),
            px(ui_font_size * 1.5),
            theme.text_primary,
            theme.text_muted,
            theme.selection_bg(),
        );
    });

    div()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(12.0))
        .py(px(12.0))
        .border_b_1()
        .border_color(theme.border)
        .child(div().flex_1().min_w_0().child(input))
        .child(
            div()
                .id("inline-create-confirm")
                .cursor_pointer()
                .text_size(px(ui_font_size * 0.9))
                .text_color(theme.text_muted)
                .hover(move |s| s.text_color(theme.text_primary))
                .on_click(cx.listener(move |this, _, _window, cx| {
                    on_submit(this, cx);
                }))
                .child(t.common_confirm()),
        )
        .child(
            div()
                .id("inline-create-cancel")
                .cursor_pointer()
                .text_size(px(ui_font_size * 0.9))
                .text_color(theme.text_muted)
                .hover(move |s| s.text_color(theme.text_primary))
                .on_click(cx.listener(move |this, _, _window, cx| {
                    on_cancel(this, cx);
                }))
                .child(t.common_cancel()),
        )
}
