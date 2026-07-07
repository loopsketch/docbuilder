# 開発ガイド

## 前提

- Node.js 18+
- Rust 1.70+
- macOS（WKWebView）/ Windows11 (WebView2)

## セットアップ

```bash
git clone <repository-url>
cd docbuilder
npm install
```

Gemini API キーはアプリ起動後、設定画面から入力・保存します。

## コマンド

| コマンド | 説明 |
|---------|------|
| `npm run tauri dev` | 開発サーバー + アプリ起動 |
| `npm run build` | フロントエンドビルド |
| `npm run check` | Svelte 型チェック |
| `npm run tauri build` | リリースビルド + インストーラ生成 |

## インストーラのビルド

macOS 向けの配布物は Tauri のバンドル機能で生成します。`tauri.conf.json` の `bundle.targets` は `all` のため、`.app` と `.dmg` の両方が作成されます。

### 前提

- [Xcode Command Line Tools](https://developer.apple.com/xcode/)（`xcode-select --install`）
- 依存関係のインストール済み（`npm install`）

### ビルド

```bash
npm run tauri build
```

このコマンドは次を順に実行します。

1. `npm run build`（SvelteKit のフロントエンドビルド）
2. Rust のリリースビルド
3. macOS 向けバンドル（`.app` / `.dmg`）の生成

初回は Rust の依存コンパイルがあるため、数分かかることがあります。

### 出力先

ビルド成功後、成果物は `src-tauri/target/release/bundle/` 以下に出力されます。

| 種別 | パス（例） | 用途 |
|------|-----------|------|
| アプリ本体 | `macos/docbuilder.app` | ローカル配布・動作確認 |
| DMG インストーラ | `dmg/docbuilder_0.1.0_aarch64.dmg` | 配布用インストーラ |

ファイル名のバージョン番号・アーキテクチャ（`aarch64` / `x86_64`）は `tauri.conf.json` の `version` とビルド環境に依存します。

### バンドル種別を指定する

すべてではなく特定の形式だけ欲しい場合:

```bash
# DMG のみ
npm run tauri build -- --bundles dmg

# .app のみ
npm run tauri build -- --bundles app
```

### バージョンの更新

配布前に次のバージョンを揃えてください。

- `src-tauri/tauri.conf.json` の `version`
- `src-tauri/Cargo.toml` の `version`
- `package.json` の `version`（任意だが推奨）

### 配布時の注意（macOS）

- スクリーンショット取得のため、初回起動時に **画面収録** 権限の許可が必要です。
- App Store 外で配布する場合、Gatekeeper 回避のために **コード署名** と **公証（Notarization）** が必要になることがあります。現状のリポジトリには署名設定は含まれていません。Apple Developer Program の証明書を用意したうえで、[Tauri の macOS コード署名ドキュメント](https://v2.tauri.app/distribute/sign/macos/) を参照して `tauri.conf.json` に設定を追加してください。

## プロジェクト構成

```
docbuilder/
├── src/                        # SvelteKit（操作パネル）
│   ├── routes/                 # ページ
│   ├── lib/components/         # UI コンポーネント
│   └── lib/i18n/               # 翻訳
├── static/                     # ブラウザ用静的 HTML
├── src-tauri/
│   ├── src/
│   │   ├── browser/            # WebView 管理
│   │   ├── recorder/           # 操作記録
│   │   ├── screenshot/         # キャプチャ
│   │   ├── ai/                 # Gemini 連携
│   │   ├── storage/            # .docb / ワークスペース
│   │   ├── settings/           # 設定永続化
│   │   ├── export/             # Markdown エクスポート
│   │   └── i18n/               # Rust 側 i18n
│   ├── scripts/recorder.js     # WebView 注入スクリプト
│   ├── permissions/            # Tauri 権限
│   └── tauri.conf.json
└── docs/                       # 設計ドキュメント
```

## Tauri 権限

`src-tauri/permissions/recorder.toml` にアプリコマンドを定義し、`capabilities/default.json` で付与しています。新しいコマンドを追加した場合は両方を更新してください。

## データの保存先（macOS）

ベース: `~/Library/Application Support/com.toruinoue.docbuilder/`

| 種別 | パス |
|------|------|
| 設定 | `settings.json`（`app_config_dir`） |
| セッション画像 | `docbuilder/sessions/{session_id}/`（`app_data_dir`） |
| 自動保存 | `docbuilder/autosave.docb`（`app_data_dir`） |

## 今後の検討事項

- Notion 連携
- 追加エクスポート形式
