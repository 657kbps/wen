use anyhow::{Result, bail};
use chrono::{Local, Utc};
use serde::{Serialize, de::DeserializeOwned};
use std::fs;
use std::path::{Path, PathBuf};
use unicode_segmentation::UnicodeSegmentation;
use uuid::Uuid;

use crate::i18n::{self, LocaleMessages};
use crate::models::{
    AppSettings, BookData, BookWithMeta, ChapterMeta, LibraryBook, LibraryData, Locale,
    RawAppSettings, StatsData, StatsSummary,
};

const APP_DATA_DIR: &str = "wen";
const LEGACY_APP_DATA_DIR: &str = "just-write-it";
const USER_DATA_FILES: &[&str] = &["library.json", "settings.json", "stats.json"];

pub fn get_user_data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(APP_DATA_DIR)
}

fn get_legacy_user_data_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join(LEGACY_APP_DATA_DIR)
}

pub fn migrate_legacy_user_data() {
    let user_data_dir = get_user_data_dir();
    let legacy_dir = get_legacy_user_data_dir();
    if user_data_dir == legacy_dir {
        return;
    }

    for name in USER_DATA_FILES {
        let target = user_data_dir.join(name);
        let source = legacy_dir.join(name);
        if target.exists() || !source.exists() {
            continue;
        }
        if fs::create_dir_all(&user_data_dir).is_ok() {
            let _ = fs::copy(&source, &target);
        }
    }
}

pub fn get_library_path() -> PathBuf {
    get_user_data_dir().join("library.json")
}

pub fn get_settings_path() -> PathBuf {
    get_user_data_dir().join("settings.json")
}

pub fn get_stats_path() -> PathBuf {
    get_user_data_dir().join("stats.json")
}

pub fn get_book_json_path(book_path: &Path) -> PathBuf {
    book_path.join("book.json")
}

pub fn get_chapters_dir(book_path: &Path) -> PathBuf {
    book_path.join("chapters")
}

pub fn get_chapter_path(book_path: &Path, chapter_id: &str) -> PathBuf {
    get_chapters_dir(book_path).join(format!("{chapter_id}.md"))
}

fn read_json<T: DeserializeOwned>(path: &Path, fallback: T) -> T {
    let Ok(raw) = fs::read_to_string(path) else {
        return fallback;
    };
    serde_json::from_str(&raw).unwrap_or(fallback)
}

fn write_json<T: Serialize>(path: &Path, data: &T) -> Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    let content = serde_json::to_string_pretty(data)?;
    fs::write(path, content)?;
    Ok(())
}

pub fn count_words(text: &str) -> u64 {
    if text.is_empty() {
        return 0;
    }
    text.graphemes(true)
        .filter(|g| !g.chars().all(|c| c.is_whitespace()))
        .count() as u64
}

