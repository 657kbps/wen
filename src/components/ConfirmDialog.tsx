import { useEffect, useId, useRef, useState, type ReactNode } from 'react'
import { useT } from '@/i18n/I18nProvider'

type Props = {
  title: string
  description?: ReactNode
  confirmLabel?: string
  cancelLabel?: string
  /** When set, confirm stays disabled until input matches exactly. */
  requireText?: string
  requireTextLabel?: ReactNode
  requireTextPlaceholder?: string
  danger?: boolean
  busy?: boolean
  wide?: boolean
  onConfirm: () => void
  onCancel: () => void
}

export function ConfirmDialog({
  title,
  description,
  confirmLabel,
  cancelLabel,
  requireText,
  requireTextLabel,
  requireTextPlaceholder,
  danger = true,
  busy = false,
  wide = false,
  onConfirm,
  onCancel
}: Props) {
  const t = useT()
  const titleId = useId()
  const inputRef = useRef<HTMLInputElement>(null)
  const [typed, setTyped] = useState('')
  const canConfirm = !requireText || typed === requireText
  const resolvedConfirmLabel = confirmLabel ?? t('common.delete')
  const resolvedCancelLabel = cancelLabel ?? t('common.cancel')

  useEffect(() => {
    if (requireText) {
      inputRef.current?.focus()
    }
  }, [requireText])

  useEffect(() => {
    const onKeyDown = (e: KeyboardEvent) => {
      if (e.key === 'Escape' && !busy) onCancel()
    }
    window.addEventListener('keydown', onKeyDown)
    return () => window.removeEventListener('keydown', onKeyDown)
  }, [busy, onCancel])

  return (
    <div className="confirm-dialog-backdrop" role="presentation" onClick={() => !busy && onCancel()}>
      <div
        className={`confirm-dialog${wide ? ' confirm-dialog--wide' : ''}`}
        role="alertdialog"
        aria-modal="true"
        aria-labelledby={titleId}
        onClick={(e) => e.stopPropagation()}
      >
        <h2 id={titleId} className="confirm-dialog-title">
          {title}
        </h2>
        {description && <div className="confirm-dialog-desc">{description}</div>}
        {requireText && (
          <label className="confirm-dialog-field">
            <span>
              {requireTextLabel ?? (
                <>
                  {t('dialogs.confirmName')}
                  <span className="confirm-dialog-require-name">{requireText}</span>
                </>
              )}
            </span>
            <input
              ref={inputRef}
              type="text"
              value={typed}
              placeholder={requireTextPlaceholder ?? requireText}
              disabled={busy}
              onChange={(e) => setTyped(e.target.value)}
              onKeyDown={(e) => {
                if (e.key === 'Enter' && canConfirm && !busy) onConfirm()
              }}
            />
          </label>
        )}
        <div className="confirm-dialog-actions">
          <button type="button" className="text-btn" onClick={onCancel} disabled={busy}>
            {resolvedCancelLabel}
          </button>
          <button
            type="button"
            className={danger ? 'text-btn text-btn--danger' : 'text-btn'}
            onClick={onConfirm}
            disabled={!canConfirm || busy}
          >
            {resolvedConfirmLabel}
          </button>
        </div>
      </div>
    </div>
  )
}
