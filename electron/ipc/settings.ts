import { ipcMain } from 'electron'
import { getSettingsPath } from '../lib/paths'
import { readJson, writeJson } from '../lib/fs'
import { refreshLocale } from '../lib/i18n'
import { DEFAULT_SETTINGS, normalizeSettings, type AppSettings } from '../lib/types'

async function loadSettings(): Promise<AppSettings> {
  const raw = await readJson<Partial<AppSettings> & { fontSize?: number }>(getSettingsPath(), {
    ...DEFAULT_SETTINGS
  })
  return normalizeSettings(raw)
}

export function registerSettingsIpc(): void {
  void loadSettings().then((settings) => refreshLocale(settings.locale))

  ipcMain.handle('settings:get', async () => {
    return loadSettings()
  })

  ipcMain.handle('settings:set', async (_event, patch: Partial<AppSettings>) => {
    const current = await loadSettings()
    const merged = normalizeSettings({ ...current, ...patch })
    await writeJson(getSettingsPath(), merged)
    refreshLocale(merged.locale)
    return merged
  })
}
