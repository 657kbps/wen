import { useEffect, useMemo, useState } from 'react'
import { LuRotateCcw } from 'react-icons/lu'
import { PageShell } from '@/components/PageShell'
import { Select } from '@/components/Select'
import { Slider } from '@/components/Slider'
import { useI18n, useT } from '@/i18n/I18nProvider'
import { api } from '@/lib/api'
import {
  cssFontToFamily,
  DEFAULT_EDITOR_FONT,
  DEFAULT_UI_FONT,
  familyToCss
} from '@/lib/fonts'
import { useSettings } from '@/lib/SettingsProvider'
import type { AppSettings, ColorMode, Locale } from '@/lib/types'

function buildFontOptions(
  families: string[],
  currentCss: string,
  fallback: 'sans-serif' | 'serif'
) {
  const currentFamily = cssFontToFamily(currentCss)
  const names = families.includes(currentFamily)
    ? families
    : currentFamily
      ? [currentFamily, ...families]
      : families

  return names.map((name) => ({
    label: name,
    value: familyToCss(name, fallback)
  }))
}

const COLOR_MODE_OPTIONS: { value: ColorMode; labelKey: string }[] = [
  { value: 'light', labelKey: 'appSettings.colorModeLight' },
  { value: 'dark', labelKey: 'appSettings.colorModeDark' },
  { value: 'system', labelKey: 'appSettings.colorModeSystem' }
]

const LOCALE_OPTIONS: { value: Locale; label: string }[] = [
  { value: 'zh-CN', label: '中文' },
  { value: 'en', label: 'English' }
]

export function AppSettingsPage() {
  const t = useT()
  const { setLocale } = useI18n()
  const { settings, updateSettings } = useSettings()
  const [fontFamilies, setFontFamilies] = useState<string[]>([])

  useEffect(() => {
    api.app.listFonts().then(setFontFamilies)
  }, [])

  const update = async (patch: Partial<AppSettings>) => {
    await updateSettings(patch)
  }

  const colorModeOptions = useMemo(
    () =>
      COLOR_MODE_OPTIONS.map((option) => ({
        value: option.value,
        label: t(option.labelKey)
      })),
    [t]
  )

  const uiFontOptions = useMemo(
    () => buildFontOptions(fontFamilies, settings.uiFont, 'sans-serif'),
    [fontFamilies, settings.uiFont]
  )
  const editorFontOptions = useMemo(
    () => buildFontOptions(fontFamilies, settings.editorFont, 'serif'),
    [fontFamilies, settings.editorFont]
  )

  return (
    <PageShell title={t('appSettings.title')} backTo="/">
      <div>
        <div className="setting-row">
          <label htmlFor="colorMode">{t('appSettings.appearance')}</label>
          <Select
            id="colorMode"
            value={settings.colorMode}
            options={colorModeOptions}
            onChange={(colorMode) => update({ colorMode: colorMode as ColorMode })}
          />
        </div>

        <div className="setting-row">
          <label htmlFor="locale">{t('appSettings.language')}</label>
          <Select
            id="locale"
            value={settings.locale}
            options={LOCALE_OPTIONS}
            onChange={(locale) => setLocale(locale as Locale)}
          />
        </div>

        <div className="setting-row">
          <label htmlFor="themeColor">{t('appSettings.themeColor')}</label>
          <div className="flex items-center gap-3">
            <input
              id="themeColor"
              type="color"
              value={settings.themeColor}
              onChange={(e) => update({ themeColor: e.target.value })}
            />
            <span className="text-sm text-(--text-muted)">{settings.themeColor}</span>
          </div>
        </div>

        <div className="setting-row">
          <label htmlFor="uiFont">{t('appSettings.uiFont')}</label>
          <div className="setting-font-control">
            <button
              type="button"
              className="setting-icon-btn"
              aria-label={t('common.resetDefault')}
              title={t('common.resetDefault')}
              onClick={() => update({ uiFont: DEFAULT_UI_FONT })}
            >
              <LuRotateCcw aria-hidden />
            </button>
            <Select
              id="uiFont"
              value={
                uiFontOptions.find(
                  (o) => cssFontToFamily(o.value) === cssFontToFamily(settings.uiFont)
                )?.value ?? settings.uiFont
              }
              options={uiFontOptions}
              onChange={(uiFont) => update({ uiFont })}
            />
          </div>
        </div>

        <div className="setting-row">
          <label htmlFor="uiFontSize">{t('appSettings.uiFontSize')}</label>
          <div className="setting-control">
            <Slider
              id="uiFontSize"
              min={12}
              max={20}
              step={1}
              value={settings.uiFontSize}
              onChange={(uiFontSize) => update({ uiFontSize })}
            />
            <span className="setting-value">{settings.uiFontSize}</span>
          </div>
        </div>

        <div className="setting-row">
          <label htmlFor="editorFont">{t('appSettings.editorFont')}</label>
          <div className="setting-font-control">
            <button
              type="button"
              className="setting-icon-btn"
              aria-label={t('common.resetDefault')}
              title={t('common.resetDefault')}
              onClick={() => update({ editorFont: DEFAULT_EDITOR_FONT })}
            >
              <LuRotateCcw aria-hidden />
            </button>
            <Select
              id="editorFont"
              value={
                editorFontOptions.find(
                  (o) => cssFontToFamily(o.value) === cssFontToFamily(settings.editorFont)
                )?.value ?? settings.editorFont
              }
              options={editorFontOptions}
              onChange={(editorFont) => update({ editorFont })}
            />
          </div>
        </div>

        <div className="setting-row">
          <label htmlFor="editorFontSize">{t('appSettings.editorFontSize')}</label>
          <div className="setting-control">
            <Slider
              id="editorFontSize"
              min={14}
              max={28}
              step={1}
              value={settings.editorFontSize}
              onChange={(editorFontSize) => update({ editorFontSize })}
            />
            <span className="setting-value">{settings.editorFontSize}</span>
          </div>
        </div>

        <div className="setting-row">
          <label htmlFor="lineHeight">{t('appSettings.lineHeight')}</label>
          <div className="setting-control">
            <Slider
              id="lineHeight"
              min={1.0}
              max={3.0}
              step={0.1}
              value={settings.lineHeight}
              onChange={(lineHeight) => update({ lineHeight })}
            />
            <span className="setting-value">{settings.lineHeight}</span>
          </div>
        </div>

        <div className="setting-row">
          <label htmlFor="paragraphSpacing">{t('appSettings.paragraphSpacing')}</label>
          <div className="setting-control">
            <Slider
              id="paragraphSpacing"
              min={1.0}
              max={3.0}
              step={0.1}
              value={settings.paragraphSpacing}
              onChange={(paragraphSpacing) => update({ paragraphSpacing })}
            />
            <span className="setting-value">{settings.paragraphSpacing}</span>
          </div>
        </div>
      </div>
    </PageShell>
  )
}
