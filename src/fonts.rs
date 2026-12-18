use std::collections::BTreeSet;
use std::process::Command;

use gpui::{App, SharedString};

pub const SYSTEM_UI_FONT_FAMILY: &str = "system-ui";

/// Extract the primary family name from a CSS font-family stack.
pub fn css_font_to_family(css: &str) -> String {
    let first = css.split(',').next().unwrap_or(css).trim();
    first
        .trim_start_matches(['"', '\''])
        .trim_end_matches(['"', '\''])
        .to_string()
}

/// Build a CSS font-family value from a system font family name.
pub fn family_to_css(family: &str, fallback: &str) -> String {
    let escaped = family.replace('\\', "\\\\").replace('"', "\\\"");
    format!("\"{escaped}\", {fallback}")
}

/// Resolve a CSS font stack into a GPUI font family name that actually exists on the system.
pub fn resolve_gpui_font_family(css: &str, is_editor: bool, available: &[String]) -> SharedString {
    if css.contains("system-ui") {
        let first = css_font_to_family(css);
        if first == SYSTEM_UI_FONT_FAMILY {
            return gpui::Font::from(gpui::font(".SystemUIFont")).family;
        }
    }

    for part in css.split(',') {
        let candidate = part
            .trim()
            .trim_start_matches(['"', '\''])
            .trim_end_matches(['"', '\'']);
        if candidate.is_empty()
            || matches!(
                candidate,
                "system-ui" | "-apple-system" | "sans-serif" | "serif" | "monospace"
            )
        {
            continue;
        }
        if available.iter().any(|f| f.eq_ignore_ascii_case(candidate)) {
            return SharedString::from(candidate.to_string());
        }
    }

    if is_editor {
        for fallback in [
            "Noto Serif CJK SC",
            "Noto Serif SC",
            "Source Han Serif SC",
            "Songti SC",
            "DejaVu Serif",
            "Liberation Serif",
            "serif",
        ] {
            if available.iter().any(|f| f.eq_ignore_ascii_case(fallback)) {
                return SharedString::from(fallback.to_string());
            }
        }
    } else {
        for fallback in [
            "Noto Sans CJK SC",
            "Noto Sans SC",
            "Inter",
            "DejaVu Sans",
            "Liberation Sans",
        ] {
            if available.iter().any(|f| f.eq_ignore_ascii_case(fallback)) {
                return SharedString::from(fallback.to_string());
            }
        }
    }

    SharedString::from(css_font_to_family(css))
}

pub fn list_system_fonts(cx: &App) -> Vec<String> {
    let mut families = BTreeSet::new();
    for name in cx.text_system().all_font_names() {
        let trimmed = name.trim();
        if !trimmed.is_empty() && !trimmed.starts_with('.') {
            families.insert(trimmed.to_string());
        }
    }

    // Supplement with fontconfig on Linux if available (matches Electron's listSystemFonts).
    if families.is_empty()
        && let Ok(output) = Command::new("fc-list")
            .args([":", "family"])
            .env("LC_ALL", "C")
            .output()
        && output.status.success()
    {
        let stdout = String::from_utf8_lossy(&output.stdout);
        for line in stdout.lines() {
            for part in line.split(',') {
                let name = part.trim();
                if !name.is_empty() {
                    families.insert(name.to_string());
                }
            }
        }
    }

    let mut list: Vec<String> = families.into_iter().collect();
    list.sort_by_key(|a| a.to_lowercase());
    list
}
