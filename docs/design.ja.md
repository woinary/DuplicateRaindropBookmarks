# 設計書: DuplicateRaindropBookmarks

## 概要

Raindrop.io からエクスポートした CSV ファイル内の重複 URL を検出・抽出する CLI ツール。

- **バイナリ名**: `dup-raindrop`
- **言語**: Rust (edition 2024)
- **入力**: Raindrop.io エクスポート CSV
- **出力**: 重複 URL エントリの CSV（stdout またはファイル）

---

## 入力フォーマット

| 項目 | 値 |
|------|-----|
| エンコーディング | UTF-8 |
| 区切り文字 | カンマ (`,`) |
| クォート文字 | `"` |
| ヘッダー行 | あり |

### カラム定義

```
id, title, note, excerpt, url, folder, tags, created, cover, highlights, favorite
```

- `tags`: カンマ区切り文字列が 1 フィールドに格納（例: `"Games, HoI4"`）
- `folder`: フォルダ階層は文字列として格納（例: `放置中 / Rust関連`）

---

## 出力フォーマット

URL（大文字小文字を区別しない）が 2 件以上存在するエントリのみ CSV 出力。

| フィールド | CSVカラム名 | 説明 |
|-----------|------------|------|
| id        | id         | Raindrop エントリ ID |
| title     | title      | ブックマークタイトル |
| url       | url        | URL（重複判定キー）|
| created   | created    | 作成日時（ISO 8601）|
| folder    | folder     | コレクションパス |
| tags      | tags       | タグ |

同一 URL のエントリをグループとしてまとめて出力する。stdout 出力時はグループ間に `--` の区切り行を挿入する。`--output` でファイル出力する場合は区切りなしの純粋な CSV になる。`--no-separator` / `-n` フラグを使うと stdout 出力でも区切りを抑制できる。

---

## アーキテクチャ

### モジュール構成

```
src/
├── lib.rs                   — 統合テスト向けにモジュールを公開
├── main.rs                  — エントリポイント・CLI 引数パース
├── raindrop_csv.rs          — Raindrop.io エクスポート CSV の読み込み・デシリアライズ
├── duplicate_detector.rs    — 重複 URL の検出とグループ化
└── output_csv.rs            — グループ化された結果の CSV 出力（stdout / ファイル）
```

### 主要な型

#### `RaindropRecord`（`raindrop_csv.rs`）

```rust
#[derive(Deserialize, Clone)]
struct RaindropRecord {
    id, title, note, excerpt, url, folder, tags,
    created, cover, highlights, favorite: String,
}
```

#### `OutputRecord`（`duplicate_detector.rs`）

```rust
#[derive(Serialize, Clone, PartialEq)]
struct OutputRecord {
    id, title, url, created, folder, tags: String,
}
```

#### `OutputDest`（`output_csv.rs`）

```rust
enum OutputDest {
    Stdout,
    File(PathBuf),
}
```

---

## 処理フロー

```
main()
  ├─ clap で CLI 引数パース
  │    input: PathBuf（必須）
  │    --output / -o: Option<PathBuf>（省略時 stdout）
  │    --no-separator / -n: bool（stdout 出力でも区切りを抑制）
  │
  ├─ raindrop_csv::load_records(path) -> Vec<RaindropRecord>
  │    csv::ReaderBuilder でデシリアライズ
  │    ファイル不存在・空・フォーマット不正はエラー
  │
  ├─ duplicate_detector::find_duplicates(records) -> Vec<Vec<OutputRecord>>
  │    HashMap で URL（小文字化）をキーにグループ集計
  │    2 件以上のグループのみ抽出
  │    グループを初出現位置順にソート
  │    グループ内は入力順を保持
  │
  └─ output_csv::write_csv(groups, dest, separator) -> Result<()>
       ヘッダー行を出力後、グループごとにシリアライズ
       separator=true の場合のみグループ間に `--` の区切り行を挿入（stdout 出力時・--no-separator なし）
```

### URL 照合方式

大文字小文字を区別しない完全一致（正規化なし）。末尾スラッシュやクエリパラメータの違い、
パーセントエンコーディングのケース差（`%E3` と `%e3` など）は同一 URL として扱う。

---

## エラーハンドリング

- 全層で `anyhow::Result<()>` + `?` 伝播
- `unwrap()` / `expect()` 使用禁止
- ファイルオープン・CSV パース失敗には `.with_context(|| ...)` でメッセージ付与
- `main()` は `-> anyhow::Result<()>` として anyhow にエラー出力を委ねる

---

## 依存クレート

| クレート | バージョン | 用途 |
|---------|-----------|------|
| csv | 1.3 | CSV 読み書き |
| serde | 1 | シリアライズ / デシリアライズ |
| anyhow | 1.0 | エラーハンドリング |
| clap | 4.5 | CLI 引数パース |
| tempfile | 3 (dev) | テスト用一時ファイル |

---

## CLI 使用方法

```bash
# stdout に出力（グループ間に区切りあり）
dup-raindrop <CSVファイルパス>

# ファイルに出力（純粋な CSV・区切りなし）
dup-raindrop <CSVファイルパス> --output <出力パス>
dup-raindrop <CSVファイルパス> -o <出力パス>

# stdout 出力でも区切りを抑制（パイプ連携用）
dup-raindrop <CSVファイルパス> --no-separator
dup-raindrop <CSVファイルパス> -n
```

---

## テスト方針

| 種別 | モジュール | 内容 |
|------|-----------|------|
| 単体 | `duplicate_detector` | 重複なし→空Vec、2件グループ、3件グループ（入力順確認）、複数グループ（初出現順確認）、大文字小文字無視 |
| 単体 | `raindrop_csv` | 正常 CSV、空ファイル、不正パス、不正フォーマット |
| 単体 | `output_csv` | 1グループ（区切りなし）、複数グループ（区切りあり）、複数グループ（区切りなし）|
| 統合 | `integration_test` | 引数なし、存在しないファイル、空ファイル、ヘッダーのみCSV、不正フォーマット、重複なし、stderrメッセージ確認、重複数のstderr確認、全グループ検出、区切り動作（ファイル/stdout/--no-separator）、ファイル出力 |

---

## テストデータ

| ファイル | 内容 |
|---------|------|
| `testdata/with_duplicates.csv` | 4 重複グループ（計 9 件）+ 1 件のユニークエントリ、計 10 行 |
| `testdata/no_duplicates.csv` | 3 件、全て異なる URL |
