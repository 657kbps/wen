use std::rc::Rc;

#[cfg(not(target_os = "windows"))]
use gpui::MouseButton;
#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "freebsd")))]
use gpui::white;
use gpui::{AnyElement, Context, Window, div, prelude::*, px, svg};

#[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "freebsd")))]
use crate::assets::{ICON_COPY, ICON_MINUS, ICON_SQUARE, ICON_X};
#[cfg(any(target_os = "linux", target_os = "freebsd"))]
use crate::assets::{ICON_GNOME_CLOSE, ICON_GNOME_MAX, ICON_GNOME_MIN, ICON_GNOME_RESTORE};
use crate::theme::ThemeColors;

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
pub const TITLEBAR_HEIGHT: f32 = 44.0;
#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
pub const TITLEBAR_HEIGHT: f32 = 36.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitlebarButton {
    Minimize,
    Maximize,
    Close,
}

pub fn resolve_titlebar_hover(
    current: Option<TitlebarButton>,
    button: TitlebarButton,
    hovered: bool,
) -> Option<TitlebarButton> {
    if hovered {
        Some(button)
    } else if current == Some(button) {
        None
    } else {
        current
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
#[derive(Debug, Clone, PartialEq, Eq)]
struct GnomeButtonLayout {
    left: Vec<TitlebarButton>,
    right: Vec<TitlebarButton>,
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn parse_gnome_button_layout(raw: &str) -> GnomeButtonLayout {
    let trimmed = raw.trim().trim_matches('\'').trim_matches('"');
    let (left_str, right_str) = match trimmed.split_once(':') {
        Some((l, r)) => (l, r),
        None => ("", trimmed),
    };
    let parse_side = |s: &str| {
        s.split(',')
            .filter_map(|tok| match tok.trim() {
                "minimize" => Some(TitlebarButton::Minimize),
                "maximize" => Some(TitlebarButton::Maximize),
                "close" => Some(TitlebarButton::Close),
                _ => None,
            })
            .collect::<Vec<_>>()
    };
    GnomeButtonLayout {
        left: parse_side(left_str),
        right: parse_side(right_str),
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn gnome_button_layout() -> &'static GnomeButtonLayout {
    use std::process::Command;
    use std::sync::OnceLock;

    static LAYOUT: OnceLock<GnomeButtonLayout> = OnceLock::new();
    LAYOUT.get_or_init(|| {
        let output = Command::new("gsettings")
            .args(["get", "org.gnome.desktop.wm.preferences", "button-layout"])
            .output();
        if let Ok(out) = output
            && out.status.success()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            let parsed = parse_gnome_button_layout(&text);
            if !parsed.left.is_empty() || !parsed.right.is_empty() {
                return parsed;
            }
        }
        parse_gnome_button_layout(":minimize,maximize,close")
    })
}

fn render_drag_area() -> impl IntoElement {
    let drag_area = div().id("titlebar-drag").flex_1().min_w_0().h_full();

    #[cfg(target_os = "windows")]
    {
        // `start_window_move` is a no-op on Windows; map the region to HTCAPTION
        // so DefWindowProc handles dragging and double-click maximize/restore.
        drag_area.window_control_area(gpui::WindowControlArea::Drag)
    }

    #[cfg(not(target_os = "windows"))]
    {
        drag_area.on_mouse_down(MouseButton::Left, |event, window, _cx| {
            if event.click_count >= 2 {
                window.zoom_window();
            } else {
                window.start_window_move();
            }
        })
    }
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn render_gnome_button<V: 'static>(
    btn: TitlebarButton,
    theme: ThemeColors,
    hovered_btn: Option<TitlebarButton>,
    is_maximized: bool,
    cx: &mut Context<V>,
    on_hover: Rc<impl Fn(&mut V, TitlebarButton, bool, &mut Context<V>) + 'static>,
    on_close: Rc<impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static>,
) -> AnyElement {
    let is_hovered = hovered_btn == Some(btn);
    // Exact Libadwaita 1.9.4 windowcontrols > button > image states:
    // rest: 10% currentColor, hover: 15% currentColor, active: 30% currentColor.
    let circle_bg = if is_hovered {
        theme.text_primary.opacity(0.15)
    } else {
        theme.text_primary.opacity(0.10)
    };
    let active_bg = theme.text_primary.opacity(0.30);
    let icon_color = theme.text_primary.opacity(0.90);

    let (elem_id, icon_path) = match btn {
        TitlebarButton::Minimize => ("titlebar-min", ICON_GNOME_MIN),
        TitlebarButton::Maximize => (
            "titlebar-max",
            if is_maximized {
                ICON_GNOME_RESTORE
            } else {
                ICON_GNOME_MAX
            },
        ),
        TitlebarButton::Close => ("titlebar-close", ICON_GNOME_CLOSE),
    };

    let mut el = div()
        .id(elem_id)
        .flex()
        .items_center()
        .justify_center()
        .w(px(24.0))
        .h(px(24.0))
        .rounded_full()
        .bg(circle_bg)
        .active(move |s| s.bg(active_bg))
        .cursor_pointer()
        .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
            on_hover(this, btn, *hovered, cx);
        }))
        .child(svg().path(icon_path).size(px(16.0)).text_color(icon_color));

    el = match btn {
        TitlebarButton::Minimize => el.on_click(|_, window, _cx| {
            window.minimize_window();
        }),
        TitlebarButton::Maximize => el.on_click(|_, window, _cx| {
            window.zoom_window();
        }),
        TitlebarButton::Close => el.on_click(cx.listener(move |this, _, window, cx| {
            on_close(this, window, cx);
            window.remove_window();
            cx.quit();
        })),
    };

    el.into_any_element()
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn render_gnome_controls<V: 'static>(
    buttons: &[TitlebarButton],
    theme: ThemeColors,
    hovered_btn: Option<TitlebarButton>,
    is_maximized: bool,
    is_active: bool,
    cx: &mut Context<V>,
    on_hover: &Rc<impl Fn(&mut V, TitlebarButton, bool, &mut Context<V>) + 'static>,
    on_close: &Rc<impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static>,
) -> Option<AnyElement> {
    if buttons.is_empty() {
        return None;
    }

    let items = buttons.iter().copied().map(|btn| {
        render_gnome_button(
            btn,
            theme,
            hovered_btn,
            is_maximized,
            cx,
            on_hover.clone(),
            on_close.clone(),
        )
    });

    Some(
        div()
            .flex()
            .flex_row()
            .flex_shrink_0()
            .items_center()
            .h_full()
            .px(px(10.0))
            .gap(px(13.0))
            // Libadwaita headerbar:backdrop > windowhandle { filter: opacity(0.5); }
            .when(!is_active, |el| el.opacity(0.5))
            .children(items)
            .into_any_element(),
    )
}

