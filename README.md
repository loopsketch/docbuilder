# docbuilder

Web 操作を記録し、Gemini AI で操作手順書（Markdown）を自動生成する macOS 向けデスクトップアプリです。

## クイックスタート

```bash
npm install
npm run tauri dev
```

初回起動後、タイトルバーの **⚙** または **Settings...**（`⌘,`）から Gemini API キーを設定してください。

## 主な機能

- 左パネル + 右ブラウザの 1 ウィンドウで Web 操作を記録
- クリック時の自動スクリーンショット、AI による手順書生成
- `.docb` 形式での保存・読み込み（終了時の自動復元あり）
- 英語 / 日本語の UI 切り替え

## ドキュメント

設計・仕様の詳細は [docs/](docs/README.md) を参照してください。

| ドキュメント | 内容 |
|-------------|------|
| [アーキテクチャ](docs/architecture.md) | 全体構成とデータフロー |
| [機能一覧](docs/features.md) | 機能の詳細 |
| [.docb 形式](docs/docb-format.md) | ファイル形式仕様 |
| [国際化](docs/i18n.md) | 言語切り替え |
| [開発ガイド](docs/development.md) | セットアップ・プロジェクト構成 |

## 技術スタック

Tauri 2 (Rust) · SvelteKit · Gemini API

## ライセンス

MIT
