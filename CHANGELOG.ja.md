# 更新履歴

## [未リリース]

## [v0.1.0] - 2026-03-18

### 追加
- `dup-raindrop` CLIツールの初回リリース
- Raindrop.ioエクスポートCSVから重複URLを検出・抽出
- URLの大文字小文字を区別しない比較
- stdout出力時に重複グループ間へ `--` セパレーターを挿入
- `--output` / `-o` オプションでファイル出力（セパレーターなしのプレーンCSV）
- `--no-separator` / `-n` オプションでstdout出力のセパレーターを抑制
- 出力フィールド: `id`, `title`, `url`, `created`, `folder`, `tags`
- 初出現URL順でグループ化（入力順を保持）
