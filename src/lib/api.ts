import type {
  AppSettings,
  BookWithMeta,
  ChapterMeta,
  LibraryBook,
  Locale,
  StatsData,
  WriteResult
} from './types'

import { getRuntimeT } from '@/i18n'

function getApi() {
  if (!window.api) {
    throw new Error(getRuntimeT()('errors.apiUnavailable'))
  }
  return window.api
}

export const api = {
  app: {
    getVersion: (): Promise<string> => getApi().app.getVersion(),
    getSystemLocale: (): Promise<Locale> => getApi().app.getSystemLocale(),
    listFonts: (): Promise<string[]> => getApi().app.listFonts()
  },
  window: {
    isFullscreen: (): Promise<boolean> => getApi().window.isFullscreen(),
    toggleFullscreen: (): Promise<boolean> => getApi().window.toggleFullscreen(),
    isMaximized: (): Promise<boolean> => getApi().window.isMaximized(),
    toggleMaximize: (): Promise<boolean> => getApi().window.toggleMaximize(),
    minimize: (): Promise<void> => getApi().window.minimize(),
    close: (): Promise<void> => getApi().window.close(),
    onFullscreenChange: (callback: (isFullscreen: boolean) => void): (() => void) =>
      getApi().window.onFullscreenChange(callback),
    onMaximizeChange: (callback: (isMaximized: boolean) => void): (() => void) =>
      getApi().window.onMaximizeChange(callback)
  },
  books: {
    list: (): Promise<LibraryBook[]> => getApi().books.list(),
    create: (name: string): Promise<LibraryBook | null> => getApi().books.create(name),
    open: (bookId: string): Promise<LibraryBook | null> => getApi().books.open(bookId),
    updateMeta: (bookId: string, name: string): Promise<LibraryBook> =>
      getApi().books.updateMeta(bookId, name),
    setPath: (bookId: string, newPath?: string): Promise<LibraryBook> =>
      getApi().books.setPath(bookId, newPath),
    get: (bookId: string): Promise<BookWithMeta | null> => getApi().books.get(bookId),
    delete: (bookId: string): Promise<{ ok: true }> => getApi().books.delete(bookId)
  },
  chapters: {
    list: (bookId: string): Promise<ChapterMeta[]> => getApi().chapters.list(bookId),
    create: (bookId: string, title: string): Promise<ChapterMeta> =>
      getApi().chapters.create(bookId, title),
    rename: (bookId: string, chapterId: string, title: string): Promise<ChapterMeta> =>
      getApi().chapters.rename(bookId, chapterId, title),
    read: (bookId: string, chapterId: string): Promise<string> =>
      getApi().chapters.read(bookId, chapterId),
    write: (bookId: string, chapterId: string, content: string): Promise<WriteResult> =>
      getApi().chapters.write(bookId, chapterId, content),
    delete: (bookId: string, chapterId: string): Promise<{ ok: true }> =>
      getApi().chapters.delete(bookId, chapterId)
  },
  settings: {
    get: (): Promise<AppSettings> => getApi().settings.get(),
    set: (settings: Partial<AppSettings>): Promise<AppSettings> => getApi().settings.set(settings)
  },
  stats: {
    get: (): Promise<StatsData> => getApi().stats.get()
  }
}
