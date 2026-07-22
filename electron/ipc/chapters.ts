import { ipcMain } from 'electron'
import { readFile, writeFile, mkdir, unlink } from 'fs/promises'
import { getChapterPath, getChaptersDir } from '../lib/paths'
import { countWords } from '../lib/wordCount'
import { getBookEntry, getBookData, updateBookData } from './books'
import { addWordDelta } from './stats'
import type { ChapterMeta } from '../lib/types'

export function registerChaptersIpc(): void {
  ipcMain.handle('chapters:list', async (_event, bookId: string) => {
    const entry = await getBookEntry(bookId)
    if (!entry) throw new Error('书籍不存在')

    const book = await getBookData(entry.path)
    if (!book) throw new Error('书籍数据不存在')

    return book.chapters
  })

  ipcMain.handle('chapters:create', async (_event, bookId: string, title: string) => {
    const entry = await getBookEntry(bookId)
    if (!entry) throw new Error('书籍不存在')

    const book = await getBookData(entry.path)
    if (!book) throw new Error('书籍数据不存在')

    const id = crypto.randomUUID()
    const now = new Date().toISOString()
    const chapter: ChapterMeta = {
      id,
      title: title.trim() || '未命名章节',
      createdAt: now,
      updatedAt: now,
      wordCount: 0
    }

    await mkdir(getChaptersDir(entry.path), { recursive: true })
    await writeFile(getChapterPath(entry.path, id), '', 'utf-8')

    book.chapters.push(chapter)
    book.updatedAt = now
    await updateBookData(entry.path, book)

    return chapter
  })

  ipcMain.handle('chapters:rename', async (_event, bookId: string, chapterId: string, title: string) => {
    const entry = await getBookEntry(bookId)
    if (!entry) throw new Error('书籍不存在')

    const book = await getBookData(entry.path)
    if (!book) throw new Error('书籍数据不存在')

    const chapter = book.chapters.find((c) => c.id === chapterId)
    if (!chapter) throw new Error('章节不存在')

    chapter.title = title.trim() || '未命名章节'
    chapter.updatedAt = new Date().toISOString()
    book.updatedAt = chapter.updatedAt
    await updateBookData(entry.path, book)

    return chapter
  })

  ipcMain.handle('chapters:read', async (_event, bookId: string, chapterId: string) => {
    const entry = await getBookEntry(bookId)
    if (!entry) throw new Error('书籍不存在')

    try {
      const content = await readFile(getChapterPath(entry.path, chapterId), 'utf-8')
      return content
    } catch {
      return ''
    }
  })

  ipcMain.handle('chapters:write', async (_event, bookId: string, chapterId: string, content: string) => {
    const entry = await getBookEntry(bookId)
    if (!entry) throw new Error('书籍不存在')

    const book = await getBookData(entry.path)
    if (!book) throw new Error('书籍数据不存在')

    const chapter = book.chapters.find((c) => c.id === chapterId)
    if (!chapter) throw new Error('章节不存在')

    const oldCount = chapter.wordCount
    const newCount = countWords(content)
    const delta = newCount - oldCount

    await writeFile(getChapterPath(entry.path, chapterId), content, 'utf-8')

    chapter.wordCount = newCount
    chapter.updatedAt = new Date().toISOString()
    book.updatedAt = chapter.updatedAt
    await updateBookData(entry.path, book)

    if (delta > 0) {
      await addWordDelta(delta)
    }

    return { wordCount: newCount, delta }
  })

  ipcMain.handle('chapters:delete', async (_event, bookId: string, chapterId: string) => {
    const entry = await getBookEntry(bookId)
    if (!entry) throw new Error('书籍不存在')

    const book = await getBookData(entry.path)
    if (!book) throw new Error('书籍数据不存在')

    const index = book.chapters.findIndex((c) => c.id === chapterId)
    if (index === -1) throw new Error('章节不存在')

    book.chapters.splice(index, 1)
    book.updatedAt = new Date().toISOString()
    await updateBookData(entry.path, book)

    try {
      await unlink(getChapterPath(entry.path, chapterId))
    } catch {
      // Chapter file may already be missing
    }

    return { ok: true }
  })
}
