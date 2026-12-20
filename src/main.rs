#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod app;
mod assets;
mod components;
mod fonts;
mod i18n;
mod kinsoku;
mod models;
mod pages;
mod storage;
mod theme;

use gpui::{
    Bounds, KeyBinding, TitlebarOptions, WindowBackgroundAppearance, WindowBounds,
    WindowDecorations, WindowOptions, prelude::*, px, size,
};

use crate::app::{DismissOverlay, ToggleFullscreen, WenApp};
use crate::assets::WenAssets;
use crate::components::plain_text_editor::bind_editor_keys;
use crate::components::text_input::bind_text_input_keys;

fn main() {
    let platform = gpui_platform::current_platform(false);
    gpui::Application::with_platform(platform.clone())
        .with_assets(WenAssets)
        .run(move |cx| {
            bind_text_input_keys(cx);
            bind_editor_keys(cx);
            cx.bind_keys([
                KeyBinding::new("f11", ToggleFullscreen, None),
                KeyBinding::new("escape", DismissOverlay, None),
            ]);

            let bounds = Bounds::centered(None, size(px(720.0), px(720.0)), cx);
            let traffic_light_position = if cfg!(target_os = "macos") {
                Some(gpui::point(px(12.0), px(12.0)))
            } else {
                None
            };

            let opening = cx.open_window(
                WindowOptions {
                    window_bounds: Some(WindowBounds::Windowed(bounds)),
                    window_min_size: Some(size(px(640.0), px(720.0))),
                    titlebar: Some(TitlebarOptions {
                        title: Some("文".into()),
                        appears_transparent: true,
                        traffic_light_position,
                    }),
                    window_decorations: Some(WindowDecorations::Client),
                    window_background: WindowBackgroundAppearance::Transparent,
                    app_id: Some("com.wen-editor.app".to_string()),
                    ..Default::default()
                },
                move |window, cx| cx.new(|cx| WenApp::new(window, platform.clone(), cx)),
            );
            cx.spawn(async move |cx| {
                if let Err(err) = opening.await {
                    eprintln!("Failed to open Wen window: {err:?}");
                    cx.update(|cx| cx.quit());
                }
            })
            .detach();

            cx.activate(true);
        });
}
