import { useEffect } from 'react'
import { HashRouter, Route, Routes } from 'react-router-dom'
import { HomePage } from '@/pages/HomePage'
import { ChaptersPage } from '@/pages/ChaptersPage'
import { ChapterEditorPage } from '@/pages/ChapterEditorPage'
import { AppSettingsPage } from '@/pages/AppSettingsPage'
import { BookSettingsPage } from '@/pages/BookSettingsPage'
import { StatsPage } from '@/pages/StatsPage'
import { api } from '@/lib/api'
import { applySettingsToDom } from '@/lib/applySettings'

function SettingsLoader() {
  useEffect(() => {
    api.settings.get().then(applySettingsToDom)
  }, [])
  return null
}

export default function App() {
  return (
    <HashRouter>
      <SettingsLoader />
      <Routes>
        <Route path="/" element={<HomePage />} />
        <Route path="/book/:bookId" element={<ChaptersPage />} />
        <Route path="/book/:bookId/chapter/:chapterId" element={<ChapterEditorPage />} />
        <Route path="/book/:bookId/settings" element={<BookSettingsPage />} />
        <Route path="/settings" element={<AppSettingsPage />} />
        <Route path="/stats" element={<StatsPage />} />
      </Routes>
    </HashRouter>
  )
}
