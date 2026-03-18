# Design Document: DuplicateRaindropBookmarks

## Overview

A CLI tool that detects and extracts duplicate URLs from CSV files exported by Raindrop.io.

- **Binary name**: `dup-raindrop`
- **Language**: Rust (edition 2024)
- **Input**: Raindrop.io export CSV
- **Output**: Duplicate URL entries as CSV (stdout or file)

---

## Input Format

| Item | Value |
|------|-------|
| Encoding | UTF-8 |
| Delimiter | Comma (`,`) |
| Quote character | `"` |
| Header row | Present |

### Column definitions

```
id, title, note, excerpt, url, folder, tags, created, cover, highlights, favorite
```

- `tags`: comma-separated values stored in a single field (e.g. `"Games, HoI4"`)
- `folder`: folder hierarchy stored as a string (e.g. `Backlog / Rust`)

---

## Output Format

Only entries whose URL (case-insensitive) appears more than once are output.

| Field   | CSV column | Description |
|---------|-----------|-------------|
| id      | id        | Raindrop entry ID |
| title   | title     | Bookmark title |
| url     | url       | URL (duplicate detection key) |
| created | created   | Creation date (ISO 8601) |
| folder  | folder    | Collection path |
| tags    | tags      | Tags |

Entries are grouped by URL. When writing to stdout, a `--` separator line is written between groups. When writing to a file (`--output`), the output is a plain CSV with no separator lines. The `--no-separator` / `-n` flag suppresses separators even in stdout output.

---

## Architecture

### Module structure

```
src/
├── lib.rs                   — exposes modules for use in integration tests
├── main.rs                  — entry point and CLI argument parsing
├── raindrop_csv.rs          — reads and deserializes Raindrop.io export CSV
├── duplicate_detector.rs    — detects duplicate URLs and groups results
└── output_csv.rs            — writes grouped results to CSV (stdout or file)
```

### Key types

#### `RaindropRecord` (`raindrop_csv.rs`)

```rust
#[derive(Deserialize, Clone)]
struct RaindropRecord {
    id, title, note, excerpt, url, folder, tags,
    created, cover, highlights, favorite: String,
}
```

#### `OutputRecord` (`duplicate_detector.rs`)

```rust
#[derive(Serialize, Clone, PartialEq)]
struct OutputRecord {
    id, title, url, created, folder, tags: String,
}
```

#### `OutputDest` (`output_csv.rs`)

```rust
enum OutputDest {
    Stdout,
    File(PathBuf),
}
```

---

## Processing Flow

```
main()
  ├─ Parse CLI arguments with clap
  │    input: PathBuf  (required)
  │    --output / -o: Option<PathBuf>  (default: stdout)
  │    --no-separator / -n: bool  (suppress group separators in stdout output)
  │
  ├─ raindrop_csv::load_records(path) -> Vec<RaindropRecord>
  │    Deserialize via csv::ReaderBuilder
  │    Error if file is missing, empty, or has wrong format
  │
  ├─ duplicate_detector::find_duplicates(records) -> Vec<Vec<OutputRecord>>
  │    Group records by lowercase URL using HashMap
  │    Keep only groups with ≥ 2 entries
  │    Sort groups by first-seen position in input
  │    Preserve input order within each group
  │
  └─ output_csv::write_csv(groups, dest, separator) -> Result<()>
       Write header row, then serialize each group
       Insert a `--` separator line between groups (stdout only, unless --no-separator)
```

### URL matching

The entire URL is compared after converting to lowercase. Trailing slashes, query
parameters, and path differences are NOT normalized — they are compared literally.
Only letter-case differences (including percent-encoding like `%E3` vs `%e3`) are
treated as equivalent. For example, `https://example.com/` and `https://example.com`
are treated as **different** URLs.

---

## Error Handling

- `anyhow::Result<()>` + `?` propagation throughout all layers
- `unwrap()` / `expect()` are forbidden
- `.with_context(|| ...)` is used to attach descriptive messages to I/O and parse errors
- `main()` returns `-> anyhow::Result<()>`, delegating error display to anyhow

---

## Dependencies

| Crate | Version | Purpose |
|-------|---------|---------|
| csv | 1.3 | CSV reading/writing |
| serde | 1 | Serialization/Deserialization |
| anyhow | 1.0 | Error handling |
| clap | 4.5 | CLI argument parsing |
| tempfile | 3 (dev) | Temporary files for tests |

---

## CLI Usage

```bash
# Output to stdout (with group separators)
dup-raindrop <csv-file>

# Output to a file (plain CSV, no separators)
dup-raindrop <csv-file> --output <output-file>
dup-raindrop <csv-file> -o <output-file>

# Suppress group separators in stdout output (pipe-friendly)
dup-raindrop <csv-file> --no-separator
dup-raindrop <csv-file> -n
```

---

## Test Strategy

| Type | Module | Description |
|------|--------|-------------|
| Unit | `duplicate_detector` | No duplicates → empty; 2-entry group; 3-entry group (input order); multiple groups (first-seen order); case-insensitive URL |
| Unit | `raindrop_csv` | Valid CSV; empty file; nonexistent path; wrong format |
| Unit | `output_csv` | Single group (no separator); multiple groups with separator; multiple groups without separator |
| Integration | `integration_test` | No args; nonexistent file; empty file; header-only CSV; wrong format; no duplicates; stderr message; duplicate count in stderr; all groups detected; separator behaviour (file/stdout/--no-separator); file output |

---

## Test Data

| File | Description |
|------|-------------|
| `testdata/with_duplicates.csv` | 10 entries across 4 duplicate groups + 1 unique entry |
| `testdata/no_duplicates.csv` | 3 entries, all unique URLs |
