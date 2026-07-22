import { BrowserWindow, ipcMain, dialog } from 'electron'
import { mkdir, rm } from 'fs/promises'
import { getLibraryPath, getBookJsonPath, getChaptersDir } from '../lib/paths'
import { readJson, writeJson, pathExists } from '../lib/fs'
import { t } from '../lib/i18n'
import type { BookData, LibraryBook, LibraryData } from '../lib/types'

function parentWindow(event: Electron.IpcMainInvokeEvent): BrowserWindow | null {
  return BrowserWindow.fromWebContents(event.sender)
}

async function pickDirectory(
  event: Electron.IpcMainInvokeEvent,
  title: string
): Promise<string | null> {
  const options: Electron.OpenDialogOptions = {
    properties: ['openDirectory', 'createDirectory'],
    title
  }
  const win = parentWindow(event)
  const result = win
    ? await dialog.showOpenDialog(win, options)
    : await dialog.showOpenDialog(options)
  if (result.canceled || result.filePaths.length === 0) return null
  return result.filePaths[0]
}

async function loadLibrary(): Promise<LibraryData> {
  return readJson<LibraryData>(getLibraryPath(), { books: [] })
}

async function saveLibrary(library: LibraryData): Promise<void> {
  await writeJson(getLibraryPath(), library)
}

async function loadBook(bookPath: string): Promise<BookData | null> {
  const bookJsonPath = getBookJsonPath(bookPath)
  if (!(await pathExists(bookJsonPath))) return null
  return readJson<BookData | null>(bookJsonPath, null)
}

async function saveBook(bookPath: string, book: BookData): Promise<void> {
  await writeJson(getBookJsonPath(bookPath), book)
}

function findBook(library: LibraryData, bookId: string): LibraryBook | undefined {
  return library.books.find((b) => b.id === bookId)
}

export async function getTotalSavedWords(): Promise<number> {
  const library = await loadLibrary()
  let total = 0

  for (const entry of library.books) {
    const book = await loadBook(entry.path)
    if (!book) continue

    for (const chapter of book.chapters) {
      total += chapter.wordCount
    }
  }

  return total
}

export function registerBooksIpc(): void {
  ipcMain.handle('books:list', async () => {
    const library = await loadLibrary()
    return library.books.sort(
      (a, b) => new Date(b.lastOpenedAt).getTime() - new Date(a.lastOpenedAt).getTime()
    )
  })

  ipcMain.handle('books:create', async (event, name: string) => {
    const bookPath = await pickDirectory(event, t('native.chooseBookPath'))
    if (!bookPath) {
      return null
    }

    const id = crypto.randomUUID()
    const now = new Date().toISOString()

    const book: BookData = {
      id,
      name: name.trim() || t('common.untitled'),
      createdAt: now,
      updatedAt: now,
      chapters: []
    }

    await mkdir(getChaptersDir(bookPath), { recursive: true })
    await saveBook(bookPath, book)

    const library = await loadLibrary()
    const entry: LibraryBook = {
      id,
      name: book.name,
      path: bookPath,
      lastOpenedAt: now
    }
    library.books.push(entry)
    await saveLibrary(library)

    return entry
  })

  ipcMain.handle('books:open', async (_event, bookId: string) => {
    const library = await loadLibrary()
    const book = findBook(library, bookId)
    if (!book) return null

    book.lastOpenedAt = new Date().toISOString()
    await saveLibrary(library)
    return book
  })

  ipcMain.handle('books:updateMeta', async (_event, bookId: string, name: string) => {
    const library = await loadLibrary()
    const entry = findBook(library, bookId)
    if (!entry) throw new Error(t('errors.bookNotFound'))

    const book = await loadBook(entry.path)
    if (!book) throw new Error(t('errors.bookDataNotFound'))

    const trimmed = name.trim() || t('common.untitled')
    book.name = trimmed
    book.updatedAt = new Date().toISOString()
    await saveBook(entry.path, book)

    entry.name = trimmed
    await saveLibrary(library)
    return entry
  })

  ipcMain.handle('books:setPath', async (event, bookId: string, newPath?: string) => {
    const library = await loadLibrary()
    const entry = findBook(library, bookId)
    if (!entry) throw new Error(t('errors.bookNotFound'))

    let targetPath = newPath
    if (!targetPath) {
      const picked = await pickDirectory(event, t('native.chooseNewPath'))
      if (!picked) {
        return entry
      }
      targetPath = picked
    }

    if (targetPath === entry.path) return entry

    const oldPath = entry.path
    const bookJsonAtTarget = getBookJsonPath(targetPath)

    if (await pathExists(bookJsonAtTarget) && targetPath !== oldPath) {
      throw new Error(t('errors.targetExists'))
    }

    if (oldPath !== targetPath) {
      await mkdir(targetPath, { recursive: true })
      const book = await loadBook(oldPath)
      if (book) {
        await saveBook(targetPath, book)
        const { cp, rm } = await import('fs/promises')
        const chaptersDir = getChaptersDir(oldPath)
        const newChaptersDir = getChaptersDir(targetPath)
        if (await pathExists(chaptersDir)) {
          await cp(chaptersDir, newChaptersDir, { recursive: true })
        }
        await rm(oldPath, { recursive: true, force: true })
      }
    }

    entry.path = targetPath
    await saveLibrary(library)
    return entry
  })

  ipcMain.handle('books:get', async (_event, bookId: string) => {
    const library = await loadLibrary()
    const entry = findBook(library, bookId)
    if (!entry) return null

    const book = await loadBook(entry.path)
    if (!book) return null

    return { ...entry, book }
  })

  ipcMain.handle('books:delete', async (_event, bookId: string) => {
    const library = await loadLibrary()
    const index = library.books.findIndex((b) => b.id === bookId)
    if (index === -1) throw new Error(t('errors.bookNotFound'))

    const [entry] = library.books.splice(index, 1)
    await saveLibrary(library)

    try {
      await rm(entry.path, { recursive: true, force: true })
    } catch {
      // Book folder may already be missing
    }

    return { ok: true }
  })
}

export async function getBookEntry(bookId: string): Promise<LibraryBook | null> {
  const library = await loadLibrary()
  return findBook(library, bookId) ?? null
}

export async function getBookData(bookPath: string): Promise<BookData | null> {
  return loadBook(bookPath)
}

export async function updateBookData(bookPath: string, book: BookData): Promise<void> {
  await saveBook(bookPath, book)
}
