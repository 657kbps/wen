use crate::models::{Locale, LocaleSetting};

pub fn detect_locale_from_tag(tag: &str) -> Locale {
    let lower = tag.trim().to_lowercase().replace('_', "-");
    if lower.starts_with("zh") {
        if lower.contains("tw")
            || lower.contains("hk")
            || lower.contains("mo")
            || lower.contains("hant")
        {
            Locale::ZhTw
        } else {
            Locale::ZhCn
        }
    } else if lower.starts_with("ja") {
        Locale::Ja
    } else if lower.starts_with("de") {
        Locale::De
    } else if lower.starts_with("fr") {
        Locale::Fr
    } else if lower.starts_with("ru") {
        Locale::Ru
    } else {
        Locale::En
    }
}

pub fn get_system_locale() -> Locale {
    #[cfg(target_os = "windows")]
    if let Some(tag) = windows_system_locale() {
        return detect_locale_from_tag(&tag);
    }
    #[cfg(target_os = "macos")]
    if let Some(tag) = macos_system_locale() {
        return detect_locale_from_tag(&tag);
    }
    for var in ["LC_ALL", "LC_MESSAGES", "LANG"] {
        if let Ok(val) = std::env::var(var)
            && !val.trim().is_empty()
        {
            return detect_locale_from_tag(&val);
        }
    }
    Locale::En
}

#[cfg(target_os = "windows")]
fn windows_system_locale() -> Option<String> {
    use std::ffi::OsString;
    use std::os::windows::ffi::OsStringExt;

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetUserDefaultUILanguage() -> u16;
        fn GetUserDefaultLocaleName(locale_name: *mut u16, cch_locale_name: i32) -> i32;
        fn LCIDToLocaleName(locale: u32, name: *mut u16, cch_name: i32, flags: u32) -> i32;
    }

    const LOCALE_NAME_MAX_LENGTH: usize = 85;

    fn from_wide_null_terminated(buf: &[u16], len: i32) -> Option<String> {
        if len <= 1 {
            return None;
        }
        let len = (len as usize - 1).min(buf.len());
        OsString::from_wide(&buf[..len]).into_string().ok()
    }

    let mut buf = [0u16; LOCALE_NAME_MAX_LENGTH];
    let langid = unsafe { GetUserDefaultUILanguage() };
    if langid != 0 {
        let len = unsafe { LCIDToLocaleName(langid as u32, buf.as_mut_ptr(), buf.len() as i32, 0) };
        if let Some(tag) = from_wide_null_terminated(&buf, len) {
            return Some(tag);
        }
    }

    buf.fill(0);
    let len = unsafe { GetUserDefaultLocaleName(buf.as_mut_ptr(), buf.len() as i32) };
    from_wide_null_terminated(&buf, len)
}

#[cfg(target_os = "macos")]
fn macos_system_locale() -> Option<String> {
    use std::ffi::{CStr, c_char, c_void};

    #[link(name = "CoreFoundation", kind = "framework")]
    unsafe extern "C" {
        fn CFLocaleCopyPreferredLanguages() -> *const c_void;
        fn CFLocaleCopyCurrent() -> *const c_void;
        fn CFLocaleGetIdentifier(locale: *const c_void) -> *const c_void;
        fn CFArrayGetCount(array: *const c_void) -> isize;
        fn CFArrayGetValueAtIndex(array: *const c_void, index: isize) -> *const c_void;
        fn CFStringGetCString(
            string: *const c_void,
            buffer: *mut c_char,
            buffer_size: isize,
            encoding: u32,
        ) -> bool;
        fn CFRelease(cf: *const c_void);
    }

    const CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;

    unsafe fn cstring_from_cfstring(string: *const c_void) -> Option<String> {
        if string.is_null() {
            return None;
        }
        let mut buf = [0 as c_char; 128];
        let ok = unsafe {
            CFStringGetCString(
                string,
                buf.as_mut_ptr(),
                buf.len() as isize,
                CF_STRING_ENCODING_UTF8,
            )
        };
        if !ok {
            return None;
        }
        Some(
            unsafe { CStr::from_ptr(buf.as_ptr()) }
                .to_string_lossy()
                .into_owned(),
        )
    }

    let languages = unsafe { CFLocaleCopyPreferredLanguages() };
    if !languages.is_null() {
        let count = unsafe { CFArrayGetCount(languages) };
        let first = if count > 0 {
            let value = unsafe { CFArrayGetValueAtIndex(languages, 0) };
            unsafe { cstring_from_cfstring(value) }
        } else {
            None
        };
        unsafe { CFRelease(languages) };
        if first.is_some() {
            return first;
        }
    }

    let locale = unsafe { CFLocaleCopyCurrent() };
    if locale.is_null() {
        return None;
    }
    let identifier = unsafe { CFLocaleGetIdentifier(locale) };
    let tag = unsafe { cstring_from_cfstring(identifier) };
    unsafe { CFRelease(locale) };
    tag
}

