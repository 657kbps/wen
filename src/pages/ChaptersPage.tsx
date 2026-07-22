import { useCallback, useEffect, useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import { ConfirmDialog } from '@/components/ConfirmDialog'
import { InlineCreate } from '@/components/InlineCreate'
import { PageShell } from '@/components/PageShell'
import { useT } from '@/i18n/I18nProvider'
import { api } from '@/lib/api'
import type { ChapterMeta } from '@/lib/types'

export function ChaptersPage() {
  const t = useT()
  const { bookId } = useParams<{ bookId: string }>()
  const navigate = useNavigate()
  const [bookName, setBookName] = useState('')
  const [chapters, setChapters] = useState<ChapterMeta[]>([])
  const [loading, setLoading] = useState(true)
  const [creating, setCreating] = useState(false)
  const [pendingDelete, setPendingDelete] = useState<ChapterMeta | null>(null)
  const [deleting, setDeleting] = useState(false)

  const load = useCallback(async () => {
    if (!bookId) return
    const data = await api.books.get(bookId)
    if (!data) {
      navigate('/')
      return
    }
    setBookName(data.name)
    const list = await api.chapters.list(bookId)
    setChapters(list)
    setLoading(false)
  }, [bookId, navigate])

  useEffect(() => {
    load()
  }, [load])

  const handleCreate = async (title: string) => {
    if (!bookId) return
    setCreating(false)
    const chapter = await api.chapters.create(bookId, title || t('common.untitled'))
    navigate(`/book/${bookId}/chapter/${chapter.id}`)
  }

  const handleConfirmDelete = async () => {
    if (!bookId || !pendingDelete) return
    setDeleting(true)
    try {
      await api.chapters.delete(bookId, pendingDelete.id)
      setChapters((prev) => prev.filter((c) => c.id !== pendingDelete.id))
      setPendingDelete(null)
    } finally {
      setDeleting(false)
    }
  }

  if (!bookId) return null

  return (
    <PageShell
      title={bookName || '…'}
      backTo="/"
      right={
        <>
          {!loading && (
            <span className="text-sm text-(--text-muted)">
              {t('chapters.count', { count: chapters.length })}
            </span>
          )}
          <button
            type="button"
            className="text-btn"
            onClick={() => navigate(`/book/${bookId}/settings`)}
          >
            {t('common.settings')}
          </button>
          <button
            type="button"
            className="text-btn"
            onClick={() => setCreating(true)}
            aria-label={t('chapters.newChapter')}
            title={t('chapters.newChapter')}
          >
            {t('common.create')}
          </button>
        </>
      }
    >
      {creating && (
        <InlineCreate
          placeholder={t('chapters.titlePlaceholder')}
          onSubmit={handleCreate}
          onCancel={() => setCreating(false)}
        />
      )}

      {loading ? (
        <div className="flex flex-1 items-center justify-center">
          <p className="text-md text-(--text-muted)">{t('common.loading')}</p>
        </div>
      ) : chapters.length === 0 && !creating ? (
        <div className="flex flex-1 items-center justify-center">
          <button
            type="button"
            className="text-btn gap-1.5"
            title={t('chapters.newChapter')}
            onClick={() => setCreating(true)}
          >
            {t('chapters.newChapterEmpty')}
          </button>
        </div>
      ) : (
        <ul>
          {chapters.map((chapter) => (
            <li key={chapter.id} className="list-item list-item--row">
              <button
                type="button"
                className="list-item-main"
                onClick={() => navigate(`/book/${bookId}/chapter/${chapter.id}`)}
              >
                {chapter.title}
              </button>
              <div className="list-item-meta">
                <span className="text-sm text-(--text-muted)">{chapter.wordCount}</span>
                <button
                  type="button"
                  className="list-item-delete text-btn text-btn--danger"
                  onClick={() => setPendingDelete(chapter)}
                >
                  {t('common.delete')}
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}

      {pendingDelete && (
        <ConfirmDialog
          title={t('chapters.deleteTitle')}
          description={t('chapters.deleteConfirm', { title: pendingDelete.title })}
          busy={deleting}
          onConfirm={handleConfirmDelete}
          onCancel={() => !deleting && setPendingDelete(null)}
        />
      )}
    </PageShell>
  )
}
