<div align="center">

# 文

English | [简体中文](./README.zh-CN.md) | [繁體中文](./README.zh-TW.md) | [日本語](./README.ja.md) | [Deutsch](./README.de.md) | [Français](./README.fr.md) | [Русский](./README.ru.md)

<img src="./docs/screenshot.png" alt="文 screenshot" width="720" />

A minimalist writing desktop app built with Rust and GPUI. Focus on writing, with no extra clutter.

</div>

## Features

- **Books & chapters** — Manage multiple books and chapters stored locally as Markdown files
- **Auto-save** — Debounced 500ms auto-save while editing; chapter title, body, and book name are flushed automatically on navigation and window close
- **Word count & stats** — Live Unicode grapheme-cluster word count; total saved words, total typed words, and a 53-week writing heatmap
- **Customization** — Theme seed color with dynamic light/dark HSL paper palette, UI/editor font families and sizes, line height, and paragraph spacing; sliders show a reset button after 200ms idle
- **i18n (7 languages)** — Supports Simplified Chinese, Traditional Chinese, English, Japanese, German, French, and Russian; follows system language (falling back to English) or can be chosen manually
- **Fullscreen writing & immersion** — Toggle with `F11` or the header button; header chrome auto-hides after 3s idle and reappears on scroll/mouse move; floating overlay scrollbar fades out after 1s idle; chapter title fades into the header when scrolled out of view; caret position is preserved across fullscreen transitions
- **Typewriter scrolling** — Active line smoothly centers vertically as you type or press Enter; click the chapter title to smoothly scroll back to top
- **IME & CJK typography** — Custom GPU-rendered multi-line soft-wrapped editor with IME preedit underline, paragraph spacing, undo/redo, mouse/keyboard selection, and strict Chinese punctuation kinsoku line-breaking
- **Platform-native window controls** — Native macOS traffic lights, GNOME Libadwaita circular controls on Linux/FreeBSD (respecting `gsettings` `button-layout` and `icon-theme` with embedded GTK4 symbolic fallbacks and `15px` floating window corners), and classic rectangular controls on Windows
- **Local storage compatibility** — Compatible with existing Electron `library.json`, `settings.json`, `stats.json`, `book.json`, and `chapters/*.md` data

## Tech Stack

- [Rust](https://www.rust-lang.org/) (Edition 2024, `rustc 1.100.1+`)
- [GPUI](https://gpui.rs/) `0.3.0` + `gpui_platform 0.3.0` (`wgpu`, Wayland & X11 on Linux)
- `serde` / `serde_json`, `chrono`, `uuid`, `unicode-segmentation`, `dirs`, `anyhow`, `smallvec`

## Development

```bash
# Check formatting
cargo fmt --all -- --check

# Run unit tests
cargo test

# Run in debug mode
cargo run

# Build optimized release binary
cargo build --release
```

> **Note:** On Linux, `pkg-config`, `dbus`, `fontconfig`, `openssl`, `vulkan`, `wayland`, `xcb`, and `xkbcommon` development libraries are required.

## Data Storage

### Book data

Each book lives in the directory you choose when creating it:

```text
<book-dir>/
├── book.json          # Book metadata and chapter list
└── chapters/
    ├── <chapterId>.md # Chapter body (Markdown)
    └── ...
```

### App data

Stored in the platform config directory (`dirs::config_dir()/wen`, with automatic migration from `just-write-it`):

| File | Description |
|------|-------------|
| `library.json` | Book library index (name, path, last opened time) |
| `settings.json` | App settings |
| `stats.json` | Writing statistics (total typed words, daily counts) |

## Project Structure

```text
wen/
├── Cargo.toml
├── src/
│   ├── main.rs            # Entry point, window options, key bindings
│   ├── app.rs             # Root WenApp state, routing, animations, auto-save
│   ├── models.rs          # Data structs & legacy settings migration
│   ├── storage.rs         # Local filesystem persistence & word counting
│   ├── theme.rs           # Dynamic HSL paper palette generator
│   ├── fonts.rs           # System font discovery & font-stack resolution
│   ├── i18n.rs            # 7-language translations & pluralization
│   ├── kinsoku.rs         # Strict Chinese punctuation kinsoku line-breaking
│   ├── assets.rs          # Embedded & system symbolic SVG icons
│   ├── components/        # Reusable UI components & multi-line editor
│   └── pages/             # Home, Chapters, ChapterEditor, BookSettings, AppSettings, Stats
├── build/                 # App icons
└── docs/                  # Screenshots
```

## License

[MIT](./LICENSE)
