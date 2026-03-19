# dup-raindrop

[Raindrop.io](https://raindrop.io/) からエクスポートした CSV ファイル内の重複 URL を検出・抽出する CLI ツール。

[English README](README.md)

## 特徴

- Raindrop.io エクスポート CSV から重複 URL を検出
- URL 照合は**大文字・小文字を区別しない**（例: `https://Example.COM/path` と `https://example.com/path` は同一 URL として扱う）
- 結果を stdout（デフォルト）またはファイル（`--output`）に出力
- 出力フィールド: `id`、`title`、`url`、`created`、`folder`、`tags`
- 結果は入力順（初出現順）でグループ化され、グループ内のエントリ順も入力順を保持

## 動作要件

- Rust 1.85 以降

## インストール

```bash
git clone <リポジトリURL>
cd DuplicateRaindropBookmarks
cargo build --release
```

バイナリは `target/release/dup-raindrop` に生成されます。

## 使い方

```bash
# stdout に出力（グループ間に区切りあり）
dup-raindrop <CSVファイルパス>

# ファイルに出力（純粋な CSV・区切りなし）
dup-raindrop <CSVファイルパス> --output <出力ファイルパス>
dup-raindrop <CSVファイルパス> -o <出力ファイルパス>

# stdout 出力でも区切りを抑制（パイプ連携用）
dup-raindrop <CSVファイルパス> --no-separator
dup-raindrop <CSVファイルパス> -n
```

stdout に出力する場合は、重複グループ間に `--` の区切り行を挿入します。
`--output` でファイルに出力する場合は区切りなしの純粋な CSV になります。
`--no-separator` / `-n` を使うと stdout 出力でも区切りを抑制できます（パイプ連携時に便利）。

### 実行例

```bash
$ ./target/release/dup-raindrop export.csv
```

stderr:
```
Duplicate entries: 3 (2 groups)
```

stdout:
```
id,title,url,created,folder,tags
1001,サンプルサイト,https://example.com,2024-01-01T00:00:00.000Z,未分類,Tech
1002,サンプルサイト（再登録）,https://example.com,2024-06-01T00:00:00.000Z,お気に入り,Tech
--
1003,サンプルサイト（コピー）,https://example.com/about,2023-11-15T00:00:00.000Z,アーカイブ,"Tech, Web"
1004,サンプルサイト（コピー2）,https://example.com/about,2024-03-01T00:00:00.000Z,アーカイブ,"Tech, Web"
```

重複が存在しない場合は stderr にメッセージを出力して正常終了します（stdout への出力なし）。

```bash
$ ./target/release/dup-raindrop export.csv
No duplicate URLs found.
```

### exit code

| exit code | 意味 |
|-----------|------|
| `0` | 重複なし |
| `1` | 重複あり |
| `2` | エラー（ファイル不正・フォーマット不一致など）|

シェルスクリプトから結果を判定できます:

```bash
dup-raindrop export.csv && echo "No duplicates found"
```

## 入力 CSV フォーマット

Raindrop.io の標準エクスポート形式を想定しています。

| カラム | 説明 |
|-------|------|
| `id` | ブックマーク ID |
| `title` | タイトル |
| `note` | メモ |
| `excerpt` | 抜粋 |
| `url` | URL（重複検出のキー）|
| `folder` | コレクションパス |
| `tags` | タグ（1フィールド内にカンマ区切りで格納）|
| `created` | 作成日時（ISO 8601）|
| `cover` | カバー画像 URL |
| `highlights` | ハイライト |
| `favorite` | お気に入りフラグ |

## 出力 CSV フォーマット

| カラム | 説明 |
|-------|------|
| `id` | ブックマーク ID |
| `title` | タイトル |
| `url` | URL（元の表記を保持・正規化なし）|
| `created` | 作成日時 |
| `folder` | コレクションパス |
| `tags` | タグ |

## 開発

```bash
# テスト実行
cargo test

# Lint
cargo clippy

# フォーマット
cargo fmt
```

## 依存クレート

| クレート | バージョン | 用途 |
|---------|-----------|------|
| [csv](https://crates.io/crates/csv) | 1.3 | CSV 読み書き |
| [serde](https://crates.io/crates/serde) | 1 | シリアライズ / デシリアライズ |
| [anyhow](https://crates.io/crates/anyhow) | 1.0 | エラーハンドリング |
| [clap](https://crates.io/crates/clap) | 4.5 | CLI 引数パース |

## ライセンス

MIT
