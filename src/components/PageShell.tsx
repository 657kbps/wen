import { ReactNode } from 'react'
import { LuArrowLeft } from 'react-icons/lu'
import { useNavigate } from 'react-router-dom'
import { OverlayScrollbar } from '@/components/OverlayScrollbar'
import { useT } from '@/i18n/I18nProvider'

interface PageShellProps {
  title?: ReactNode
  backTo?: string
  backLabel?: string
  right?: ReactNode
  children: ReactNode
  flushHeaderBottom?: boolean
  /** When false, fade out header chrome (back + actions). Defaults to true. */
  chromeVisible?: boolean
  /** Top/bottom edge fades over the scroll viewport (editor). */
  fadeEdges?: boolean
  onUserScroll?: () => void
  contentClassName?: string
}

export function PageShell({
  title,
  backTo,
  backLabel,
  right,
  children,
  flushHeaderBottom,
  chromeVisible = true,
  fadeEdges = false,
  onUserScroll,
  contentClassName
}: PageShellProps) {
  const t = useT()
  const navigate = useNavigate()
  const backAriaLabel = backLabel ?? t('common.back')
  const chromeClass = `editor-header-chrome${chromeVisible ? '' : ' is-hidden'}`

  const header = (
    <header
      className={`page-header flex shrink-0 items-start justify-between${
        flushHeaderBottom ? ' page-header--flush-bottom' : ''
      }`}
    >
      <div
        className={`flex h-(--page-header-content-height) min-w-0 flex-1 items-center gap-3 ${chromeClass}`}
      >
        {backTo && (title || backLabel) ? (
          <button
            type="button"
            className="page-back inline-flex max-w-full min-w-0 items-center gap-3 text-left"
            onClick={() => navigate(backTo)}
            aria-label={backAriaLabel}
            tabIndex={chromeVisible ? undefined : -1}
          >
            <LuArrowLeft className="icon-sm shrink-0" aria-hidden />
            <span
              className="page-title min-w-0 truncate"
              role="heading"
              aria-level={1}
            >
              {title ?? backLabel}
            </span>
          </button>
        ) : (
          <>
            {backTo && (
              <button
                type="button"
                className="page-back flex shrink-0 items-center"
                onClick={() => navigate(backTo)}
                aria-label={backAriaLabel}
                tabIndex={chromeVisible ? undefined : -1}
              >
                <LuArrowLeft className="icon-sm shrink-0" aria-hidden />
              </button>
            )}
            {!backTo && title && (
              <div
                className="page-title flex min-w-0 flex-1 items-baseline gap-2"
                role="heading"
                aria-level={1}
              >
                {title}
              </div>
            )}
          </>
        )}
      </div>
      {right && (
        <div
          className={`page-header-actions flex h-(--page-header-content-height) shrink-0 items-center gap-4 ${chromeClass}`}
        >
          {right}
        </div>
      )}
    </header>
  )

  return (
    <div className="flex h-full flex-col bg-(--paper-from)">
      <div className="mx-auto w-full max-w-4xl shrink-0 px-6">{header}</div>
      <main
        className={`flex min-h-0 flex-1 flex-col overflow-hidden ${
          fadeEdges ? 'pb-16' : 'pb-6'
        }`}
      >
        <div className="page-scroll-shell relative h-full min-h-0">
          {fadeEdges && (
            <>
              <div className="page-scroll-fade page-scroll-fade--top" aria-hidden />
              <div className="page-scroll-fade page-scroll-fade--bottom" aria-hidden />
            </>
          )}
          <OverlayScrollbar onUserScroll={onUserScroll}>
            <div
              className={[
                'page-scroll-inner',
                'mx-auto',
                'w-full',
                'max-w-4xl',
                'px-6',
                contentClassName
              ]
                .filter(Boolean)
                .join(' ')}
            >
              {children}
            </div>
          </OverlayScrollbar>
        </div>
      </main>
    </div>
  )
}
