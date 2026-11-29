import { createContext, useContext, useEffect, useRef, useState, type ReactNode } from 'react'
import { I18nProvider } from '@/i18n/I18nProvider'
import { api } from '@/lib/api'
import { applySettingsToDom } from '@/lib/applySettings'
import type { AppSettings, Locale } from '@/lib/types'

type SettingsContextValue = {
  settings: AppSettings
  updateSettings: (patch: Partial<AppSettings>) => Promise<AppSettings>
}

const SettingsContext = createContext<SettingsContextValue | null>(null)

export function SettingsProvider({ children }: { children: ReactNode }) {
  const [settings, setSettings] = useState<AppSettings | null>(null)
  const [systemLocale, setSystemLocale] = useState<Locale>('en')
  const settingsRef = useRef<AppSettings | null>(null)
  const updateIdRef = useRef(0)

  const locale: Locale =
    settings === null || settings.locale === 'system' ? systemLocale : settings.locale

  const commitSettings = (next: AppSettings) => {
    settingsRef.current = next
    setSettings(next)
    applySettingsToDom(next)
  }

  useEffect(() => {
    Promise.all([api.settings.get(), api.app.getSystemLocale()]).then(([loaded, system]) => {
      setSystemLocale(system)
      commitSettings(loaded)
    })
  }, [])

  useEffect(() => {
    document.documentElement.lang = locale === 'en' ? 'en' : 'zh-CN'
  }, [locale])

  useEffect(() => {
    if (!settings || settings.colorMode !== 'system') return

    const media = window.matchMedia('(prefers-color-scheme: dark)')
    const onChange = () => applySettingsToDom(settings)
    media.addEventListener('change', onChange)
    return () => media.removeEventListener('change', onChange)
  }, [settings])

  const updateSettings = async (patch: Partial<AppSettings>) => {
    const current = settingsRef.current
    if (!current) return api.settings.set(patch)

    const updateId = ++updateIdRef.current
    commitSettings({ ...current, ...patch })

    const next = await api.settings.set(patch)
    if (updateId === updateIdRef.current) commitSettings(next)
    return next
  }

  if (!settings) return null

  return (
    <SettingsContext.Provider value={{ settings, updateSettings }}>
      <I18nProvider
        locale={locale}
        onLocaleChange={async (locale) => {
          await updateSettings({ locale })
        }}
      >
        {children}
      </I18nProvider>
    </SettingsContext.Provider>
  )
}

export function useSettings(): SettingsContextValue {
  const ctx = useContext(SettingsContext)
  if (!ctx) {
    throw new Error('useSettings must be used within SettingsProvider')
  }
  return ctx
}
