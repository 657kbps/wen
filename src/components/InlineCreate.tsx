import { useEffect, useRef, useState } from 'react'

type Props = {
  placeholder: string
  onSubmit: (value: string) => void
  onCancel: () => void
}

export function InlineCreate({ placeholder, onSubmit, onCancel }: Props) {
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
        确定
      </button>
      <button type="button" className="text-btn" onClick={onCancel}>
        取消
      </button>
    </div>
  )
}
