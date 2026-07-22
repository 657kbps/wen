import { readFileSync, existsSync } from 'fs'
import { join } from 'path'
import { homedir } from 'os'

/** Read GNOME monitors.xml primary scale (e.g. 1.5). Falls back to 1. */
export function readGnomeScaleFactor(): number {
  const candidates = [
    join(homedir(), '.config', 'monitors.xml'),
    join(process.env.XDG_CONFIG_HOME || '', 'monitors.xml')
  ].filter(Boolean)

  for (const file of candidates) {
    if (!existsSync(file)) continue
    try {
      const xml = readFileSync(file, 'utf8')
      const primaryBlock = xml.match(
        /<logicalmonitor>[\s\S]*?<primary>yes<\/primary>[\s\S]*?<\/logicalmonitor>/
      )
      const block = primaryBlock?.[0] ?? xml
      const scaleMatch = block.match(/<scale>([\d.]+)<\/scale>/)
      if (scaleMatch) {
        const scale = Number(scaleMatch[1])
        if (Number.isFinite(scale) && scale > 0) return scale
      }
    } catch {
      // ignore and fall through
    }
  }
  return 1
}

/**
 * On X11, XCURSOR_SIZE is physical pixels. On fractional HiDPI (e.g. 1.5x),
 * leaving it at the logical size (24) makes the cursor look tiny.
 *
 * Cursor themes rarely ship fractional sizes (36); Chromium then picks the
 * nearest smaller bitmap (32), so we snap up to a common size.
 */
export function applyLinuxCursorEnv(): void {
  const scale = readGnomeScaleFactor()
  if (scale <= 1) return

  const logical = Number(process.env.XCURSOR_SIZE || 24)
  if (!Number.isFinite(logical) || logical <= 0) return

  const physical = logical * scale
  process.env.XCURSOR_SIZE = String(snapXCursorSize(physical))
}

/** Prefer the smallest common theme size that is >= requested physical px. */
function snapXCursorSize(physical: number): number {
  const sizes = [24, 32, 48, 64, 96]
  return sizes.find((size) => size >= physical) ?? sizes[sizes.length - 1]
}
