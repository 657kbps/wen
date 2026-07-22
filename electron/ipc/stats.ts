import { ipcMain } from 'electron'
import { getTotalSavedWords } from './books'
import { getStatsPath } from '../lib/paths'
import { readJson, writeJson } from '../lib/fs'
import { todayKey } from '../lib/wordCount'
import { DEFAULT_STATS, type StatsData } from '../lib/types'

async function loadStats(): Promise<StatsData> {
  return readJson<StatsData>(getStatsPath(), { ...DEFAULT_STATS, days: { ...DEFAULT_STATS.days } })
}

async function saveStats(stats: StatsData): Promise<void> {
  await writeJson(getStatsPath(), stats)
}

export async function addWordDelta(delta: number): Promise<void> {
  if (delta <= 0) return

  const stats = await loadStats()
  const today = todayKey()
  stats.totalWords += delta
  stats.days[today] = (stats.days[today] ?? 0) + delta
  await saveStats(stats)
}

export function registerStatsIpc(): void {
  ipcMain.handle('stats:get', async () => {
    const stats = await loadStats()
    const savedWords = await getTotalSavedWords()
    return { ...stats, savedWords }
  })
}
