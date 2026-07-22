import { ReactNode } from 'react'
import { LuArrowLeft } from 'react-icons/lu'
import { useNavigate } from 'react-router-dom'
import { useT } from '@/i18n/I18nProvider'

interface PageShellProps {
  title?: ReactNode
  backTo?: string
  backLabel?: string
  right?: ReactNode
  children: ReactNode
  fullHeight?: boolean
  flushHeaderBottom?: boolean
}

export function PageShell({
  title,
  backTo,
  backLabel,
  right,
  children,
  fullHeight,
  flushHeaderBottom
}: PageShellProps) {
  const t = useT()
  const navigate = useNavigate()
  const backAriaLabel = backLabel ?? t('common.back')

  return (
    <div
      className={`flex flex-col bg-(--paper-from) ${fullHeight ? 'h-full' : 'min-h-full'}`}
    >
      <div
        className={`mx-auto flex w-full max-w-4xl flex-1 flex-col px-6 ${
          fullHeight ? 'h-full overflow-hidden' : ''
        }`}
      >
        <header
          className={`page-header flex shrink-0 items-start justify-between${
            flushHeaderBottom ? ' page-header--flush-bottom' : ''
          }`}
        >
          <div className="flex h-(--page-header-content-height) min-w-0 flex-1 items-center gap-3">
            {backTo && (title || backLabel) ? (
              <button
                type="button"
                className="page-back inline-flex max-w-full min-w-0 items-center gap-3 text-left"
                onClick={() => navigate(backTo)}
                aria-label={backAriaLabel}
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
            <div className="page-header-actions flex h-(--page-header-content-height) shrink-0 items-center gap-4">
              {right}
            </div>
          )}
        </header>
        <main className={`flex flex-1 flex-col pb-6 ${fullHeight ? 'overflow-hidden' : ''}`}>
          {children}
        </main>
      </div>
    </div>
  )
}
