import { LuPlus } from 'react-icons/lu'
import { useCallback, useEffect, useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { InlineCreate } from '@/components/InlineCreate'
import { PageShell } from '@/components/PageShell'
import { api } from '@/lib/api'
import type { LibraryBook } from '@/lib/types'

export function HomePage() {
  const navigate = useNavigate()
  const [books, setBooks] = useState<LibraryBook[]>([])
  const [loading, setLoading] = useState(true)
  const [creating, setCreating] = useState(false)
  const [version, setVersion] = useState('')

  const loadBooks = useCallback(async () => {
    const list = await api.books.list()
    setBooks(list)
    setLoading(false)
  }, [])

  useEffect(() => {
    loadBooks()
    api.app.getVersion().then(setVersion)
  }, [loadBooks])

  const handleCreate = async (name: string) => {
    setCreating(false)
    const book = await api.books.create(name || '未命名')
    if (book) {
      await loadBooks()
      navigate(`/book/${book.id}`)
    }
  }

  const handleOpen = async (book: LibraryBook) => {
    await api.books.open(book.id)
    navigate(`/book/${book.id}`)
  }

  return (
    <PageShell
      title={
        <>
          <span>Just Write It</span>
          {version && (
            <span className="text-xs font-normal text-(--text-muted)">v{version}</span>
          )}
        </>
      }
      right={
        <>
          <button type="button" className="text-btn" onClick={() => navigate('/stats')}>
            统计
          </button>
          <button type="button" className="text-btn" onClick={() => navigate('/settings')}>
            设置
          </button>
          <button
            type="button"
            className="icon-btn"
            onClick={() => setCreating(true)}
            aria-label="新建书籍"
            title="新建书籍"
          >
            <LuPlus className="icon-md" aria-hidden />
          </button>
        </>
      }
    >
      {creating && (
        <InlineCreate
          placeholder="书籍名称"
          onSubmit={handleCreate}
          onCancel={() => setCreating(false)}
        />
      )}

      {loading ? (
        <p className="text-sm text-(--text-muted)">加载中…</p>
      ) : books.length === 0 && !creating ? (
        <button type="button" className="text-btn inline-flex items-center gap-1.5" onClick={() => setCreating(true)}>
          <LuPlus className="icon-sm" aria-hidden />
          新建书籍
        </button>
      ) : (
        <ul>
          {books.map((book) => (
            <li key={book.id}>
              <button
                type="button"
                className="list-item w-full text-left"
                onClick={() => handleOpen(book)}
              >
                <span>{book.name}</span>
              </button>
            </li>
          ))}
        </ul>
      )}
    </PageShell>
  )
}
