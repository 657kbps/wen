use std::path::Path;
use std::rc::Rc;
use std::time::{Duration, Instant};

use gpui::{
    AnyElement, Bounds, Context, Entity, Focusable, PathPromptOptions, Pixels, Platform,
    SharedString, Task, UniformListScrollHandle, Window, actions, div, prelude::*,
};

use crate::components::color_picker::{ColorPicker, ColorPickerEvent};
use crate::components::confirm_dialog::{ConfirmDialogProps, render_confirm_dialog};
use crate::components::overlay_scrollbar::OverlayScrollbarState;
use crate::components::page_shell::{MAX_PAGE_WIDTH, PAGE_PADDING_X};
use crate::components::plain_text_editor::{PlainTextEditor, PlainTextEditorEvent};
use crate::components::select::SelectOption;
use crate::components::sequential_fade_text::SequentialFadeText;
use crate::components::text_input::{TextInput, TextInputEvent};
use crate::components::title_bar::{
    TITLEBAR_HEIGHT, TitlebarButton, render_title_bar, resolve_titlebar_hover,
};
use crate::fonts::{list_system_fonts, resolve_gpui_font_family};
use crate::i18n::{LocaleMessages, resolve_locale};
use crate::models::{AppSettings, ChapterMeta, LibraryBook, Locale, StatsSummary};
use crate::pages::app_settings::{
    EDITOR_FONT_SIZE_SPEC, LINE_HEIGHT_SPEC, PARAGRAPH_SPACING_SPEC, UI_FONT_SIZE_SPEC,
    build_font_options,
};
use crate::pages::chapter_editor::EDITOR_CONTENT_TOP_OFFSET;
use crate::storage;
use crate::theme::{ThemeColors, resolve_color_mode, theme_from_color};

actions!(wen_app, [ToggleFullscreen, DismissOverlay]);

const HEADER_HIDE_DELAY_MS: u64 = 3000;
const HEADER_FADE_MS: f32 = 200.0;
const SAVE_DEBOUNCE_MS: u64 = 500;
const SETTLED_DELAY_MS: u64 = 200;
const SMOOTH_SCROLL_MS: f32 = 260.0;

#[cfg(any(target_os = "linux", target_os = "freebsd"))]
fn window_corner_radii(window: &Window) -> (f32, f32, f32, f32) {
    if window.is_maximized() || window.is_fullscreen() {
        return (0.0, 0.0, 0.0, 0.0);
    }
    if let gpui::Decorations::Client { tiling } = window.window_decorations() {
        const R: f32 = 15.0;
        (
            if tiling.top || tiling.left { 0.0 } else { R },
            if tiling.top || tiling.right { 0.0 } else { R },
            if tiling.bottom || tiling.right {
                0.0
            } else {
                R
            },
            if tiling.bottom || tiling.left { 0.0 } else { R },
        )
    } else {
        (15.0, 15.0, 15.0, 15.0)
    }
}

