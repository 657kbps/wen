import type { Editor } from '@tiptap/core'

const rafIds = new WeakMap<Editor, number>()

function getScrollContainer(editor: Editor): HTMLElement | null {
  return editor.view.dom.closest('.editor-scroll')
}

type ScrollCenterOptions = {
  behavior?: ScrollBehavior
}

export function scrollActiveLineIntoCenter(
  editor: Editor,
  options: ScrollCenterOptions = {}
): void {
  const { behavior = 'smooth' } = options
  const { selection } = editor.state
  if (!selection.empty) return

  const scrollEl = getScrollContainer(editor)
  if (!scrollEl) return

  const caret = editor.view.coordsAtPos(selection.head)
  const caretHeight = caret.bottom - caret.top
  const scrollRect = scrollEl.getBoundingClientRect()

  const target =
    scrollEl.scrollTop +
    (caret.top - scrollRect.top) -
    scrollRect.height / 2 +
    caretHeight / 2

  scrollEl.scrollTo({ top: Math.max(0, target), behavior })
}

export function scheduleCenterActiveLine(
  editor: Editor,
  options: ScrollCenterOptions = {}
): void {
  const existing = rafIds.get(editor)
  if (existing !== undefined) {
    cancelAnimationFrame(existing)
  }

  const id = requestAnimationFrame(() => {
    rafIds.delete(editor)
    scrollActiveLineIntoCenter(editor, options)
  })

  rafIds.set(editor, id)
}
