/** Generate a calm, reading-friendly palette from a seed accent color. */

import type { ResolvedColorMode } from './types'

interface ThemeVars {
  paperFrom: string
  paperTo: string
  textPrimary: string
  textMuted: string
  border: string
  accent: string
  heatmap0: string
  heatmap1: string
  heatmap2: string
  heatmap3: string
  heatmap4: string
}

function clamp(n: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, n))
}

function hexToRgb(hex: string): { r: number; g: number; b: number } | null {
  const cleaned = hex.replace('#', '').trim()
  const full =
    cleaned.length === 3
      ? cleaned
          .split('')
          .map((c) => c + c)
          .join('')
      : cleaned
  if (!/^[0-9a-fA-F]{6}$/.test(full)) return null
  return {
    r: parseInt(full.slice(0, 2), 16),
    g: parseInt(full.slice(2, 4), 16),
    b: parseInt(full.slice(4, 6), 16)
  }
}

function rgbToHsl(r: number, g: number, b: number): { h: number; s: number; l: number } {
  const rn = r / 255
  const gn = g / 255
  const bn = b / 255
  const max = Math.max(rn, gn, bn)
  const min = Math.min(rn, gn, bn)
  const l = (max + min) / 2
  if (max === min) return { h: 0, s: 0, l }

  const d = max - min
  const s = l > 0.5 ? d / (2 - max - min) : d / (max + min)
  let h = 0
  if (max === rn) h = ((gn - bn) / d + (gn < bn ? 6 : 0)) / 6
  else if (max === gn) h = ((bn - rn) / d + 2) / 6
  else h = ((rn - gn) / d + 4) / 6
  return { h: h * 360, s, l }
}

function hslToHex(h: number, s: number, l: number): string {
  const hh = ((h % 360) + 360) % 360
  const ss = clamp(s, 0, 1)
  const ll = clamp(l, 0, 1)

  const c = (1 - Math.abs(2 * ll - 1)) * ss
  const x = c * (1 - Math.abs(((hh / 60) % 2) - 1))
  const m = ll - c / 2
  let r = 0
  let g = 0
  let b = 0

  if (hh < 60) [r, g, b] = [c, x, 0]
  else if (hh < 120) [r, g, b] = [x, c, 0]
  else if (hh < 180) [r, g, b] = [0, c, x]
  else if (hh < 240) [r, g, b] = [0, x, c]
  else if (hh < 300) [r, g, b] = [x, 0, c]
  else [r, g, b] = [c, 0, x]

  const toHex = (v: number) =>
    Math.round((v + m) * 255)
      .toString(16)
      .padStart(2, '0')

  return `#${toHex(r)}${toHex(g)}${toHex(b)}`
}

/**
 * Paper UI for long reading: soft tinted background, near-black text,
 * muted accent derived from the seed hue (never pure #000 / neon).
 */
export function themeFromColor(hex: string, mode: ResolvedColorMode = 'light'): ThemeVars {
  const rgb = hexToRgb(hex) ?? { r: 92, g: 107, b: 90 }
  const { h } = rgbToHsl(rgb.r, rgb.g, rgb.b)

  if (mode === 'dark') {
    const accent = hslToHex(h, 0.32, 0.58)
    const paperFrom = hslToHex(h, 0.14, 0.14)
    const paperTo = hslToHex(h, 0.12, 0.11)
    const textPrimary = hslToHex(h, 0.08, 0.88)
    const textMuted = hslToHex(h, 0.06, 0.58)
    const border = hslToHex(h, 0.1, 0.22)

    return {
      paperFrom,
      paperTo,
      textPrimary,
      textMuted,
      border,
      accent,
      heatmap0: hslToHex(h, 0.1, 0.2),
      heatmap1: hslToHex(h, 0.22, 0.3),
      heatmap2: hslToHex(h, 0.28, 0.4),
      heatmap3: hslToHex(h, 0.32, 0.52),
      heatmap4: hslToHex(h, 0.35, 0.65)
    }
  }

  const accent = hslToHex(h, 0.28, 0.42)
  const paperFrom = hslToHex(h, 0.12, 0.97)
  const paperTo = hslToHex(h, 0.14, 0.93)
  const textPrimary = hslToHex(h, 0.1, 0.2)
  const textMuted = hslToHex(h, 0.06, 0.55)
  const border = hslToHex(h, 0.1, 0.88)

  return {
    paperFrom,
    paperTo,
    textPrimary,
    textMuted,
    border,
    accent,
    heatmap0: hslToHex(h, 0.08, 0.91),
    heatmap1: hslToHex(h, 0.22, 0.78),
    heatmap2: hslToHex(h, 0.28, 0.65),
    heatmap3: hslToHex(h, 0.32, 0.5),
    heatmap4: hslToHex(h, 0.35, 0.38)
  }
}
