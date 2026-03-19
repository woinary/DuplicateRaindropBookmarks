# コードレビュー: DuplicateRaindropBookmarks

レビュー日: 2026-03-18

## 総評

全体として、設計・実装・テストの3層が揃っており、CLIツールとして実用レベルに仕上がっている。
以下、改善点を優先度順に列挙する。

---

## 1. 要対応: 削除漏れの旧ファイル

リネーム前のファイルが残っている。コンパイルには影響しないが、紛らわしい。

| 対象 | 対処 |
|------|------|
| `src/detector.rs` | 削除（`src/duplicate_detector.rs` に置き換え済み） |
| `docs/design.md` | 削除（`design.en.md` / `design.ja.md` に分割済み） |
| `result.csv` | ツールの出力テスト時に生成された不要ファイル。削除するか `.gitignore` に追加 |

**対処状況 (2026-03-18)**: 対処済み（ファイル削除は手動実施済み。`result.csv` は `.gitignore` に追加）

---

## 2. 要対応: README の記述がコードと不一致

### README.md（英語版）

- **L13**: `Results are sorted by URL (ascending), then by created (ascending) within each group` → 現在は入力順（初出現順）でグループ化され、グループ内も入力順を保持する。ソートの記述は旧仕様
- **L43-48**: 出力例にグループ間の `--` 区切り行が反映されていない

### README.ja.md（日本語版）

- **L13**: `結果は URL 昇順、同一 URL グループ内は created 昇順でソート` → 同上、旧仕様の記述
- **L44**: 出力例のステータスメッセージが `重複エントリ数: 3` → 実際は英語 `Duplicate entries: 3` に変更済み
- **L55**: `重複URLは見つかりませんでした。` → 実際は `No duplicate URLs found.` に変更済み
- **L43-48**: 出力例にグループ間の `--` 区切り行が反映されていない

**対処状況 (2026-03-18)**: 対処済み（README.md・README.ja.md の両方を修正。ソート順の記述を入力順に変更、出力例を `--` 区切りありで更新、メッセージを英語に統一、`--no-separator` オプションの説明を追加）

---

## 3. 推奨: ソースコードの改善

### raindrop_csv.rs — metadata と open の二重アクセス

`load_records` で `fs::metadata` を呼んだ後に `ReaderBuilder::from_path` でもう一度ファイルを開いている。TOCTOU（Time-of-check to time-of-use）問題ではないが、2回ファイルシステムにアクセスする無駄がある。
`File::open` → `metadata()` でファイルサイズを確認 → `ReaderBuilder::from_reader` に渡す形にすれば1回で済む。

**対処状況 (2026-03-18)**: 対処済み（`File::open` → `file.metadata()` → `from_reader(file)` の1回アクセスに変更）

### duplicate_detector.rs — HashMap を2つ持つ冗長性

`first_seen` と `url_map` を別々の `HashMap` で管理している。`IndexMap`（indexmap クレート）を使えば挿入順を保持しつつ1つの Map で済み、`first_seen` が不要になる。
ただし依存クレート追加とのトレードオフがあるため、現状でも許容範囲。

**対処状況 (2026-03-18)**: 保留（依存クレート追加のトレードオフあり、現状許容範囲）

### output_csv.rs — `--` 区切り行の CSV 整合性

`flexible(true)` を使って1フィールドの区切り行を書いている。CSV パーサーで出力を読み返す場合、この行がパースエラーになる可能性がある。
出力を機械的に再処理する想定があるなら `--,,,,,`（6フィールド）にするか、区切り行を含まない「純正 CSV モード」のオプションを検討する余地がある。

**対処状況 (2026-03-18)**: 対処済み（仕様変更: `--output` ファイル出力時は区切りなしの純粋な CSV、stdout 出力時のみ `--` 区切りを挿入。`--no-separator` / `-n` オプションで stdout でも抑制可能。`flexible(true)` は separator=true のときのみ使用）

