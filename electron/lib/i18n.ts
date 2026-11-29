import { app } from 'electron'
import type { Locale, LocaleSetting } from './types'

type TranslationValues = Record<string, string | number>

const messages = {
  'zh-CN': {
    common: {
      untitled: '未命名',
      untitledChapter: '未命名章节'
    },
    errors: {
      bookNotFound: '书籍不存在',
      bookDataNotFound: '书籍数据不存在',
      chapterNotFound: '章节不存在',
      targetExists: '目标位置已存在书籍数据'
    },
    native: {
      chooseBookPath: '选择书籍保存位置',
      chooseNewPath: '选择新的保存位置'
    }
  },
  en: {
    common: {
      untitled: 'Untitled',
      untitledChapter: 'Untitled chapter'
    },
    errors: {
      bookNotFound: 'Book not found',
      bookDataNotFound: 'Book data not found',
      chapterNotFound: 'Chapter not found',
      targetExists: 'Book data already exists at the target location'
    },
    native: {
      chooseBookPath: 'Choose where to save the book',
      chooseNewPath: 'Choose a new save location'
    }
  }
} as const

let currentLocale: Locale = 'en'

export function getSystemLocale(): Locale {
  return app.getLocale().toLowerCase().startsWith('zh') ? 'zh-CN' : 'en'
}

export function resolveLocale(setting: LocaleSetting): Locale {
  return setting === 'system' ? getSystemLocale() : setting
}

export function refreshLocale(locale: LocaleSetting): void {
  currentLocale = resolveLocale(locale)
}

export function getLocale(): Locale {
  return currentLocale
}

function getNested(obj: Record<string, unknown>, path: string): string {
  const parts = path.split('.')
  let current: unknown = obj
  for (const part of parts) {
    if (!current || typeof current !== 'object' || !(part in current)) {
      return path
    }
    current = (current as Record<string, unknown>)[part]
  }
  return typeof current === 'string' ? current : path
}

function interpolate(template: string, values?: TranslationValues): string {
  if (!values) return template
  return template.replace(/\{(\w+)\}/g, (_, key: string) => String(values[key] ?? `{${key}}`))
}

export function t(key: string, values?: TranslationValues): string {
  const dict = messages[currentLocale] as unknown as Record<string, unknown>
  return interpolate(getNested(dict, key), values)
}
