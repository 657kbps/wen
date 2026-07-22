import { useCallback, useEffect, useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import { ConfirmDialog } from '@/components/ConfirmDialog'
import { InlineCreate } from '@/components/InlineCreate'
import { PageShell } from '@/components/PageShell'
import { api } from '@/lib/api'
import type { ChapterMeta } from '@/lib/types'

export function ChaptersPage() {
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
    const chapter = await api.chapters.create(bookId, title || '未命名')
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
            <span className="text-sm text-(--text-muted)">共 {chapters.length} 章</span>
          )}
          <button
            type="button"
            className="text-btn"
            onClick={() => navigate(`/book/${bookId}/settings`)}
          >
            设置
          </button>
          <button
            type="button"
            className="text-btn"
            onClick={() => setCreating(true)}
            aria-label="新建章节"
            title="新建章节"
          >
            新建
          </button>
        </>
      }
    >
      {creating && (
        <InlineCreate
          placeholder="章节标题"
          onSubmit={handleCreate}
          onCancel={() => setCreating(false)}
        />
      )}

      {loading ? (
        <p className="text-md text-(--text-muted)">加载中…</p>
      ) : chapters.length === 0 && !creating ? (
        <button type="button" className="text-btn gap-1.5" title="新建章节" onClick={() => setCreating(true)}>
          + 新建章节
        </button>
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
                  删除
                </button>
              </div>
            </li>
          ))}
        </ul>
      )}

      {pendingDelete && (
        <ConfirmDialog
          title="删除章节"
          description={`确定删除「${pendingDelete.title}」？此操作不可恢复。`}
          busy={deleting}
          onConfirm={handleConfirmDelete}
          onCancel={() => !deleting && setPendingDelete(null)}
        />
      )}
    </PageShell>
  )
}
