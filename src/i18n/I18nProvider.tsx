import { createContext, useContext, useMemo, type ReactNode } from 'react'
import type { Locale } from '@/lib/types'
import { createT, setRuntimeLocale, type TFunction } from './index'

type I18nContextValue = {
  locale: Locale
  t: TFunction
  setLocale: (locale: Locale) => Promise<void>
}

const I18nContext = createContext<I18nContextValue | null>(null)

type Props = {
  locale: Locale
  onLocaleChange: (locale: Locale) => Promise<void>
  children: ReactNode
}

export function I18nProvider({ locale, onLocaleChange, children }: Props) {
  const t = useMemo(() => {
    setRuntimeLocale(locale)
    return createT(locale)
  }, [locale])

  const setLocale = async (next: Locale) => {
    await onLocaleChange(next)
    document.documentElement.lang = next === 'en' ? 'en' : 'zh-CN'
  }

  const value = useMemo(
    () => ({
      locale,
      t,
      setLocale
    }),
    [locale, t]
  )

  return <I18nContext.Provider value={value}>{children}</I18nContext.Provider>
}

export function useI18n(): I18nContextValue {
  const ctx = useContext(I18nContext)
  if (!ctx) {
    throw new Error('useI18n must be used within I18nProvider')
  }
  return ctx
}

export function useT(): TFunction {
  return useI18n().t
}
