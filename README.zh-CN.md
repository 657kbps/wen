<div align="center">

# 文

中文 | [English](./README.md)

<img src="./docs/screenshot.png" alt="文 screenshot" width="720" />

极简写作桌面应用。专注于写作本身，没有多余干扰。

</div>

## 功能

- **书籍与章节管理** — 创建多本书籍，每本书包含多个章节，章节内容以 Markdown 文件保存
- **自动保存** — 编辑时 500ms 防抖自动保存，无需手动操作
- **字数统计** — 实时显示当前章节字数；全局统计总字数、输入总字数及近一年写作热力图
- **个性化设置** — 主题颜色、界面/编辑字体与字号、行距、段距均可调节
- **语言** — 可跟随系统语言（非中文系统回退英文），也可手动选择中文或 English
- **全屏写作** — 支持 F11 或按钮切换全屏，沉浸式写作
- **本地存储** — 书籍数据保存在你选择的目录，应用配置与统计保存在用户数据目录

## 技术栈

- [Electron](https://www.electronjs.org/) 43
- [React](https://react.dev/) 19 + [React Router](https://reactrouter.com/) 7
- [TipTap](https://tiptap.dev/) 3（基于 ProseMirror 的富文本编辑器）
- [TypeScript](https://www.typescriptlang.org/) 5
- [Vite](https://vite.dev/) 7 + [electron-vite](https://electron-vite.org/) 5
- [Tailwind CSS](https://tailwindcss.com/) 4
- [electron-builder](https://www.electron.build/) 26

## 环境要求

- Node.js 18+
- pnpm（推荐）

## 开发

```bash
# 安装依赖
pnpm install

# 启动开发模式
pnpm dev
```

## 构建与打包

```bash
# 编译
pnpm build

# 本地预览编译结果
pnpm preview

# 打包（输出至 release/，均含 x64 与 arm64）
pnpm dist:win       # Windows NSIS 安装包
pnpm dist:mac       # macOS DMG（需在 macOS 上构建）
pnpm dist:deb       # Debian 包
pnpm dist:flatpak   # Flatpak 包（需安装 flatpak / flatpak-builder）
pnpm dist:rpm       # RPM 包
```

推送 `v*` 标签（如 `v1.0.0`）会自动触发 GitHub Actions 构建并发布 Release；也可在 Actions 页手动运行 **Release** workflow 仅上传构建产物。

发布安装包：[GitHub Releases](https://github.com/657kbps/wen/releases)

## 数据存储

### 书籍数据

每本书对应一个目录，由用户在创建时选择保存位置：

```
<书籍目录>/
├── book.json          # 书籍元数据与章节列表
└── chapters/
    ├── <章节ID>.md    # 章节正文（Markdown）
    └── ...
```

### 应用数据

保存在 Electron 用户数据目录（`app.getPath('userData')`）：

| 文件 | 说明 |
|------|------|
| `library.json` | 书籍库索引（名称、路径、最近打开时间） |
| `settings.json` | 应用设置 |
| `stats.json` | 写作统计（输入总字数、每日字数） |

## 项目结构

```
wen/
├── electron/           # Electron 主进程
│   ├── main.ts         # 应用入口
│   ├── preload.ts      # 预加载脚本（IPC 桥接）
│   ├── ipc/            # IPC 处理器（书籍、章节、设置、统计）
│   └── lib/            # 主进程工具库
├── src/                # 渲染进程（React）
│   ├── pages/          # 页面组件
│   ├── components/     # 通用组件
│   └── lib/            # 前端工具与 API 封装
├── build/              # 应用图标等资源
└── index.html          # 渲染进程入口
```

## 许可证

[MIT](./LICENSE)
