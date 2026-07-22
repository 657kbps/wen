import type { CSSProperties } from 'react'

type Props = {
  id?: string
  min: number
  max: number
  step?: number
  value: number
  onChange: (value: number) => void
  className?: string
}

export function Slider({ id, min, max, step = 1, value, onChange, className }: Props) {
  const pct = max === min ? 0 : ((value - min) / (max - min)) * 100

  return (
    <input
      id={id}
      type="range"
      className={`ui-slider ${className ?? ''}`}
      min={min}
      max={max}
      step={step}
      value={value}
      style={{ '--slider-pct': `${pct}%` } as CSSProperties}
      onChange={(e) => onChange(Number(e.target.value))}
    />
  )
}
