import {
  useEffect,
  useRef,
  useState,
  type TransitionEvent
} from 'react'

type Phase = 'idle' | 'out' | 'swap' | 'in'

type Props = {
  value: string
  className?: string
}

const FADE_MS = 100

export function SequentialFadeText({ value, className }: Props) {
  const [shown, setShown] = useState(value)
  const [phase, setPhase] = useState<Phase>('idle')
  const pendingRef = useRef(value)
  const phaseRef = useRef<Phase>('idle')
  const shownRef = useRef(value)
  const timerRef = useRef<ReturnType<typeof setTimeout> | null>(null)

  phaseRef.current = phase
  shownRef.current = shown

  useEffect(() => {
    pendingRef.current = value
    if (value === shownRef.current) return

    // First reveal after blank: appear immediately (e.g. editor page enter).
    if (shownRef.current === '' && value !== '') {
      setShown(value)
      shownRef.current = value
      setPhase('idle')
      return
    }

    if (phaseRef.current === 'idle') {
      setPhase('out')
    }
  }, [value])

  useEffect(() => {
    return () => {
      if (timerRef.current) clearTimeout(timerRef.current)
    }
  }, [])

  const clearTimer = () => {
    if (timerRef.current) {
      clearTimeout(timerRef.current)
      timerRef.current = null
    }
  }

  const finishOut = () => {
    if (phaseRef.current !== 'out') return
    const next = pendingRef.current
    setShown(next)
    shownRef.current = next
    setPhase('swap')
  }

  const finishIn = () => {
    if (phaseRef.current !== 'in') return
    if (pendingRef.current !== shownRef.current) {
      setPhase('out')
      return
    }
    setPhase('idle')
  }

  const onTransitionEnd = (e: TransitionEvent<HTMLSpanElement>) => {
    if (e.propertyName !== 'opacity') return
    clearTimer()
    if (phaseRef.current === 'out') finishOut()
    else if (phaseRef.current === 'in') finishIn()
  }

  useEffect(() => {
    if (phase !== 'swap') return
    const id = requestAnimationFrame(() => {
      setPhase('in')
    })
    return () => cancelAnimationFrame(id)
  }, [phase])

  useEffect(() => {
    clearTimer()
    if (phase !== 'out' && phase !== 'in') return

    timerRef.current = setTimeout(() => {
      if (phaseRef.current === 'out') finishOut()
      else if (phaseRef.current === 'in') finishIn()
    }, FADE_MS + 50)

    return clearTimer
  }, [phase])

  const faded = phase === 'out' || phase === 'swap'

  return (
    <span
      className={[
        'sequential-fade-text',
        faded ? 'is-faded' : '',
        className
      ]
        .filter(Boolean)
        .join(' ')}
      onTransitionEnd={onTransitionEnd}
    >
      {shown}
    </span>
  )
}
