# dup-raindrop

A CLI tool to detect and extract duplicate URLs from CSV files exported by [Raindrop.io](https://raindrop.io/).

[日本語版 README はこちら](README.ja.md)

## Features

- Detects duplicate URLs from Raindrop.io export CSV files
- URL matching is **case-insensitive** (e.g., `https://Example.COM/path` and `https://example.com/path` are treated as the same URL)
- Outputs results to stdout (default) or a file (`--output`)
- Output fields: `id`, `title`, `url`, `created`, `folder`, `tags`
- Results are grouped by first-seen URL order (input order); entry order within each group is also preserved from the input

## Requirements

- Rust 1.85 or later

## Installation

```bash
git clone <repository-url>
cd DuplicateRaindropBookmarks
cargo build --release
```

The binary will be available at `target/release/dup-raindrop`.

## Usage

```bash
# Output to stdout (with group separators)
dup-raindrop <CSV file path>

# Output to a file (plain CSV, no separators)
dup-raindrop <CSV file path> --output <output file path>
dup-raindrop <CSV file path> -o <output file path>

# Suppress group separators in stdout output (pipe-friendly)
dup-raindrop <CSV file path> --no-separator
dup-raindrop <CSV file path> -n
```

When writing to stdout, a `--` separator line is inserted between duplicate groups.
When writing to a file (`--output`), the output is a plain CSV with no separator lines.
Use `--no-separator` / `-n` to suppress the separator even in stdout output (useful for piping).

### Example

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
1001,Example Site,https://example.com,2024-01-01T00:00:00.000Z,Unsorted,Tech
1002,Example Site (re-added),https://example.com,2024-06-01T00:00:00.000Z,Favorites,Tech
--
1003,Example Site (copy),https://example.com/about,2023-11-15T00:00:00.000Z,Archive,"Tech, Web"
1004,Example Site (copy 2),https://example.com/about,2024-03-01T00:00:00.000Z,Archive,"Tech, Web"
```

If no duplicates are found, a message is printed to stderr and the process exits successfully with no stdout output.

```bash
$ ./target/release/dup-raindrop export.csv
No duplicate URLs found.
```

### Exit Codes

| Exit Code | Meaning |
|-----------|---------|
| `0` | No duplicates found |
| `1` | Duplicates found |
| `2` | Error (invalid file, wrong format, etc.) |

This makes it easy to use in shell scripts:

```bash
dup-raindrop export.csv && echo "No duplicates found"
```

## Input CSV Format

This tool expects the standard Raindrop.io export format:

| Column | Description |
|--------|-------------|
| `id` | Bookmark ID |
| `title` | Bookmark title |
| `note` | Note |
| `excerpt` | Excerpt |
| `url` | URL (used for duplicate detection) |
| `folder` | Collection path |
| `tags` | Tags (comma-separated within a single field) |
| `created` | Created date (ISO 8601) |
| `cover` | Cover image URL |
| `highlights` | Highlights |
| `favorite` | Favorite flag |

## Output CSV Format

| Column | Description |
|--------|-------------|
| `id` | Bookmark ID |
| `title` | Bookmark title |
| `url` | URL (original, not normalized) |
| `created` | Created date |
| `folder` | Collection path |
| `tags` | Tags |

## Development

```bash
# Run tests
cargo test

# Lint
cargo clippy

# Format
cargo fmt
```

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| [csv](https://crates.io/crates/csv) | 1.3 | CSV reading/writing |
| [serde](https://crates.io/crates/serde) | 1 | Serialization/Deserialization |
| [anyhow](https://crates.io/crates/anyhow) | 1.0 | Error handling |
| [clap](https://crates.io/crates/clap) | 4.5 | CLI argument parsing |

## License

MIT
