import type { AppSettings } from './types'

export interface Api {
  app: {
    getVersion: () => Promise<string>
    getSystemLocale: () => Promise<import('./types').Locale>
    listFonts: () => Promise<string[]>
  }
  window: {
    isFullscreen: () => Promise<boolean>
    toggleFullscreen: () => Promise<boolean>
    isMaximized: () => Promise<boolean>
    toggleMaximize: () => Promise<boolean>
    minimize: () => Promise<void>
    close: () => Promise<void>
    onFullscreenChange: (callback: (isFullscreen: boolean) => void) => () => void
    onMaximizeChange: (callback: (isMaximized: boolean) => void) => () => void
  }
  books: {
    list: () => Promise<import('./types').LibraryBook[]>
    create: (name: string) => Promise<import('./types').LibraryBook | null>
    open: (bookId: string) => Promise<import('./types').LibraryBook | null>
    updateMeta: (bookId: string, name: string) => Promise<import('./types').LibraryBook>
    setPath: (bookId: string, newPath?: string) => Promise<import('./types').LibraryBook>
    get: (bookId: string) => Promise<import('./types').BookWithMeta | null>
    delete: (bookId: string) => Promise<{ ok: true }>
  }
  chapters: {
    list: (bookId: string) => Promise<import('./types').ChapterMeta[]>
    create: (bookId: string, title: string) => Promise<import('./types').ChapterMeta>
    rename: (bookId: string, chapterId: string, title: string) => Promise<import('./types').ChapterMeta>
    read: (bookId: string, chapterId: string) => Promise<string>
    write: (bookId: string, chapterId: string, content: string) => Promise<import('./types').WriteResult>
    delete: (bookId: string, chapterId: string) => Promise<{ ok: true }>
  }
  settings: {
    get: () => Promise<AppSettings>
    set: (settings: Partial<AppSettings>) => Promise<AppSettings>
  }
  stats: {
    get: () => Promise<import('./types').StatsData>
  }
}

declare global {
  interface Window {
    api: Api
  }
}

export {}
