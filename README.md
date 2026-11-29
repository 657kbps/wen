<div align="center">

# Wen

[中文](./README.zh-CN.md) | English

<img src="./docs/screenshot.png" alt="Wen screenshot" width="720" />

A minimalist writing desktop app. Focus on writing — nothing else.

</div>

## Features

- **Books & chapters** — Create multiple books, each with multiple chapters saved as Markdown files
- **Auto-save** — Debounced auto-save (500ms) while editing; no manual save needed
- **Word count** — Live count for the current chapter; global totals for words written, input characters, and a writing heatmap for the past year
- **Personalization** — Theme color, UI/editor fonts and sizes, line height, and paragraph spacing are all adjustable
- **Language** — Follow your system language (falls back to English) or pick Chinese/English
- **Fullscreen writing** — Toggle fullscreen with F11 or a button for distraction-free writing
- **Local storage** — Book data lives in a directory you choose; app settings and stats live in the user data directory

## Tech Stack

- [Electron](https://www.electronjs.org/) 43
- [React](https://react.dev/) 19 + [React Router](https://reactrouter.com/) 7
- [TipTap](https://tiptap.dev/) 3 (ProseMirror-based rich text editor)
- [TypeScript](https://www.typescriptlang.org/) 5
- [Vite](https://vite.dev/) 7 + [electron-vite](https://electron-vite.org/) 5
- [Tailwind CSS](https://tailwindcss.com/) 4
- [electron-builder](https://www.electron.build/) 26

## Requirements

- Node.js 18+
- pnpm (recommended)

## Development

```bash
# Install dependencies
pnpm install

# Start development mode
pnpm dev
```

## Build & Package

```bash
# Compile
pnpm build

# Preview the build locally
pnpm preview

# Package (output to release/, x64 and arm64)
pnpm dist:win       # Windows NSIS installer
pnpm dist:mac       # macOS DMG (build on macOS)
pnpm dist:deb       # Debian package
pnpm dist:flatpak   # Flatpak bundle (requires flatpak / flatpak-builder)
pnpm dist:rpm       # RPM package
```

Pushing a `v*` tag (e.g. `v1.0.0`) triggers a GitHub Actions build and GitHub Release. You can also run the **Release** workflow manually from the Actions tab to upload build artifacts only.

Downloads: [GitHub Releases](https://github.com/657kbps/wen/releases)

## Data Storage

### Book data

Each book is a directory chosen by the user when creating it:

```
<book-directory>/
├── book.json          # Book metadata and chapter list
└── chapters/
    ├── <chapter-id>.md  # Chapter content (Markdown)
    └── ...
```

### App data

Stored in the Electron user data directory (`app.getPath('userData')`):

| File | Description |
|------|-------------|
| `library.json` | Library index (name, path, last opened) |
| `settings.json` | App settings |
| `stats.json` | Writing stats (total input characters, daily word counts) |

## Project Structure

```
wen/
├── electron/           # Electron main process
│   ├── main.ts         # App entry
│   ├── preload.ts      # Preload script (IPC bridge)
│   ├── ipc/            # IPC handlers (books, chapters, settings, stats)
│   └── lib/            # Main-process utilities
├── src/                # Renderer process (React)
│   ├── pages/          # Page components
│   ├── components/     # Shared components
│   └── lib/            # Frontend utilities and API wrappers
├── build/              # App icons and assets
└── index.html          # Renderer entry
```

## License

[MIT](./LICENSE)
