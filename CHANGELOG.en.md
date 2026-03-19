# Changelog

## [Unreleased]

## [v0.2.0] - 2026-03-19

### Added
- Exit code differentiation: 0 = no duplicates, 1 = duplicates found, 2 = error ([#2](https://github.com/woinary/DuplicateRaindropBookmarks/issues/2))
- Show duplicate group count in stderr output: `Duplicate entries: N (M groups)` ([#1](https://github.com/woinary/DuplicateRaindropBookmarks/issues/1))

## [v0.1.0] - 2026-03-18

### Added
- Initial release of `dup-raindrop` CLI tool
- Detect and extract duplicate URLs from Raindrop.io export CSV files
- Case-insensitive URL matching
- Output to stdout with `--` group separators between duplicate groups
- Output to file with `--output` / `-o` option (plain CSV, no separators)
- `--no-separator` / `-n` option to suppress separators in stdout output
- Output fields: `id`, `title`, `url`, `created`, `folder`, `tags`
- Results grouped by first-seen URL order (input order preserved)
