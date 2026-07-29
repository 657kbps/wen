import { useLayoutEffect, useRef } from 'react'
import { EditorContent, useEditor } from '@tiptap/react'
import Document from '@tiptap/extension-document'
import History from '@tiptap/extension-history'
import Paragraph from '@tiptap/extension-paragraph'
import Text from '@tiptap/extension-text'
import { plainTextToDoc } from '@/lib/editorText'
import {
  scheduleCenterActiveLine,
  scrollActiveLineIntoCenter
} from '@/lib/scrollActiveLineIntoCenter'
import type { AppSettings } from '@/lib/types'

type Props = {
  initialText: string
  settings: AppSettings
  onChange: (text: string) => void
}

export function PlainTextEditor({ initialText, settings, onChange }: Props) {
  const onChangeRef = useRef(onChange)
  onChangeRef.current = onChange
  const editorRef = useRef<ReturnType<typeof useEditor>>(null)

  const editor = useEditor({
    extensions: [Document, Paragraph, Text, History],
    content: plainTextToDoc(initialText),
    autofocus: false,
    enableInputRules: false,
    enablePasteRules: false,
    onCreate({ editor: created }) {
      editorRef.current = created
    },
    onUpdate({ editor: updated }) {
      onChangeRef.current(updated.getText({ blockSeparator: '\n' }))
    },
    editorProps: {
      attributes: {
        class: 'editor-prosemirror',
        spellcheck: 'false'
      },
      handleTextInput() {
        if (editorRef.current) scheduleCenterActiveLine(editorRef.current)
        return false
      },
      handleKeyDown(_view, event) {
        if (event.key === 'Enter' && editorRef.current) {
          scheduleCenterActiveLine(editorRef.current)
        }
        return false
      }
    }
  })

  editorRef.current = editor

  // Focus end + snap active line to center before paint (so header observer sees final scroll).
  useLayoutEffect(() => {
    if (!editor) return
    editor.chain().focus('end').run()
    scrollActiveLineIntoCenter(editor, { behavior: 'auto' })
  }, [editor])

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
