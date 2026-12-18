# AGENTS.md

## 项目概览

**Wen（文）** 是使用 **Rust（Edition 2024，需 `rustc 1.100.1+`）+ GPUI `0.3.0` + `gpui_platform 0.3.0`（`wgpu`）** 构建的极简桌面写作应用。

- 用户数据目录：`dirs::config_dir()/wen`（兼容迁移旧版 `just-write-it`），JSON 字段保持 `camelCase`。
- 目录结构：
  - `src/main.rs`：窗口初始化、快捷键绑定与平台启动（`gpui_platform::application()`）。
  - `src/app.rs`：根视图 `WenApp`、路由、设置/保存调度、全屏状态与顶层弹窗。
  - `src/models.rs` / `src/storage.rs`：数据模型、磁盘读写、字数统计（grapheme）。
  - `src/theme.rs` / `src/fonts.rs` / `src/assets.rs`：HSL 配色、系统字体解析、内嵌/系统 SVG 图标。
  - `src/i18n.rs`：7 种语言文案与复数规则。
  - `src/kinsoku.rs`：严格中文标点避头尾换行逻辑。
  - `src/components/`：通用组件（标题栏、页面壳、编辑器、输入框、下拉菜单、取色器、滚动条、热力图、弹窗等）。
  - `src/pages/`：首页、章节列表、章节编辑、书籍设置、应用设置、统计。

## 构建与验证标准

提交前确保以下命令全部通过且 **0 errors / 0 warnings**：

```bash
cargo fmt --all -- --check
cargo test
cargo build
cargo build --release
```

- CI 使用 `--locked`：修改 `Cargo.toml` 依赖或版本号后必须同步更新 `Cargo.lock`。
- 保留 `Cargo.toml` 中的 `[profile.dev.package."*"] opt-level = 3`，否则 debug 下 `cosmic-text`/`rustybuzz` 中文排版性能会退化约 60 倍。
- 涉及 UI/布局/动画改动时，应通过 headless Wayland 截图实测确认视觉与交互效果，不要仅依赖编译通过。
- 新增核心纯逻辑（如存储、排版、国际化、解析）应附带单元测试。

## GPUI 开发约束

- **`svg()` 着色**：必须直接在 `svg()` 元素上调用 `.text_color(...)`，不会继承父容器颜色。
- **浮层层级**：下拉菜单、Popover 等浮层必须使用 `deferred().with_priority(10)` + `anchored()`（`Anchor`），不要依赖 `absolute()` 模拟 `z-index`。
- **长列表性能**：字体列表等长菜单使用 `uniform_list` 并缓存选项；下拉菜单通过 `estimate_menu_width()` 动态定宽且文本加 `.truncate()`。
- **禁止定时器泄漏**：严禁在 `paint()` / `render()` 中 `spawn(...).detach()`；光标闪烁或循环任务必须由结构体持有单一 `Option<Task<()>>`，失焦或停止时置 `None`。
- **稳定元素树**：条件渲染的顶层元素（如全屏时隐藏标题栏）必须包裹在固定占位 `div().id(...)`（如 `titlebar-slot` / `wen-page-container`）内，避免子节点下标变化重置滚动视口状态。
- **编辑器排版**：保持 `ensure_layout` 缓存、`VisualLineContent::Sliced` 零重排切片与视口裁剪，并严格走 `src/kinsoku.rs` 避头尾换行。
- **窗口圆角**：浮窗使用 GNOME `15px` 圆角（最大化/全屏/贴边为 `0px`）。GPUI 的 `overflow_hidden()` 不裁剪子元素不透明矩形背景，子层避免重复绘制实心底色，遮罩层需同步应用窗口圆角。

## 平台与产品规范

- **跨平台窗口按钮**（`src/components/title_bar.rs`）：
  - **macOS**：使用原生 `traffic_light_position`，仅渲染拖拽区。
  - **Linux / FreeBSD**：GNOME Libadwaita 圆形按钮（`24×24`，间距 `13px`，边距 `10px`，标题栏高 `44px`，失焦 `opacity(0.5)`）；遵循 `gsettings` 的 `button-layout` 与 `icon-theme`（未命中时回退内嵌 GTK4 符号图标），并结合 `window.window_controls()` 过滤。
  - **Windows**：保留 `44×36` 矩形按钮与关闭按钮红色悬停态。
- **国际化**：新增或修改 UI 文案需同步更新 `src/i18n.rs` 全部 7 种语言（`zh-CN`、`zh-TW`、`en`、`ja`、`de`、`fr`、`ru`）；首页左上角品牌名固定显示中文 `“文”`，不做国际化。
- **自动保存**：离开编辑页（返回、跳转、关闭窗口）前必须同时保存章节标题与正文；离开或关闭书籍设置页前保存书名。
- **仓库卫生**：保留 `build/`、`docs/`、`LICENSE` 与 git 历史；不要将临时调试脚本、截图或测试数据提交到仓库。
