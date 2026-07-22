import { useCallback, useEffect, useState } from 'react'
import { useNavigate, useParams } from 'react-router-dom'
import { ConfirmDialog } from '@/components/ConfirmDialog'
import { PageShell } from '@/components/PageShell'
import { api } from '@/lib/api'

export function BookSettingsPage() {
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
      const trimmed = name.trim() || '未命名'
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
      window.alert(err instanceof Error ? err.message : '路径更改失败')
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
      window.alert(err instanceof Error ? err.message : '删除失败')
      setDeleting(false)
    }
  }

  if (!bookId) return null

  return (
    <PageShell
      title="书籍设置"
      backTo={`/book/${bookId}`}
      right={
        <button
          type="button"
          className="text-btn text-btn--danger"
          onClick={() => setConfirmOpen(true)}
          disabled={saving || deleting}
        >
          删除书籍
        </button>
      }
    >
      <div>
        <div className="setting-row">
          <label htmlFor="bookName">名称</label>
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
          <span>保存路径</span>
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
              修改
            </button>
          </div>
        </div>
      </div>

      {confirmOpen && (
        <ConfirmDialog
          title="删除书籍"
          description="删除后书籍及其全部章节将从本地移除，且不可恢复。"
          requireText={savedName}
          requireTextLabel={
            <>
              请输入书籍名称以确认删除：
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
