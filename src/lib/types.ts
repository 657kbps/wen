export interface ChapterMeta {
  id: string
  title: string
  createdAt: string
  updatedAt: string
  wordCount: number
}

export interface LibraryBook {
  id: string
  name: string
  path: string
  lastOpenedAt: string
}

export interface BookData {
  id: string
  name: string
  createdAt: string
  updatedAt: string
  chapters: ChapterMeta[]
}

export interface BookWithMeta extends LibraryBook {
  book: BookData
}

export type ColorMode = 'light' | 'dark' | 'system'
export type ResolvedColorMode = 'light' | 'dark'
export type Locale = 'zh-CN' | 'en'

export interface AppSettings {
  themeColor: string
  colorMode: ColorMode
  locale: Locale
  uiFont: string
  uiFontSize: number
  editorFont: string
  editorFontSize: number
  lineHeight: number
  paragraphSpacing: number
}

export interface StatsData {
  savedWords: number
  totalWords: number
  days: Record<string, number>
}

export interface WriteResult {
  wordCount: number
  delta: number
}
