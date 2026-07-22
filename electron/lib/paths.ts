import { app } from 'electron'
import { join } from 'path'

export function getUserDataDir(): string {
  return app.getPath('userData')
}

export function getLibraryPath(): string {
  return join(getUserDataDir(), 'library.json')
}

export function getSettingsPath(): string {
  return join(getUserDataDir(), 'settings.json')
}

export function getStatsPath(): string {
  return join(getUserDataDir(), 'stats.json')
}

export function getBookJsonPath(bookPath: string): string {
  return join(bookPath, 'book.json')
}

export function getChaptersDir(bookPath: string): string {
  return join(bookPath, 'chapters')
}

export function getChapterPath(bookPath: string, chapterId: string): string {
  return join(getChaptersDir(bookPath), `${chapterId}.md`)
}
