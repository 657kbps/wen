import type { JSONContent } from '@tiptap/core'

/** Split pasted plain text into lines; strip a single trailing newline. */
export function splitPastedLines(text: string): string[] {
  const lines = text.split(/\r?\n/)
  while (lines.length > 1 && lines.at(-1) === '') {
    lines.pop()
  }
  return lines
}

/** Paragraph nodes for one line per paragraph (document load). */
export function plainTextToParagraphs(text: string): JSONContent[] {
  return splitPastedLines(text).map((line) => ({
    type: 'paragraph',
    content: line ? [{ type: 'text', text: line }] : []
  }))
}

/** Convert plain text (lines separated by `\n`) to a TipTap document. */
export function plainTextToDoc(text: string): JSONContent {
  return {
    type: 'doc',
    content: plainTextToParagraphs(text)
  }
}