pub fn today_key() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn now_iso() -> String {
    Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

pub fn load_settings() -> AppSettings {
    let raw: RawAppSettings = read_json(&get_settings_path(), RawAppSettings::default());
    raw.normalize()
}

pub fn save_settings(settings: &AppSettings) -> Result<()> {
    write_json(&get_settings_path(), settings)
}

pub fn load_library() -> LibraryData {
    read_json(&get_library_path(), LibraryData::default())
}

fn save_library(library: &LibraryData) -> Result<()> {
    write_json(&get_library_path(), library)
}

fn load_book(book_path: &Path) -> Option<BookData> {
    let path = get_book_json_path(book_path);
    if !path.exists() {
        return None;
    }
    let raw = fs::read_to_string(path).ok()?;
    serde_json::from_str(&raw).ok()
}

fn save_book(book_path: &Path, book: &BookData) -> Result<()> {
    write_json(&get_book_json_path(book_path), book)
}

pub fn list_books() -> Vec<LibraryBook> {
    let mut books = load_library().books;
    books.sort_by(|a, b| b.last_opened_at.cmp(&a.last_opened_at));
    books
}

pub fn create_book(name: &str, book_path: &Path, locale: Locale) -> Result<LibraryBook> {
    let t = LocaleMessages::new(locale);
    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    let trimmed = name.trim();
    let final_name = if trimmed.is_empty() {
        t.common_untitled().to_string()
    } else {
        trimmed.to_string()
    };

    let book = BookData {
        id: id.clone(),
        name: final_name.clone(),
        created_at: now.clone(),
        updated_at: now.clone(),
        chapters: Vec::new(),
    };

    fs::create_dir_all(get_chapters_dir(book_path))?;
    save_book(book_path, &book)?;

    let mut library = load_library();
    let entry = LibraryBook {
        id,
        name: final_name,
        path: book_path.to_string_lossy().to_string(),
        last_opened_at: now,
    };
    library.books.push(entry.clone());
    save_library(&library)?;
    Ok(entry)
}

pub fn open_book(book_id: &str) -> Option<LibraryBook> {
    let mut library = load_library();
    let book = library.books.iter_mut().find(|b| b.id == book_id)?;
    book.last_opened_at = now_iso();
    let cloned = book.clone();
    let _ = save_library(&library);
    Some(cloned)
}

pub fn get_book(book_id: &str) -> Option<BookWithMeta> {
    let library = load_library();
    let entry = library.books.into_iter().find(|b| b.id == book_id)?;
    let book = load_book(Path::new(&entry.path))?;
    Some(BookWithMeta {
        id: entry.id,
        name: entry.name,
        path: entry.path,
        last_opened_at: entry.last_opened_at,
        book,
    })
}

pub fn update_book_meta(book_id: &str, name: &str, locale: Locale) -> Result<LibraryBook> {
    let t = LocaleMessages::new(locale);
    let mut library = load_library();
    let entry = library
        .books
        .iter_mut()
        .find(|b| b.id == book_id)
        .ok_or_else(|| anyhow::anyhow!("{}", t.err_book_not_found()))?;

    let book_path = PathBuf::from(&entry.path);
    let mut book =
        load_book(&book_path).ok_or_else(|| anyhow::anyhow!("{}", t.err_book_data_not_found()))?;

    let trimmed = name.trim();
    let final_name = if trimmed.is_empty() {
        t.common_untitled().to_string()
    } else {
        trimmed.to_string()
    };

    book.name = final_name.clone();
    book.updated_at = now_iso();
    save_book(&book_path, &book)?;

    entry.name = final_name;
    let updated = entry.clone();
    save_library(&library)?;
    Ok(updated)
}

fn copy_dir_recursive(src: &Path, dst: &Path) -> Result<()> {
    fs::create_dir_all(dst)?;
    for entry in fs::read_dir(src)? {
        let entry = entry?;
        let file_type = entry.file_type()?;
        let target = dst.join(entry.file_name());
        if file_type.is_dir() {
            copy_dir_recursive(&entry.path(), &target)?;
        } else {
            fs::copy(entry.path(), &target)?;
        }
    }
    Ok(())
}

pub fn set_book_path(book_id: &str, target_path: &Path, locale: Locale) -> Result<LibraryBook> {
    let t = LocaleMessages::new(locale);
    let mut library = load_library();
    let entry = library
        .books
        .iter_mut()
        .find(|b| b.id == book_id)
        .ok_or_else(|| anyhow::anyhow!("{}", t.err_book_not_found()))?;

    let old_path = PathBuf::from(&entry.path);
    if target_path == old_path {
        return Ok(entry.clone());
    }

    if get_book_json_path(target_path).exists() {
        bail!("{}", t.err_target_exists());
    }

    fs::create_dir_all(target_path)?;
    if let Some(book) = load_book(&old_path) {
        save_book(target_path, &book)?;
        let old_chapters = get_chapters_dir(&old_path);
        let new_chapters = get_chapters_dir(target_path);
        if old_chapters.exists() {
            copy_dir_recursive(&old_chapters, &new_chapters)?;
        }
        let _ = fs::remove_dir_all(&old_path);
    }

    entry.path = target_path.to_string_lossy().to_string();
    let updated = entry.clone();
    save_library(&library)?;
    Ok(updated)
}

pub fn delete_book(book_id: &str, locale: Locale) -> Result<()> {
    let t = LocaleMessages::new(locale);
    let mut library = load_library();
    let Some(index) = library.books.iter().position(|b| b.id == book_id) else {
        bail!("{}", t.err_book_not_found());
    };

    let entry = library.books.remove(index);
    save_library(&library)?;
    let _ = fs::remove_dir_all(&entry.path);
    Ok(())
}

pub fn create_chapter(book_id: &str, title: &str, locale: Locale) -> Result<ChapterMeta> {
    let t = LocaleMessages::new(locale);
    let library = load_library();
    let entry = library
        .books
        .into_iter()
        .find(|b| b.id == book_id)
        .ok_or_else(|| anyhow::anyhow!("{}", t.err_book_not_found()))?;
    let book_path = PathBuf::from(&entry.path);
    let mut book =
        load_book(&book_path).ok_or_else(|| anyhow::anyhow!("{}", t.err_book_data_not_found()))?;

    let id = Uuid::new_v4().to_string();
    let now = now_iso();
    let trimmed = title.trim();
    let chapter = ChapterMeta {
        id: id.clone(),
        title: if trimmed.is_empty() {
            t.common_untitled_chapter().to_string()
        } else {
            trimmed.to_string()
        },
        created_at: now.clone(),
        updated_at: now.clone(),
        word_count: 0,
    };

    fs::create_dir_all(get_chapters_dir(&book_path))?;
    fs::write(get_chapter_path(&book_path, &id), "")?;

    book.chapters.push(chapter.clone());
    book.updated_at = now;
    save_book(&book_path, &book)?;
    Ok(chapter)
}

pub fn rename_chapter(
    book_id: &str,
    chapter_id: &str,
    title: &str,
    locale: Locale,
) -> Result<ChapterMeta> {
    let t = LocaleMessages::new(locale);
    let library = load_library();
    let entry = library
        .books
        .into_iter()
        .find(|b| b.id == book_id)
        .ok_or_else(|| anyhow::anyhow!("{}", t.err_book_not_found()))?;
    let book_path = PathBuf::from(&entry.path);
    let mut book =
        load_book(&book_path).ok_or_else(|| anyhow::anyhow!("{}", t.err_book_data_not_found()))?;

    let chapter = book
        .chapters
        .iter_mut()
        .find(|c| c.id == chapter_id)
        .ok_or_else(|| anyhow::anyhow!("{}", t.err_chapter_not_found()))?;

    let trimmed = title.trim();
    chapter.title = if trimmed.is_empty() {
        t.common_untitled_chapter().to_string()
    } else {
        trimmed.to_string()
    };
    let now = now_iso();
    chapter.updated_at = now.clone();
    let updated = chapter.clone();
    book.updated_at = now;
    save_book(&book_path, &book)?;
    Ok(updated)
}

pub fn read_chapter(book_id: &str, chapter_id: &str, locale: Locale) -> Result<String> {
    let t = LocaleMessages::new(locale);
    let library = load_library();
    let entry = library
        .books
        .into_iter()
        .find(|b| b.id == book_id)
        .ok_or_else(|| anyhow::anyhow!("{}", t.err_book_not_found()))?;
    let path = get_chapter_path(Path::new(&entry.path), chapter_id);
    Ok(fs::read_to_string(path).unwrap_or_default())
}

pub fn write_chapter(
    book_id: &str,
    chapter_id: &str,
    content: &str,
    locale: Locale,
) -> Result<u64> {
    let t = LocaleMessages::new(locale);
    let library = load_library();
    let entry = library
        .books
        .into_iter()
        .find(|b| b.id == book_id)
        .ok_or_else(|| anyhow::anyhow!("{}", t.err_book_not_found()))?;
    let book_path = PathBuf::from(&entry.path);
    let mut book =
        load_book(&book_path).ok_or_else(|| anyhow::anyhow!("{}", t.err_book_data_not_found()))?;

    let chapter = book
        .chapters
        .iter_mut()
        .find(|c| c.id == chapter_id)
        .ok_or_else(|| anyhow::anyhow!("{}", t.err_chapter_not_found()))?;

    let old_count = chapter.word_count;
    let new_count = count_words(content);
    let delta = new_count.saturating_sub(old_count);

    fs::create_dir_all(get_chapters_dir(&book_path))?;
    fs::write(get_chapter_path(&book_path, chapter_id), content)?;

    chapter.word_count = new_count;
    let now = now_iso();
    chapter.updated_at = now.clone();
    book.updated_at = now;
    save_book(&book_path, &book)?;

    if delta > 0 {
        add_word_delta(delta)?;
    }

    Ok(new_count)
}

pub fn delete_chapter(book_id: &str, chapter_id: &str, locale: Locale) -> Result<()> {
    let t = LocaleMessages::new(locale);
    let library = load_library();
    let entry = library
        .books
        .into_iter()
        .find(|b| b.id == book_id)
        .ok_or_else(|| anyhow::anyhow!("{}", t.err_book_not_found()))?;
    let book_path = PathBuf::from(&entry.path);
    let mut book =
        load_book(&book_path).ok_or_else(|| anyhow::anyhow!("{}", t.err_book_data_not_found()))?;

    let Some(index) = book.chapters.iter().position(|c| c.id == chapter_id) else {
        bail!("{}", t.err_chapter_not_found());
    };

    book.chapters.remove(index);
    book.updated_at = now_iso();
    save_book(&book_path, &book)?;
    let _ = fs::remove_file(get_chapter_path(&book_path, chapter_id));
    Ok(())
}

pub fn load_stats() -> StatsData {
    read_json(&get_stats_path(), StatsData::default())
}

pub fn add_word_delta(delta: u64) -> Result<()> {
    if delta == 0 {
        return Ok(());
    }
    let mut stats = load_stats();
    let today = today_key();
    stats.total_words += delta;
    *stats.days.entry(today).or_insert(0) += delta;
    write_json(&get_stats_path(), &stats)
}

pub fn get_total_saved_words() -> u64 {
    let library = load_library();
    let mut total = 0u64;
    for entry in library.books {
        if let Some(book) = load_book(Path::new(&entry.path)) {
            for chapter in book.chapters {
                total += chapter.word_count;
            }
        }
    }
    total
}

pub fn get_stats_summary() -> StatsSummary {
    let stats = load_stats();
    let saved_words = get_total_saved_words();
    StatsSummary {
        total_words: stats.total_words,
        saved_words,
        days: stats.days,
    }
}

pub fn format_number(n: u64) -> String {
    i18n::format_with_commas(n)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fonts::{css_font_to_family, family_to_css};
    use crate::models::{ColorMode, Locale, LocaleSetting, RawAppSettings};
    use crate::theme::{hex_to_rgb, hsl_to_hex, rgb_to_hsl};

    #[test]
    fn test_count_words_matches_grapheme_rules() {
        assert_eq!(count_words(""), 0);
        assert_eq!(count_words("   \n\t  "), 0);
        assert_eq!(count_words("你好世界"), 4);
        assert_eq!(count_words("Hello world!"), 11);
        assert_eq!(count_words("你好 world\n第二行"), 10);
        // Combining emoji / grapheme cluster counts as 1
        assert_eq!(count_words("e\u{0301}"), 1);
    }

    #[test]
    fn test_legacy_settings_migration() {
        let json =
            r##"{"themeColor":"#4a6fa5","fontSize":22,"colorMode":"dark","locale":"zh-CN"}"##;
        let raw: RawAppSettings = serde_json::from_str(json).unwrap();
        let s = raw.normalize();
        assert_eq!(s.theme_color, "#4a6fa5");
        assert_eq!(s.editor_font_size, 22.0);
        assert_eq!(s.color_mode, ColorMode::Dark);
        assert_eq!(s.locale, LocaleSetting::ZhCn);
        assert_eq!(s.ui_font_size, 16.0);
        assert_eq!(s.line_height, 1.5);
    }

    #[test]
    fn test_theme_hsl_roundtrip() {
        let (r, g, b) = hex_to_rgb("#5c6b5a").unwrap();
        let (h, s, l) = rgb_to_hsl(r, g, b);
        let round = hsl_to_hex(h, s, l);
        assert_eq!(round, "#5c6b5a");
    }

    #[test]
    fn test_font_stack_helpers() {
        assert_eq!(
            css_font_to_family(r#""Noto Serif SC", "Songti SC", serif"#),
            "Noto Serif SC"
        );
        assert_eq!(
            family_to_css("Inter", "sans-serif"),
            r#""Inter", sans-serif"#
        );
    }

    #[test]
    fn test_i18n_plurals_and_commas() {
        assert_eq!(format_number(0), "0");
        assert_eq!(format_number(999), "999");
        assert_eq!(format_number(1234567), "1,234,567");

        let en = LocaleMessages::new(Locale::En);
        assert_eq!(en.chapters_count(1), "1 chapter");
        assert_eq!(en.chapters_count(3), "3 chapters");
        assert_eq!(en.editor_word_count(1), "1 word");
        assert_eq!(en.editor_word_count(1200), "1,200 words");

        let zh = LocaleMessages::new(Locale::ZhCn);
        assert_eq!(zh.chapters_count(3), "共 3 章");
        assert_eq!(zh.editor_word_count(1200), "1,200 字");
    }
}
