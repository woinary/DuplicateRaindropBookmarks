//! Writes duplicate bookmark records to CSV output.
//!
//! Supports writing to stdout or a file via [`OutputDest`].
//! When `separator` is `true`, a `--` line is written between each duplicate group.
//! When `separator` is `false` (e.g. for file output or pipe-friendly stdout), groups are
//! written consecutively as a plain CSV.

use crate::duplicate_detector::OutputRecord;
use anyhow::{Context, Result};
use csv::WriterBuilder;
use std::fs::File;
use std::io::{self, BufWriter, Write};
use std::path::PathBuf;

/// Destination for CSV output: stdout or a file path.
pub enum OutputDest {
    Stdout,
    File(PathBuf),
}

/// Writes grouped duplicate bookmark records as CSV to the specified destination.
///
/// When `separator` is `true`, a `--` line is inserted between groups.
/// When `separator` is `false`, groups are written as a plain CSV with no separator lines.
pub fn write_csv(groups: &[Vec<OutputRecord>], dest: OutputDest, separator: bool) -> Result<()> {
    match dest {
        OutputDest::Stdout => {
            let stdout = io::stdout();
            let buf = BufWriter::new(stdout.lock());
            write_to(groups, buf, separator)
        }
        OutputDest::File(path) => {
            let file = File::create(&path)
                .with_context(|| format!("Failed to create output file: {}", path.display()))?;
            let buf = BufWriter::new(file);
            write_to(groups, buf, separator)
        }
    }
}

/// Serializes grouped records as CSV into the given writer.
///
/// When `separator` is `true`, inserts a `--` line between groups.
fn write_to<W: Write>(groups: &[Vec<OutputRecord>], writer: W, separator: bool) -> Result<()> {
    // flexible(true) is needed only when writing the separator row (fewer fields than data rows).
    let mut wtr = WriterBuilder::new().flexible(separator).from_writer(writer);
    for (i, group) in groups.iter().enumerate() {
        if separator && i > 0 {
            wtr.write_record(["--"])
                .with_context(|| "Failed to write separator")?;
        }
        for record in group {
            wtr.serialize(record)
                .with_context(|| "Failed to write CSV record")?;
        }
    }
    wtr.flush().with_context(|| "Failed to flush output")?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::duplicate_detector::OutputRecord;
    use tempfile::NamedTempFile;

    fn make_record(id: &str, url: &str) -> OutputRecord {
        OutputRecord {
            id: id.to_string(),
            title: String::new(),
            url: url.to_string(),
            created: String::new(),
            folder: String::new(),
            tags: String::new(),
        }
    }

    #[test]
    fn test_single_group_has_no_separator() {
        let groups = vec![vec![
            make_record("1", "https://example.com"),
            make_record("2", "https://example.com"),
        ]];
        let f = NamedTempFile::new().unwrap();
        let path = f.path().to_path_buf();
        write_csv(&groups, OutputDest::File(path.clone()), true).unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        assert!(content.contains("id,title,url,created,folder,tags"));
        assert!(content.contains("https://example.com"));
        assert!(
            !content.contains("--"),
            "single group must have no separator"
        );
    }

    #[test]
    fn test_multiple_groups_have_separator() {
        let groups = vec![
            vec![
                make_record("1", "https://alpha.example.com"),
                make_record("2", "https://alpha.example.com"),
            ],
            vec![
                make_record("3", "https://beta.example.com"),
                make_record("4", "https://beta.example.com"),
            ],
        ];
        let f = NamedTempFile::new().unwrap();
        let path = f.path().to_path_buf();
        write_csv(&groups, OutputDest::File(path.clone()), true).unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        assert!(
            content.contains("--"),
            "multiple groups must have separator"
        );
        // Separator appears exactly once (between the two groups)
        assert_eq!(content.matches("--").count(), 1);
    }

    #[test]
    fn test_multiple_groups_no_separator() {
        let groups = vec![
            vec![
                make_record("1", "https://alpha.example.com"),
                make_record("2", "https://alpha.example.com"),
            ],
            vec![
                make_record("3", "https://beta.example.com"),
                make_record("4", "https://beta.example.com"),
            ],
        ];
        let f = NamedTempFile::new().unwrap();
        let path = f.path().to_path_buf();
        write_csv(&groups, OutputDest::File(path.clone()), false).unwrap();

        let content = std::fs::read_to_string(&path).unwrap();
        assert!(
            !content.contains("--"),
            "separator=false must produce no separator lines"
        );
    }
}