pub fn resolve_locale(setting: LocaleSetting) -> Locale {
    match setting {
        LocaleSetting::System => get_system_locale(),
        LocaleSetting::ZhCn => Locale::ZhCn,
        LocaleSetting::ZhTw => Locale::ZhTw,
        LocaleSetting::En => Locale::En,
        LocaleSetting::Ja => Locale::Ja,
        LocaleSetting::De => Locale::De,
        LocaleSetting::Fr => Locale::Fr,
        LocaleSetting::Ru => Locale::Ru,
    }
}

pub fn format_with_commas(n: u64) -> String {
    let s = n.to_string();
    let bytes = s.as_bytes();
    let mut out = String::with_capacity(s.len() + s.len() / 3);
    for (i, b) in bytes.iter().enumerate() {
        if i > 0 && (bytes.len() - i).is_multiple_of(3) {
            out.push(',');
        }
        out.push(*b as char);
    }
    out
}

fn ru_plural<'a>(n: u64, one: &'a str, few: &'a str, many: &'a str) -> &'a str {
    let mod10 = n % 10;
    let mod100 = n % 100;
    if mod10 == 1 && mod100 != 11 {
        one
    } else if (2..=4).contains(&mod10) && !(12..=14).contains(&mod100) {
        few
    } else {
        many
    }
}

#[derive(Debug, Clone, Copy)]
pub struct LocaleMessages {
    pub locale: Locale,
}

impl LocaleMessages {
    pub fn new(locale: Locale) -> Self {
        Self { locale }
    }

