<div align="center">

# 文

中文 | [English](./README.md)

<img src="./docs/screenshot.png" alt="文 screenshot" width="720" />

极简写作桌面应用（Rust + GPUI 实现）。专注于写作本身，没有多余干扰。

</div>

## 功能

- **书籍与章节管理** — 创建多本书籍，每本书包含多个章节，章节内容以 Markdown 文件保存
- **自动保存** — 编辑时 500ms 防抖自动保存，切换页面或关闭窗口时自动落盘
- **字数统计** — 基于 Unicode 字素簇实时统计当前章节字数；全局统计已保存总字数、输入总字数及近一年 53 周写作热力图
- **个性化设置** — 主题颜色（动态生成浅色/深色纸感配色）、界面/编辑字体与字号、行距、段距均可调节，滑块支持 200ms 稳定后显示重置按钮
- **语言** — 可跟随系统语言（非中文系统回退英文），也可手动选择中文或 English
- **全屏写作与沉浸交互** — 支持 `F11` 或按钮切换全屏；顶栏空闲 3 秒自动淡出、滚轮/鼠标移动自动唤出；悬浮滚动条空闲 1 秒自动淡出；标题滚出视口时顺序淡入顶栏
- **打字机滚动** — 输入或回车时平滑将当前行滚动至视口中央；点击标题自动平滑回到顶部
- **完整中文输入法支持** — 自研多行软换行编辑器，支持 IME 预编辑下划线、段落间距、撤销/重做与鼠标/键盘选区
- **本地存储兼容** — 完全兼容原 Electron 版本的 `library.json`、`settings.json`、`stats.json`、`book.json` 与 `chapters/*.md` 数据格式

## 技术栈

- [Rust](https://www.rust-lang.org/)（Edition 2024）
- [GPUI](https://gpui.rs/) 0.2.2（GPU 加速桌面 UI 框架）
- `serde` / `serde_json`、`chrono`、`uuid`、`unicode-segmentation`、`dirs`

## 开发与构建

```bash
# 运行单元测试
cargo test

# 开发运行
cargo run

# Release 编译
cargo build --release
```

> **提示：** Linux 下需要安装 `fontconfig`、`freetype2`、`wayland`、`xcb`、`xkbcommon`、`vulkan` 开发库。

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
│   ├── i18n.rs            # 中英文文案与复数规则
│   ├── assets.rs          # 内嵌 Lucide SVG 图标
│   ├── components/        # 通用组件与多行编辑器
│   └── pages/             # 首页、章节列表、编辑器、书籍设置、应用设置、统计
├── build/                 # 应用图标等资源
└── docs/                  # 截图资源
```

## 许可证

[MIT](./LICENSE)
