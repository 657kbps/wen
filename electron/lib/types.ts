export interface ChapterMeta {
  id: string
  title: string
  createdAt: string
  updatedAt: string
  wordCount: number
}

export interface BookData {
  id: string
  name: string
  createdAt: string
  updatedAt: string
  chapters: ChapterMeta[]
}

export interface LibraryBook {
  id: string
  name: string
  path: string
  lastOpenedAt: string
}

export interface LibraryData {
  books: LibraryBook[]
}

export type ColorMode = 'light' | 'dark' | 'system'
export type Locale = 'zh-CN' | 'en'
export type LocaleSetting = Locale | 'system'

export interface AppSettings {
  themeColor: string
  colorMode: ColorMode
  locale: LocaleSetting
  uiFont: string
  uiFontSize: number
  editorFont: string
  editorFontSize: number
  lineHeight: number
  paragraphSpacing: number
}

export interface StatsData {
  totalWords: number
  days: Record<string, number>
}

export const DEFAULT_SETTINGS: AppSettings = {
  themeColor: '#5c6b5a',
  colorMode: 'system',
  locale: 'system',
  uiFont: 'system-ui, -apple-system, "Segoe UI", sans-serif',
  uiFontSize: 16,
  editorFont: '"Noto Serif SC", "Source Han Serif SC", "Songti SC", serif',
  editorFontSize: 18,
  lineHeight: 1.5,
  paragraphSpacing: 1.5
}

export const DEFAULT_STATS: StatsData = {
  totalWords: 0,
  days: {}
}

/** Merge stored JSON with defaults; migrate legacy `fontSize` → `editorFontSize`. */
export function normalizeSettings(raw: Partial<AppSettings> & { fontSize?: number }): AppSettings {
  const editorFontSize =
    raw.editorFontSize ?? raw.fontSize ?? DEFAULT_SETTINGS.editorFontSize

  const colorMode =
    raw.colorMode === 'light' || raw.colorMode === 'dark' || raw.colorMode === 'system'
      ? raw.colorMode
      : DEFAULT_SETTINGS.colorMode
  const locale =
    raw.locale === 'system' || raw.locale === 'en' || raw.locale === 'zh-CN'
      ? raw.locale
      : DEFAULT_SETTINGS.locale

  return {
    themeColor: raw.themeColor ?? DEFAULT_SETTINGS.themeColor,
    colorMode,
    locale,
    uiFont: raw.uiFont ?? DEFAULT_SETTINGS.uiFont,
    uiFontSize: raw.uiFontSize ?? DEFAULT_SETTINGS.uiFontSize,
    editorFont: raw.editorFont ?? DEFAULT_SETTINGS.editorFont,
    editorFontSize,
    lineHeight: raw.lineHeight ?? DEFAULT_SETTINGS.lineHeight,
    paragraphSpacing: raw.paragraphSpacing ?? DEFAULT_SETTINGS.paragraphSpacing
  }
}
