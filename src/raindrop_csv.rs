//! Reads and deserializes Raindrop.io export CSV files.
//!
//! The expected format matches the standard Raindrop.io export:
//! `id, title, note, excerpt, url, folder, tags, created, cover, highlights, favorite`

use anyhow::{Context, Result, bail};
use csv::ReaderBuilder;
use serde::Deserialize;
use std::{fs::File, path::Path};

/// A single bookmark record as exported from Raindrop.io.
#[derive(Debug, Deserialize, Clone)]
pub struct RaindropRecord {
    pub id: String,
    pub title: String,
    pub note: String,
    pub excerpt: String,
    pub url: String,
    pub folder: String,
    pub tags: String,
    pub created: String,
    pub cover: String,
    pub highlights: String,
    pub favorite: String,
}

/// Loads all bookmark records from a Raindrop.io export CSV file.
///
/// Returns an error if the file cannot be opened, is empty, or does not match
/// the expected Raindrop.io CSV format.
pub fn load_records(path: &Path) -> Result<Vec<RaindropRecord>> {
    let file =
        File::open(path).with_context(|| format!("Failed to open file: {}", path.display()))?;
    let meta = file
        .metadata()
        .with_context(|| format!("Failed to open file: {}", path.display()))?;
    if meta.len() == 0 {
        bail!("File is empty: {}", path.display());
    }

    let mut rdr = ReaderBuilder::new().from_reader(file);

    let records: Result<Vec<RaindropRecord>, _> = rdr.deserialize().collect();
    let records = records.with_context(|| "Failed to parse CSV")?;

    Ok(records)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Write;
    use tempfile::NamedTempFile;

    fn make_csv(content: &str) -> NamedTempFile {
        let mut f = NamedTempFile::new().unwrap();
        f.write_all(content.as_bytes()).unwrap();
        f
    }

    #[test]
    fn test_load_records_success() {
        let csv = "id,title,note,excerpt,url,folder,tags,created,cover,highlights,favorite\n\
                   1,Title,,,,folder,,2025-01-01T00:00:00.000Z,,,false\n";
        let f = make_csv(csv);
        let records = load_records(f.path()).unwrap();
        assert_eq!(records.len(), 1);
        assert_eq!(records[0].id, "1");
        assert_eq!(records[0].title, "Title");
    }

    #[test]
    fn test_load_records_empty_file() {
        let f = NamedTempFile::new().unwrap();
        let result = load_records(f.path());
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("empty"));
    }

    #[test]
    fn test_load_records_invalid_path() {
        let result = load_records(Path::new("/nonexistent/file.csv"));
        assert!(result.is_err());
    }

    #[test]
    fn test_load_records_invalid_format() {
        // CSV with insufficient columns
        let csv = "id,title\n1,Title\n";
        let f = make_csv(csv);
        let result = load_records(f.path());
        assert!(result.is_err());
    }
}
