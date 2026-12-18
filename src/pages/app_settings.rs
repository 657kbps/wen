use std::rc::Rc;

use gpui::{Context, ElementId, MouseButton, SharedString, Window, div, prelude::*, px, svg};

use crate::app::{OpenDropdown, Route, SliderId, WenApp};
use crate::assets::ICON_ROTATE_CCW;
use crate::components::page_shell::{PageShellConfig, render_page_shell};
use crate::components::select::{
    SelectOption, estimate_menu_width, render_select_menu_overlay, render_select_trigger,
};
use crate::components::slider::{SliderSpec, render_slider};
use crate::fonts::{SYSTEM_UI_FONT_FAMILY, css_font_to_family, family_to_css};
use crate::models::{
    ColorMode, DEFAULT_EDITOR_FONT, DEFAULT_EDITOR_FONT_SIZE, DEFAULT_LINE_HEIGHT,
    DEFAULT_PARAGRAPH_SPACING, DEFAULT_THEME_COLOR, DEFAULT_UI_FONT, DEFAULT_UI_FONT_SIZE,
    LocaleSetting,
};
use crate::theme::ThemeColors;

pub const UI_FONT_SIZE_SPEC: SliderSpec = SliderSpec {
    min: 12.0,
    max: 20.0,
    step: 1.0,
};
pub const EDITOR_FONT_SIZE_SPEC: SliderSpec = SliderSpec {
    min: 14.0,
    max: 28.0,
    step: 1.0,
};
pub const LINE_HEIGHT_SPEC: SliderSpec = SliderSpec {
    min: 1.0,
    max: 3.0,
    step: 0.1,
};
pub const PARAGRAPH_SPACING_SPEC: SliderSpec = SliderSpec {
    min: 1.0,
    max: 3.0,
    step: 0.1,
};

pub fn build_font_options(
    families: &[String],
    current_css: &str,
    fallback: &str,
    system_label: &str,
) -> Vec<SelectOption> {
    let current_family = css_font_to_family(current_css);
    let mut names: Vec<String> = Vec::with_capacity(families.len() + 1);
    if !current_family.is_empty() && !families.iter().any(|f| f == &current_family) {
        names.push(current_family);
    }
    names.extend(families.iter().cloned());

    names
        .into_iter()
        .map(|name| {
            let label = if name == SYSTEM_UI_FONT_FAMILY {
                system_label.to_string()
            } else {
                name.clone()
            };
            let value = family_to_css(&name, fallback);
            SelectOption {
                label: label.into(),
                value: value.into(),
            }
        })
        .collect()
}

fn is_same_font(a: &str, b: &str) -> bool {
    css_font_to_family(a) == css_font_to_family(b)
}

fn render_reset_btn<V: 'static>(
    id: impl Into<ElementId>,
    show: bool,
    theme: ThemeColors,
    ui_font_size: f32,
    cx: &mut Context<V>,
    on_click: impl Fn(&mut V, &mut Context<V>) + 'static,
) -> Option<impl IntoElement> {
    if !show {
        return None;
    }
    Some(
        div()
            .id(id.into())
            .flex()
            .items_center()
            .justify_center()
            .flex_shrink_0()
            .w(px(28.0))
            .h(px(28.0))
            .cursor_pointer()
            .hover(|s| s.opacity(0.7))
            .on_click(cx.listener(move |this, _, _window, cx| {
                on_click(this, cx);
            }))
            .child(
                svg()
                    .path(ICON_ROTATE_CCW)
                    .size(px(ui_font_size * 1.1))
                    .text_color(theme.text_muted),
            ),
    )
}

fn setting_row(
    label: &str,
    control: impl IntoElement,
    theme: ThemeColors,
    ui_font_size: f32,
    is_last: bool,
) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .py(px(16.0))
        .when(!is_last, |el| el.border_b_1().border_color(theme.border))
        .child(
            div()
                .flex_shrink_0()
                .text_size(px(ui_font_size))
                .text_color(theme.text_primary)
                .child(label.to_string()),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .min_h(px(28.0))
                .items_center()
                .gap(px(10.0))
                .child(control),
        )
}

fn format_slider_value(val: f32, step: f32) -> String {
    if step >= 1.0 || (val - val.round()).abs() < 0.01 {
        format!("{}", val.round() as i32)
    } else {
        format!("{val:.1}")
    }
}

