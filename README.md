<div align="center">

# Wen

English | [中文](./README.zh-CN.md)

<img src="./docs/screenshot.png" alt="Wen screenshot" width="720" />

A minimalist writing desktop app built with Rust and GPUI. Focus on writing, with no extra clutter.

</div>

## Features

- **Books & chapters** — Manage multiple books and chapters stored locally as Markdown files
- **Auto-save** — Debounced 500ms auto-save while editing, flushed automatically on navigation and exit
- **Word count & stats** — Live grapheme-cluster word count; total saved words, total typed words, and a 53-week writing heatmap
- **Customization** — Theme seed color with dynamic light/dark paper palette, UI/editor font families and sizes, line height, and paragraph spacing
- **i18n** — Follow system language (falls back to English on non-Chinese locales) or choose Chinese / English manually
- **Fullscreen writing** — Toggle with `F11` or the header button; auto-hiding header chrome and floating overlay scrollbar
- **Typewriter scrolling** — Active line smoothly centers vertically as you type; chapter title fades into the header when scrolled out of view
- **Full IME / CJK support** — Native GPUI text input and multi-line wrapped editor with composition underline and undo/redo history
- **Local storage** — Compatible with existing Electron `library.json`, `settings.json`, `stats.json`, `book.json`, and `chapters/*.md` data

## Tech Stack

- [Rust](https://www.rust-lang.org/) (Edition 2024)
- [GPUI](https://gpui.rs/) 0.2.2 (GPU-accelerated desktop UI framework)
- `serde` / `serde_json`, `chrono`, `uuid`, `unicode-segmentation`, `dirs`

## Development

```bash
# Run unit tests
cargo test

# Run in debug mode
cargo run

# Build optimized release binary
cargo build --release
```

> **Note:** On Linux, `fontconfig`, `freetype2`, `wayland`, `xcb`, `xkbcommon`, and `vulkan` development libraries are required.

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
│   ├── app.rs             # Root WenApp state, routing, animations, timers
│   ├── models.rs          # Data structs & legacy settings migration
│   ├── storage.rs         # Local filesystem persistence & word counting
│   ├── theme.rs           # Dynamic HSL paper palette generator
│   ├── fonts.rs           # System font discovery & CSS font-stack resolution
│   ├── i18n.rs            # zh-CN / en translations & pluralization
│   ├── assets.rs          # Embedded Lucide SVG icons
│   ├── components/        # Reusable UI components & multi-line editor
│   └── pages/             # Home, Chapters, ChapterEditor, BookSettings, AppSettings, Stats
├── build/                 # App icons
└── docs/                  # Screenshots
```

## License

[MIT](./LICENSE)
