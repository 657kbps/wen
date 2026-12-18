use serde::{Deserialize, Serialize};
use std::collections::HashMap;

pub const APP_VERSION: &str = env!("CARGO_PKG_VERSION");

pub const DEFAULT_THEME_COLOR: &str = "#5c6b5a";
pub const DEFAULT_UI_FONT: &str = r#"system-ui, -apple-system, "Segoe UI", sans-serif"#;
pub const DEFAULT_UI_FONT_SIZE: f32 = 16.0;
pub const DEFAULT_EDITOR_FONT: &str =
    r#""Noto Serif SC", "Source Han Serif SC", "Songti SC", serif"#;
pub const DEFAULT_EDITOR_FONT_SIZE: f32 = 18.0;
pub const DEFAULT_LINE_HEIGHT: f32 = 1.5;
pub const DEFAULT_PARAGRAPH_SPACING: f32 = 1.5;

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ChapterMeta {
    pub id: String,
    pub title: String,
    pub created_at: String,
    pub updated_at: String,
    pub word_count: u64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct BookData {
    pub id: String,
    pub name: String,
    pub created_at: String,
    pub updated_at: String,
    pub chapters: Vec<ChapterMeta>,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct LibraryBook {
    pub id: String,
    pub name: String,
    pub path: String,
    pub last_opened_at: String,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct LibraryData {
    #[serde(default)]
    pub books: Vec<LibraryBook>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct BookWithMeta {
    pub id: String,
    pub name: String,
    pub path: String,
    pub last_opened_at: String,
    pub book: BookData,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
#[serde(rename_all = "lowercase")]
pub enum ColorMode {
    Light,
    Dark,
    #[default]
    System,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ResolvedColorMode {
    Light,
    Dark,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum Locale {
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "zh-TW")]
    ZhTw,
    #[serde(rename = "en")]
    #[default]
    En,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "ru")]
    Ru,
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Default)]
pub enum LocaleSetting {
    #[serde(rename = "zh-CN")]
    ZhCn,
    #[serde(rename = "zh-TW")]
    ZhTw,
    #[serde(rename = "en")]
    En,
    #[serde(rename = "ja")]
    Ja,
    #[serde(rename = "de")]
    De,
    #[serde(rename = "fr")]
    Fr,
    #[serde(rename = "ru")]
    Ru,
    #[serde(rename = "system")]
    #[default]
    System,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    pub theme_color: String,
    pub color_mode: ColorMode,
    pub locale: LocaleSetting,
    pub ui_font: String,
    pub ui_font_size: f32,
    pub editor_font: String,
    pub editor_font_size: f32,
    pub line_height: f32,
    pub paragraph_spacing: f32,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            theme_color: DEFAULT_THEME_COLOR.to_string(),
            color_mode: ColorMode::System,
            locale: LocaleSetting::System,
            ui_font: DEFAULT_UI_FONT.to_string(),
            ui_font_size: DEFAULT_UI_FONT_SIZE,
            editor_font: DEFAULT_EDITOR_FONT.to_string(),
            editor_font_size: DEFAULT_EDITOR_FONT_SIZE,
            line_height: DEFAULT_LINE_HEIGHT,
            paragraph_spacing: DEFAULT_PARAGRAPH_SPACING,
        }
    }
}

/// Raw JSON representation supporting legacy `fontSize` migration.
#[derive(Debug, Clone, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct RawAppSettings {
    pub theme_color: Option<String>,
    pub color_mode: Option<String>,
    pub locale: Option<String>,
    pub ui_font: Option<String>,
    pub ui_font_size: Option<f32>,
    pub editor_font: Option<String>,
    pub editor_font_size: Option<f32>,
    pub font_size: Option<f32>,
    pub line_height: Option<f32>,
    pub paragraph_spacing: Option<f32>,
}

impl RawAppSettings {
    pub fn normalize(self) -> AppSettings {
        let color_mode = match self.color_mode.as_deref() {
            Some("light") => ColorMode::Light,
            Some("dark") => ColorMode::Dark,
            Some("system") => ColorMode::System,
            _ => ColorMode::System,
        };
        let locale = match self.locale.as_deref() {
            Some("zh-CN") => LocaleSetting::ZhCn,
            Some("zh-TW") => LocaleSetting::ZhTw,
            Some("en") => LocaleSetting::En,
            Some("ja") => LocaleSetting::Ja,
            Some("de") => LocaleSetting::De,
            Some("fr") => LocaleSetting::Fr,
            Some("ru") => LocaleSetting::Ru,
            Some("system") => LocaleSetting::System,
            _ => LocaleSetting::System,
        };

        AppSettings {
            theme_color: self
                .theme_color
                .unwrap_or_else(|| DEFAULT_THEME_COLOR.to_string()),
            color_mode,
            locale,
            ui_font: self.ui_font.unwrap_or_else(|| DEFAULT_UI_FONT.to_string()),
            ui_font_size: self.ui_font_size.unwrap_or(DEFAULT_UI_FONT_SIZE),
            editor_font: self
                .editor_font
                .unwrap_or_else(|| DEFAULT_EDITOR_FONT.to_string()),
            editor_font_size: self
                .editor_font_size
                .or(self.font_size)
                .unwrap_or(DEFAULT_EDITOR_FONT_SIZE),
            line_height: self.line_height.unwrap_or(DEFAULT_LINE_HEIGHT),
            paragraph_spacing: self.paragraph_spacing.unwrap_or(DEFAULT_PARAGRAPH_SPACING),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
#[serde(rename_all = "camelCase")]
pub struct StatsData {
    #[serde(default)]
    pub total_words: u64,
    #[serde(default)]
    pub days: HashMap<String, u64>,
}

#[derive(Debug, Clone)]
pub struct StatsSummary {
    pub total_words: u64,
    pub saved_words: u64,
    pub days: HashMap<String, u64>,
}
