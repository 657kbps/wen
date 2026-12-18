<div align="center">

# 文

[English](./README.md) | [简体中文](./README.zh-CN.md) | [繁體中文](./README.zh-TW.md) | 日本語 | [Deutsch](./README.de.md) | [Français](./README.fr.md) | [Русский](./README.ru.md)

<img src="./docs/screenshot.png" alt="文 スクリーンショット" width="720" />

Rust と GPUI で構築されたミニマルなデスクトップ執筆アプリ。余計な要素を排し、書くことだけに集中できます。

</div>

## 主な機能

- **書籍・章管理** — 複数の書籍と章を管理でき、本文はローカルの Markdown ファイルとして保存されます
- **自動保存** — 編集時は 500ms のデバウンスで自動保存。ページ遷移やウィンドウ終了時にも章タイトル・本文・書籍名を確実に保存します
- **文字数カウント・統計** — Unicode 書記素クラスタ単位でリアルタイムに集計。保存済み総文字数、総入力文字数、直近 53 週間の執筆ヒートマップを表示します
- **カスタマイズ** — テーマカラー（ライト／ダークの HSL 紙風パレットを動的生成）、UI・エディタのフォントとサイズ、行間、段落間隔を調整可能。スライダーは 200ms 静止後にリセットボタンを表示します
- **多言語対応（7 言語）** — 簡体字中国語、繁体字中国語、英語、日本語、ドイツ語、フランス語、ロシア語に対応。システム言語に追従（未対応時は英語へフォールバック）または手動で選択できます
- **フルスクリーン執筆と没入 UI** — `F11` またはボタンで切替。ヘッダーは 3 秒無操作で自動フェードアウトし、スクロールやマウス移動で再表示。フローティングスクロールバーは 1 秒後にフェードアウト。タイトルが画面外に出るとヘッダーに順次フェードインし、フルスクリーン切替時もカーソル位置を維持します
- **タイプライタースクロール** — 入力や改行時に入力行を画面中央へ滑らかにスクロール。タイトルをクリックすると先頭へ滑らかに戻ります
- **IME・CJK 組版対応** — 自作のマルチライン折り返しエディタ。IME 変換下線、段落間隔、元に戻す／やり直し、マウス／キーボード選択、厳密な中国語句読点の禁則処理を備えます
- **OS ネイティブ風のウィンドウボタン** — macOS はネイティブのトラフィックライト、Linux / FreeBSD は GNOME Libadwaita スタイルの円形ボタン（`gsettings` の `button-layout` と `icon-theme` に追従し、未検出時は内蔵 GTK4 シンボリックアイコンを使用、角丸 `15px`）、Windows はクラシックな矩形ボタンを採用
- **ローカル保存の互換性** — 旧 Electron 版の `library.json`、`settings.json`、`stats.json`、`book.json`、`chapters/*.md` と完全互換

## 技術スタック

- [Rust](https://www.rust-lang.org/)（Edition 2024、`rustc 1.100.1+`）
- [GPUI](https://gpui.rs/) `0.3.0` + `gpui_platform 0.3.0`（`wgpu`、Linux は Wayland / X11 対応）
- `serde` / `serde_json`、`chrono`、`uuid`、`unicode-segmentation`、`dirs`、`anyhow`、`smallvec`

## 開発とビルド

```bash
# フォーマットチェック
cargo fmt --all -- --check

# ユニットテストの実行
cargo test

# 開発モードで起動
cargo run

# リリースビルド
cargo build --release
```

> **注意：** Linux では `pkg-config`、`dbus`、`fontconfig`、`openssl`、`vulkan`、`wayland`、`xcb`、`xkbcommon` の開発ライブラリが必要です。

## データ保存

### 書籍データ

各書籍は作成時に指定したディレクトリに保存されます：

```text
<書籍ディレクトリ>/
├── book.json          # 書籍メタデータと章一覧
└── chapters/
    ├── <章ID>.md      # 章本文（Markdown）
    └── ...
```

### アプリデータ

OS の設定ディレクトリ（`dirs::config_dir()/wen`、旧ディレクトリ `just-write-it` から自動移行）に保存されます：

| ファイル | 説明 |
|----------|------|
| `library.json` | 書籍ライブラリ一覧（名前、パス、最終オープン日時） |
| `settings.json` | アプリ設定 |
| `stats.json` | 執筆統計（総入力文字数、日別カウント） |

## プロジェクト構成

```text
wen/
├── Cargo.toml
├── src/
│   ├── main.rs            # エントリーポイント、ウィンドウ設定、キーバインド
│   ├── app.rs             # WenApp の状態管理、ルーティング、アニメーション、自動保存
│   ├── models.rs          # データ構造と旧設定の移行
│   ├── storage.rs         # ローカルファイル I/O と文字数カウント
│   ├── theme.rs           # 動的 HSL 紙風パレット生成
│   ├── fonts.rs           # システムフォント検出とフォントスタック解決
│   ├── i18n.rs            # 7 言語の翻訳と複数形ルール
│   ├── kinsoku.rs         # 厳密な中国語句読点の禁則処理
│   ├── assets.rs          # 内蔵およびシステムシンボリック SVG アイコン
│   ├── components/        # 共通 UI コンポーネントとマルチラインエディタ
│   └── pages/             # ホーム、章一覧、エディタ、書籍設定、アプリ設定、統計
├── build/                 # アプリアイコン
└── docs/                  # スクリーンショット
```

## ライセンス

[MIT](./LICENSE)