### Cargo.toml — `description` / `license` フィールド未設定

公開予定がなくても `description` を入れておくと `cargo metadata` やツール連携時に有用。
`license = "MIT"` は README に記載があるので Cargo.toml にも入れると一貫性がある。

**対処状況 (2026-03-18)**: 対処済み（`description` と `license = "MIT"` を追加）

---

## 4. 推奨: テストの改善

### 統合テスト — ヘッダーのみ（データ行なし）の CSV ケースがない

ヘッダー行はあるがデータ行が0件のCSVを入力したとき、現在のコードは空の `Vec<RaindropRecord>` を返して「No duplicate URLs found.」で正常終了する。これが意図した動作であることをテストで明示すると良い。

### 統合テスト — stderr メッセージの検証が弱い

`test_no_duplicates_exits_success_with_no_output` は stdout が空であることだけ確認しているが、stderr に `No duplicate URLs found.` が出ていることも検証すると仕様のドキュメントになる。同様に重複あり時の `Duplicate entries: N` の検証もあると良い。

### 統合テスト — `test_output_has_separators_between_groups` の脆弱性

`content.matches("\n--\n").count()` でセパレータ数を数えているが、末尾改行の有無によって最後のセパレータがマッチしない可能性がある。OS間のテスト安定性のために `\r\n` も考慮すると堅牢になる（ただし現在の csv クレートのデフォルトは `\n` のため実質問題にはなりにくい）。

**対処状況 (2026-03-18)**: 対処済み（以下を追加: `test_header_only_csv_exits_with_no_duplicates`、`test_no_duplicates_stderr_message`、`test_duplicates_stderr_shows_count`。また `test_output_has_separators_between_groups` を3ケースに拡張: ファイル出力で区切りなし、stdout で区切りあり、`--no-separator` で区切りなし）

---

## 5. 推奨: ドキュメントの改善

### design.en.md — URL matching セクションの表現が曖昧

> Differences in trailing slashes, query parameters, or percent-encoding digit case
> are treated as the same URL when they differ only in letter case

これは「末尾スラッシュやクエリパラメータの違いも同一視する」と誤読される。実際は `to_lowercase()` による全体一致であり、正規化は行わない。「末尾スラッシュの違いは別 URL」であることを明記すべき。
design.ja.md の対応箇所は正確に記述されている。

**対処状況 (2026-03-18)**: 対処済み（`design.en.md` の URL matching セクションを正確な表現に修正。正規化は行わず、末尾スラッシュの違いは別URLと明記）

### .gitignore がない

`target/`、`result.csv` などをバージョン管理から除外するために `.gitignore` の追加を推奨。

**対処状況 (2026-03-18)**: 対処済み（既存の `.gitignore` に `result.csv` を追加。`/target` は既に記載済み）

---

## 6. 軽微: 将来の拡張に向けた検討事項

以下は現時点では対応不要だが、今後の拡張で検討する余地がある項目。

- **URL 正規化の導入**: 末尾スラッシュ除去、スキーム統一（http/https）、クエリパラメータの正規化など。false positive のリスクと引き換えに検出率向上
- **出力フォーマットの選択**: `--format json` や `--format table` のような出力形式の切り替え
- **重複グループ数の表示**: ~~現在はのべ件数のみ。`Duplicate entries: 9 (4 groups)` のようにグループ数も表示すると視認性向上~~ → [#1](https://github.com/woinary/DuplicateRaindropBookmarks/issues/1) で対処済み（2026-03-19）
- **exit code の使い分け**: ~~重複あり=1、なし=0 とすることでシェルスクリプトから結果を判定しやすくなる~~ → [#2](https://github.com/woinary/DuplicateRaindropBookmarks/issues/2) で対処済み（2026-03-18）

**対処状況 (2026-03-19)**: URL正規化・出力フォーマットは将来検討のまま。重複グループ数表示・exit codeは実装完了
