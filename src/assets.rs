use anyhow::Result;
use gpui::{AssetSource, SharedString};
use std::borrow::Cow;

pub const ICON_ARROW_LEFT: &str = "icons/arrow-left.svg";
pub const ICON_MINUS: &str = "icons/minus.svg";
pub const ICON_SQUARE: &str = "icons/square.svg";
pub const ICON_COPY: &str = "icons/copy.svg";
pub const ICON_X: &str = "icons/x.svg";
pub const ICON_CHEVRON_DOWN: &str = "icons/chevron-down.svg";
pub const ICON_ROTATE_CCW: &str = "icons/rotate-ccw.svg";
pub const ICON_GNOME_MIN: &str = "icons/gnome-minimize-symbolic.svg";
pub const ICON_GNOME_MAX: &str = "icons/gnome-maximize-symbolic.svg";
pub const ICON_GNOME_RESTORE: &str = "icons/gnome-restore-symbolic.svg";
pub const ICON_GNOME_CLOSE: &str = "icons/gnome-close-symbolic.svg";

const ARROW_LEFT_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m12 19-7-7 7-7"/><path d="M19 12H5"/></svg>"##;

const MINUS_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M5 12h14"/></svg>"##;

const SQUARE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="18" height="18" x="3" y="3" rx="2"/></svg>"##;

const COPY_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><rect width="14" height="14" x="8" y="8" rx="2" ry="2"/><path d="M4 16c-1.1 0-2-.9-2-2V4c0-1.1.9-2 2-2h10c1.1 0 2 .9 2 2"/></svg>"##;

const X_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M18 6 6 18"/><path d="m6 6 12 12"/></svg>"##;

const CHEVRON_DOWN_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="m6 9 6 6 6-6"/></svg>"##;

const ROTATE_CCW_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="24" height="24" viewBox="0 0 24 24" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"><path d="M3 12a9 9 0 1 0 9-9 9.75 9.75 0 0 0-6.74 2.74L3 8"/><path d="M3 3v5h5"/></svg>"##;

// Official GTK4 Libadwaita symbolic UI icons (16x16) used as fallback when no system
// icon theme overrides them. Normalized stroke="#000" for GPUI tinting.
const GNOME_MIN_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path d="M 4 12 L 12 12" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;

const GNOME_MAX_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path d="M 4 2 L 12 2 C 13.108 2, 14 2.892, 14 4 L 14 12 C 14 13.108, 13.108 14, 12 14 L 4 14 C 2.892 14, 2 13.108, 2 12 L 2 4 C 2 2.892, 2.892 2, 4 2 Z" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;

const GNOME_RESTORE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path d="M 6 4 L 10 4 C 11.108 4, 12 4.892, 12 6 L 12 10 C 12 11.108, 11.108 12, 10 12 L 6 12 C 4.892 12, 4 11.108, 4 10 L 4 6 C 4 4.892, 4.892 4, 6 4 Z" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;

