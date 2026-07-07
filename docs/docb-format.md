# .docb ドキュメント形式

## 概要

`.docb` は docbuilder のドキュメントパッケージです。実体は **ZIP アーカイブ** で、セッションデータ・画像・生成済み Markdown をひとまとめに保存します。

## ファイル構成

```
example.docb (ZIP)
├── docb.json       # マニフェスト（必須）
├── document.md     # 生成済み Markdown（任意）
└── images/
    └── {image_id}.png
```

## マニフェスト (`docb.json`)

```json
{
  "format_version": 1,
  "app": "docbuilder",
  "saved_at": 1710000000000,
  "last_url": "https://example.com",
  "session": {
    "id": "...",
    "name": "...",
    "started_at": 1710000000000,
    "is_recording": false,
    "steps": [ ... ],
    "images": [ ... ],
    "generated_markdown": "..."
  }
}
```

| フィールド | 説明 |
|-----------|------|
| `format_version` | 形式バージョン（現在 `1`） |
| `app` | 常に `"docbuilder"` |
| `saved_at` | 保存日時（Unix ms） |
| `last_url` | ブラウザに表示していた URL |
| `session` | セッション全体（ステップ・画像・Markdown） |

パッケージ内の画像パスは `images/{id}.png` の相対形式で保存し、読み込み時にアプリデータディレクトリへ展開して絶対パスに解決します。

## 自動保存

終了時に以下へ自動保存されます:

```
{AppData}/docbuilder/autosave.docb
```

次回起動時に存在すれば自動で復元します。明示的な Save で別パスに保存することもできます。

## 実装

- 書き込み: `src-tauri/src/storage/docb.rs` — `write_package`
- 読み込み: `src-tauri/src/storage/docb.rs` — `read_package`
- コマンド: `src-tauri/src/storage/workspace.rs` — `new_document` / `open_document` / `save_document`
