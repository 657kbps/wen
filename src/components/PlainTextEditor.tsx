import { useRef } from 'react'
import { EditorContent, useEditor } from '@tiptap/react'
import Document from '@tiptap/extension-document'
import History from '@tiptap/extension-history'
import Paragraph from '@tiptap/extension-paragraph'
import Text from '@tiptap/extension-text'
import { plainTextToDoc } from '@/lib/editorText'
import type { AppSettings } from '@/lib/types'

type Props = {
  initialText: string
  settings: AppSettings
  onChange: (text: string) => void
}

export function PlainTextEditor({ initialText, settings, onChange }: Props) {
  const onChangeRef = useRef(onChange)
  onChangeRef.current = onChange

  const editor = useEditor({
    extensions: [Document, Paragraph, Text, History],
    content: plainTextToDoc(initialText),
    autofocus: 'end',
    enableInputRules: false,
    enablePasteRules: false,
    onUpdate({ editor: updated }) {
      onChangeRef.current(updated.getText({ blockSeparator: '\n' }))
    },
    editorProps: {
      attributes: {
        class: 'editor-prosemirror',
        spellcheck: 'false'
      },
    }
  })

  const focusEditor = () => {
    editor?.chain().focus('end').run()
  }

  return (
    <div
      className="editor-text"
      style={{
        fontFamily: settings.editorFont,
        fontSize: `${settings.editorFontSize}px`,
        lineHeight: settings.lineHeight,
        letterSpacing: '0.02em',
        ['--paragraph-spacing' as string]: `${settings.paragraphSpacing}em`
      }}
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) {
          e.preventDefault()
          focusEditor()
        }
      }}
    >
      <EditorContent
        editor={editor}
        className="editor-content"
        onMouseDown={(e) => {
          if (e.target === e.currentTarget) {
            e.preventDefault()
            focusEditor()
          }
        }}
      />
    </div>
  )
}
