import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import { PageShell } from '@/components/PageShell'
import { PlainTextEditor } from '@/components/PlainTextEditor'
import { useT } from '@/i18n/I18nProvider'
import { api } from '@/lib/api'
import { applySettingsToDom } from '@/lib/applySettings'
import type { AppSettings } from '@/lib/types'
import { countWords } from '@/lib/wordCount'

export function ChapterEditorPage() {
  const t = useT()
  const { bookId, chapterId } = useParams<{ bookId: string; chapterId: string }>()
  const navigate = useNavigate()
  const [title, setTitle] = useState('')
  const [content, setContent] = useState('')
  const [settings, setSettings] = useState<AppSettings | null>(null)
  const [loading, setLoading] = useState(true)
  const [isFullscreen, setIsFullscreen] = useState(false)
  const contentRef = useRef(content)
  const saveTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)

  const wordCount = useMemo(() => countWords(content), [content])

  const toggleFullscreen = useCallback(async () => {
    const next = await api.window.toggleFullscreen()
    setIsFullscreen(next)
  }, [])

  const load = useCallback(async () => {
    if (!bookId || !chapterId) return

    setLoading(true)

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
    applySettingsToDom(appSettings)
    setLoading(false)

    document.title = `${chapter.title} — Just Write It`
  }, [bookId, chapterId, navigate])

  useEffect(() => {
    load()
    return () => {
      document.title = 'Just Write It'
    }
  }, [load])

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
    const trimmed = title.trim() || t('common.untitledChapter')
    if (trimmed !== title) setTitle(trimmed)
    await api.chapters.rename(bookId, chapterId, trimmed)
    document.title = `${trimmed} — Just Write It`
  }

  if (!bookId || !chapterId || loading || !settings) return null

  return (
    <PageShell
      backTo={`/book/${bookId}`}
      backLabel={t('common.back')}
      fullHeight
      flushHeaderBottom
      right={
        <>
          <span className="text-sm text-(--text-muted)">
            {t('editor.wordCount', {
              count: wordCount,
              formatted: wordCount.toLocaleString()
            })}
          </span>
          <button
            type="button"
            className="text-btn fullscreen-btn"
            onClick={() => void toggleFullscreen()}
            aria-label={isFullscreen ? t('editor.exitFullscreen') : t('editor.fullscreen')}
            title={isFullscreen ? t('editor.exitFullscreenTitle') : t('editor.fullscreenTitle')}
          >
            {isFullscreen ? t('editor.exitFullscreen') : t('editor.fullscreen')}
          </button>
        </>
      }
    >
      <div className="editor-scroll-shell relative h-full min-h-0">
        <div className="editor-scroll-fade editor-scroll-fade--top" aria-hidden />
        <div className="editor-scroll-fade editor-scroll-fade--bottom" aria-hidden />
        <div className="editor-scroll h-full min-h-0 overflow-auto">
          <div className="editor-scroll-inner">
            <input
              type="text"
              value={title}
              onChange={(e) => setTitle(e.target.value)}
              onBlur={handleTitleBlur}
              className="editor-chapter-title w-full border-b border-(--border)"
              placeholder={t('editor.titlePlaceholder')}
              style={{ fontFamily: settings.editorFont }}
            />
            <PlainTextEditor
              key={chapterId}
              initialText={content}
              settings={settings}
              onChange={handleContentChange}
            />
          </div>
        </div>
      </div>
    </PageShell>
  )
}
