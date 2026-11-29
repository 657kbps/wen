import { ipcMain } from 'electron'
import { getSettingsPath } from '../lib/paths'
import { readJson, writeJson } from '../lib/fs'
import { refreshLocale } from '../lib/i18n'
import { DEFAULT_SETTINGS, normalizeSettings, type AppSettings } from '../lib/types'

let settingsQueue: Promise<unknown> = Promise.resolve()

function enqueueSettings<T>(task: () => Promise<T>): Promise<T> {
  const result = settingsQueue.then(task, task)
  settingsQueue = result.catch(() => undefined)
  return result
}

async function loadSettings(): Promise<AppSettings> {
  const raw = await readJson<Partial<AppSettings> & { fontSize?: number }>(getSettingsPath(), {
    ...DEFAULT_SETTINGS
  })
  return normalizeSettings(raw)
}

export function registerSettingsIpc(): void {
  void loadSettings().then((settings) => refreshLocale(settings.locale))

  ipcMain.handle('settings:get', () => enqueueSettings(loadSettings))

  ipcMain.handle('settings:set', (_event, patch: Partial<AppSettings>) =>
    enqueueSettings(async () => {
      const current = await loadSettings()
      const merged = normalizeSettings({ ...current, ...patch })
      await writeJson(getSettingsPath(), merged)
      refreshLocale(merged.locale)
      return merged
    })
  )
}
