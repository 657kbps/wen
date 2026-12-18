use gpui::{Hsla, Rgba, WindowAppearance, rgb};

use crate::models::{ColorMode, ResolvedColorMode};

#[derive(Debug, Clone, Copy)]
pub struct ThemeColors {
    pub paper_from: Hsla,
    pub paper_to: Hsla,
    pub text_primary: Hsla,
    pub text_muted: Hsla,
    pub border: Hsla,
    pub accent: Hsla,
    pub danger: Hsla,
    pub heatmap: [Hsla; 5],
}

pub fn resolve_color_mode(mode: ColorMode, appearance: WindowAppearance) -> ResolvedColorMode {
    match mode {
        ColorMode::Light => ResolvedColorMode::Light,
        ColorMode::Dark => ResolvedColorMode::Dark,
        ColorMode::System => match appearance {
            WindowAppearance::Dark | WindowAppearance::VibrantDark => ResolvedColorMode::Dark,
            _ => ResolvedColorMode::Light,
        },
    }
}

pub fn mix_hsla(a: Hsla, b: Hsla, weight_a: f32) -> Hsla {
    let wa = weight_a.clamp(0.0, 1.0);
    let wb = 1.0 - wa;
    let ar: Rgba = a.into();
    let br: Rgba = b.into();
    Rgba {
        r: ar.r * wa + br.r * wb,
        g: ar.g * wa + br.g * wb,
        b: ar.b * wa + br.b * wb,
        a: ar.a * wa + br.a * wb,
    }
    .into()
}

pub fn hex_to_rgb(hex: &str) -> Option<(u8, u8, u8)> {
    let cleaned = hex.trim().trim_start_matches('#');
    let full = if cleaned.len() == 3 {
        let mut s = String::with_capacity(6);
        for c in cleaned.chars() {
            s.push(c);
            s.push(c);
        }
        s
    } else if cleaned.len() == 6 {
        cleaned.to_string()
    } else {
        return None;
    };

    if !full.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }

    let r = u8::from_str_radix(&full[0..2], 16).ok()?;
    let g = u8::from_str_radix(&full[2..4], 16).ok()?;
    let b = u8::from_str_radix(&full[4..6], 16).ok()?;
    Some((r, g, b))
}

pub fn rgb_to_hsl(r: u8, g: u8, b: u8) -> (f32, f32, f32) {
    let rn = r as f32 / 255.0;
    let gn = g as f32 / 255.0;
    let bn = b as f32 / 255.0;
    let max = rn.max(gn).max(bn);
    let min = rn.min(gn).min(bn);
    let l = (max + min) / 2.0;
    if (max - min).abs() < f32::EPSILON {
        return (0.0, 0.0, l);
    }

    let d = max - min;
    let s = if l > 0.5 {
        d / (2.0 - max - min)
    } else {
        d / (max + min)
    };

    let h = if (max - rn).abs() < f32::EPSILON {
        ((gn - bn) / d + if gn < bn { 6.0 } else { 0.0 }) / 6.0
    } else if (max - gn).abs() < f32::EPSILON {
        ((bn - rn) / d + 2.0) / 6.0
    } else {
        ((rn - gn) / d + 4.0) / 6.0
    };

    (h * 360.0, s, l)
}

pub fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (u8, u8, u8) {
    let hh = ((h % 360.0) + 360.0) % 360.0;
    let ss = s.clamp(0.0, 1.0);
    let ll = l.clamp(0.0, 1.0);

    let c = (1.0 - (2.0 * ll - 1.0).abs()) * ss;
    let x = c * (1.0 - (((hh / 60.0) % 2.0) - 1.0).abs());
    let m = ll - c / 2.0;

    let (r, g, b) = if hh < 60.0 {
        (c, x, 0.0)
    } else if hh < 120.0 {
        (x, c, 0.0)
    } else if hh < 180.0 {
        (0.0, c, x)
    } else if hh < 240.0 {
        (0.0, x, c)
    } else if hh < 300.0 {
        (x, 0.0, c)
    } else {
        (c, 0.0, x)
    };

    let to_u8 = |v: f32| ((v + m) * 255.0).round().clamp(0.0, 255.0) as u8;
    (to_u8(r), to_u8(g), to_u8(b))
}

