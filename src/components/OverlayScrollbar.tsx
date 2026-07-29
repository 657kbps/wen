import {
  useCallback,
  useEffect,
  useRef,
  useState,
  type PointerEvent as ReactPointerEvent,
  type ReactNode
} from 'react'
import { createPortal } from 'react-dom'

const MIN_THUMB = 32
const HIDE_DELAY_MS = 1000

type Metrics = {
  railTop: number
  railHeight: number
  thumbHeight: number
  thumbTop: number
  scrollable: boolean
}

const emptyMetrics: Metrics = {
  railTop: 0,
  railHeight: 0,
  thumbHeight: 0,
  thumbTop: 0,
  scrollable: false
}

type Props = {
  children: ReactNode
  className?: string
  onUserScroll?: () => void
}

export function OverlayScrollbar({ children, className, onUserScroll }: Props) {
  const viewportRef = useRef<HTMLDivElement>(null)
  const hideTimerRef = useRef<ReturnType<typeof setTimeout> | null>(null)
  const onUserScrollRef = useRef(onUserScroll)
  onUserScrollRef.current = onUserScroll
  const dragRef = useRef<{
    startY: number
    startScrollTop: number
    maxScroll: number
    trackTravel: number
  } | null>(null)
  const hoveringRailRef = useRef(false)
  const metricsRef = useRef<Metrics>(emptyMetrics)

  const [metrics, setMetrics] = useState<Metrics>(emptyMetrics)
  const [visible, setVisible] = useState(false)

  const clearHideTimer = useCallback(() => {
    if (hideTimerRef.current) {
      clearTimeout(hideTimerRef.current)
      hideTimerRef.current = null
    }
  }, [])

  const scheduleHide = useCallback(() => {
    clearHideTimer()
    hideTimerRef.current = setTimeout(() => {
      if (!hoveringRailRef.current && !dragRef.current) {
        setVisible(false)
      }
    }, HIDE_DELAY_MS)
  }, [clearHideTimer])

  const show = useCallback(() => {
    setVisible(true)
    if (!hoveringRailRef.current && !dragRef.current) {
      scheduleHide()
    } else {
      clearHideTimer()
    }
  }, [clearHideTimer, scheduleHide])

  const sync = useCallback(() => {
    const el = viewportRef.current
    if (!el) return

    const { scrollTop, scrollHeight, clientHeight } = el
    const rect = el.getBoundingClientRect()
    const maxScroll = scrollHeight - clientHeight
    const scrollable = maxScroll > 1

    if (!scrollable) {
      metricsRef.current = emptyMetrics
      setMetrics(emptyMetrics)
      return
    }

    const thumbHeight = Math.max(
      MIN_THUMB,
      (clientHeight / scrollHeight) * clientHeight
    )
    const trackTravel = clientHeight - thumbHeight
    const thumbTop =
      maxScroll > 0 ? (scrollTop / maxScroll) * trackTravel : 0

    const next: Metrics = {
      railTop: rect.top,
      railHeight: rect.height,
      thumbHeight,
      thumbTop,
      scrollable: true
    }
    metricsRef.current = next
    setMetrics(next)
  }, [])

  useEffect(() => {
    const el = viewportRef.current
    if (!el) return

    sync()

    const onScroll = () => {
      sync()
      show()
    }

    el.addEventListener('scroll', onScroll, { passive: true })
    window.addEventListener('resize', sync)

    const ro = new ResizeObserver(sync)
    ro.observe(el)
    if (el.firstElementChild) ro.observe(el.firstElementChild)

    return () => {
      el.removeEventListener('scroll', onScroll)
      window.removeEventListener('resize', sync)
      ro.disconnect()
      clearHideTimer()
    }
  }, [clearHideTimer, show, sync])

  const onRailEnter = () => {
    hoveringRailRef.current = true
    if (metricsRef.current.scrollable) {
      setVisible(true)
      clearHideTimer()
    }
  }

  const onRailLeave = () => {
    if (dragRef.current) return
    hoveringRailRef.current = false
    scheduleHide()
  }

  const notifyUserScroll = () => {
    onUserScrollRef.current?.()
  }

  const scrollFromThumbTop = (thumbTop: number) => {
    const el = viewportRef.current
    if (!el) return

    const { thumbHeight } = metricsRef.current
    const maxScroll = el.scrollHeight - el.clientHeight
    const trackTravel = el.clientHeight - thumbHeight
    if (trackTravel <= 0 || maxScroll <= 0) return

    const clamped = Math.max(0, Math.min(trackTravel, thumbTop))
    el.scrollTop = (clamped / trackTravel) * maxScroll
    notifyUserScroll()
  }

  const onThumbPointerDown = (e: ReactPointerEvent<HTMLDivElement>) => {
    e.preventDefault()
    e.stopPropagation()
    const el = viewportRef.current
    if (!el) return

    const maxScroll = el.scrollHeight - el.clientHeight
    const trackTravel = el.clientHeight - metricsRef.current.thumbHeight
    dragRef.current = {
      startY: e.clientY,
      startScrollTop: el.scrollTop,
      maxScroll,
      trackTravel
    }
    hoveringRailRef.current = true
    setVisible(true)
    clearHideTimer()
    notifyUserScroll()
    e.currentTarget.setPointerCapture(e.pointerId)
  }

  const onThumbPointerMove = (e: ReactPointerEvent<HTMLDivElement>) => {
    const drag = dragRef.current
    const el = viewportRef.current
    if (!drag || !el || drag.trackTravel <= 0) return

    const deltaY = e.clientY - drag.startY
    const next =
      drag.startScrollTop + (deltaY / drag.trackTravel) * drag.maxScroll
    el.scrollTop = Math.max(0, Math.min(drag.maxScroll, next))
    notifyUserScroll()
  }

  const onThumbPointerUp = (e: ReactPointerEvent<HTMLDivElement>) => {
    if (!dragRef.current) return
    dragRef.current = null
    try {
      e.currentTarget.releasePointerCapture(e.pointerId)
    } catch {
      /* already released */
    }
    if (!hoveringRailRef.current) {
      scheduleHide()
    }
  }

  const onRailPointerDown = (e: ReactPointerEvent<HTMLDivElement>) => {
    if ((e.target as HTMLElement).closest('.overlay-scrollbar-thumb')) return
    e.preventDefault()
    const railRect = e.currentTarget.getBoundingClientRect()
    const thumbTop =
      e.clientY - railRect.top - metricsRef.current.thumbHeight / 2
    scrollFromThumbTop(thumbTop)
    show()
  }

  const rail =
    metrics.scrollable &&
    createPortal(
      <div
        className={`overlay-scrollbar-rail${visible ? ' is-visible' : ''}`}
        style={{ top: metrics.railTop, height: metrics.railHeight }}
        aria-hidden
        onPointerEnter={onRailEnter}
        onPointerLeave={onRailLeave}
        onPointerDown={onRailPointerDown}
      >
        <div
          className="overlay-scrollbar-thumb"
          style={{ height: metrics.thumbHeight, top: metrics.thumbTop }}
          onPointerDown={onThumbPointerDown}
          onPointerMove={onThumbPointerMove}
          onPointerUp={onThumbPointerUp}
          onPointerCancel={onThumbPointerUp}
        />
      </div>,
      document.body
    )

  return (
    <>
      <div
        ref={viewportRef}
        className={['editor-scroll', 'h-full', 'min-h-0', 'overflow-auto', className]
          .filter(Boolean)
          .join(' ')}
      >
        {children}
      </div>
      {rail}
    </>
  )
}
