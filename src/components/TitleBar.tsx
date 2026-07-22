import { useEffect, useState } from 'react'
import { LuCopy, LuMinus, LuSquare, LuX } from 'react-icons/lu'
import { api } from '@/lib/api'

export function TitleBar() {
  const [isFullscreen, setIsFullscreen] = useState(false)
  const [isMaximized, setIsMaximized] = useState(false)

  useEffect(() => {
    void api.window.isFullscreen().then(setIsFullscreen)
    void api.window.isMaximized().then(setIsMaximized)

    const unsubFullscreen = api.window.onFullscreenChange(setIsFullscreen)
    const unsubMaximized = api.window.onMaximizeChange(setIsMaximized)
    return () => {
      unsubFullscreen()
      unsubMaximized()
    }
  }, [])

  if (isFullscreen) return null

  return (
    <header
      className="titlebar"
      onDoubleClick={() => void api.window.toggleMaximize()}
    >
      <span className="titlebar-drag" aria-hidden />
      <div className="titlebar-controls">
        <button
          type="button"
          className="titlebar-btn"
          onClick={() => void api.window.minimize()}
          aria-label="最小化"
        >
          <LuMinus className="titlebar-icon" aria-hidden />
        </button>
        <button
          type="button"
          className="titlebar-btn"
          onClick={() => void api.window.toggleMaximize()}
          aria-label={isMaximized ? '还原' : '最大化'}
        >
          {isMaximized ? (
            <LuCopy className="titlebar-icon titlebar-icon--resize" aria-hidden />
          ) : (
            <LuSquare className="titlebar-icon titlebar-icon--resize" aria-hidden />
          )}
        </button>
        <button
          type="button"
          className="titlebar-btn titlebar-btn--close"
          onClick={() => void api.window.close()}
          aria-label="关闭"
        >
          <LuX className="titlebar-icon" aria-hidden />
        </button>
      </div>
    </header>
  )
}
