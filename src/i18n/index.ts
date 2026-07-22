import type { Locale } from '@/lib/types'
import { en } from './locales/en'
import { zhCN } from './locales/zh-CN'

export type TranslationValues = Record<string, string | number>

type PluralForms = { one: string; other: string }

const messages: Record<Locale, Record<string, unknown>> = {
  'zh-CN': zhCN,
  en
}

function getNested(obj: Record<string, unknown>, path: string): unknown {
  const parts = path.split('.')
  let current: unknown = obj
  for (const part of parts) {
    if (!current || typeof current !== 'object' || !(part in current)) {
      return path
    }
    current = (current as Record<string, unknown>)[part]
  }
  return current
}

function isPluralForms(value: unknown): value is PluralForms {
  return (
    typeof value === 'object' &&
    value !== null &&
    'one' in value &&
    'other' in value &&
    typeof (value as PluralForms).one === 'string' &&
    typeof (value as PluralForms).other === 'string'
  )
}

function resolveTemplate(raw: unknown, values?: TranslationValues): string {
  if (typeof raw === 'string') return raw
  if (isPluralForms(raw)) {
    const count = values?.count
    return count === 1 ? raw.one : raw.other
  }
  return typeof raw === 'string' ? raw : String(raw)
}

function interpolate(template: string, values?: TranslationValues): string {
  if (!values) return template
  return template.replace(/\{(\w+)\}/g, (_, key: string) => String(values[key] ?? `{${key}}`))
}

export function createT(locale: Locale) {
  const dict = messages[locale]
  return (key: string, values?: TranslationValues) =>
    interpolate(resolveTemplate(getNested(dict, key), values), values)
}

export type TFunction = ReturnType<typeof createT>

let runtimeLocale: Locale = 'zh-CN'
let runtimeT = createT(runtimeLocale)

export function setRuntimeLocale(locale: Locale): void {
  runtimeLocale = locale
  runtimeT = createT(locale)
}

export function getRuntimeLocale(): Locale {
  return runtimeLocale
}

export function getRuntimeT(): TFunction {
  return runtimeT
}
