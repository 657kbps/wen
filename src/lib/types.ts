import { DEFAULT_EDITOR_FONT, DEFAULT_UI_FONT } from './fonts'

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

export const DEFAULT_SETTINGS: AppSettings = {
  themeColor: '#5c6b5a',
  colorMode: 'system',
  locale: 'system',
  uiFont: DEFAULT_UI_FONT,
  uiFontSize: 16,
  editorFont: DEFAULT_EDITOR_FONT,
  editorFontSize: 18,
  lineHeight: 1.5,
  paragraphSpacing: 1.5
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
