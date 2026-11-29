export const zhCN = {
  brand: {
    name: '文'
  },
  common: {
    loading: '加载中…',
    create: '新建',
    delete: '删除',
    cancel: '取消',
    confirm: '确定',
    back: '返回',
    settings: '设置',
    stats: '统计',
    untitled: '未命名',
    untitledChapter: '未命名章节',
    resetDefault: '重置为默认'
  },
  home: {
    newBook: '新建书籍',
    newBookEmpty: '+ 新建书籍',
    bookNamePlaceholder: '书籍名称'
  },
  chapters: {
    count: '共 {count} 章',
    newChapter: '新建章节',
    newChapterEmpty: '+ 新建章节',
    titlePlaceholder: '章节标题',
    deleteTitle: '删除章节',
    deleteConfirm: '确定删除「{title}」？此操作不可恢复。'
  },
  bookSettings: {
    title: '书籍设置',
    name: '名称',
    savePath: '保存路径',
    changePath: '修改',
    deleteBook: '删除书籍',
    deleteTitle: '删除书籍',
    deleteDescription: '删除后书籍及其全部章节将从本地移除，且不可恢复。',
    confirmDeleteLabel: '请输入书籍名称以确认删除：',
    pathChangeFailed: '路径更改失败',
    deleteFailed: '删除失败'
  },
  editor: {
    wordCount: '{formatted} 字',
    fullscreen: '全屏',
    exitFullscreen: '退出全屏',
    fullscreenTitle: '全屏 (F11)',
    exitFullscreenTitle: '退出全屏 (F11)',
    titlePlaceholder: '章节标题'
  },
  stats: {
    title: '统计',
    savedWords: '已保存总字数',
    inputWords: '输入总字数',
    lastYear: '近一年'
  },
  appSettings: {
    title: '设置',
    appearance: '外观',
    colorModeLight: '浅色',
    colorModeDark: '深色',
    colorModeSystem: '跟随系统',
    language: '语言',
    themeColor: '主题颜色',
    uiFont: '界面字体',
    uiFontSize: '界面字号',
    editorFont: '编辑字体',
    editorFontSize: '编辑字号',
    lineHeight: '行距',
    paragraphSpacing: '段距'
  },
  titleBar: {
    minimize: '最小化',
    maximize: '最大化',
    restore: '还原',
    close: '关闭'
  },
  dialogs: {
    confirmName: '请输入以下名称以确认'
  },
  heatmap: {
    dayTooltip: '{date}：{formatted} 字'
  },
  errors: {
    apiUnavailable: 'Electron API 不可用',
    bookNotFound: '书籍不存在',
    bookDataNotFound: '书籍数据不存在',
    chapterNotFound: '章节不存在',
    targetExists: '目标位置已存在书籍数据'
  },
  native: {
    chooseBookPath: '选择书籍保存位置',
    chooseNewPath: '选择新的保存位置'
  }
} as const