/// Platform-appropriate frameless custom title bar:
/// - macOS: uses native GPUI/AppKit traffic lights; renders drag/double-click region only.
/// - Linux/BSD: renders GNOME Libadwaita circular controls respecting system `button-layout`
///   and compositor `window_controls()`.
/// - Windows (and other platforms): renders standard 44x36 rectangular buttons.
///
/// Note: GPUI `svg()` requires `.text_color(...)` set directly on the `Svg` element itself
/// (it does not inherit `text_color` from its parent `div`).
#[cfg_attr(
    any(target_os = "macos", target_os = "linux", target_os = "freebsd"),
    allow(unused_variables)
)]
pub fn render_title_bar<V: 'static>(
    theme: ThemeColors,
    hovered_btn: Option<TitlebarButton>,
    top_right_radius: f32,
    window: &Window,
    cx: &mut Context<V>,
    on_hover: impl Fn(&mut V, TitlebarButton, bool, &mut Context<V>) + 'static,
    on_close: impl Fn(&mut V, &mut Window, &mut Context<V>) + 'static,
) -> Option<AnyElement> {
    if window.is_fullscreen() {
        return None;
    }

    #[cfg(target_os = "macos")]
    {
        return Some(
            div()
                .id("titlebar")
                .flex()
                .flex_row()
                .flex_shrink_0()
                .w_full()
                .h(px(TITLEBAR_HEIGHT))
                .child(render_drag_area())
                .into_any_element(),
        );
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    {
        let is_maximized = window.is_maximized();
        let is_active = window.is_window_active();
        let wc = window.window_controls();
        let layout = gnome_button_layout();
        let filter_supported = |list: &[TitlebarButton]| {
            list.iter()
                .copied()
                .filter(|b| match b {
                    TitlebarButton::Minimize => wc.minimize,
                    TitlebarButton::Maximize => wc.maximize,
                    TitlebarButton::Close => true,
                })
                .collect::<Vec<_>>()
        };
        let left_btns = filter_supported(&layout.left);
        let right_btns = filter_supported(&layout.right);

        let on_hover_rc = Rc::new(on_hover);
        let on_close_rc = Rc::new(on_close);
        let left_group = render_gnome_controls(
            &left_btns,
            theme,
            hovered_btn,
            is_maximized,
            is_active,
            cx,
            &on_hover_rc,
            &on_close_rc,
        );
        let right_group = render_gnome_controls(
            &right_btns,
            theme,
            hovered_btn,
            is_maximized,
            is_active,
            cx,
            &on_hover_rc,
            &on_close_rc,
        );

        return Some(
            div()
                .id("titlebar")
                .flex()
                .flex_row()
                .flex_shrink_0()
                .items_center()
                .w_full()
                .h(px(TITLEBAR_HEIGHT))
                .children(left_group)
                .child(render_drag_area())
                .children(right_group)
                .into_any_element(),
        );
    }

    #[cfg(not(any(target_os = "macos", target_os = "linux", target_os = "freebsd")))]
    {
        let is_maximized = window.is_maximized();
        let on_hover_rc = Rc::new(on_hover);
        let h_min = on_hover_rc.clone();
        let h_max = on_hover_rc.clone();
        let h_close = on_hover_rc;

        let min_hovered = hovered_btn == Some(TitlebarButton::Minimize);
        let max_hovered = hovered_btn == Some(TitlebarButton::Maximize);
        let close_hovered = hovered_btn == Some(TitlebarButton::Close);

        Some(
            div()
                .id("titlebar")
                .flex()
                .flex_row()
                .flex_shrink_0()
                .w_full()
                .h(px(TITLEBAR_HEIGHT))
                .child(render_drag_area())
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_shrink_0()
                        .h_full()
                        .child(
                            div()
                                .id("titlebar-min")
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(44.0))
                                .h_full()
                                .cursor_pointer()
                                .when(min_hovered, |el| el.bg(theme.titlebar_hover_bg()))
                                .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                                    h_min(this, TitlebarButton::Minimize, *hovered, cx);
                                }))
                                .on_click(|_, window, _cx| {
                                    window.minimize_window();
                                })
                                .child(svg().path(ICON_MINUS).size(px(16.0)).text_color(
                                    if min_hovered {
                                        theme.text_primary
                                    } else {
                                        theme.text_muted
                                    },
                                )),
                        )
                        .child(
                            div()
                                .id("titlebar-max")
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(44.0))
                                .h_full()
                                .cursor_pointer()
                                .when(max_hovered, |el| el.bg(theme.titlebar_hover_bg()))
                                .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                                    h_max(this, TitlebarButton::Maximize, *hovered, cx);
                                }))
                                .on_click(|_, window, _cx| {
                                    window.zoom_window();
                                })
                                .child(
                                    svg()
                                        .path(if is_maximized { ICON_COPY } else { ICON_SQUARE })
                                        .size(px(13.0))
                                        .text_color(if max_hovered {
                                            theme.text_primary
                                        } else {
                                            theme.text_muted
                                        }),
                                ),
                        )
                        .child(
                            div()
                                .id("titlebar-close")
                                .flex()
                                .items_center()
                                .justify_center()
                                .w(px(44.0))
                                .h_full()
                                .rounded_tr(px(top_right_radius))
                                .cursor_pointer()
                                .when(close_hovered, |el| el.bg(theme.danger))
                                .on_hover(cx.listener(move |this, hovered: &bool, _window, cx| {
                                    h_close(this, TitlebarButton::Close, *hovered, cx);
                                }))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    on_close(this, window, cx);
                                    window.remove_window();
                                    cx.quit();
                                }))
                                .child(svg().path(ICON_X).size(px(16.0)).text_color(
                                    if close_hovered {
                                        white()
                                    } else {
                                        theme.text_muted
                                    },
                                )),
                        ),
                )
                .into_any_element(),
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_titlebar_hover_transition_across_buttons() {
        let min = TitlebarButton::Minimize;
        let max = TitlebarButton::Maximize;
        let close = TitlebarButton::Close;

        assert_eq!(resolve_titlebar_hover(None, min, true), Some(min));
        assert_eq!(resolve_titlebar_hover(Some(min), min, false), None);

        // A leave callback for the previously hovered button can arrive after
        // the next button's enter callback; it must not clear the new hover.
        let next = resolve_titlebar_hover(Some(min), max, true);
        assert_eq!(next, Some(max));
        assert_eq!(resolve_titlebar_hover(next, min, false), Some(max));

        assert_eq!(resolve_titlebar_hover(Some(max), close, false), Some(max));
    }

    #[cfg(any(target_os = "linux", target_os = "freebsd"))]
    #[test]
    fn test_parse_gnome_button_layout() {
        let default = parse_gnome_button_layout("':minimize,maximize,close'\n");
        assert!(default.left.is_empty());
        assert_eq!(
            default.right,
            vec![
                TitlebarButton::Minimize,
                TitlebarButton::Maximize,
                TitlebarButton::Close
            ]
        );

        let left = parse_gnome_button_layout("'close,minimize,maximize:appmenu'");
        assert_eq!(
            left.left,
            vec![
                TitlebarButton::Close,
                TitlebarButton::Minimize,
                TitlebarButton::Maximize
            ]
        );
        assert!(left.right.is_empty());

        let minimal = parse_gnome_button_layout("':close'");
        assert!(minimal.left.is_empty());
        assert_eq!(minimal.right, vec![TitlebarButton::Close]);
    }
}
