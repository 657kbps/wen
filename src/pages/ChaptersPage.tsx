import { LuPlus } from 'react-icons/lu'
import { useCallback, useEffect, useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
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
            className="icon-btn"
            onClick={() => setCreating(true)}
            aria-label="新建章节"
            title="新建章节"
          >
            <LuPlus className="icon-md" aria-hidden />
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
        <p className="text-sm text-(--text-muted)">加载中…</p>
      ) : chapters.length === 0 && !creating ? (
        <button type="button" className="text-btn inline-flex items-center gap-1.5" onClick={() => setCreating(true)}>
          <LuPlus className="icon-sm" aria-hidden />
          新建章节
        </button>
      ) : (
        <ul>
          {chapters.map((chapter) => (
            <li key={chapter.id}>
              <button
                type="button"
                className="list-item w-full text-left"
                onClick={() => navigate(`/book/${bookId}/chapter/${chapter.id}`)}
              >
                <span>{chapter.title}</span>
                <span className="text-sm text-(--text-muted)">{chapter.wordCount}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </PageShell>
  )
}
