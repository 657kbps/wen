import { contextBridge, ipcRenderer } from 'electron'
import type { Locale } from './lib/types'

const api = {
  app: {
    getVersion: () => ipcRenderer.invoke('app:getVersion') as Promise<string>,
    getSystemLocale: () => ipcRenderer.invoke('app:getSystemLocale') as Promise<Locale>,
    listFonts: () => ipcRenderer.invoke('app:listFonts') as Promise<string[]>
  },
  window: {
    isFullscreen: () => ipcRenderer.invoke('window:isFullscreen') as Promise<boolean>,
    toggleFullscreen: () => ipcRenderer.invoke('window:toggleFullscreen') as Promise<boolean>,
    isMaximized: () => ipcRenderer.invoke('window:isMaximized') as Promise<boolean>,
    toggleMaximize: () => ipcRenderer.invoke('window:toggleMaximize') as Promise<boolean>,
    minimize: () => ipcRenderer.invoke('window:minimize') as Promise<void>,
    close: () => ipcRenderer.invoke('window:close') as Promise<void>,
    onFullscreenChange: (callback: (isFullscreen: boolean) => void) => {
      const listener = (_event: Electron.IpcRendererEvent, isFullscreen: boolean) => callback(isFullscreen)
      ipcRenderer.on('window:fullscreen-changed', listener)
      return () => ipcRenderer.removeListener('window:fullscreen-changed', listener)
    },
    onMaximizeChange: (callback: (isMaximized: boolean) => void) => {
      const listener = (_event: Electron.IpcRendererEvent, isMaximized: boolean) => callback(isMaximized)
      ipcRenderer.on('window:maximized-changed', listener)
      return () => ipcRenderer.removeListener('window:maximized-changed', listener)
    }
  },
  books: {
    list: () => ipcRenderer.invoke('books:list'),
    create: (name: string) => ipcRenderer.invoke('books:create', name),
    open: (bookId: string) => ipcRenderer.invoke('books:open', bookId),
    updateMeta: (bookId: string, name: string) => ipcRenderer.invoke('books:updateMeta', bookId, name),
    setPath: (bookId: string, newPath?: string) => ipcRenderer.invoke('books:setPath', bookId, newPath),
    get: (bookId: string) => ipcRenderer.invoke('books:get', bookId),
    delete: (bookId: string) => ipcRenderer.invoke('books:delete', bookId)
  },
  chapters: {
    list: (bookId: string) => ipcRenderer.invoke('chapters:list', bookId),
    create: (bookId: string, title: string) => ipcRenderer.invoke('chapters:create', bookId, title),
    rename: (bookId: string, chapterId: string, title: string) =>
      ipcRenderer.invoke('chapters:rename', bookId, chapterId, title),
    read: (bookId: string, chapterId: string) => ipcRenderer.invoke('chapters:read', bookId, chapterId),
    write: (bookId: string, chapterId: string, content: string) =>
      ipcRenderer.invoke('chapters:write', bookId, chapterId, content),
    delete: (bookId: string, chapterId: string) => ipcRenderer.invoke('chapters:delete', bookId, chapterId)
  },
  settings: {
    get: () => ipcRenderer.invoke('settings:get'),
    set: (settings: Record<string, unknown>) => ipcRenderer.invoke('settings:set', settings)
  },
  stats: {
    get: () => ipcRenderer.invoke('stats:get')
  }
}

contextBridge.exposeInMainWorld('api', api)

export type Api = typeof api
