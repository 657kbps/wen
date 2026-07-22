import { LuMaximize2, LuMinimize2 } from 'react-icons/lu'
import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import { PageShell } from '@/components/PageShell'
import { api } from '@/lib/api'
import type { AppSettings } from '@/lib/types'
import { countWords } from '@/lib/wordCount'

export function ChapterEditorPage() {
  const { bookId, chapterId } = useParams<{ bookId: string; chapterId: string }>()
  const navigate = useNavigate()
  const [title, setTitle] = useState('')
  const [content, setContent] = useState('')
  const [settings, setSettings] = useState<AppSettings | null>(null)
  const [loading, setLoading] = useState(true)
  const [isFullscreen, setIsFullscreen] = useState(false)
  const contentRef = useRef(content)
  const textareaRef = useRef<HTMLTextAreaElement>(null)
  const caretPlacedRef = useRef(false)
  const saveTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)

  const wordCount = useMemo(() => countWords(content), [content])

  const toggleFullscreen = useCallback(async () => {
    const next = await api.window.toggleFullscreen()
    setIsFullscreen(next)
  }, [])

  const load = useCallback(async () => {
    if (!bookId || !chapterId) return

    setLoading(true)
    caretPlacedRef.current = false

    const [bookData, chapterContent, appSettings, chapters] = await Promise.all([
      api.books.get(bookId),
      api.chapters.read(bookId, chapterId),
      api.settings.get(),
      api.chapters.list(bookId)
    ])

    if (!bookData) {
      navigate('/')
      return
    }

    const chapter = chapters.find((c) => c.id === chapterId)
    if (!chapter) {
      navigate(`/book/${bookId}`)
      return
    }

    setTitle(chapter.title)
    setContent(chapterContent)
    contentRef.current = chapterContent
    setSettings(appSettings)
    setLoading(false)

    document.title = `${chapter.title} — Just Write It`
  }, [bookId, chapterId, navigate])

  useEffect(() => {
    load()
    return () => {
      document.title = 'Just Write It'
    }
  }, [load])

  useEffect(() => {
    if (loading || !settings || caretPlacedRef.current) return
    const el = textareaRef.current
    if (!el) return

    caretPlacedRef.current = true
    const len = content.length
    el.focus()
    el.setSelectionRange(len, len)
  }, [loading, settings, content])

  const saveContent = useCallback(
    async (text: string) => {
      if (!bookId || !chapterId) return
      await api.chapters.write(bookId, chapterId, text)
    },
    [bookId, chapterId]
  )

  const handleContentChange = (text: string) => {
    setContent(text)
    contentRef.current = text
    if (saveTimerRef.current) clearTimeout(saveTimerRef.current)
    saveTimerRef.current = setTimeout(() => {
      saveContent(text)
    }, 500)
  }

  useEffect(() => {
    return () => {
      if (saveTimerRef.current) clearTimeout(saveTimerRef.current)
    }
  }, [])

  useEffect(() => {
    api.window.isFullscreen().then(setIsFullscreen)
    return api.window.onFullscreenChange(setIsFullscreen)
  }, [])

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'F11') {
        e.preventDefault()
        void toggleFullscreen()
      }
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [toggleFullscreen])

  const handleTitleBlur = async () => {
    if (!bookId || !chapterId) return
    const trimmed = title.trim() || '未命名章节'
    if (trimmed !== title) setTitle(trimmed)
    await api.chapters.rename(bookId, chapterId, trimmed)
    document.title = `${trimmed} — Just Write It`
  }

  if (!bookId || !chapterId || loading || !settings) return null

  return (
    <PageShell
      backTo={`/book/${bookId}`}
      backLabel="返回"
      fullHeight
      flushHeaderBottom
      right={
        <>
          <span className="text-sm text-(--text-muted)">{wordCount.toLocaleString()} 字</span>
          <button
            type="button"
            className="icon-btn fullscreen-btn"
            onClick={() => void toggleFullscreen()}
            aria-label={isFullscreen ? '退出全屏' : '全屏'}
            title={isFullscreen ? '退出全屏 (F11)' : '全屏 (F11)'}
          >
            {isFullscreen ? (
              <LuMinimize2 className="icon-sm" aria-hidden />
            ) : (
              <LuMaximize2 className="icon-sm" aria-hidden />
            )}
          </button>
        </>
      }
    >
      <div className="flex h-full flex-col">
        <input
          type="text"
          value={title}
          onChange={(e) => setTitle(e.target.value)}
          onBlur={handleTitleBlur}
          className="editor-text editor-chapter-title shrink-0 w-full border-b border-(--border) pb-2 text-xl"
          placeholder="章节标题"
          style={{ fontFamily: settings.editorFont }}
        />
        <textarea
          ref={textareaRef}
          className="editor-text editor-textarea flex-1"
          value={content}
          onChange={(e) => handleContentChange(e.target.value)}
          style={{
            fontFamily: settings.editorFont,
            fontSize: `${settings.editorFontSize}px`,
            lineHeight: settings.lineHeight,
            letterSpacing: '0.02em'
          }}
          spellCheck={false}
        />
      </div>
    </PageShell>
  )
}