const GNOME_CLOSE_SVG: &[u8] = br##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" viewBox="0 0 16 16"><path d="M 5 11 L 11 5 M 5 5 L 11 11" fill="none" stroke="#000" stroke-width="2" stroke-linecap="round" stroke-linejoin="round"/></svg>"##;

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
struct GnomeIconOverrides {
    minimize: Option<Vec<u8>>,
    maximize: Option<Vec<u8>>,
    restore: Option<Vec<u8>>,
    close: Option<Vec<u8>>,
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn normalize_symbolic_svg(raw: &str) -> Vec<u8> {
    let mut s = raw.to_string();

    // Strip <defs>...</defs> blocks (common in Papirus/Breeze symbolic SVGs).
    while let Some(start) = s.find("<defs") {
        if let Some(rel_end) = s[start..].find("</defs>") {
            let end = start + rel_end + "</defs>".len();
            s.replace_range(start..end, "");
        } else {
            break;
        }
    }

    // Normalize CSS currentColor fills so GPUI tints the symbolic glyph cleanly.
    s = s.replace("style=\"fill:currentColor\"", "fill=\"#000\"");
    s = s.replace("style=\"fill: currentColor\"", "fill=\"#000\"");
    s = s.replace("fill=\"currentColor\"", "fill=\"#000\"");
    s = s.replace("class=\"ColorScheme-Text\"", "");

    // Ensure viewBox is present so resvg scales 16x16 icons accurately at any DPI.
    if !s.contains("viewBox=")
        && s.contains("width=\"16\"")
        && s.contains("height=\"16\"")
        && let Some(pos) = s.find("<svg")
    {
        let insert_at = pos + "<svg".len();
        s.insert_str(insert_at, " viewBox=\"0 0 16 16\"");
    }

    s.into_bytes()
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn load_theme_icon(theme: &str, icon_name: &str) -> Option<Vec<u8>> {
    use std::fs;
    use std::path::PathBuf;

    let mut roots: Vec<PathBuf> = Vec::new();
    if let Some(home) = dirs::home_dir() {
        roots.push(home.join(".local/share/icons").join(theme));
        roots.push(home.join(".icons").join(theme));
    }
    roots.push(PathBuf::from("/usr/local/share/icons").join(theme));
    roots.push(PathBuf::from("/usr/share/icons").join(theme));

    const SUBDIRS: &[&str] = &[
        "16x16/symbolic/actions",
        "symbolic/ui",
        "symbolic/actions",
        "actions/16",
        "actions/symbolic",
        "24x24/symbolic/actions",
        "22x22/symbolic/actions",
    ];

    let filename = format!("{icon_name}.svg");
    for root in roots {
        for sub in SUBDIRS {
            let candidate = root.join(sub).join(&filename);
            if let Ok(raw) = fs::read_to_string(&candidate) {
                return Some(normalize_symbolic_svg(&raw));
            }
        }
    }
    None
}

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn gnome_icon_overrides() -> &'static GnomeIconOverrides {
    use std::process::Command;
    use std::sync::OnceLock;

    static OVERRIDES: OnceLock<GnomeIconOverrides> = OnceLock::new();
    OVERRIDES.get_or_init(|| {
        let theme = Command::new("gsettings")
            .args(["get", "org.gnome.desktop.interface", "icon-theme"])
            .output()
            .ok()
            .filter(|out| out.status.success())
            .map(|out| {
                String::from_utf8_lossy(&out.stdout)
                    .trim()
                    .trim_matches('\'')
                    .trim_matches('"')
                    .to_string()
            })
            .unwrap_or_default();

        if theme.is_empty() || theme.eq_ignore_ascii_case("adwaita") {
            return GnomeIconOverrides {
                minimize: None,
                maximize: None,
                restore: None,
                close: None,
            };
        }

        GnomeIconOverrides {
            minimize: load_theme_icon(&theme, "window-minimize-symbolic"),
            maximize: load_theme_icon(&theme, "window-maximize-symbolic"),
            restore: load_theme_icon(&theme, "window-restore-symbolic"),
            close: load_theme_icon(&theme, "window-close-symbolic"),
        }
    })
}

pub struct WenAssets;

impl AssetSource for WenAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        #[cfg(any(target_os = "linux", target_os = "freebsd"))]
        {
            let ov = gnome_icon_overrides();
            match path {
                ICON_GNOME_MIN => {
                    if let Some(bytes) = ov.minimize.as_deref() {
                        return Ok(Some(Cow::Borrowed(bytes)));
                    }
                }
                ICON_GNOME_MAX => {
                    if let Some(bytes) = ov.maximize.as_deref() {
                        return Ok(Some(Cow::Borrowed(bytes)));
                    }
                }
                ICON_GNOME_RESTORE => {
                    if let Some(bytes) = ov.restore.as_deref() {
                        return Ok(Some(Cow::Borrowed(bytes)));
                    }
                }
                ICON_GNOME_CLOSE => {
                    if let Some(bytes) = ov.close.as_deref() {
                        return Ok(Some(Cow::Borrowed(bytes)));
                    }
                }
                _ => {}
            }
        }

        let bytes = match path {
            ICON_ARROW_LEFT => Some(ARROW_LEFT_SVG),
            ICON_MINUS => Some(MINUS_SVG),
            ICON_SQUARE => Some(SQUARE_SVG),
            ICON_COPY => Some(COPY_SVG),
            ICON_X => Some(X_SVG),
            ICON_CHEVRON_DOWN => Some(CHEVRON_DOWN_SVG),
            ICON_ROTATE_CCW => Some(ROTATE_CCW_SVG),
            ICON_GNOME_MIN => Some(GNOME_MIN_SVG),
            ICON_GNOME_MAX => Some(GNOME_MAX_SVG),
            ICON_GNOME_RESTORE => Some(GNOME_RESTORE_SVG),
            ICON_GNOME_CLOSE => Some(GNOME_CLOSE_SVG),
            _ => None,
        };
        Ok(bytes.map(Cow::Borrowed))
    }

    fn list(&self, _path: &str) -> Result<Vec<SharedString>> {
        Ok(vec![
            ICON_ARROW_LEFT.into(),
            ICON_MINUS.into(),
            ICON_SQUARE.into(),
            ICON_COPY.into(),
            ICON_X.into(),
            ICON_CHEVRON_DOWN.into(),
            ICON_ROTATE_CCW.into(),
            ICON_GNOME_MIN.into(),
            ICON_GNOME_MAX.into(),
            ICON_GNOME_RESTORE.into(),
            ICON_GNOME_CLOSE.into(),
        ])
    }
}

#[cfg(all(test, any(target_os = "linux", target_os = "freebsd")))]
mod tests {
    use super::*;

    #[test]
    fn test_normalize_papirus_symbolic_svg() {
        let raw = r##"<svg xmlns="http://www.w3.org/2000/svg" width="16" height="16" version="1.1">
 <defs><style id="current-color-scheme" type="text/css">.ColorScheme-Text { color:#444444; }</style></defs>
 <path style="fill:currentColor" class="ColorScheme-Text" d="M 7,4 Z"/>
</svg>"##;
        let norm = String::from_utf8(normalize_symbolic_svg(raw)).unwrap();
        assert!(!norm.contains("<defs"));
        assert!(!norm.contains("currentColor"));
        assert!(norm.contains("fill=\"#000\""));
        assert!(norm.contains("viewBox=\"0 0 16 16\""));
    }
}
