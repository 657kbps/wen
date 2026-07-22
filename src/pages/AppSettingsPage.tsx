import { useEffect, useMemo, useState } from 'react'
import { LuRotateCcw } from 'react-icons/lu'
import { PageShell } from '@/components/PageShell'
import { Select } from '@/components/Select'
import { Slider } from '@/components/Slider'
import { api } from '@/lib/api'
import { applySettingsToDom } from '@/lib/applySettings'
import {
  cssFontToFamily,
  DEFAULT_EDITOR_FONT,
  DEFAULT_UI_FONT,
  familyToCss
} from '@/lib/fonts'
import type { AppSettings } from '@/lib/types'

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

export function AppSettingsPage() {
  const [settings, setSettings] = useState<AppSettings | null>(null)
  const [fontFamilies, setFontFamilies] = useState<string[]>([])

  useEffect(() => {
    Promise.all([api.settings.get(), api.app.listFonts()]).then(([s, fonts]) => {
      setSettings(s)
      setFontFamilies(fonts)
      applySettingsToDom(s)
    })
  }, [])

  const update = async (patch: Partial<AppSettings>) => {
    const next = await api.settings.set(patch)
    setSettings(next)
    applySettingsToDom(next)
  }

  const uiFontOptions = useMemo(
    () => (settings ? buildFontOptions(fontFamilies, settings.uiFont, 'sans-serif') : []),
    [fontFamilies, settings]
  )
  const editorFontOptions = useMemo(
    () => (settings ? buildFontOptions(fontFamilies, settings.editorFont, 'serif') : []),
    [fontFamilies, settings]
  )

  if (!settings) return null

  return (
    <PageShell title="设置" backTo="/">
      <div>
        <div className="setting-row">
          <label htmlFor="themeColor">主题颜色</label>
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
          <label htmlFor="uiFont">界面字体</label>
          <div className="setting-font-control">
            <button
              type="button"
              className="setting-icon-btn"
              aria-label="重置为默认界面字体"
              title="重置为默认界面字体"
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
          <label htmlFor="uiFontSize">界面字号</label>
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
          <label htmlFor="editorFont">编辑字体</label>
          <div className="setting-font-control">
            <button
              type="button"
              className="setting-icon-btn"
              aria-label="重置为默认编辑字体"
              title="重置为默认编辑字体"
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
          <label htmlFor="editorFontSize">编辑字号</label>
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
          <label htmlFor="lineHeight">行距</label>
          <div className="setting-control">
            <Slider
              id="lineHeight"
              min={1.4}
              max={2.4}
              step={0.1}
              value={settings.lineHeight}
              onChange={(lineHeight) => update({ lineHeight })}
            />
            <span className="setting-value">{settings.lineHeight}</span>
          </div>
        </div>

        <div className="setting-row">
          <label htmlFor="paragraphSpacing">段距</label>
          <div className="setting-control">
            <Slider
              id="paragraphSpacing"
              min={0.8}
              max={2}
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
