import { useCallback, useEffect, useState } from 'react'
import { useNavigate } from 'react-router-dom'
import { InlineCreate } from '@/components/InlineCreate'
import { PageShell } from '@/components/PageShell'
import { useT } from '@/i18n/I18nProvider'
import { api } from '@/lib/api'
import type { LibraryBook } from '@/lib/types'

export function HomePage() {
  const t = useT()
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

  useEffect(() => {
    document.title = t('brand.name')
  }, [t])

  const handleCreate = async (name: string) => {
    setCreating(false)
    const book = await api.books.create(name || t('common.untitled'))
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
          <span>{t('brand.name')}</span>
          {version && (
            <span className="text-xs font-normal text-(--text-muted)">v{version}</span>
          )}
        </>
      }
      right={
        <>
          <button type="button" className="text-btn" onClick={() => navigate('/stats')}>
            {t('common.stats')}
          </button>
          <button type="button" className="text-btn" onClick={() => navigate('/settings')}>
            {t('common.settings')}
          </button>
          <button
            type="button"
            className="text-btn"
            onClick={() => setCreating(true)}
            aria-label={t('home.newBook')}
            title={t('home.newBook')}
          >
            {t('common.create')}
          </button>
        </>
      }
    >
      {creating && (
        <InlineCreate
          placeholder={t('home.bookNamePlaceholder')}
          onSubmit={handleCreate}
          onCancel={() => setCreating(false)}
        />
      )}

      {loading ? (
        <div className="flex flex-1 items-center justify-center">
          <p className="text-sm text-(--text-muted)">{t('common.loading')}</p>
        </div>
      ) : books.length === 0 && !creating ? (
        <div className="flex flex-1 items-center justify-center">
          <button
            type="button"
            className="text-btn gap-1.5"
            title={t('home.newBook')}
            onClick={() => setCreating(true)}
          >
            {t('home.newBookEmpty')}
          </button>
        </div>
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
