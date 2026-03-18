# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## このリポジトリの目的

- Raindrop.ioからエクスポートしたCSVファイル内の重複URLを検出・抽出するCLIツール
- 入力: Raindrop.ioのエクスポートCSV
- 出力: 重複URLのエントリ一覧（id, title, url, created, folder, tags）
- 成果物: 設計書（docs/）、実行バイナリ

## 開発の前提

- 言語: Rust
- ビルド: `cargo build --release`
- 実行: `cargo run -- <csvファイルパス>`
- テスト: `cargo test`
- Lint/Format: `cargo clippy` / `cargo fmt`
- サンプルファイル: `./samples/`

## 出力項目

重複URLが検出された場合、以下の項目を出力する:

| フィールド | CSVカラム名 |
|-----------|------------|
| id        | id         |
| タイトル  | title      |
| URL       | url        |
| 作成日時  | created    |
| コレクション | folder  |
| タグ      | tags       |

## コーディング規約（重要）

- 命名規則: Rustの標準規約（snake_case, CamelCase）に従う
- エラー処理: `Result`型を使い、`unwrap()`は避ける
- 禁止事項: `unsafe`ブロックの使用

## エージェント情報

- 報告フォルダ名: duplicate-raindrop
- 表示名: DuplicateRaindrop

## 作業記録

- タスク完了時・コンパクト前・セッション終了前に `record-work` スキルを実行する