    pub fn brand_name(self) -> &'static str {
        "文"
    }

    pub fn common_create(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "新建",
            Locale::ZhTw => "新增",
            Locale::En => "Create",
            Locale::Ja => "新規",
            Locale::De => "Erstellen",
            Locale::Fr => "Créer",
            Locale::Ru => "Создать",
        }
    }

    pub fn common_delete(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "删除",
            Locale::ZhTw => "刪除",
            Locale::En => "Delete",
            Locale::Ja => "削除",
            Locale::De => "Löschen",
            Locale::Fr => "Supprimer",
            Locale::Ru => "Удалить",
        }
    }

    pub fn common_cancel(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "取消",
            Locale::ZhTw => "取消",
            Locale::En => "Cancel",
            Locale::Ja => "キャンセル",
            Locale::De => "Abbrechen",
            Locale::Fr => "Annuler",
            Locale::Ru => "Отмена",
        }
    }

    pub fn common_confirm(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "确定",
            Locale::ZhTw => "確定",
            Locale::En => "OK",
            Locale::Ja => "OK",
            Locale::De => "OK",
            Locale::Fr => "OK",
            Locale::Ru => "ОК",
        }
    }

    pub fn common_back(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "返回",
            Locale::ZhTw => "返回",
            Locale::En => "Back",
            Locale::Ja => "戻る",
            Locale::De => "Zurück",
            Locale::Fr => "Retour",
            Locale::Ru => "Назад",
        }
    }

    pub fn common_settings(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "设置",
            Locale::ZhTw => "設定",
            Locale::En => "Settings",
            Locale::Ja => "設定",
            Locale::De => "Einstellungen",
            Locale::Fr => "Paramètres",
            Locale::Ru => "Настройки",
        }
    }

    pub fn common_stats(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "统计",
            Locale::ZhTw => "統計",
            Locale::En => "Stats",
            Locale::Ja => "統計",
            Locale::De => "Statistik",
            Locale::Fr => "Statistiques",
            Locale::Ru => "Статистика",
        }
    }

    pub fn common_untitled(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "未命名",
            Locale::ZhTw => "未命名",
            Locale::En => "Untitled",
            Locale::Ja => "無題",
            Locale::De => "Ohne Titel",
            Locale::Fr => "Sans titre",
            Locale::Ru => "Без названия",
        }
    }

    pub fn common_untitled_chapter(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "未命名章节",
            Locale::ZhTw => "未命名章節",
            Locale::En => "Untitled chapter",
            Locale::Ja => "無題の章",
            Locale::De => "Kapitel ohne Titel",
            Locale::Fr => "Chapitre sans titre",
            Locale::Ru => "Глава без названия",
        }
    }

    pub fn home_new_book_empty(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "+ 新建书籍",
            Locale::ZhTw => "+ 新增書籍",
            Locale::En => "+ New book",
            Locale::Ja => "+ 新しい本",
            Locale::De => "+ Neues Buch",
            Locale::Fr => "+ Nouveau livre",
            Locale::Ru => "+ Новая книга",
        }
    }

    pub fn home_book_name_placeholder(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "书籍名称",
            Locale::ZhTw => "書籍名稱",
            Locale::En => "Book name",
            Locale::Ja => "本のタイトル",
            Locale::De => "Buchtitel",
            Locale::Fr => "Titre du livre",
            Locale::Ru => "Название книги",
        }
    }

    pub fn chapters_count(self, count: usize) -> String {
        match self.locale {
            Locale::ZhCn => format!("共 {count} 章"),
            Locale::ZhTw => format!("共 {count} 章"),
            Locale::En => {
                if count == 1 {
                    format!("{count} chapter")
                } else {
                    format!("{count} chapters")
                }
            }
            Locale::Ja => format!("全 {count} 章"),
            Locale::De => {
                if count == 1 {
                    format!("{count} Kapitel")
                } else {
                    format!("{count} Kapitel")
                }
            }
            Locale::Fr => {
                if count <= 1 {
                    format!("{count} chapitre")
                } else {
                    format!("{count} chapitres")
                }
            }
            Locale::Ru => {
                let word = ru_plural(count as u64, "глава", "главы", "глав");
                format!("{count} {word}")
            }
        }
    }

    pub fn chapters_new_chapter_empty(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "+ 新建章节",
            Locale::ZhTw => "+ 新增章節",
            Locale::En => "+ New chapter",
            Locale::Ja => "+ 新しい章",
            Locale::De => "+ Neues Kapitel",
            Locale::Fr => "+ Nouveau chapitre",
            Locale::Ru => "+ Новая глава",
        }
    }

    pub fn chapters_title_placeholder(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "章节标题",
            Locale::ZhTw => "章節標題",
            Locale::En => "Chapter title",
            Locale::Ja => "章のタイトル",
            Locale::De => "Kapiteltitel",
            Locale::Fr => "Titre du chapitre",
            Locale::Ru => "Название главы",
        }
    }

    pub fn chapters_delete_title(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "删除章节",
            Locale::ZhTw => "刪除章節",
            Locale::En => "Delete chapter",
            Locale::Ja => "章を削除",
            Locale::De => "Kapitel löschen",
            Locale::Fr => "Supprimer le chapitre",
            Locale::Ru => "Удалить главу",
        }
    }

    pub fn chapters_delete_confirm(self, title: &str) -> String {
        match self.locale {
            Locale::ZhCn => format!("确定删除「{title}」？此操作不可恢复。"),
            Locale::ZhTw => format!("確定刪除「{title}」？此操作無法復原。"),
            Locale::En => format!("Delete “{title}”? This cannot be undone."),
            Locale::Ja => format!("「{title}」を削除しますか？この操作は取り消せません。"),
            Locale::De => {
                format!("„{title}“ wirklich löschen? Dies kann nicht rückgängig gemacht werden.")
            }
            Locale::Fr => format!("Supprimer « {title} » ? Cette action est irréversible."),
            Locale::Ru => format!("Удалить «{title}»? Это действие нельзя отменить."),
        }
    }

    pub fn book_settings_title(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "书籍设置",
            Locale::ZhTw => "書籍設定",
            Locale::En => "Book settings",
            Locale::Ja => "本の設定",
            Locale::De => "Bucheinstellungen",
            Locale::Fr => "Paramètres du livre",
            Locale::Ru => "Настройки книги",
        }
    }

    pub fn book_settings_name(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "名称",
            Locale::ZhTw => "名稱",
            Locale::En => "Name",
            Locale::Ja => "タイトル",
            Locale::De => "Titel",
            Locale::Fr => "Titre",
            Locale::Ru => "Название",
        }
    }

    pub fn book_settings_save_path(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "保存路径",
            Locale::ZhTw => "儲存路徑",
            Locale::En => "Save path",
            Locale::Ja => "保存先",
            Locale::De => "Speicherort",
            Locale::Fr => "Emplacement",
            Locale::Ru => "Путь сохранения",
        }
    }

    pub fn book_settings_change_path(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "修改",
            Locale::ZhTw => "變更",
            Locale::En => "Change",
            Locale::Ja => "変更",
            Locale::De => "Ändern",
            Locale::Fr => "Modifier",
            Locale::Ru => "Изменить",
        }
    }

    pub fn book_settings_delete_book(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "删除书籍",
            Locale::ZhTw => "刪除書籍",
            Locale::En => "Delete book",
            Locale::Ja => "本を削除",
            Locale::De => "Buch löschen",
            Locale::Fr => "Supprimer le livre",
            Locale::Ru => "Удалить книгу",
        }
    }

    pub fn book_settings_delete_title(self) -> &'static str {
        self.book_settings_delete_book()
    }

    pub fn book_settings_delete_description(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "删除后书籍及其全部章节将从本地移除，且不可恢复。",
            Locale::ZhTw => "刪除後書籍及其全部章節將從本機移除，且無法復原。",
            Locale::En => {
                "The book and all its chapters will be removed from this device. This cannot be undone."
            }
            Locale::Ja => {
                "この本とすべての章がデバイスから削除されます。この操作は取り消せません。"
            }
            Locale::De => {
                "Das Buch und alle Kapitel werden von diesem Gerät entfernt. Dies kann nicht rückgängig gemacht werden."
            }
            Locale::Fr => {
                "Le livre et tous ses chapitres seront supprimés de cet appareil. Cette action est irréversible."
            }
            Locale::Ru => {
                "Книга и все её главы будут удалены с этого устройства. Это действие нельзя отменить."
            }
        }
    }

    pub fn book_settings_confirm_delete_label(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "请输入书籍名称以确认删除：",
            Locale::ZhTw => "請輸入書籍名稱以確認刪除：",
            Locale::En => "Type the book name to confirm deletion:",
            Locale::Ja => "削除を確認するため、本のタイトルを入力してください：",
            Locale::De => "Buchtitel zur Bestätigung eingeben:",
            Locale::Fr => "Saisissez le titre du livre pour confirmer la suppression :",
            Locale::Ru => "Введите название книги для подтверждения удаления:",
        }
    }

    pub fn editor_word_count(self, count: u64) -> String {
        let formatted = format_with_commas(count);
        match self.locale {
            Locale::ZhCn | Locale::ZhTw => format!("{formatted} 字"),
            Locale::En => {
                if count == 1 {
                    format!("{formatted} word")
                } else {
                    format!("{formatted} words")
                }
            }
            Locale::Ja => format!("{formatted} 文字"),
            Locale::De => {
                if count == 1 {
                    format!("{formatted} Wort")
                } else {
                    format!("{formatted} Wörter")
                }
            }
            Locale::Fr => {
                if count <= 1 {
                    format!("{formatted} mot")
                } else {
                    format!("{formatted} mots")
                }
            }
            Locale::Ru => {
                let word = ru_plural(count, "слово", "слова", "слов");
                format!("{formatted} {word}")
            }
        }
    }

    pub fn editor_fullscreen(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "全屏",
            Locale::ZhTw => "全螢幕",
            Locale::En => "Fullscreen",
            Locale::Ja => "全画面",
            Locale::De => "Vollbild",
            Locale::Fr => "Plein écran",
            Locale::Ru => "На весь экран",
        }
    }

    pub fn editor_exit_fullscreen(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "退出全屏",
            Locale::ZhTw => "結束全螢幕",
            Locale::En => "Exit fullscreen",
            Locale::Ja => "全画面を終了",
            Locale::De => "Vollbild beenden",
            Locale::Fr => "Quitter le plein écran",
            Locale::Ru => "Выйти из полноэкранного режима",
        }
    }

    pub fn editor_title_placeholder(self) -> &'static str {
        self.chapters_title_placeholder()
    }

    pub fn stats_title(self) -> &'static str {
        self.common_stats()
    }

    pub fn stats_saved_words(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "已保存总字数",
            Locale::ZhTw => "已儲存總字數",
            Locale::En => "Total saved words",
            Locale::Ja => "保存済み総文字数",
            Locale::De => "Gespeicherte Wörter",
            Locale::Fr => "Mots enregistrés",
            Locale::Ru => "Всего сохранено слов",
        }
    }

    pub fn stats_input_words(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "输入总字数",
            Locale::ZhTw => "輸入總字數",
            Locale::En => "Total typed words",
            Locale::Ja => "累計入力文字数",
            Locale::De => "Geschriebene Wörter",
            Locale::Fr => "Mots saisis",
            Locale::Ru => "Всего введено слов",
        }
    }

    pub fn stats_last_year(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "近一年",
            Locale::ZhTw => "近一年",
            Locale::En => "Last year",
            Locale::Ja => "過去1年",
            Locale::De => "Letztes Jahr",
            Locale::Fr => "Dernière année",
            Locale::Ru => "За последний год",
        }
    }

    pub fn app_settings_title(self) -> &'static str {
        self.common_settings()
    }

    pub fn app_settings_appearance(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "外观",
            Locale::ZhTw => "外觀",
            Locale::En => "Appearance",
            Locale::Ja => "外観",
            Locale::De => "Erscheinungsbild",
            Locale::Fr => "Apparence",
            Locale::Ru => "Оформление",
        }
    }

    pub fn app_settings_color_mode_light(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "浅色",
            Locale::ZhTw => "淺色",
            Locale::En => "Light",
            Locale::Ja => "ライト",
            Locale::De => "Hell",
            Locale::Fr => "Clair",
            Locale::Ru => "Светлая",
        }
    }

    pub fn app_settings_color_mode_dark(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "深色",
            Locale::ZhTw => "深色",
            Locale::En => "Dark",
            Locale::Ja => "ダーク",
            Locale::De => "Dunkel",
            Locale::Fr => "Sombre",
            Locale::Ru => "Тёмная",
        }
    }

    pub fn app_settings_follow_system(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "跟随系统",
            Locale::ZhTw => "跟隨系統",
            Locale::En => "Follow system",
            Locale::Ja => "システムに従う",
            Locale::De => "Systemstandard",
            Locale::Fr => "Suivre le système",
            Locale::Ru => "Как в системе",
        }
    }

    pub fn app_settings_language(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "语言",
            Locale::ZhTw => "語言",
            Locale::En => "Language",
            Locale::Ja => "言語",
            Locale::De => "Sprache",
            Locale::Fr => "Langue",
            Locale::Ru => "Язык",
        }
    }

    pub fn app_settings_theme_color(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "主题颜色",
            Locale::ZhTw => "主題顏色",
            Locale::En => "Theme color",
            Locale::Ja => "テーマカラー",
            Locale::De => "Akzentfarbe",
            Locale::Fr => "Couleur du thème",
            Locale::Ru => "Цвет темы",
        }
    }

    pub fn app_settings_ui_font(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "界面字体",
            Locale::ZhTw => "介面字型",
            Locale::En => "UI font",
            Locale::Ja => "UI フォント",
            Locale::De => "UI-Schriftart",
            Locale::Fr => "Police de l'interface",
            Locale::Ru => "Шрифт интерфейса",
        }
    }

    pub fn app_settings_ui_font_size(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "界面字号",
            Locale::ZhTw => "介面字級",
            Locale::En => "UI font size",
            Locale::Ja => "UI フォントサイズ",
            Locale::De => "UI-Schriftgröße",
            Locale::Fr => "Taille de police de l'interface",
            Locale::Ru => "Размер шрифта интерфейса",
        }
    }

    pub fn app_settings_editor_font(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "编辑字体",
            Locale::ZhTw => "編輯字型",
            Locale::En => "Editor font",
            Locale::Ja => "エディタフォント",
            Locale::De => "Editor-Schriftart",
            Locale::Fr => "Police de l'éditeur",
            Locale::Ru => "Шрифт редактора",
        }
    }

    pub fn app_settings_editor_font_size(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "编辑字号",
            Locale::ZhTw => "編輯字級",
            Locale::En => "Editor font size",
            Locale::Ja => "エディタフォントサイズ",
            Locale::De => "Editor-Schriftgröße",
            Locale::Fr => "Taille de police de l'éditeur",
            Locale::Ru => "Размер шрифта редактора",
        }
    }

    pub fn app_settings_line_height(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "行距",
            Locale::ZhTw => "行距",
            Locale::En => "Line height",
            Locale::Ja => "行間",
            Locale::De => "Zeilenhöhe",
            Locale::Fr => "Interligne",
            Locale::Ru => "Межстрочный интервал",
        }
    }

    pub fn app_settings_paragraph_spacing(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "段距",
            Locale::ZhTw => "段距",
            Locale::En => "Paragraph spacing",
            Locale::Ja => "段落間隔",
            Locale::De => "Absatzabstand",
            Locale::Fr => "Espacement des paragraphes",
            Locale::Ru => "Отступ между абзацами",
        }
    }

    pub fn heatmap_day_tooltip(self, date: &str, count: u64) -> String {
        let formatted = format_with_commas(count);
        match self.locale {
            Locale::ZhCn | Locale::ZhTw => format!("{date}：{formatted} 字"),
            Locale::En => {
                if count == 1 {
                    format!("{date}: {formatted} word")
                } else {
                    format!("{date}: {formatted} words")
                }
            }
            Locale::Ja => format!("{date}：{formatted} 文字"),
            Locale::De => {
                if count == 1 {
                    format!("{date}: {formatted} Wort")
                } else {
                    format!("{date}: {formatted} Wörter")
                }
            }
            Locale::Fr => {
                if count <= 1 {
                    format!("{date} : {formatted} mot")
                } else {
                    format!("{date} : {formatted} mots")
                }
            }
            Locale::Ru => {
                let word = ru_plural(count, "слово", "слова", "слов");
                format!("{date}: {formatted} {word}")
            }
        }
    }

    pub fn err_book_not_found(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "书籍不存在",
            Locale::ZhTw => "書籍不存在",
            Locale::En => "Book not found",
            Locale::Ja => "本が見つかりません",
            Locale::De => "Buch nicht gefunden",
            Locale::Fr => "Livre introuvable",
            Locale::Ru => "Книга не найдена",
        }
    }

    pub fn err_book_data_not_found(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "书籍数据不存在",
            Locale::ZhTw => "書籍資料不存在",
            Locale::En => "Book data not found",
            Locale::Ja => "本のデータが見つかりません",
            Locale::De => "Buchdaten nicht gefunden",
            Locale::Fr => "Données du livre introuvables",
            Locale::Ru => "Данные книги не найдены",
        }
    }

    pub fn err_chapter_not_found(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "章节不存在",
            Locale::ZhTw => "章節不存在",
            Locale::En => "Chapter not found",
            Locale::Ja => "章が見つかりません",
            Locale::De => "Kapitel nicht gefunden",
            Locale::Fr => "Chapitre introuvable",
            Locale::Ru => "Глава не найдена",
        }
    }

    pub fn err_target_exists(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "目标位置已存在书籍数据",
            Locale::ZhTw => "目標位置已存在書籍資料",
            Locale::En => "Book data already exists at the target location",
            Locale::Ja => "指定した場所にはすでに本のデータが存在します",
            Locale::De => "Am Zielort sind bereits Buchdaten vorhanden",
            Locale::Fr => "Des données de livre existent déjà à cet emplacement",
            Locale::Ru => "В указанном месте уже есть данные книги",
        }
    }

    pub fn native_choose_book_path(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "选择书籍保存位置",
            Locale::ZhTw => "選擇書籍儲存位置",
            Locale::En => "Choose where to save the book",
            Locale::Ja => "本の保存先を選択",
            Locale::De => "Speicherort für das Buch wählen",
            Locale::Fr => "Choisir l'emplacement du livre",
            Locale::Ru => "Выберите место сохранения книги",
        }
    }

    pub fn native_choose_new_path(self) -> &'static str {
        match self.locale {
            Locale::ZhCn => "选择新的保存位置",
            Locale::ZhTw => "選擇新的儲存位置",
            Locale::En => "Choose a new save location",
            Locale::Ja => "新しい保存先を選択",
            Locale::De => "Neuen Speicherort wählen",
            Locale::Fr => "Choisir un nouvel emplacement",
            Locale::Ru => "Выберите новое место сохранения",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::models::RawAppSettings;

    #[test]
    fn test_detect_locale_from_tag() {
        assert_eq!(detect_locale_from_tag("zh_CN.UTF-8"), Locale::ZhCn);
        assert_eq!(detect_locale_from_tag("zh-Hans"), Locale::ZhCn);
        assert_eq!(detect_locale_from_tag("zh_TW.UTF-8"), Locale::ZhTw);
        assert_eq!(detect_locale_from_tag("zh_HK.UTF-8"), Locale::ZhTw);
        assert_eq!(detect_locale_from_tag("zh-Hant-TW"), Locale::ZhTw);
        assert_eq!(detect_locale_from_tag("ja_JP.UTF-8"), Locale::Ja);
        assert_eq!(detect_locale_from_tag("de_DE.UTF-8"), Locale::De);
        assert_eq!(detect_locale_from_tag("fr_FR.UTF-8"), Locale::Fr);
        assert_eq!(detect_locale_from_tag("ru_RU.UTF-8"), Locale::Ru);
        assert_eq!(detect_locale_from_tag("en_US.UTF-8"), Locale::En);
        assert_eq!(detect_locale_from_tag("C"), Locale::En);
    }

    #[test]
    fn test_new_locales_plurals_and_strings() {
        let zh_tw = LocaleMessages::new(Locale::ZhTw);
        assert_eq!(zh_tw.common_settings(), "設定");
        assert_eq!(zh_tw.editor_word_count(1200), "1,200 字");

        let ja = LocaleMessages::new(Locale::Ja);
        assert_eq!(ja.common_settings(), "設定");
        assert_eq!(ja.chapters_count(5), "全 5 章");
        assert_eq!(ja.editor_word_count(1200), "1,200 文字");

        let de = LocaleMessages::new(Locale::De);
        assert_eq!(de.common_settings(), "Einstellungen");
        assert_eq!(de.editor_word_count(1), "1 Wort");
        assert_eq!(de.editor_word_count(2), "2 Wörter");

        let fr = LocaleMessages::new(Locale::Fr);
        assert_eq!(fr.common_settings(), "Paramètres");
        assert_eq!(fr.chapters_count(0), "0 chapitre");
        assert_eq!(fr.chapters_count(2), "2 chapitres");
        assert_eq!(fr.editor_word_count(1), "1 mot");
        assert_eq!(fr.editor_word_count(1200), "1,200 mots");

        let ru = LocaleMessages::new(Locale::Ru);
        assert_eq!(ru.common_settings(), "Настройки");
        assert_eq!(ru.chapters_count(1), "1 глава");
        assert_eq!(ru.chapters_count(2), "2 главы");
        assert_eq!(ru.chapters_count(5), "5 глав");
        assert_eq!(ru.chapters_count(11), "11 глав");
        assert_eq!(ru.chapters_count(21), "21 глава");
        assert_eq!(ru.editor_word_count(1), "1 слово");
        assert_eq!(ru.editor_word_count(3), "3 слова");
        assert_eq!(ru.editor_word_count(5), "5 слов");
        assert_eq!(ru.editor_word_count(14), "14 слов");
        assert_eq!(ru.editor_word_count(21), "21 слово");

        for locale in [
            Locale::ZhCn,
            Locale::ZhTw,
            Locale::En,
            Locale::Ja,
            Locale::De,
            Locale::Fr,
            Locale::Ru,
        ] {
            assert_eq!(LocaleMessages::new(locale).brand_name(), "文");
        }
    }

    #[test]
    fn test_settings_locale_normalization() {
        for (raw_code, expected) in [
            ("zh-CN", LocaleSetting::ZhCn),
            ("zh-TW", LocaleSetting::ZhTw),
            ("en", LocaleSetting::En),
            ("ja", LocaleSetting::Ja),
            ("de", LocaleSetting::De),
            ("fr", LocaleSetting::Fr),
            ("ru", LocaleSetting::Ru),
            ("system", LocaleSetting::System),
        ] {
            let json = format!(r#"{{"locale":"{raw_code}"}}"#);
            let raw: RawAppSettings = serde_json::from_str(&json).unwrap();
            assert_eq!(raw.normalize().locale, expected);
        }
    }
}
