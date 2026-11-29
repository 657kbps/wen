export const en = {
  brand: {
    name: 'Wen'
  },
  common: {
    loading: 'Loading…',
    create: 'Create',
    delete: 'Delete',
    cancel: 'Cancel',
    confirm: 'OK',
    back: 'Back',
    settings: 'Settings',
    stats: 'Stats',
    untitled: 'Untitled',
    untitledChapter: 'Untitled chapter',
    resetDefault: 'Reset to default'
  },
  home: {
    newBook: 'New book',
    newBookEmpty: '+ New book',
    bookNamePlaceholder: 'Book name'
  },
  chapters: {
    count: {
      one: '{count} chapter',
      other: '{count} chapters'
    },
    newChapter: 'New chapter',
    newChapterEmpty: '+ New chapter',
    titlePlaceholder: 'Chapter title',
    deleteTitle: 'Delete chapter',
    deleteConfirm: 'Delete “{title}”? This cannot be undone.'
  },
  bookSettings: {
    title: 'Book settings',
    name: 'Name',
    savePath: 'Save path',
    changePath: 'Change',
    deleteBook: 'Delete book',
    deleteTitle: 'Delete book',
    deleteDescription:
      'The book and all its chapters will be removed from this device. This cannot be undone.',
    confirmDeleteLabel: 'Type the book name to confirm deletion:',
    pathChangeFailed: 'Failed to change path',
    deleteFailed: 'Failed to delete'
  },
  editor: {
    wordCount: {
      one: '{formatted} word',
      other: '{formatted} words'
    },
    fullscreen: 'Fullscreen',
    exitFullscreen: 'Exit fullscreen',
    fullscreenTitle: 'Fullscreen (F11)',
    exitFullscreenTitle: 'Exit fullscreen (F11)',
    titlePlaceholder: 'Chapter title'
  },
  stats: {
    title: 'Stats',
    savedWords: 'Total saved words',
    inputWords: 'Total typed words',
    lastYear: 'Last year'
  },
  appSettings: {
    title: 'Settings',
    appearance: 'Appearance',
    colorModeLight: 'Light',
    colorModeDark: 'Dark',
    followSystem: 'Follow system',
    language: 'Language',
    themeColor: 'Theme color',
    uiFont: 'UI font',
    uiFontSize: 'UI font size',
    editorFont: 'Editor font',
    editorFontSize: 'Editor font size',
    lineHeight: 'Line height',
    paragraphSpacing: 'Paragraph spacing'
  },
  titleBar: {
    minimize: 'Minimize',
    maximize: 'Maximize',
    restore: 'Restore',
    close: 'Close'
  },
  dialogs: {
    confirmName: 'Type the following name to confirm'
  },
  heatmap: {
    dayTooltip: {
      one: '{date}: {formatted} word',
      other: '{date}: {formatted} words'
    }
  },
  errors: {
    apiUnavailable: 'Electron API is unavailable',
    bookNotFound: 'Book not found',
    bookDataNotFound: 'Book data not found',
    chapterNotFound: 'Chapter not found',
    targetExists: 'Book data already exists at the target location'
  },
  native: {
    chooseBookPath: 'Choose where to save the book',
    chooseNewPath: 'Choose a new save location'
  }
} as const
