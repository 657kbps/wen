<div align="center">

# 文

[English](./README.md) | 简体中文 | [繁體中文](./README.zh-TW.md) | [日本語](./README.ja.md) | [Deutsch](./README.de.md) | [Français](./README.fr.md) | [Русский](./README.ru.md)

<img src="./docs/screenshot.png" alt="文 截图" width="720" />

极简写作桌面应用（Rust + GPUI 实现）。专注于写作本身，没有多余干扰。

</div>

## 功能

- **书籍与章节管理** — 创建多本书籍，每本书包含多个章节，章节内容以 Markdown 文件保存
- **自动保存** — 编辑时 500ms 防抖自动保存；返回、跳转或关闭窗口时自动保存章节标题、正文与书名
- **字数统计** — 基于 Unicode 字素簇实时统计当前章节字数；全局统计已保存总字数、输入总字数及近一年 53 周写作热力图
- **个性化设置** — 主题颜色（动态生成浅色/深色 HSL 纸感配色）、界面/编辑字体与字号、行距、段距均可调节，滑块支持 200ms 稳定后显示重置按钮
- **多语言（7 种）** — 支持简体中文、繁體中文、English、日本語、Deutsch、Français、Русский；可跟随系统语言（未匹配时回退英文），也可手动切换
- **全屏写作与沉浸交互** — 支持 `F11` 或按钮切换全屏；顶栏空闲 3 秒自动淡出、滚轮/鼠标移动自动唤出；悬浮滚动条空闲 1 秒自动淡出；标题滚出视口时顺序淡入顶栏；切换全屏后保留光标聚焦位置
- **打字机滚动** — 输入或回车时平滑将当前行滚动至视口中央；点击标题自动平滑回到顶部
- **中文输入法与排版** — 自研多行软换行编辑器，支持 IME 预编辑下划线、段落间距、撤销/重做、鼠标/键盘选区，以及严格中文标点避头尾换行
- **跨平台窗口按钮** — macOS 原生交通灯按钮；Linux / FreeBSD 采用 GNOME Libadwaita 圆形按钮（遵循 `gsettings` 的 `button-layout` 与 `icon-theme`，未命中时回退内嵌 GTK4 符号图标，浮窗圆角 `15px`）；Windows 保留经典矩形按钮
- **本地存储兼容** — 完全兼容原 Electron 版本的 `library.json`、`settings.json`、`stats.json`、`book.json` 与 `chapters/*.md` 数据格式

## 技术栈

- [Rust](https://www.rust-lang.org/)（Edition 2024，`rustc 1.100.1+`）
- [GPUI](https://gpui.rs/) `0.3.0` + `gpui_platform 0.3.0`（`wgpu`，Linux 支持 Wayland 与 X11）
- `serde` / `serde_json`、`chrono`、`uuid`、`unicode-segmentation`、`dirs`、`anyhow`、`smallvec`

## 开发与构建

```bash
# 检查代码格式
cargo fmt --all -- --check

# 运行单元测试
cargo test

# 开发运行
cargo run

# Release 编译
cargo build --release
```

> **提示：** Linux 下需要安装 `pkg-config`、`dbus`、`fontconfig`、`openssl`、`vulkan`、`wayland`、`xcb` 与 `xkbcommon` 开发库。

## 数据存储

### 书籍数据

每本书对应一个目录，由用户在创建时选择保存位置：

```text
<书籍目录>/
├── book.json          # 书籍元数据与章节列表
└── chapters/
    ├── <章节ID>.md    # 章节正文（Markdown）
    └── ...
```

### 应用数据

保存在系统配置目录（`dirs::config_dir()/wen`，启动时自动从旧目录 `just-write-it` 迁移）：

| 文件 | 说明 |
|------|------|
| `library.json` | 书籍库索引（名称、路径、最近打开时间） |
| `settings.json` | 应用设置 |
| `stats.json` | 写作统计（输入总字数、每日字数） |

## 项目结构

```text
wen/
├── Cargo.toml
├── src/
│   ├── main.rs            # 应用入口、窗口配置、快捷键绑定
│   ├── app.rs             # WenApp 状态、路由、动画与自动保存调度
│   ├── models.rs          # 数据结构与旧版设置迁移
│   ├── storage.rs         # 本地文件读写与字数统计
│   ├── theme.rs           # 动态 HSL 纸感配色
│   ├── fonts.rs           # 系统字体枚举与字体栈解析
│   ├── i18n.rs            # 7 种语言文案与复数规则
│   ├── kinsoku.rs         # 严格中文标点避头尾换行
│   ├── assets.rs          # 内嵌及系统符号 SVG 图标
│   ├── components/        # 通用组件与多行编辑器
│   └── pages/             # 首页、章节列表、编辑器、书籍设置、应用设置、统计
├── build/                 # 应用图标等资源
└── docs/                  # 截图资源
```

## 许可证

[MIT](./LICENSE)