pub fn hsl_to_hex(h: f32, s: f32, l: f32) -> String {
    let (r, g, b) = hsl_to_rgb(h, s, l);
    format!("#{r:02x}{g:02x}{b:02x}")
}

fn hsl_color(h: f32, s: f32, l: f32) -> Hsla {
    let (r, g, b) = hsl_to_rgb(h, s, l);
    Rgba {
        r: r as f32 / 255.0,
        g: g as f32 / 255.0,
        b: b as f32 / 255.0,
        a: 1.0,
    }
    .into()
}

/// Paper UI palette matching src/lib/theme.ts exactly.
pub fn theme_from_color(hex: &str, mode: ResolvedColorMode) -> ThemeColors {
    let (r, g, b) = hex_to_rgb(hex).unwrap_or((92, 107, 90));
    let (h, _, _) = rgb_to_hsl(r, g, b);
    let danger: Hsla = rgb(0xc42b1c).into();

    match mode {
        ResolvedColorMode::Dark => ThemeColors {
            paper_from: hsl_color(h, 0.14, 0.14),
            paper_to: hsl_color(h, 0.12, 0.11),
            text_primary: hsl_color(h, 0.08, 0.88),
            text_muted: hsl_color(h, 0.06, 0.58),
            border: hsl_color(h, 0.10, 0.22),
            accent: hsl_color(h, 0.32, 0.58),
            danger,
            heatmap: [
                hsl_color(h, 0.10, 0.20),
                hsl_color(h, 0.22, 0.30),
                hsl_color(h, 0.28, 0.40),
                hsl_color(h, 0.32, 0.52),
                hsl_color(h, 0.35, 0.65),
            ],
        },
        ResolvedColorMode::Light => ThemeColors {
            paper_from: hsl_color(h, 0.12, 0.97),
            paper_to: hsl_color(h, 0.14, 0.93),
            text_primary: hsl_color(h, 0.10, 0.20),
            text_muted: hsl_color(h, 0.06, 0.55),
            border: hsl_color(h, 0.10, 0.88),
            accent: hsl_color(h, 0.28, 0.42),
            danger,
            heatmap: [
                hsl_color(h, 0.08, 0.91),
                hsl_color(h, 0.22, 0.78),
                hsl_color(h, 0.28, 0.65),
                hsl_color(h, 0.32, 0.50),
                hsl_color(h, 0.35, 0.38),
            ],
        },
    }
}

impl ThemeColors {
    pub fn selection_bg(&self) -> Hsla {
        mix_hsla(self.accent, self.paper_from, 0.30)
    }

    pub fn select_trigger_bg(&self) -> Hsla {
        mix_hsla(self.paper_from, self.paper_to, 0.88)
    }

    pub fn select_trigger_hover_bg(&self) -> Hsla {
        mix_hsla(self.paper_to, self.paper_from, 0.70)
    }

    pub fn select_trigger_hover_border(&self) -> Hsla {
        mix_hsla(self.accent, self.border, 0.45)
    }

    pub fn select_option_hover_bg(&self) -> Hsla {
        mix_hsla(self.accent, self.paper_from, 0.12)
    }

    pub fn slider_thumb_hover_bg(&self) -> Hsla {
        mix_hsla(self.accent, self.paper_from, 0.12)
    }

    pub fn dialog_backdrop(&self) -> Hsla {
        self.text_primary.opacity(0.28)
    }

    pub fn dialog_desc(&self) -> Hsla {
        mix_hsla(self.text_primary, self.text_muted, 0.78)
    }

    #[cfg_attr(
        any(target_os = "macos", target_os = "linux", target_os = "freebsd"),
        allow(dead_code)
    )]
    pub fn titlebar_hover_bg(&self) -> Hsla {
        self.text_muted.opacity(0.10)
    }

    pub fn scrollbar_thumb(&self) -> Hsla {
        self.text_muted.opacity(0.45)
    }

    pub fn scrollbar_thumb_hover(&self) -> Hsla {
        self.accent.opacity(0.70)
    }
}
