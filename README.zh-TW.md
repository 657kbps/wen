<div align="center">

# 文

[English](./README.md) | [简体中文](./README.zh-CN.md) | 繁體中文 | [日本語](./README.ja.md) | [Deutsch](./README.de.md) | [Français](./README.fr.md) | [Русский](./README.ru.md)

<img src="./docs/screenshot.png" alt="文 截圖" width="720" />

極簡寫作桌面應用（Rust + GPUI 實作）。專注於寫作本身，沒有多餘干擾。

</div>

## 功能

- **書籍與章節管理** — 建立多本書籍，每本書包含多個章節，章節內容以 Markdown 檔案儲存
- **自動儲存** — 編輯時 500ms 防抖自動儲存；返回、跳轉或關閉視窗時自動儲存章節標題、內文與書名
- **字數統計** — 依據 Unicode 字素簇即時統計目前章節字數；全域統計已儲存總字數、輸入總字數及近一年 53 週寫作熱力圖
- **個人化設定** — 主題色彩（動態產生淺色/深色 HSL 紙感配色）、介面/編輯字體與字級、行距、段距皆可調整，滑桿支援 200ms 穩定後顯示重設按鈕
- **多語言（7 種）** — 支援简体中文、繁體中文、English、日本語、Deutsch、Français、Русский；可跟隨系統語言（未匹配時回退英文），亦可手動切換
- **全螢幕寫作與沉浸互動** — 支援 `F11` 或按鈕切換全螢幕；頂欄閒置 3 秒自動淡出、滾輪/滑鼠移動自動喚出；懸浮捲軸閒置 1 秒自動淡出；標題捲出視口時依序淡入頂欄；切換全螢幕後保留游標聚焦位置
- **打字機捲動** — 輸入或換行時平滑將目前行捲動至視口中央；點擊標題自動平滑回到頂部
- **中文輸入法與排版** — 自研多行軟換行編輯器，支援 IME 預編輯底線、段落間距、復原/重做、滑鼠/鍵盤選取，以及嚴格中文標點避頭尾換行
- **跨平台視窗按鈕** — macOS 原生交通燈按鈕；Linux / FreeBSD 採用 GNOME Libadwaita 圓形按鈕（遵循 `gsettings` 的 `button-layout` 與 `icon-theme`，未命中時回退內嵌 GTK4 符號圖示，浮窗圓角 `15px`）；Windows 保留經典矩形按鈕
- **本機儲存相容** — 完全相容原 Electron 版本的 `library.json`、`settings.json`、`stats.json`、`book.json` 與 `chapters/*.md` 資料格式

## 技術棧

- [Rust](https://www.rust-lang.org/)（Edition 2024，`rustc 1.100.1+`）
- [GPUI](https://gpui.rs/) `0.3.0` + `gpui_platform 0.3.0`（`wgpu`，Linux 支援 Wayland 與 X11）
- `serde` / `serde_json`、`chrono`、`uuid`、`unicode-segmentation`、`dirs`、`anyhow`、`smallvec`

## 開發與建置

```bash
# 檢查程式碼格式
cargo fmt --all -- --check

# 執行單元測試
cargo test

# 開發執行
cargo run

# Release 編譯
cargo build --release
```

> **提示：** Linux 下需要安裝 `pkg-config`、`dbus`、`fontconfig`、`openssl`、`vulkan`、`wayland`、`xcb` 與 `xkbcommon` 開發函式庫。

## 資料儲存

### 書籍資料

每本書對應一個目錄，由使用者在建立時選擇儲存位置：

```text
<書籍目錄>/
├── book.json          # 書籍中繼資料與章節清單
└── chapters/
    ├── <章節ID>.md    # 章節內文（Markdown）
    └── ...
```

### 應用資料

儲存在系統設定目錄（`dirs::config_dir()/wen`，啟動時自動從舊目錄 `just-write-it` 遷移）：

| 檔案 | 說明 |
|------|------|
| `library.json` | 書籍庫索引（名稱、路徑、最近開啟時間） |
| `settings.json` | 應用設定 |
| `stats.json` | 寫作統計（輸入總字數、每日字數） |

## 專案結構

```text
wen/
├── Cargo.toml
├── src/
│   ├── main.rs            # 應用入口、視窗設定、快捷鍵綁定
│   ├── app.rs             # WenApp 狀態、路由、動畫與自動儲存排程
│   ├── models.rs          # 資料結構與舊版設定遷移
│   ├── storage.rs         # 本機檔案讀寫與字數統計
│   ├── theme.rs           # 動態 HSL 紙感配色
│   ├── fonts.rs           # 系統字體列舉與字體堆疊解析
│   ├── i18n.rs            # 7 種語言文案與複數規則
│   ├── kinsoku.rs         # 嚴格中文標點避頭尾換行
│   ├── assets.rs          # 內嵌及系統符號 SVG 圖示
│   ├── components/        # 通用元件與多行編輯器
│   └── pages/             # 首頁、章節清單、編輯器、書籍設定、應用設定、統計
├── build/                 # 應用圖示等資源
└── docs/                  # 截圖資源
```

## 授權條款

[MIT](./LICENSE)
