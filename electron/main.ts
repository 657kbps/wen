import { app, BrowserWindow, Menu, shell, ipcMain } from 'electron'
import { copyFileSync, existsSync, mkdirSync } from 'fs'
import { join } from 'path'
import { registerBooksIpc } from './ipc/books'
import { registerChaptersIpc } from './ipc/chapters'
import { registerSettingsIpc } from './ipc/settings'
import { registerStatsIpc } from './ipc/stats'
import { listSystemFonts } from './lib/fonts'
import { getSystemLocale } from './lib/i18n'



let mainWindow: BrowserWindow | null = null

const LEGACY_USER_DATA_DIR = 'just-write-it'
const USER_DATA_FILES = ['library.json', 'settings.json', 'stats.json']

function migrateLegacyUserData(): void {
  const userDataDir = app.getPath('userData')
  const legacyDir = join(app.getPath('appData'), LEGACY_USER_DATA_DIR)
  if (userDataDir === legacyDir) return

  for (const name of USER_DATA_FILES) {
    const target = join(userDataDir, name)
    const source = join(legacyDir, name)
    if (existsSync(target) || !existsSync(source)) continue
    try {
      mkdirSync(userDataDir, { recursive: true })
      copyFileSync(source, target)
    } catch (error) {
      console.warn(`Failed to migrate ${name} from ${legacyDir}`, error)
    }
  }
}

function createWindow(): void {
  mainWindow = new BrowserWindow({
    width: 720,
    height: 720,
    minWidth: 640,
    minHeight: 720,
    show: false,
    frame: false,
    title: 'Wen',
    icon: join(__dirname, '../../build/icons/512x512.png'),
    backgroundColor: '#f7f8f6',
    webPreferences: {
      preload: join(__dirname, '../preload/index.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: false
    }
  })

  mainWindow.on('enter-full-screen', () => {
    mainWindow?.webContents.send('window:fullscreen-changed', true)
  })

  mainWindow.on('leave-full-screen', () => {
    mainWindow?.webContents.send('window:fullscreen-changed', false)
  })

  mainWindow.on('maximize', () => {
    mainWindow?.webContents.send('window:maximized-changed', true)
  })

  mainWindow.on('unmaximize', () => {
    mainWindow?.webContents.send('window:maximized-changed', false)
  })

  mainWindow.on('ready-to-show', () => {
    mainWindow?.show()
  })

  mainWindow.on('closed', () => {
    mainWindow = null
  })

  if (process.env.NODE_ENV === 'development') {
    mainWindow.webContents.on('before-input-event', (_, input) => {
      if (input.key === 'F12' && input.type === 'keyDown' && mainWindow) {
        mainWindow.webContents.openDevTools()
      }
    })
  }

  mainWindow.webContents.setWindowOpenHandler((details) => {
    shell.openExternal(details.url)
    return { action: 'deny' }
  })

  if (process.env.ELECTRON_RENDERER_URL) {
    mainWindow.loadURL(process.env.ELECTRON_RENDERER_URL)
  } else {
    mainWindow.loadFile(join(__dirname, '../renderer/index.html'))
  }
}

function focusedWindow(): BrowserWindow | null {
  return BrowserWindow.getFocusedWindow() ?? mainWindow
}

app.whenReady().then(() => {
  migrateLegacyUserData()

  Menu.setApplicationMenu(null)

  ipcMain.handle('app:getVersion', () => app.getVersion())
  ipcMain.handle('app:getSystemLocale', () => getSystemLocale())
  ipcMain.handle('app:listFonts', () => listSystemFonts())
  ipcMain.handle('window:isFullscreen', () => focusedWindow()?.isFullScreen() ?? false)
  ipcMain.handle('window:toggleFullscreen', () => {
    const win = focusedWindow()
    if (!win) return false
    const next = !win.isFullScreen()
    win.setFullScreen(next)
    return next
  })
  ipcMain.handle('window:isMaximized', () => focusedWindow()?.isMaximized() ?? false)
  ipcMain.handle('window:toggleMaximize', () => {
    const win = focusedWindow()
    if (!win) return false
    if (win.isMaximized()) {
      win.unmaximize()
      return false
    }
    win.maximize()
    return true
  })
  ipcMain.handle('window:minimize', () => {
    focusedWindow()?.minimize()
  })
  ipcMain.handle('window:close', () => {
    focusedWindow()?.close()
  })

  registerBooksIpc()
  registerChaptersIpc()
  registerSettingsIpc()
  registerStatsIpc()

  createWindow()

  app.on('activate', () => {
    if (BrowserWindow.getAllWindows().length === 0) createWindow()
  })
})

app.on('window-all-closed', () => {
  if (process.platform !== 'darwin') {
    app.quit()
  }
})
