export const DEFAULT_UI_FONT = 'system-ui, -apple-system, "Segoe UI", sans-serif'
export const DEFAULT_EDITOR_FONT = '"Noto Serif SC", "Source Han Serif SC", "Songti SC", serif'
export const SYSTEM_UI_FONT_FAMILY = 'system-ui'

/** Extract the primary family name from a CSS font-family stack. */
export function cssFontToFamily(css: string): string {
  const first = css.split(',')[0]?.trim() ?? css
  return first.replace(/^["']|["']$/g, '')
}

/** Build a CSS font-family value from a system font family name. */
export function familyToCss(family: string, fallback: 'sans-serif' | 'serif'): string {
  const escaped = family.replace(/\\/g, '\\\\').replace(/"/g, '\\"')
  return `"${escaped}", ${fallback}`
}
