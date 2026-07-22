import { useEffect, useState } from 'react'
import { PageShell } from '@/components/PageShell'
import { Heatmap } from '@/components/Heatmap'
import { useT } from '@/i18n/I18nProvider'
import { api } from '@/lib/api'
import type { StatsData } from '@/lib/types'

export function StatsPage() {
  const t = useT()
  const [stats, setStats] = useState<StatsData | null>(null)

  useEffect(() => {
    api.stats.get().then(setStats)
  }, [])

  if (!stats) return null

  return (
    <PageShell title={t('stats.title')} backTo="/">
      <div className="space-y-8">
        <div className="space-y-6">
          <div>
            <p className="text-sm text-(--text-muted)">{t('stats.savedWords')}</p>
            <p className="mt-1 text-3xl font-light">{stats.savedWords.toLocaleString()}</p>
          </div>
          <div>
            <p className="text-sm text-(--text-muted)">{t('stats.inputWords')}</p>
            <p className="mt-1 text-3xl font-light">{stats.totalWords.toLocaleString()}</p>
          </div>
        </div>
        <div>
          <p className="mb-4 text-sm text-(--text-muted)">{t('stats.lastYear')}</p>
          <Heatmap days={stats.days} />
        </div>
      </div>
    </PageShell>
  )
}