pub fn render_app_settings(
    app: &mut WenApp,
    window: &mut Window,
    cx: &mut Context<WenApp>,
) -> impl IntoElement {
    let theme = app.theme(window);
    let t = app.messages();
    let ui_font = app.ui_font();
    let ui_font_size = app.settings.ui_font_size;
    let settings = app.settings.clone();

    let color_mode_options = Rc::new(vec![
        SelectOption {
            label: t.app_settings_color_mode_light().into(),
            value: "light".into(),
        },
        SelectOption {
            label: t.app_settings_color_mode_dark().into(),
            value: "dark".into(),
        },
        SelectOption {
            label: t.app_settings_follow_system().into(),
            value: "system".into(),
        },
    ]);
    let color_mode_val = match settings.color_mode {
        ColorMode::Light => "light",
        ColorMode::Dark => "dark",
        ColorMode::System => "system",
    };

    let locale_options = Rc::new(vec![
        SelectOption {
            label: t.app_settings_follow_system().into(),
            value: "system".into(),
        },
        SelectOption {
            label: "简体中文".into(),
            value: "zh-CN".into(),
        },
        SelectOption {
            label: "繁體中文".into(),
            value: "zh-TW".into(),
        },
        SelectOption {
            label: "English".into(),
            value: "en".into(),
        },
        SelectOption {
            label: "日本語".into(),
            value: "ja".into(),
        },
        SelectOption {
            label: "Deutsch".into(),
            value: "de".into(),
        },
        SelectOption {
            label: "Français".into(),
            value: "fr".into(),
        },
        SelectOption {
            label: "Русский".into(),
            value: "ru".into(),
        },
    ]);
    let locale_val = match settings.locale {
        LocaleSetting::System => "system",
        LocaleSetting::ZhCn => "zh-CN",
        LocaleSetting::ZhTw => "zh-TW",
        LocaleSetting::En => "en",
        LocaleSetting::Ja => "ja",
        LocaleSetting::De => "de",
        LocaleSetting::Fr => "fr",
        LocaleSetting::Ru => "ru",
    };

    let (ui_font_options, editor_font_options) = app.cached_font_options();
    let ui_font_val = ui_font_options
        .iter()
        .find(|o| css_font_to_family(o.value.as_ref()) == css_font_to_family(&settings.ui_font))
        .map(|o| o.value.to_string())
        .unwrap_or_else(|| settings.ui_font.clone());
    let editor_font_val = editor_font_options
        .iter()
        .find(|o| css_font_to_family(o.value.as_ref()) == css_font_to_family(&settings.editor_font))
        .map(|o| o.value.to_string())
        .unwrap_or_else(|| settings.editor_font.clone());

    let color_picker_swatch = app.color_picker.update(cx, |picker, cx| {
        picker
            .render_swatch(
                &settings.theme_color,
                theme,
                ui_font.clone(),
                ui_font_size,
                cx,
            )
            .into_any_element()
    });
    let color_picker_overlay = app.color_picker.update(cx, |picker, cx| {
        picker.render_popover_overlay(theme, ui_font.clone(), ui_font_size, cx)
    });

    let open_dd = app.open_dropdown;
    let body = div()
        .flex()
        .flex_col()
        .w_full()
        // 1. Appearance
        .child(setting_row(
            t.app_settings_appearance(),
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .children(render_reset_btn(
                    "reset-color-mode",
                    settings.color_mode != ColorMode::System,
                    theme,
                    ui_font_size,
                    cx,
                    |this, cx| {
                        this.update_settings(|s| s.color_mode = ColorMode::System, cx);
                    },
                ))
                .child(render_select_trigger(
                    "select-color-mode",
                    color_mode_val,
                    &color_mode_options,
                    open_dd == Some(OpenDropdown::ColorMode),
                    theme,
                    ui_font.clone(),
                    ui_font_size,
                    cx,
                    |this, b| this.dropdown_bounds[0] = b,
                    |this, cx| this.toggle_dropdown(OpenDropdown::ColorMode, cx),
                )),
            theme,
            ui_font_size,
            false,
        ))
        // 2. Language
        .child(setting_row(
            t.app_settings_language(),
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .children(render_reset_btn(
                    "reset-locale",
                    settings.locale != LocaleSetting::System,
                    theme,
                    ui_font_size,
                    cx,
                    |this, cx| {
                        this.update_settings(|s| s.locale = LocaleSetting::System, cx);
                    },
                ))
                .child(render_select_trigger(
                    "select-locale",
                    locale_val,
                    &locale_options,
                    open_dd == Some(OpenDropdown::Locale),
                    theme,
                    ui_font.clone(),
                    ui_font_size,
                    cx,
                    |this, b| this.dropdown_bounds[1] = b,
                    |this, cx| this.toggle_dropdown(OpenDropdown::Locale, cx),
                )),
            theme,
            ui_font_size,
            false,
        ))
        // 3. Theme color
        .child(setting_row(
            t.app_settings_theme_color(),
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .children(render_reset_btn(
                    "reset-theme-color",
                    !settings
                        .theme_color
                        .eq_ignore_ascii_case(DEFAULT_THEME_COLOR),
                    theme,
                    ui_font_size,
                    cx,
                    |this, cx| {
                        this.color_picker.update(cx, |p, cx| {
                            p.sync_hex(DEFAULT_THEME_COLOR, cx);
                        });
                        this.update_settings(
                            |s| s.theme_color = DEFAULT_THEME_COLOR.to_string(),
                            cx,
                        );
                    },
                ))
                .child(color_picker_swatch),
            theme,
            ui_font_size,
            false,
        ))
        // 4. UI font
        .child(setting_row(
            t.app_settings_ui_font(),
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .children(render_reset_btn(
                    "reset-ui-font",
                    !is_same_font(&settings.ui_font, DEFAULT_UI_FONT),
                    theme,
                    ui_font_size,
                    cx,
                    |this, cx| {
                        this.update_settings(|s| s.ui_font = DEFAULT_UI_FONT.to_string(), cx);
                    },
                ))
                .child(render_select_trigger(
                    "select-ui-font",
                    &ui_font_val,
                    &ui_font_options,
                    open_dd == Some(OpenDropdown::UiFont),
                    theme,
                    ui_font.clone(),
                    ui_font_size,
                    cx,
                    |this, b| this.dropdown_bounds[2] = b,
                    |this, cx| this.toggle_dropdown(OpenDropdown::UiFont, cx),
                )),
            theme,
            ui_font_size,
            false,
        ))
        // 5. UI font size
        .child(setting_row(
            t.app_settings_ui_font_size(),
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .children(render_reset_btn(
                    "reset-ui-font-size",
                    (app.settled_ui_font_size - DEFAULT_UI_FONT_SIZE).abs() > 0.01,
                    theme,
                    ui_font_size,
                    cx,
                    |this, cx| {
                        this.update_settings(|s| s.ui_font_size = DEFAULT_UI_FONT_SIZE, cx);
                    },
                ))
                .child(render_slider(
                    "slider-ui-font-size",
                    UI_FONT_SIZE_SPEC,
                    settings.ui_font_size,
                    app.hovered_slider == Some(SliderId::UiFontSize),
                    theme,
                    |this, b| this.slider_bounds[0] = b,
                    |this, x, cx| this.start_slider_drag(SliderId::UiFontSize, x, cx),
                    |this, h, cx| this.set_slider_hover(SliderId::UiFontSize, h, cx),
                    cx,
                ))
                .child(
                    div()
                        .w(px(36.0))
                        .text_right()
                        .text_size(px(ui_font_size * 0.875))
                        .text_color(theme.text_muted)
                        .child(format_slider_value(settings.ui_font_size, 1.0)),
                ),
            theme,
            ui_font_size,
            false,
        ))
        // 6. Editor font
        .child(setting_row(
            t.app_settings_editor_font(),
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .children(render_reset_btn(
                    "reset-editor-font",
                    !is_same_font(&settings.editor_font, DEFAULT_EDITOR_FONT),
                    theme,
                    ui_font_size,
                    cx,
                    |this, cx| {
                        this.update_settings(
                            |s| s.editor_font = DEFAULT_EDITOR_FONT.to_string(),
                            cx,
                        );
                    },
                ))
                .child(render_select_trigger(
                    "select-editor-font",
                    &editor_font_val,
                    &editor_font_options,
                    open_dd == Some(OpenDropdown::EditorFont),
                    theme,
                    ui_font.clone(),
                    ui_font_size,
                    cx,
                    |this, b| this.dropdown_bounds[3] = b,
                    |this, cx| this.toggle_dropdown(OpenDropdown::EditorFont, cx),
                )),
            theme,
            ui_font_size,
            false,
        ))
        // 7. Editor font size
        .child(setting_row(
            t.app_settings_editor_font_size(),
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .children(render_reset_btn(
                    "reset-editor-font-size",
                    (app.settled_editor_font_size - DEFAULT_EDITOR_FONT_SIZE).abs() > 0.01,
                    theme,
                    ui_font_size,
                    cx,
                    |this, cx| {
                        this.update_settings(|s| s.editor_font_size = DEFAULT_EDITOR_FONT_SIZE, cx);
                    },
                ))
                .child(render_slider(
                    "slider-editor-font-size",
                    EDITOR_FONT_SIZE_SPEC,
                    settings.editor_font_size,
                    app.hovered_slider == Some(SliderId::EditorFontSize),
                    theme,
                    |this, b| this.slider_bounds[1] = b,
                    |this, x, cx| this.start_slider_drag(SliderId::EditorFontSize, x, cx),
                    |this, h, cx| this.set_slider_hover(SliderId::EditorFontSize, h, cx),
                    cx,
                ))
                .child(
                    div()
                        .w(px(36.0))
                        .text_right()
                        .text_size(px(ui_font_size * 0.875))
                        .text_color(theme.text_muted)
                        .child(format_slider_value(settings.editor_font_size, 1.0)),
                ),
            theme,
            ui_font_size,
            false,
        ))
        // 8. Line height
        .child(setting_row(
            t.app_settings_line_height(),
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .children(render_reset_btn(
                    "reset-line-height",
                    (app.settled_line_height - DEFAULT_LINE_HEIGHT).abs() > 0.01,
                    theme,
                    ui_font_size,
                    cx,
                    |this, cx| {
                        this.update_settings(|s| s.line_height = DEFAULT_LINE_HEIGHT, cx);
                    },
                ))
                .child(render_slider(
                    "slider-line-height",
                    LINE_HEIGHT_SPEC,
                    settings.line_height,
                    app.hovered_slider == Some(SliderId::LineHeight),
                    theme,
                    |this, b| this.slider_bounds[2] = b,
                    |this, x, cx| this.start_slider_drag(SliderId::LineHeight, x, cx),
                    |this, h, cx| this.set_slider_hover(SliderId::LineHeight, h, cx),
                    cx,
                ))
                .child(
                    div()
                        .w(px(36.0))
                        .text_right()
                        .text_size(px(ui_font_size * 0.875))
                        .text_color(theme.text_muted)
                        .child(format_slider_value(settings.line_height, 0.1)),
                ),
            theme,
            ui_font_size,
            false,
        ))
        // 9. Paragraph spacing
        .child(setting_row(
            t.app_settings_paragraph_spacing(),
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .children(render_reset_btn(
                    "reset-paragraph-spacing",
                    (app.settled_paragraph_spacing - DEFAULT_PARAGRAPH_SPACING).abs() > 0.01,
                    theme,
                    ui_font_size,
                    cx,
                    |this, cx| {
                        this.update_settings(
                            |s| s.paragraph_spacing = DEFAULT_PARAGRAPH_SPACING,
                            cx,
                        );
                    },
                ))
                .child(render_slider(
                    "slider-paragraph-spacing",
                    PARAGRAPH_SPACING_SPEC,
                    settings.paragraph_spacing,
                    app.hovered_slider == Some(SliderId::ParagraphSpacing),
                    theme,
                    |this, b| this.slider_bounds[3] = b,
                    |this, x, cx| this.start_slider_drag(SliderId::ParagraphSpacing, x, cx),
                    |this, h, cx| this.set_slider_hover(SliderId::ParagraphSpacing, h, cx),
                    cx,
                ))
                .child(
                    div()
                        .w(px(36.0))
                        .text_right()
                        .text_size(px(ui_font_size * 0.875))
                        .text_color(theme.text_muted)
                        .child(format_slider_value(settings.paragraph_spacing, 0.1)),
                ),
            theme,
            ui_font_size,
            true,
        ));

    // Topmost overlay menu for whichever dropdown is open (rendered with deferred + anchored + uniform_list).
    let dropdown_overlay = match open_dd {
        Some(OpenDropdown::ColorMode) => {
            let menu_w = estimate_menu_width(&color_mode_options, ui_font_size);
            Some(render_select_menu_overlay(
                "menu-color-mode",
                app.dropdown_bounds[0],
                color_mode_val.to_string(),
                color_mode_options,
                menu_w,
                app.dropdown_scroll_handle.clone(),
                theme,
                ui_font.clone(),
                ui_font_size,
                window,
                cx,
                |this, val, cx| {
                    let mode = match val.as_str() {
                        "light" => ColorMode::Light,
                        "dark" => ColorMode::Dark,
                        _ => ColorMode::System,
                    };
                    this.open_dropdown = None;
                    this.update_settings(|s| s.color_mode = mode, cx);
                },
            ))
        }
        Some(OpenDropdown::Locale) => {
            let menu_w = estimate_menu_width(&locale_options, ui_font_size);
            Some(render_select_menu_overlay(
                "menu-locale",
                app.dropdown_bounds[1],
                locale_val.to_string(),
                locale_options,
                menu_w,
                app.dropdown_scroll_handle.clone(),
                theme,
                ui_font.clone(),
                ui_font_size,
                window,
                cx,
                |this, val, cx| {
                    let loc = match val.as_str() {
                        "zh-CN" => LocaleSetting::ZhCn,
                        "zh-TW" => LocaleSetting::ZhTw,
                        "en" => LocaleSetting::En,
                        "ja" => LocaleSetting::Ja,
                        "de" => LocaleSetting::De,
                        "fr" => LocaleSetting::Fr,
                        "ru" => LocaleSetting::Ru,
                        _ => LocaleSetting::System,
                    };
                    this.open_dropdown = None;
                    this.update_settings(|s| s.locale = loc, cx);
                },
            ))
        }
        Some(OpenDropdown::UiFont) => {
            let menu_w = estimate_menu_width(&ui_font_options, ui_font_size);
            Some(render_select_menu_overlay(
                "menu-ui-font",
                app.dropdown_bounds[2],
                ui_font_val,
                ui_font_options,
                menu_w,
                app.dropdown_scroll_handle.clone(),
                theme,
                ui_font.clone(),
                ui_font_size,
                window,
                cx,
                |this, val, cx| {
                    this.open_dropdown = None;
                    this.update_settings(|s| s.ui_font = val.clone(), cx);
                },
            ))
        }
        Some(OpenDropdown::EditorFont) => {
            let menu_w = estimate_menu_width(&editor_font_options, ui_font_size);
            Some(render_select_menu_overlay(
                "menu-editor-font",
                app.dropdown_bounds[3],
                editor_font_val,
                editor_font_options,
                menu_w,
                app.dropdown_scroll_handle.clone(),
                theme,
                ui_font.clone(),
                ui_font_size,
                window,
                cx,
                |this, val, cx| {
                    this.open_dropdown = None;
                    this.update_settings(|s| s.editor_font = val.clone(), cx);
                },
            ))
        }
        None => None,
    };

    let scroll_handle = app.scrollbar.scroll_handle.clone();
    let rail = app.render_scrollbar_rail(theme, window, cx);

    let shell = render_page_shell(
        PageShellConfig {
            title: Some(
                div()
                    .child(SharedString::from(t.app_settings_title()))
                    .into_any_element(),
            ),
            has_back: true,
            right: None,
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
            this.close_overlays(cx);
            this.navigate(Route::Home, window, cx);
        },
        |this, _window, cx| {
            this.close_overlays(cx);
        },
    );

    div()
        .relative()
        .size_full()
        .on_mouse_down(
            MouseButton::Left,
            cx.listener(|this, _, _window, cx| {
                this.close_overlays(cx);
            }),
        )
        .on_mouse_move(cx.listener(|this, e: &gpui::MouseMoveEvent, _window, cx| {
            this.update_slider_drag(e.position.x, cx);
        }))
        .on_mouse_up(
            MouseButton::Left,
            cx.listener(|this, _, _window, _| {
                this.active_slider = None;
            }),
        )
        .child(shell)
        .children(dropdown_overlay)
        .children(color_picker_overlay)
}
