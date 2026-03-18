# Changelog

## [Unreleased]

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
