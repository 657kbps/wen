import { execFile } from 'child_process'
import { promisify } from 'util'

const execFileAsync = promisify(execFile)

/** List unique system font family names (sorted). Prefer fontconfig on Linux. */
export async function listSystemFonts(): Promise<string[]> {
  try {
    const { stdout } = await execFileAsync('fc-list', [':', 'family'], {
      maxBuffer: 10 * 1024 * 1024,
      env: { ...process.env, LC_ALL: 'C' }
    })

    const families = new Set<string>()
    for (const line of stdout.split('\n')) {
      const trimmed = line.trim()
      if (!trimmed) continue
      // fc-list may list alternate names comma-separated; take each unique name.
      for (const part of trimmed.split(',')) {
        const name = part.trim()
        if (name) families.add(name)
      }
    }

    return Array.from(families).sort((a, b) => a.localeCompare(b, undefined, { sensitivity: 'base' }))
  } catch {
    return []
  }
}
