import { useCallback, useEffect, useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import { ConfirmDialog } from '@/components/ConfirmDialog'
import { PageShell } from '@/components/PageShell'
import { useT } from '@/i18n/I18nProvider'
import { api } from '@/lib/api'

export function BookSettingsPage() {
  const t = useT()
  const { bookId } = useParams<{ bookId: string }>()
  const navigate = useNavigate()
  const [name, setName] = useState('')
  const [savedName, setSavedName] = useState('')
  const [path, setPath] = useState('')
  const [saving, setSaving] = useState(false)
  const [confirmOpen, setConfirmOpen] = useState(false)
  const [deleting, setDeleting] = useState(false)

  const load = useCallback(async () => {
    if (!bookId) return
    const data = await api.books.get(bookId)
    if (!data) {
      navigate('/')
      return
    }
    setName(data.name)
    setSavedName(data.name)
    setPath(data.path)
  }, [bookId, navigate])

  useEffect(() => {
    load()
  }, [load])

  const handleSaveName = async () => {
    if (!bookId) return
    setSaving(true)
    try {
      const trimmed = name.trim() || t('common.untitled')
      await api.books.updateMeta(bookId, trimmed)
      setName(trimmed)
      setSavedName(trimmed)
    } finally {
      setSaving(false)
    }
  }

  const handleChangePath = async () => {
    if (!bookId) return
    setSaving(true)
    try {
      const updated = await api.books.setPath(bookId)
      setPath(updated.path)
    } catch (err) {
      window.alert(err instanceof Error ? err.message : t('bookSettings.pathChangeFailed'))
    } finally {
      setSaving(false)
    }
  }

  const handleConfirmDelete = async () => {
    if (!bookId) return
    setDeleting(true)
    try {
      await api.books.delete(bookId)
      navigate('/')
    } catch (err) {
      window.alert(err instanceof Error ? err.message : t('bookSettings.deleteFailed'))
      setDeleting(false)
    }
  }

  if (!bookId) return null

  return (
    <PageShell
      title={t('bookSettings.title')}
      backTo={`/book/${bookId}`}
      right={
        <button
          type="button"
          className="text-btn text-btn--danger"
          onClick={() => setConfirmOpen(true)}
          disabled={saving || deleting}
        >
          {t('bookSettings.deleteBook')}
        </button>
      }
    >
      <div>
        <div className="setting-row">
          <label htmlFor="bookName">{t('bookSettings.name')}</label>
          <input
            id="bookName"
            type="text"
            value={name}
            onChange={(e) => setName(e.target.value)}
            onBlur={handleSaveName}
            className="flex-1 border-b border-(--border) py-1 text-right"
            disabled={saving}
          />
        </div>
        <div className="setting-row">
          <span>{t('bookSettings.savePath')}</span>
          <div className="setting-control min-w-0 max-w-[75%] flex-1 justify-end">
            <span className="min-w-0 truncate text-sm text-(--text-muted)" title={path}>
              {path}
            </span>
            <button
              type="button"
              className="shrink-0 text-(--text-primary) transition-opacity hover:opacity-70"
              onClick={handleChangePath}
              disabled={saving}
            >
              {t('bookSettings.changePath')}
            </button>
          </div>
        </div>
      </div>

      {confirmOpen && (
        <ConfirmDialog
          title={t('bookSettings.deleteTitle')}
          description={t('bookSettings.deleteDescription')}
          requireText={savedName}
          requireTextLabel={
            <>
              {t('bookSettings.confirmDeleteLabel')}
              <span className="confirm-dialog-require-name">「{savedName}」</span>
            </>
          }
          wide
          busy={deleting}
          onConfirm={handleConfirmDelete}
          onCancel={() => !deleting && setConfirmOpen(false)}
        />
      )}
    </PageShell>
  )
}
