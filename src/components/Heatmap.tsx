import { useMemo } from 'react'
import { useT } from '@/i18n/I18nProvider'

interface HeatmapProps {
  days: Record<string, number>
}

const WEEKS = 53
const DAYS_PER_WEEK = 7

function formatDate(date: Date): string {
  const y = date.getFullYear()
  const m = String(date.getMonth() + 1).padStart(2, '0')
  const d = String(date.getDate()).padStart(2, '0')
  return `${y}-${m}-${d}`
}

function getLevel(count: number, max: number): number {
  if (count <= 0) return 0
  if (max <= 0) return 0
  const ratio = count / max
  if (ratio < 0.25) return 1
  if (ratio < 0.5) return 2
  if (ratio < 0.75) return 3
  return 4
}

export function Heatmap({ days }: HeatmapProps) {
  const t = useT()

  const { grid, maxCount } = useMemo(() => {
    const today = new Date()
    today.setHours(0, 0, 0, 0)

    const totalDays = WEEKS * DAYS_PER_WEEK
    const start = new Date(today)
    start.setDate(start.getDate() - totalDays + 1)

    const dayOfWeek = start.getDay()
    start.setDate(start.getDate() - dayOfWeek)

    const cells: { date: string; count: number }[] = []
    let max = 0

    for (let i = 0; i < totalDays + dayOfWeek; i++) {
      const d = new Date(start)
      d.setDate(start.getDate() + i)
      if (d > today) break

      const key = formatDate(d)
      const count = days[key] ?? 0
      if (count > max) max = count
      cells.push({ date: key, count })
    }

    const weeks: { date: string; count: number }[][] = []
    for (let w = 0; w < cells.length; w += DAYS_PER_WEEK) {
      weeks.push(cells.slice(w, w + DAYS_PER_WEEK))
    }

    return { grid: weeks, maxCount: max }
  }, [days])

  return (
    <div className="overflow-x-auto">
      <div className="inline-flex gap-0.75">
        {grid.map((week, wi) => (
          <div key={wi} className="flex flex-col gap-0.75">
            {week.map((day) => (
              <div
                key={day.date}
                className="heatmap-cell"
                data-level={getLevel(day.count, maxCount)}
                title={t('heatmap.dayTooltip', {
                  date: day.date,
                  count: day.count,
                  formatted: day.count.toLocaleString()
                })}
              />
            ))}
          </div>
        ))}
      </div>
    </div>
  )
}
