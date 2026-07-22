import { useEffect, useState } from 'react'
import { PageShell } from '@/components/PageShell'
import { Heatmap } from '@/components/Heatmap'
import { api } from '@/lib/api'
import type { StatsData } from '@/lib/types'

export function StatsPage() {
  const [stats, setStats] = useState<StatsData | null>(null)

  useEffect(() => {
    api.stats.get().then(setStats)
  }, [])

  if (!stats) return null

  return (
    <PageShell title="统计" backTo="/">
      <div className="space-y-8">
        <div className="space-y-6">
          <div>
            <p className="text-sm text-(--text-muted)">已保存总字数</p>
            <p className="mt-1 text-3xl font-light">{stats.savedWords.toLocaleString()}</p>
          </div>
          <div>
            <p className="text-sm text-(--text-muted)">输入总字数</p>
            <p className="mt-1 text-3xl font-light">{stats.totalWords.toLocaleString()}</p>
          </div>
        </div>
        <div>
          <p className="mb-4 text-sm text-(--text-muted)">近一年</p>
          <Heatmap days={stats.days} />
        </div>
      </div>
    </PageShell>
  )
}
