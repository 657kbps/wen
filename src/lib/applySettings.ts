import type { AppSettings } from './types'
import { themeFromColor } from './theme'

/** Apply theme + typography CSS variables to :root. */
export function applySettingsToDom(settings: AppSettings): void {
  const root = document.documentElement
  const theme = themeFromColor(settings.themeColor)

  root.style.setProperty('--paper-from', theme.paperFrom)
  root.style.setProperty('--paper-to', theme.paperTo)
  root.style.setProperty('--text-primary', theme.textPrimary)
  root.style.setProperty('--text-muted', theme.textMuted)
  root.style.setProperty('--border', theme.border)
  root.style.setProperty('--accent', theme.accent)
  root.style.setProperty('--heatmap-0', theme.heatmap0)
  root.style.setProperty('--heatmap-1', theme.heatmap1)
  root.style.setProperty('--heatmap-2', theme.heatmap2)
  root.style.setProperty('--heatmap-3', theme.heatmap3)
  root.style.setProperty('--heatmap-4', theme.heatmap4)

  root.style.setProperty('--ui-font', settings.uiFont)
  root.style.setProperty('--ui-font-size', `${settings.uiFontSize}px`)
  root.style.setProperty('--editor-font', settings.editorFont)
  root.style.setProperty('--font-size', `${settings.editorFontSize}px`)
  root.style.setProperty('--line-height', String(settings.lineHeight))
  root.style.setProperty('--paragraph-spacing', `${settings.paragraphSpacing}em`)
}
