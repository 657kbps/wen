import { useEffect, useMemo, useState } from 'react'
import { LuRotateCcw } from 'react-icons/lu'
import { PageShell } from '@/components/PageShell'
import { Select } from '@/components/Select'
import { Slider } from '@/components/Slider'
import { useI18n, useT } from '@/i18n/I18nProvider'
import { api } from '@/lib/api'
import { cssFontToFamily, familyToCss, SYSTEM_UI_FONT_FAMILY } from '@/lib/fonts'
import { useSettings } from '@/lib/SettingsProvider'
import { useSettledValue } from '@/lib/useSettledValue'
import { DEFAULT_SETTINGS, type AppSettings, type ColorMode, type LocaleSetting } from '@/lib/types'

function buildFontOptions(
  families: string[],
  currentCss: string,
  fallback: 'sans-serif' | 'serif',
  systemLabel: string
) {
  const currentFamily = cssFontToFamily(currentCss)
  const names = families.includes(currentFamily)
    ? families
    : currentFamily
      ? [currentFamily, ...families]
      : families

  return names.map((name) => ({
    label: name === SYSTEM_UI_FONT_FAMILY ? systemLabel : name,
    value: familyToCss(name, fallback)
  }))
}

function ResetDefaultButton({ show, onClick }: { show: boolean; onClick: () => void }) {
  const t = useT()
  if (!show) return null
  return (
    <button
      type="button"
      className="setting-icon-btn"
      aria-label={t('common.resetDefault')}
      title={t('common.resetDefault')}
      onClick={onClick}
    >
      <LuRotateCcw aria-hidden />
    </button>
  )
}

function isSameFont(a: string, b: string) {
  return cssFontToFamily(a) === cssFontToFamily(b)
}

const COLOR_MODE_OPTIONS: { value: ColorMode; labelKey: string }[] = [
  { value: 'light', labelKey: 'appSettings.colorModeLight' },
  { value: 'dark', labelKey: 'appSettings.colorModeDark' },
  { value: 'system', labelKey: 'appSettings.followSystem' }
]

export function AppSettingsPage() {
  const t = useT()
  const { setLocale } = useI18n()
  const { settings, updateSettings } = useSettings()
  const [fontFamilies, setFontFamilies] = useState<string[]>([])
  const settledUiFontSize = useSettledValue(settings.uiFontSize)
  const settledEditorFontSize = useSettledValue(settings.editorFontSize)
  const settledLineHeight = useSettledValue(settings.lineHeight)
  const settledParagraphSpacing = useSettledValue(settings.paragraphSpacing)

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

  const localeOptions = useMemo(
    () => [
      { value: 'system', label: t('appSettings.followSystem') },
      { value: 'zh-CN', label: '中文' },
      { value: 'en', label: 'English' }
    ],
    [t]
  )

  const uiFontOptions = useMemo(
    () =>
      buildFontOptions(
        fontFamilies,
        settings.uiFont,
        'sans-serif',
        t('appSettings.followSystem')
      ),
    [fontFamilies, settings.uiFont, t]
  )
  const editorFontOptions = useMemo(
    () =>
      buildFontOptions(
        fontFamilies,
        settings.editorFont,
        'serif',
        t('appSettings.followSystem')
      ),
    [fontFamilies, settings.editorFont, t]
  )

  return (
    <PageShell title={t('appSettings.title')} backTo="/">
      <div>
        <div className="setting-row">
          <label htmlFor="colorMode">{t('appSettings.appearance')}</label>
          <div className="setting-control">
            <ResetDefaultButton
              show={settings.colorMode !== DEFAULT_SETTINGS.colorMode}
              onClick={() => update({ colorMode: DEFAULT_SETTINGS.colorMode })}
            />
            <Select
              id="colorMode"
              value={settings.colorMode}
              options={colorModeOptions}
              onChange={(colorMode) => update({ colorMode: colorMode as ColorMode })}
            />
          </div>
        </div>

        <div className="setting-row">
          <label htmlFor="locale">{t('appSettings.language')}</label>
          <div className="setting-control">
            <ResetDefaultButton
              show={settings.locale !== DEFAULT_SETTINGS.locale}
              onClick={() => setLocale(DEFAULT_SETTINGS.locale)}
            />
            <Select
              id="locale"
              value={settings.locale}
              options={localeOptions}
              onChange={(locale) => setLocale(locale as LocaleSetting)}
            />
          </div>
        </div>

        <div className="setting-row">
          <label htmlFor="themeColor">{t('appSettings.themeColor')}</label>
          <div className="setting-control">
            <ResetDefaultButton
              show={
                settings.themeColor.toLowerCase() !== DEFAULT_SETTINGS.themeColor.toLowerCase()
              }
              onClick={() => update({ themeColor: DEFAULT_SETTINGS.themeColor })}
            />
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
          <div className="setting-control">
            <ResetDefaultButton
              show={!isSameFont(settings.uiFont, DEFAULT_SETTINGS.uiFont)}
              onClick={() => update({ uiFont: DEFAULT_SETTINGS.uiFont })}
            />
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
            <ResetDefaultButton
              show={settledUiFontSize !== DEFAULT_SETTINGS.uiFontSize}
              onClick={() => update({ uiFontSize: DEFAULT_SETTINGS.uiFontSize })}
            />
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
          <div className="setting-control">
            <ResetDefaultButton
              show={!isSameFont(settings.editorFont, DEFAULT_SETTINGS.editorFont)}
              onClick={() => update({ editorFont: DEFAULT_SETTINGS.editorFont })}
            />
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
            <ResetDefaultButton
              show={settledEditorFontSize !== DEFAULT_SETTINGS.editorFontSize}
              onClick={() => update({ editorFontSize: DEFAULT_SETTINGS.editorFontSize })}
            />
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
            <ResetDefaultButton
              show={settledLineHeight !== DEFAULT_SETTINGS.lineHeight}
              onClick={() => update({ lineHeight: DEFAULT_SETTINGS.lineHeight })}
            />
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
            <ResetDefaultButton
              show={settledParagraphSpacing !== DEFAULT_SETTINGS.paragraphSpacing}
              onClick={() => update({ paragraphSpacing: DEFAULT_SETTINGS.paragraphSpacing })}
            />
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
