import { useEffect, useRef, useState } from 'react'
import { useT } from '@/i18n/I18nProvider'

type Props = {
  placeholder: string
  onSubmit: (value: string) => void
  onCancel: () => void
}

export function InlineCreate({ placeholder, onSubmit, onCancel }: Props) {
  const t = useT()
  const [value, setValue] = useState('')
  const inputRef = useRef<HTMLInputElement>(null)

  useEffect(() => {
    inputRef.current?.focus()
  }, [])

  const submit = () => {
    onSubmit(value.trim())
  }

  return (
    <div className="flex items-center gap-3 py-3 border-b border-(--border)">
      <input
        ref={inputRef}
        type="text"
        className="flex-1 min-w-0"
        placeholder={placeholder}
        value={value}
        onChange={(e) => setValue(e.target.value)}
        onKeyDown={(e) => {
          if (e.key === 'Enter') submit()
          if (e.key === 'Escape') onCancel()
        }}
      />
      <button type="button" className="text-btn" onClick={submit}>
        {t('common.confirm')}
      </button>
      <button type="button" className="text-btn" onClick={onCancel}>
        {t('common.cancel')}
      </button>
    </div>
  )
}
