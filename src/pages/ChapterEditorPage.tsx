import { useCallback, useEffect, useMemo, useRef, useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import { PageShell } from '@/components/PageShell'
import { PlainTextEditor } from '@/components/PlainTextEditor'
import { SequentialFadeText } from '@/components/SequentialFadeText'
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
  const [titleOutOfView, setTitleOutOfView] = useState(false)
  const [titleVisibilityReady, setTitleVisibilityReady] = useState(false)
  const [headerActionsVisible, setHeaderActionsVisible] = useState(true)
  const contentRef = useRef(content)
  const saveTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const titleInputRef = useRef<HTMLInputElement>(null)
  const headerIdleTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)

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

    document.title = `${chapter.title} — ${t('brand.name')}`
  }, [bookId, chapterId, navigate, t])

  useEffect(() => {
    load()
    return () => {
      document.title = t('brand.name')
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

  const bumpHeaderChrome = useCallback(() => {
    setHeaderActionsVisible(true)
    if (headerIdleTimerRef.current) clearTimeout(headerIdleTimerRef.current)
    headerIdleTimerRef.current = setTimeout(() => {
      setHeaderActionsVisible(false)
    }, 3000)
  }, [])

  useEffect(() => {
    if (loading) return

    bumpHeaderChrome()
    window.addEventListener('mousemove', bumpHeaderChrome)

    const scrollEl = titleInputRef.current?.closest('.editor-scroll')
    // User-driven scroll only — not programmatic (typewriter / title focus).
    scrollEl?.addEventListener('wheel', bumpHeaderChrome, { passive: true })
    scrollEl?.addEventListener('touchmove', bumpHeaderChrome, { passive: true })

    return () => {
      window.removeEventListener('mousemove', bumpHeaderChrome)
      scrollEl?.removeEventListener('wheel', bumpHeaderChrome)
      scrollEl?.removeEventListener('touchmove', bumpHeaderChrome)
      if (headerIdleTimerRef.current) clearTimeout(headerIdleTimerRef.current)
    }
  }, [loading, chapterId, bumpHeaderChrome])

  useEffect(() => {
    setTitleOutOfView(false)
    setTitleVisibilityReady(false)
  }, [chapterId])

  useEffect(() => {
    const titleEl = titleInputRef.current
    if (!titleEl || loading) return

    const root = titleEl.closest('.editor-scroll')
    if (!root) return

    const observer = new IntersectionObserver(
      ([entry]) => {
        // Show chapter title once ~90% of the title has scrolled out.
        setTitleOutOfView(entry.intersectionRatio < 0.1)
        setTitleVisibilityReady(true)
      },
      { root, threshold: [0, 0.1, 0.2, 0.3, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1] }
    )
    observer.observe(titleEl)
    return () => observer.disconnect()
  }, [loading, chapterId])

  const handleTitleFocus = () => {
    const scrollEl = titleInputRef.current?.closest('.editor-scroll')
    if (scrollEl instanceof HTMLElement) {
      scrollEl.scrollTo({ top: 0, behavior: 'smooth' })
    }
  }

  const handleTitleBlur = async () => {
    if (!bookId || !chapterId) return
    const trimmed = title.trim() || t('common.untitledChapter')
    if (trimmed !== title) setTitle(trimmed)
    await api.chapters.rename(bookId, chapterId, trimmed)
    document.title = `${trimmed} — ${t('brand.name')}`
  }

  if (!bookId || !chapterId || loading || !settings) return null

  const backLabel = t('common.back')
  const displayLabel = !titleVisibilityReady
    ? ''
    : titleOutOfView
      ? title.trim() || t('common.untitledChapter')
      : backLabel

  return (
    <PageShell
      backTo={`/book/${bookId}`}
      backLabel={backLabel}
      title={<SequentialFadeText key={chapterId} value={displayLabel} />}
      flushHeaderBottom
      fadeEdges
      chromeVisible={headerActionsVisible}
      onUserScroll={bumpHeaderChrome}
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
            tabIndex={headerActionsVisible ? undefined : -1}
          >
            {isFullscreen ? t('editor.exitFullscreen') : t('editor.fullscreen')}
          </button>
        </>
      }
    >
      <input
        ref={titleInputRef}
        type="text"
        value={title}
        onChange={(e) => setTitle(e.target.value)}
        onFocus={handleTitleFocus}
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
    </PageShell>
  )
}