#[cfg(not(any(target_os = "linux", target_os = "freebsd")))]
fn window_corner_radii(_window: &Window) -> (f32, f32, f32, f32) {
    // DWM and AppKit round native windows themselves.
    (0.0, 0.0, 0.0, 0.0)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Route {
    Home,
    Chapters { book_id: String },
    ChapterEditor { book_id: String, chapter_id: String },
    BookSettings { book_id: String },
    AppSettings,
    Stats,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpenDropdown {
    ColorMode,
    Locale,
    UiFont,
    EditorFont,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderId {
    UiFontSize,
    EditorFontSize,
    LineHeight,
    ParagraphSpacing,
}

pub struct WenApp {
    pub route: Route,
    pub settings: AppSettings,
    pub system_fonts: Vec<String>,
    platform: Rc<dyn Platform>,
    pub scrollbar: OverlayScrollbarState,

    // Home state
    pub books: Vec<LibraryBook>,
    pub home_creating: bool,

    // Chapters state
    pub current_book_name: String,
    pub current_book_saved_name: String,
    pub current_book_path: String,
    pub chapters: Vec<ChapterMeta>,
    pub chapter_creating: bool,
    pub hovered_chapter_id: Option<String>,
    pub pending_delete_chapter: Option<ChapterMeta>,

    // Shared inline create input
    pub inline_create_input: Entity<TextInput>,

    // Editor state
    pub editor_book_id: Option<String>,
    pub editor_chapter_id: Option<String>,
    pub editor_title_text: String,
    editor_saved_title: String,
    pub editor_word_count: u64,
    pub editor_dirty: bool,
    pub editor_title_input: Entity<TextInput>,
    pub editor: Entity<PlainTextEditor>,
    pub header_title_fade: Entity<SequentialFadeText>,
    save_timer: Option<Task<()>>,
    last_editor_content: String,

    // Header chrome auto-hide animation
    chrome_visible: bool,
    chrome_opacity_from: f32,
    chrome_opacity_to: f32,
    chrome_anim_start: Instant,
    chrome_idle_timer: Option<Task<()>>,
    chrome_last_bump: Instant,

    // Smooth scroll animation
    scroll_anim_start: Option<Instant>,
    scroll_anim_from: f32,
    scroll_anim_to: f32,
    scroll_anim_active: bool,

    // Book settings state
    pub book_name_input: Entity<TextInput>,
    pub delete_book_dialog_open: bool,
    pub delete_book_confirm_input: Entity<TextInput>,

    // App settings state
    pub open_dropdown: Option<OpenDropdown>,
    pub dropdown_bounds: [Bounds<Pixels>; 4],
    pub dropdown_scroll_handle: UniformListScrollHandle,
    cached_font_locale: Option<Locale>,
    cached_ui_font_options: Rc<Vec<SelectOption>>,
    cached_editor_font_options: Rc<Vec<SelectOption>>,
    pub color_picker: Entity<ColorPicker>,
    pub active_slider: Option<SliderId>,
    pub hovered_slider: Option<SliderId>,
    pub slider_bounds: [Bounds<Pixels>; 4],
    pub settled_ui_font_size: f32,
    pub settled_editor_font_size: f32,
    pub settled_line_height: f32,
    pub settled_paragraph_spacing: f32,
    settled_timer: Option<Task<()>>,

    // Titlebar hover
    hovered_titlebar_btn: Option<TitlebarButton>,

    // Stats state
    pub stats: StatsSummary,

    // Error alert modal
    pub error_message: Option<String>,
    pending_window_title: Option<String>,
    last_viewport_height: f32,
    last_fullscreen: bool,
    last_editor_vp_size: (i32, i32),
    pending_fs_recenter_until: Option<Instant>,

    _appearance_sub: Option<gpui::Subscription>,
}

impl WenApp {
    pub fn new(window: &mut Window, platform: Rc<dyn Platform>, cx: &mut Context<Self>) -> Self {
        storage::migrate_legacy_user_data();
        let settings = storage::load_settings();
        let system_fonts = list_system_fonts(cx);
        let books = storage::list_books();
        let stats = storage::get_stats_summary();

        let inline_create_input = cx.new(|cx| TextInput::new(cx, ""));
        let editor_title_input = cx.new(|cx| TextInput::new(cx, ""));
        let editor = cx.new(|cx| PlainTextEditor::new(cx, String::new()));
        let header_title_fade = cx.new(|_| SequentialFadeText::new(""));
        let book_name_input = cx.new(|cx| TextInput::new(cx, ""));
        let delete_book_confirm_input = cx.new(|cx| TextInput::new(cx, ""));
        let color_picker = cx.new(|cx| ColorPicker::new(&settings.theme_color, cx));

        // Subscribe to inline create Enter/Cancel
        cx.subscribe(
            &inline_create_input,
            |this, _, event: &TextInputEvent, cx| match event {
                TextInputEvent::Submit(val) => {
                    let trimmed = val.trim().to_string();
                    match this.route.clone() {
                        Route::Home if this.home_creating => {
                            this.home_creating = false;
                            this.prompt_create_book(trimmed, cx);
                        }
                        Route::Chapters { book_id } if this.chapter_creating => {
                            this.chapter_creating = false;
                            this.create_and_open_chapter(&book_id, &trimmed, cx);
                        }
                        _ => {}
                    }
                }
                TextInputEvent::Cancel => {
                    this.home_creating = false;
                    this.chapter_creating = false;
                    cx.notify();
                }
                _ => {}
            },
        )
        .detach();

        // Subscribe to chapter title input
        cx.subscribe(
            &editor_title_input,
            |this, _, event: &TextInputEvent, cx| match event {
                TextInputEvent::Changed(val) => {
                    this.editor_title_text = val.clone();
                    cx.notify();
                }
                TextInputEvent::Focus => {
                    this.start_smooth_scroll(0.0, cx);
                }
                TextInputEvent::Blur | TextInputEvent::Submit(_) => {
                    this.save_editor_title(cx);
                }
                _ => {}
            },
        )
        .detach();

        // Subscribe to editor text changes and typewriter centering
        cx.subscribe(
            &editor,
            |this, _, event: &PlainTextEditorEvent, cx| match event {
                PlainTextEditorEvent::Changed(text) => {
                    this.last_editor_content = text.clone();
                    this.editor_word_count = storage::count_words(text);
                    this.editor_dirty = true;
                    this.schedule_editor_save(cx);
                    cx.notify();
                }
                PlainTextEditorEvent::CenterCaret {
                    caret_y,
                    line_height,
                    smooth,
                } => {
                    let measured = this.scrollbar.viewport_height();
                    let vp_h = if measured > 10.0 {
                        measured
                    } else {
                        this.last_viewport_height
                    };
                    if vp_h > 10.0 {
                        let target = (EDITOR_CONTENT_TOP_OFFSET + *caret_y - vp_h / 2.0
                            + *line_height / 2.0)
                            .max(0.0);
                        if *smooth {
                            this.start_smooth_scroll(target, cx);
                        } else {
                            this.scroll_anim_active = false;
                            this.scrollbar.set_scroll_top(target);
                            cx.notify();
                        }
                    }
                }
            },
        )
        .detach();

        // Subscribe to book name input in BookSettingsPage
        cx.subscribe(
            &book_name_input,
            |this, _, event: &TextInputEvent, cx| match event {
                TextInputEvent::Blur | TextInputEvent::Submit(_) => {
                    if let Route::BookSettings { book_id } = this.route.clone() {
                        this.save_book_name(&book_id, cx);
                    }
                }
                _ => {}
            },
        )
        .detach();

        // Subscribe to delete book confirmation input
        cx.subscribe(
            &delete_book_confirm_input,
            |this, _, event: &TextInputEvent, cx| match event {
                TextInputEvent::Changed(_) => cx.notify(),
                TextInputEvent::Submit(val) => {
                    if let Route::BookSettings { book_id } = this.route.clone()
                        && val == &this.current_book_saved_name
                    {
                        this.confirm_delete_book(&book_id, cx);
                    }
                }
                TextInputEvent::Cancel => {
                    this.delete_book_dialog_open = false;
                    cx.notify();
                }
                _ => {}
            },
        )
        .detach();

        // Subscribe to color picker changes
        cx.subscribe(
            &color_picker,
            |this, _, event: &ColorPickerEvent, cx| match event {
                ColorPickerEvent::Changed(hex) => {
                    let hex = hex.clone();
                    this.update_settings(|s| s.theme_color = hex.clone(), cx);
                }
                ColorPickerEvent::ToggleRequested => {
                    this.open_dropdown = None;
                    cx.notify();
                }
            },
        )
        .detach();

        let appearance_sub = Some(cx.observe_window_appearance(window, |_, _window, cx| {
            cx.notify();
        }));

        let settled_ui = settings.ui_font_size;
        let settled_ed = settings.editor_font_size;
        let settled_lh = settings.line_height;
        let settled_ps = settings.paragraph_spacing;

        let t = LocaleMessages::new(resolve_locale(settings.locale));
        window.set_window_title(t.brand_name());

        Self {
            route: Route::Home,
            settings,
            system_fonts,
            platform,
            scrollbar: OverlayScrollbarState::new(),
            books,
            home_creating: false,
            current_book_name: String::new(),
            current_book_saved_name: String::new(),
            current_book_path: String::new(),
            chapters: Vec::new(),
            chapter_creating: false,
            hovered_chapter_id: None,
            pending_delete_chapter: None,
            inline_create_input,
            editor_book_id: None,
            editor_chapter_id: None,
            editor_title_text: String::new(),
            editor_saved_title: String::new(),
            editor_word_count: 0,
            editor_dirty: false,
            editor_title_input,
            editor,
            header_title_fade,
            save_timer: None,
            last_editor_content: String::new(),
            chrome_visible: true,
            chrome_opacity_from: 1.0,
            chrome_opacity_to: 1.0,
            chrome_anim_start: Instant::now() - Duration::from_secs(1),
            chrome_idle_timer: None,
            chrome_last_bump: Instant::now() - Duration::from_secs(1),
            scroll_anim_start: None,
            scroll_anim_from: 0.0,
            scroll_anim_to: 0.0,
            scroll_anim_active: false,
            book_name_input,
            delete_book_dialog_open: false,
            delete_book_confirm_input,
            open_dropdown: None,
            dropdown_bounds: [Bounds::default(); 4],
            dropdown_scroll_handle: UniformListScrollHandle::new(),
            cached_font_locale: None,
            cached_ui_font_options: Rc::new(Vec::new()),
            cached_editor_font_options: Rc::new(Vec::new()),
            color_picker,
            active_slider: None,
            hovered_slider: None,
            slider_bounds: [Bounds::default(); 4],
            settled_ui_font_size: settled_ui,
            settled_editor_font_size: settled_ed,
            settled_line_height: settled_lh,
            settled_paragraph_spacing: settled_ps,
            settled_timer: None,
            hovered_titlebar_btn: None,
            stats,
            error_message: None,
            pending_window_title: None,
            last_viewport_height: 572.0,
            last_fullscreen: window.is_fullscreen(),
            last_editor_vp_size: {
                let sz = window.viewport_size();
                (
                    (f32::from(sz.width) * 10.0).round() as i32,
                    (f32::from(sz.height) * 10.0).round() as i32,
                )
            },
            pending_fs_recenter_until: None,
            _appearance_sub: appearance_sub,
        }
    }

    pub fn scrollbar_mut(&mut self) -> &mut OverlayScrollbarState {
        &mut self.scrollbar
    }

    pub fn render_scrollbar_rail(
        &mut self,
        theme: ThemeColors,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<AnyElement> {
        let is_editor = matches!(self.route, Route::ChapterEditor { .. });
        self.scrollbar.render_rail(
            theme,
            window,
            cx,
            WenApp::scrollbar_mut,
            move |this, _window, cx| {
                if is_editor {
                    this.bump_header_chrome(cx);
                }
            },
        )
    }

    pub fn theme(&self, window: &Window) -> ThemeColors {
        let mode = resolve_color_mode(self.settings.color_mode, window.appearance());
        theme_from_color(&self.settings.theme_color, mode)
    }

    pub fn messages(&self) -> LocaleMessages {
        LocaleMessages::new(resolve_locale(self.settings.locale))
    }

    pub fn ui_font(&self) -> SharedString {
        resolve_gpui_font_family(&self.settings.ui_font, false, &self.system_fonts)
    }

    pub fn editor_font(&self) -> SharedString {
        resolve_gpui_font_family(&self.settings.editor_font, true, &self.system_fonts)
    }

    pub fn cached_font_options(&mut self) -> (Rc<Vec<SelectOption>>, Rc<Vec<SelectOption>>) {
        let t = self.messages();
        if self.cached_font_locale != Some(t.locale) {
            let ui = build_font_options(
                &self.system_fonts,
                &self.settings.ui_font,
                "sans-serif",
                t.app_settings_follow_system(),
            );
            let ed = build_font_options(
                &self.system_fonts,
                &self.settings.editor_font,
                "serif",
                t.app_settings_follow_system(),
            );
            self.cached_ui_font_options = Rc::new(ui);
            self.cached_editor_font_options = Rc::new(ed);
            self.cached_font_locale = Some(t.locale);
        }
        (
            self.cached_ui_font_options.clone(),
            self.cached_editor_font_options.clone(),
        )
    }

    pub fn update_settings(
        &mut self,
        mutate: impl FnOnce(&mut AppSettings),
        cx: &mut Context<Self>,
    ) {
        mutate(&mut self.settings);
        let _ = storage::save_settings(&self.settings);
        self.schedule_settled_sync(cx);
        cx.notify();
    }

    fn schedule_settled_sync(&mut self, cx: &mut Context<Self>) {
        self.settled_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(SETTLED_DELAY_MS))
                .await;
            let _ = this.update(cx, |this, cx| {
                this.settled_ui_font_size = this.settings.ui_font_size;
                this.settled_editor_font_size = this.settings.editor_font_size;
                this.settled_line_height = this.settings.line_height;
                this.settled_paragraph_spacing = this.settings.paragraph_spacing;
                cx.notify();
            });
        }));
    }

    pub fn navigate(&mut self, next: Route, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.route, Route::ChapterEditor { .. }) {
            self.save_editor_title(cx);
            self.flush_editor_save();
            self.chrome_idle_timer = None;
            self.chrome_visible = true;
            self.chrome_opacity_from = 1.0;
            self.chrome_opacity_to = 1.0;
        }

        self.home_creating = false;
        self.chapter_creating = false;
        self.hovered_chapter_id = None;
        self.pending_delete_chapter = None;
        self.delete_book_dialog_open = false;
        self.close_overlays(cx);
        self.scroll_anim_active = false;
        self.scrollbar.set_initial_scroll_top(0.0);

        let locale = self.messages().locale;
        let t = self.messages();

        match &next {
            Route::Home => {
                self.books = storage::list_books();
                window.set_window_title(t.brand_name());
            }
            Route::Chapters { book_id } => {
                if let Some(book) = storage::get_book(book_id) {
                    self.current_book_name = book.name.clone();
                    self.current_book_saved_name = book.name;
                    self.current_book_path = book.path;
                    self.chapters = book.book.chapters;
                } else {
                    self.books = storage::list_books();
                    self.route = Route::Home;
                    window.set_window_title(t.brand_name());
                    cx.notify();
                    return;
                }
                window.set_window_title(t.brand_name());
            }
            Route::ChapterEditor {
                book_id,
                chapter_id,
            } => {
                let Some(book) = storage::get_book(book_id) else {
                    self.books = storage::list_books();
                    self.route = Route::Home;
                    cx.notify();
                    return;
                };
                let Some(chapter) = book.book.chapters.iter().find(|c| c.id == *chapter_id) else {
                    self.current_book_name = book.name;
                    self.chapters = book.book.chapters;
                    self.route = Route::Chapters {
                        book_id: book_id.clone(),
                    };
                    cx.notify();
                    return;
                };
                let content =
                    storage::read_chapter(book_id, chapter_id, locale).unwrap_or_default();
                self.editor_book_id = Some(book_id.clone());
                self.editor_chapter_id = Some(chapter_id.clone());
                self.editor_title_text = chapter.title.clone();
                self.editor_saved_title = chapter.title.clone();
                self.editor_word_count = storage::count_words(&content);
                self.last_editor_content = content.clone();
                self.editor_dirty = false;

                self.editor_title_input.update(cx, |inp, cx| {
                    inp.set_value(&chapter.title, cx);
                });

                // Compute layout once and warm the editor cache so frame 1 paints
                // already centered with zero redundant HarfBuzz shaping.
                let vp_size = window.viewport_size();
                let is_fs = window.is_fullscreen();
                let titlebar_h = if is_fs { 0.0 } else { TITLEBAR_HEIGHT };
                let wrap_w = (f32::from(vp_size.width).min(MAX_PAGE_WIDTH) - PAGE_PADDING_X * 2.0)
                    .max(200.0);
                let vp_h = (f32::from(vp_size.height) - titlebar_h - 48.0 - 64.0).max(160.0);
                let editor_font = self.editor_font();
                let theme_now = theme_from_color(
                    &self.settings.theme_color,
                    resolve_color_mode(self.settings.color_mode, window.appearance()),
                );
                let (caret_y, lh) = self.editor.update(cx, |ed, cx| {
                    ed.apply_style(
                        editor_font,
                        self.settings.editor_font_size,
                        self.settings.line_height,
                        self.settings.paragraph_spacing,
                        vp_h,
                        theme_now.text_primary,
                        theme_now.selection_bg(),
                    );
                    ed.reset_content(content, None, cx);
                    ed.focus_end(window, cx);
                    ed.ensure_layout(gpui::px(wrap_w), window)
                });
                let initial_scroll =
                    (EDITOR_CONTENT_TOP_OFFSET + caret_y - vp_h / 2.0 + lh / 2.0).max(0.0);
                let title_visible_bottom = (128.0 + 36.0 - initial_scroll).max(0.0);
                let initial_title_out = (title_visible_bottom / 36.0).clamp(0.0, 1.0) < 0.1;
                let initial_header_label = if initial_title_out {
                    let trimmed = chapter.title.trim();
                    if trimmed.is_empty() {
                        t.common_untitled_chapter().to_string()
                    } else {
                        trimmed.to_string()
                    }
                } else {
                    t.common_back().to_string()
                };

                self.scrollbar.set_initial_scroll_top(initial_scroll);
                self.last_fullscreen = is_fs;
                self.last_editor_vp_size = (
                    (f32::from(vp_size.width) * 10.0).round() as i32,
                    (f32::from(vp_size.height) * 10.0).round() as i32,
                );
                self.pending_fs_recenter_until = None;
                self.header_title_fade.update(cx, |fade, _| {
                    fade.reset(initial_header_label);
                });
                window.set_window_title(&format!("{} — {}", chapter.title, t.brand_name()));
                self.bump_header_chrome(cx);
            }
            Route::BookSettings { book_id } => {
                if let Some(book) = storage::get_book(book_id) {
                    self.current_book_name = book.name.clone();
                    self.current_book_saved_name = book.name.clone();
                    self.current_book_path = book.path;
                    self.book_name_input.update(cx, |inp, cx| {
                        inp.set_value(&book.name, cx);
                    });
                } else {
                    self.books = storage::list_books();
                    self.route = Route::Home;
                    cx.notify();
                    return;
                }
            }
            Route::AppSettings => {
                self.color_picker.update(cx, |p, cx| {
                    p.sync_hex(&self.settings.theme_color, cx);
                });
            }
            Route::Stats => {
                self.stats = storage::get_stats_summary();
            }
        }

        self.route = next;
        cx.notify();
    }

    pub fn open_book(&mut self, book_id: &str, window: &mut Window, cx: &mut Context<Self>) {
        storage::open_book(book_id);
        self.navigate(
            Route::Chapters {
                book_id: book_id.to_string(),
            },
            window,
            cx,
        );
    }

    pub fn start_home_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let placeholder = self.messages().home_book_name_placeholder().to_string();
        self.home_creating = true;
        self.inline_create_input.update(cx, |inp, cx| {
            inp.set_placeholder(placeholder, cx);
            inp.set_value("", cx);
            inp.focus(window, cx);
        });
        cx.notify();
    }

    pub fn prompt_create_book(&mut self, name: String, cx: &mut Context<Self>) {
        let t = self.messages();
        let prompt = t.native_choose_book_path().to_string();
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        let locale = t.locale;
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(book_path) = paths.into_iter().next() else {
                return;
            };
            let book_name = if name.trim().is_empty() {
                LocaleMessages::new(locale).common_untitled().to_string()
            } else {
                name
            };
            let _ = this.update(cx, |this, cx| {
                match storage::create_book(&book_name, &book_path, locale) {
                    Ok(entry) => {
                        this.books = storage::list_books();
                        this.current_book_name = entry.name.clone();
                        this.current_book_saved_name = entry.name;
                        this.current_book_path = entry.path;
                        this.chapters.clear();
                        this.route = Route::Chapters { book_id: entry.id };
                    }
                    Err(err) => {
                        this.error_message = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn start_chapter_create(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let placeholder = self.messages().chapters_title_placeholder().to_string();
        self.chapter_creating = true;
        self.inline_create_input.update(cx, |inp, cx| {
            inp.set_placeholder(placeholder, cx);
            inp.set_value("", cx);
            inp.focus(window, cx);
        });
        cx.notify();
    }

    pub fn create_and_open_chapter(&mut self, book_id: &str, title: &str, cx: &mut Context<Self>) {
        let locale = self.messages().locale;
        let final_title = if title.trim().is_empty() {
            self.messages().common_untitled().to_string()
        } else {
            title.trim().to_string()
        };
        match storage::create_chapter(book_id, &final_title, locale) {
            Ok(chapter) => {
                self.editor_book_id = Some(book_id.to_string());
                self.editor_chapter_id = Some(chapter.id.clone());
                self.editor_title_text = chapter.title.clone();
                self.editor_saved_title = chapter.title.clone();
                self.editor_word_count = 0;
                self.last_editor_content.clear();
                self.editor_dirty = false;
                self.editor_title_input.update(cx, |inp, cx| {
                    inp.set_value(&chapter.title, cx);
                });
                self.editor.update(cx, |ed, cx| {
                    ed.reset_content(String::new(), None, cx);
                });
                self.header_title_fade.update(cx, |fade, _| fade.reset(""));
                self.route = Route::ChapterEditor {
                    book_id: book_id.to_string(),
                    chapter_id: chapter.id,
                };
                self.bump_header_chrome(cx);
            }
            Err(err) => {
                self.error_message = Some(err.to_string());
            }
        }
        cx.notify();
    }

    pub fn confirm_delete_chapter(
        &mut self,
        book_id: &str,
        chapter_id: &str,
        cx: &mut Context<Self>,
    ) {
        let locale = self.messages().locale;
        if let Err(err) = storage::delete_chapter(book_id, chapter_id, locale) {
            self.error_message = Some(err.to_string());
        } else {
            self.chapters.retain(|c| c.id != chapter_id);
        }
        self.pending_delete_chapter = None;
        cx.notify();
    }

    pub fn save_book_name(&mut self, book_id: &str, cx: &mut Context<Self>) {
        let t = self.messages();
        let raw = self.book_name_input.read(cx).value().trim().to_string();
        let final_name = if raw.is_empty() {
            t.common_untitled().to_string()
        } else {
            raw
        };
        if let Ok(updated) = storage::update_book_meta(book_id, &final_name, t.locale) {
            self.current_book_name = updated.name.clone();
            self.current_book_saved_name = updated.name.clone();
            self.book_name_input.update(cx, |inp, cx| {
                inp.set_value(&updated.name, cx);
            });
            cx.notify();
        }
    }

    pub fn prompt_change_book_path(&mut self, book_id: &str, cx: &mut Context<Self>) {
        let t = self.messages();
        let prompt = t.native_choose_new_path().to_string();
        let rx = cx.prompt_for_paths(PathPromptOptions {
            files: false,
            directories: true,
            multiple: false,
            prompt: Some(prompt.into()),
        });
        let book_id = book_id.to_string();
        let locale = t.locale;
        cx.spawn(async move |this, cx| {
            let Ok(Ok(Some(paths))) = rx.await else {
                return;
            };
            let Some(new_path) = paths.into_iter().next() else {
                return;
            };
            let _ = this.update(cx, |this, cx| {
                match storage::set_book_path(&book_id, Path::new(&new_path), locale) {
                    Ok(updated) => {
                        this.current_book_path = updated.path;
                    }
                    Err(err) => {
                        this.error_message = Some(err.to_string());
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn open_delete_book_dialog(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.delete_book_dialog_open = true;
        self.delete_book_confirm_input.update(cx, |inp, cx| {
            inp.set_value("", cx);
            inp.set_placeholder(&self.current_book_saved_name, cx);
            inp.focus(window, cx);
        });
        cx.notify();
    }

    pub fn confirm_delete_book(&mut self, book_id: &str, cx: &mut Context<Self>) {
        let locale = self.messages().locale;
        match storage::delete_book(book_id, locale) {
            Ok(()) => {
                self.delete_book_dialog_open = false;
                self.books = storage::list_books();
                self.route = Route::Home;
            }
            Err(err) => {
                self.delete_book_dialog_open = false;
                self.error_message = Some(err.to_string());
            }
        }
        cx.notify();
    }

    pub fn save_editor_title(&mut self, cx: &mut Context<Self>) {
        let (Some(book_id), Some(chapter_id)) =
            (self.editor_book_id.clone(), self.editor_chapter_id.clone())
        else {
            return;
        };
        let t = self.messages();
        let raw = self.editor_title_input.read(cx).value().trim().to_string();
        let final_title = if raw.is_empty() {
            t.common_untitled_chapter().to_string()
        } else {
            raw
        };
        if final_title != self.editor_title_text {
            self.editor_title_text = final_title.clone();
            self.editor_title_input.update(cx, |inp, cx| {
                inp.set_value(&final_title, cx);
            });
        }
        if final_title == self.editor_saved_title {
            return;
        }
        let _ = storage::rename_chapter(&book_id, &chapter_id, &final_title, t.locale);
        self.editor_saved_title = final_title.clone();
        self.pending_window_title = Some(format!("{final_title} — {}", t.brand_name()));
        cx.notify();
    }

    fn schedule_editor_save(&mut self, cx: &mut Context<Self>) {
        self.save_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(SAVE_DEBOUNCE_MS))
                .await;
            let _ = this.update(cx, |this, _cx| {
                this.flush_editor_save();
            });
        }));
    }

    pub fn flush_editor_save(&mut self) {
        self.save_timer = None;
        if !self.editor_dirty {
            return;
        }
        let (Some(book_id), Some(chapter_id)) =
            (self.editor_book_id.clone(), self.editor_chapter_id.clone())
        else {
            return;
        };
        let locale = self.messages().locale;
        let _ = storage::write_chapter(&book_id, &chapter_id, &self.last_editor_content, locale);
        self.editor_dirty = false;
    }

    pub fn bump_header_chrome(&mut self, cx: &mut Context<Self>) {
        let now = Instant::now();
        if !self.chrome_visible {
            let current = self.chrome_opacity();
            self.chrome_visible = true;
            self.chrome_opacity_from = current;
            self.chrome_opacity_to = 1.0;
            self.chrome_anim_start = now;
            self.chrome_last_bump = now;
            cx.notify();
        } else if now.duration_since(self.chrome_last_bump) < Duration::from_millis(200) {
            return;
        } else {
            self.chrome_last_bump = now;
        }
        self.chrome_idle_timer = Some(cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(Duration::from_millis(HEADER_HIDE_DELAY_MS))
                .await;
            let _ = this.update(cx, |this, cx| {
                if matches!(this.route, Route::ChapterEditor { .. }) {
                    let current = this.chrome_opacity();
                    this.chrome_visible = false;
                    this.chrome_opacity_from = current;
                    this.chrome_opacity_to = 0.0;
                    this.chrome_anim_start = Instant::now();
                    if this.last_fullscreen {
                        this.platform.hide_cursor_until_mouse_moves();
                    }
                    cx.notify();
                }
            });
        }));
    }

    pub fn chrome_opacity(&self) -> f32 {
        let elapsed = self.chrome_anim_start.elapsed().as_secs_f32() * 1000.0;
        let t = (elapsed / HEADER_FADE_MS).clamp(0.0, 1.0);
        let eased = t * t * (3.0 - 2.0 * t);
        self.chrome_opacity_from + (self.chrome_opacity_to - self.chrome_opacity_from) * eased
    }

    pub fn is_chrome_animating(&self) -> bool {
        self.chrome_anim_start.elapsed().as_secs_f32() * 1000.0 < HEADER_FADE_MS
    }

    pub fn start_smooth_scroll(&mut self, target_top: f32, cx: &mut Context<Self>) {
        let current = self.scrollbar.scroll_top();
        let clamped_target = target_top.clamp(0.0, self.scrollbar.max_scroll().max(target_top));
        if (clamped_target - current).abs() < 1.0 {
            return;
        }
        self.scroll_anim_from = current;
        self.scroll_anim_to = clamped_target;
        self.scroll_anim_start = Some(Instant::now());
        self.scroll_anim_active = true;
        cx.notify();
    }

    fn tick_smooth_scroll(&mut self, window: &mut Window) {
        if !self.scroll_anim_active {
            return;
        }
        let Some(start) = self.scroll_anim_start else {
            self.scroll_anim_active = false;
            return;
        };
        let elapsed = start.elapsed().as_secs_f32() * 1000.0;
        let t = (elapsed / SMOOTH_SCROLL_MS).clamp(0.0, 1.0);
        // Smooth cubic ease-out
        let eased = 1.0 - (1.0 - t).powi(3);
        let next = self.scroll_anim_from + (self.scroll_anim_to - self.scroll_anim_from) * eased;
        self.scrollbar.set_scroll_top(next);
        if t >= 1.0 {
            self.scroll_anim_active = false;
        } else {
            window.request_animation_frame();
        }
    }

    pub fn toggle_dropdown(&mut self, dd: OpenDropdown, cx: &mut Context<Self>) {
        self.color_picker.update(cx, |p, cx| p.close(cx));
        let opening = self.open_dropdown != Some(dd);
        self.open_dropdown = if opening { Some(dd) } else { None };
        if opening {
            self.dropdown_scroll_handle = UniformListScrollHandle::new();
        }
        cx.notify();
    }

    pub fn close_overlays(&mut self, cx: &mut Context<Self>) {
        let mut changed = false;
        if self.open_dropdown.take().is_some() {
            changed = true;
        }
        self.color_picker.update(cx, |p, cx| {
            if p.open {
                p.close(cx);
                changed = true;
            }
        });
        if changed {
            cx.notify();
        }
    }

    pub fn start_slider_drag(&mut self, id: SliderId, mouse_x: Pixels, cx: &mut Context<Self>) {
        self.active_slider = Some(id);
        self.update_slider_drag(mouse_x, cx);
    }

    pub fn set_slider_hover(&mut self, id: SliderId, hovered: bool, cx: &mut Context<Self>) {
        if hovered {
            self.hovered_slider = Some(id);
            cx.notify();
        } else if self.hovered_slider == Some(id) {
            self.hovered_slider = None;
            cx.notify();
        }
    }

    pub fn update_slider_drag(&mut self, mouse_x: Pixels, cx: &mut Context<Self>) {
        let Some(id) = self.active_slider else {
            return;
        };
        match id {
            SliderId::UiFontSize => {
                let val = UI_FONT_SIZE_SPEC.value_from_mouse_x(mouse_x, self.slider_bounds[0]);
                if (self.settings.ui_font_size - val).abs() > 0.001 {
                    self.update_settings(|s| s.ui_font_size = val, cx);
                }
            }
            SliderId::EditorFontSize => {
                let val = EDITOR_FONT_SIZE_SPEC.value_from_mouse_x(mouse_x, self.slider_bounds[1]);
                if (self.settings.editor_font_size - val).abs() > 0.001 {
                    self.update_settings(|s| s.editor_font_size = val, cx);
                }
            }
            SliderId::LineHeight => {
                let val = LINE_HEIGHT_SPEC.value_from_mouse_x(mouse_x, self.slider_bounds[2]);
                if (self.settings.line_height - val).abs() > 0.001 {
                    self.update_settings(|s| s.line_height = val, cx);
                }
            }
            SliderId::ParagraphSpacing => {
                let val = PARAGRAPH_SPACING_SPEC.value_from_mouse_x(mouse_x, self.slider_bounds[3]);
                if (self.settings.paragraph_spacing - val).abs() > 0.001 {
                    self.update_settings(|s| s.paragraph_spacing = val, cx);
                }
            }
        }
    }

    fn on_toggle_fullscreen(
        &mut self,
        _: &ToggleFullscreen,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if matches!(self.route, Route::ChapterEditor { .. }) {
            window.toggle_fullscreen();
            cx.notify();
        }
    }

    fn on_dismiss_overlay(
        &mut self,
        _: &DismissOverlay,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.error_message.take().is_some() {
            cx.notify();
        } else if self.pending_delete_chapter.take().is_some() {
            cx.notify();
        } else if self.delete_book_dialog_open {
            self.delete_book_dialog_open = false;
            cx.notify();
        } else if self.open_dropdown.is_some() || self.color_picker.read(cx).open {
            self.close_overlays(cx);
        } else if window.is_fullscreen() {
            window.toggle_fullscreen();
            cx.notify();
        }
    }
}

impl Render for WenApp {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        if let Some(title) = self.pending_window_title.take() {
            window.set_window_title(&title);
        }
        let is_fullscreen = window.is_fullscreen();
        let vp_size = window.viewport_size();
        let vp_key = (
            (f32::from(vp_size.width) * 10.0).round() as i32,
            (f32::from(vp_size.height) * 10.0).round() as i32,
        );
        let titlebar_h = if is_fullscreen { 0.0 } else { TITLEBAR_HEIGHT };
        let vp = f32::from(vp_size.height) - titlebar_h - 48.0 - 64.0;
        if vp > 100.0 {
            self.last_viewport_height = vp;
        }
        let fs_changed = is_fullscreen != self.last_fullscreen;
        if fs_changed {
            self.last_fullscreen = is_fullscreen;
            self.pending_fs_recenter_until = Some(Instant::now() + Duration::from_millis(500));
        }
        let pending_active = match self.pending_fs_recenter_until {
            Some(until) if Instant::now() < until => true,
            Some(_) => {
                self.pending_fs_recenter_until = None;
                false
            }
            None => false,
        };
        if matches!(self.route, Route::ChapterEditor { .. })
            && (fs_changed || (pending_active && vp_key != self.last_editor_vp_size))
        {
            let editor_focused = self.editor.read(cx).focus_handle(cx).is_focused(window);
            if editor_focused {
                let wrap_w = (f32::from(vp_size.width).min(MAX_PAGE_WIDTH) - PAGE_PADDING_X * 2.0)
                    .max(200.0);
                let vp_h = vp.max(160.0);
                let editor_font = self.editor_font();
                let theme_now = self.theme(window);
                let (caret_y, lh) = self.editor.update(cx, |ed, _| {
                    ed.apply_style(
                        editor_font,
                        self.settings.editor_font_size,
                        self.settings.line_height,
                        self.settings.paragraph_spacing,
                        vp_h,
                        theme_now.text_primary,
                        theme_now.selection_bg(),
                    );
                    ed.ensure_layout(gpui::px(wrap_w), window)
                });
                let target = (EDITOR_CONTENT_TOP_OFFSET + caret_y - vp_h / 2.0 + lh / 2.0).max(0.0);
                self.scroll_anim_active = false;
                self.scrollbar.set_initial_scroll_top(target);
            }
        }
        self.last_editor_vp_size = vp_key;
        self.tick_smooth_scroll(window);
        let theme = self.theme(window);
        let ui_font = self.ui_font();
        let ui_font_size = self.settings.ui_font_size;
        let t = self.messages();

        let radii @ (tl, tr, br, bl) = window_corner_radii(window);

        let title_bar = render_title_bar(
            theme,
            self.hovered_titlebar_btn,
            tr,
            window,
            cx,
            |this, btn, hovered, cx| {
                let next = resolve_titlebar_hover(this.hovered_titlebar_btn, btn, hovered);
                if this.hovered_titlebar_btn != next {
                    this.hovered_titlebar_btn = next;
                    cx.notify();
                }
            },
            |this, _window, cx| match this.route.clone() {
                Route::ChapterEditor { .. } => {
                    this.save_editor_title(cx);
                    this.flush_editor_save();
                }
                Route::BookSettings { book_id } => {
                    this.save_book_name(&book_id, cx);
                }
                _ => {}
            },
        );

        let page_content: AnyElement = match self.route.clone() {
            Route::Home => crate::pages::home::render_home(self, window, cx).into_any_element(),
            Route::Chapters { book_id } => {
                crate::pages::chapters::render_chapters(self, &book_id, window, cx)
                    .into_any_element()
            }
            Route::ChapterEditor {
                book_id,
                chapter_id,
            } => crate::pages::chapter_editor::render_chapter_editor(
                self,
                &book_id,
                &chapter_id,
                window,
                cx,
            )
            .into_any_element(),
            Route::BookSettings { book_id } => {
                crate::pages::book_settings::render_book_settings(self, &book_id, window, cx)
                    .into_any_element()
            }
            Route::AppSettings => {
                crate::pages::app_settings::render_app_settings(self, window, cx).into_any_element()
            }
            Route::Stats => crate::pages::stats::render_stats(self, window, cx).into_any_element(),
        };

        let mut root = div()
            .id("wen-root")
            .relative()
            .flex()
            .flex_col()
            .size_full()
            .bg(theme.paper_from)
            .rounded_tl(gpui::px(tl))
            .rounded_tr(gpui::px(tr))
            .rounded_br(gpui::px(br))
            .rounded_bl(gpui::px(bl))
            .overflow_hidden()
            .font_family(ui_font.clone())
            .text_size(gpui::px(ui_font_size))
            .text_color(theme.text_primary)
            .on_action(cx.listener(Self::on_toggle_fullscreen))
            .on_action(cx.listener(Self::on_dismiss_overlay))
            .child(
                div()
                    .id("titlebar-slot")
                    .flex_shrink_0()
                    .w_full()
                    .children(title_bar),
            )
            .child(
                div()
                    .id("wen-page-container")
                    .flex_1()
                    .min_h_0()
                    .w_full()
                    .child(page_content),
            );

        if let Some(pending) = self.pending_delete_chapter.clone()
            && let Route::Chapters { book_id } = self.route.clone()
        {
            root = root.child(render_confirm_dialog(
                ConfirmDialogProps {
                    title: t.chapters_delete_title().into(),
                    description: Some(t.chapters_delete_confirm(&pending.title).into()),
                    confirm_label: t.common_delete().into(),
                    cancel_label: t.common_cancel().into(),
                    require_text: None,
                    require_text_label: None,
                    require_text_input: None,
                    danger: true,
                    busy: false,
                    wide: false,
                    alert_only: false,
                    backdrop_radii: radii,
                },
                theme,
                ui_font.clone(),
                ui_font_size,
                cx,
                move |this, cx| {
                    this.confirm_delete_chapter(&book_id, &pending.id, cx);
                },
                |this, cx| {
                    this.pending_delete_chapter = None;
                    cx.notify();
                },
            ));
        }

        if self.delete_book_dialog_open
            && let Route::BookSettings { book_id } = self.route.clone()
        {
            let confirm_input = self.delete_book_confirm_input.clone();
            let saved_name = self.current_book_saved_name.clone();
            root = root.child(render_confirm_dialog(
                ConfirmDialogProps {
                    title: t.book_settings_delete_title().into(),
                    description: Some(t.book_settings_delete_description().into()),
                    confirm_label: t.common_delete().into(),
                    cancel_label: t.common_cancel().into(),
                    require_text: Some(saved_name),
                    require_text_label: Some(t.book_settings_confirm_delete_label().into()),
                    require_text_input: Some(confirm_input),
                    danger: true,
                    busy: false,
                    wide: true,
                    alert_only: false,
                    backdrop_radii: radii,
                },
                theme,
                ui_font.clone(),
                ui_font_size,
                cx,
                move |this, cx| {
                    this.confirm_delete_book(&book_id, cx);
                },
                |this, cx| {
                    this.delete_book_dialog_open = false;
                    cx.notify();
                },
            ));
        }

        if let Some(err) = self.error_message.clone() {
            root = root.child(render_confirm_dialog(
                ConfirmDialogProps {
                    title: t.brand_name().into(),
                    description: Some(err.into()),
                    confirm_label: t.common_confirm().into(),
                    cancel_label: t.common_cancel().into(),
                    require_text: None,
                    require_text_label: None,
                    require_text_input: None,
                    danger: false,
                    busy: false,
                    wide: false,
                    alert_only: true,
                    backdrop_radii: radii,
                },
                theme,
                ui_font,
                ui_font_size,
                cx,
                |this, cx| {
                    this.error_message = None;
                    cx.notify();
                },
                |this, cx| {
                    this.error_message = None;
                    cx.notify();
                },
            ));
        }

        root
    }
}
