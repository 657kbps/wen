import { app, BrowserWindow, Menu, shell, ipcMain } from 'electron'
import { join } from 'path'
import { registerBooksIpc } from './ipc/books'
import { registerChaptersIpc } from './ipc/chapters'
import { registerSettingsIpc } from './ipc/settings'
import { registerStatsIpc } from './ipc/stats'
import { applyLinuxCursorEnv } from './lib/linuxDisplay'
import { listSystemFonts } from './lib/fonts'

if (process.platform === 'linux') {
  // Electron 36+ defaults to GTK4 on GNOME; Fedora mixes GTK3/4 and aborts.
  app.commandLine.appendSwitch('gtk-version', '3')

  // Env var ELECTRON_OZONE_PLATFORM_HINT=auto (common on Fedora) overrides
  // ozone-platform-hint switch — force both env + hard ozone-platform.
  if (process.env.WAYLAND_DISPLAY || process.env.XDG_SESSION_TYPE === 'wayland') {
    process.env.ELECTRON_OZONE_PLATFORM_HINT = 'x11'
    app.commandLine.appendSwitch('ozone-platform-hint', 'x11')
    app.commandLine.appendSwitch('ozone-platform', 'x11')
    // X11 treats XCURSOR_SIZE as physical px; scale logical size for HiDPI.
    applyLinuxCursorEnv()
  }
}

function createWindow(): void {
  const mainWindow = new BrowserWindow({
    width: 960,
    height: 720,
    minWidth: 640,
    minHeight: 480,
    show: false,
    title: 'Just Write It',
    autoHideMenuBar: true,
    webPreferences: {
      preload: join(__dirname, '../preload/index.js'),
      contextIsolation: true,
      nodeIntegration: false,
      sandbox: false
    }
  })

  mainWindow.setMenuBarVisibility(false)

  mainWindow.on('enter-full-screen', () => {
    mainWindow.webContents.send('window:fullscreen-changed', true)
  })

  mainWindow.on('leave-full-screen', () => {
    mainWindow.webContents.send('window:fullscreen-changed', false)
  })

  mainWindow.on('ready-to-show', () => {
    mainWindow.show()
  })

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

app.whenReady().then(() => {
  Menu.setApplicationMenu(null)

  ipcMain.handle('app:getVersion', () => app.getVersion())
  ipcMain.handle('app:listFonts', () => listSystemFonts())
  ipcMain.handle('window:isFullscreen', () => {
    const win = BrowserWindow.getFocusedWindow()
    return win?.isFullScreen() ?? false
  })
  ipcMain.handle('window:toggleFullscreen', () => {
    const win = BrowserWindow.getFocusedWindow()
    if (!win) return false
    const next = !win.isFullScreen()
    win.setFullScreen(next)
    return next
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
