//! Detects duplicate URLs across a set of Raindrop.io bookmark records.
//!
//! URL comparison is case-insensitive. Duplicate groups appear in the order
//! their first entry was found in the input; within each group, input order is preserved.

use crate::raindrop_csv::RaindropRecord;
use serde::Serialize;
use std::collections::HashMap;

/// A bookmark record filtered down to the fields included in duplicate output.
#[derive(Debug, Serialize, Clone, PartialEq)]
pub struct OutputRecord {
    pub id: String,
    pub title: String,
    pub url: String,
    pub created: String,
    pub folder: String,
    pub tags: String,
}

/// Converts a full [`RaindropRecord`] into an [`OutputRecord`] by selecting output fields.
impl From<&RaindropRecord> for OutputRecord {
    fn from(r: &RaindropRecord) -> Self {
        OutputRecord {
            id: r.id.clone(),
            title: r.title.clone(),
            url: r.url.clone(),
            created: r.created.clone(),
            folder: r.folder.clone(),
            tags: r.tags.clone(),
        }
    }
}

/// Returns all records whose URL (case-insensitive) appears more than once,
/// grouped by URL.
///
/// Groups are ordered by the position of their first occurrence in `records`.
/// Within each group, the original input order is preserved.
pub fn find_duplicates(records: &[RaindropRecord]) -> Vec<Vec<OutputRecord>> {
    let mut first_seen: HashMap<String, usize> = HashMap::new();
    let mut url_map: HashMap<String, Vec<OutputRecord>> = HashMap::new();

    for (i, record) in records.iter().enumerate() {
        let key = record.url.to_lowercase();
        first_seen.entry(key.clone()).or_insert(i);
        url_map
            .entry(key)
            .or_default()
            .push(OutputRecord::from(record));
    }

    let mut groups: Vec<(usize, Vec<OutputRecord>)> = url_map
        .into_iter()
        .filter(|(_, entries)| entries.len() >= 2)
        .map(|(key, entries)| (first_seen[&key], entries))
        .collect();

    // Sort groups by first-seen position; input order within groups is naturally preserved.
    groups.sort_by_key(|(pos, _)| *pos);
    groups.into_iter().map(|(_, entries)| entries).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::raindrop_csv::RaindropRecord;

    fn make_record(id: &str, url: &str, created: &str) -> RaindropRecord {
        RaindropRecord {
            id: id.to_string(),
            title: String::new(),
            note: String::new(),
            excerpt: String::new(),
            url: url.to_string(),
            folder: String::new(),
            tags: String::new(),
            created: created.to_string(),
            cover: String::new(),
            highlights: String::new(),
            favorite: String::new(),
        }
    }

    #[test]
    fn test_no_duplicates() {
        let records = vec![
            make_record("1", "https://example.com", "2025-01-01T00:00:00.000Z"),
            make_record("2", "https://other.com", "2025-01-02T00:00:00.000Z"),
        ];
        let groups = find_duplicates(&records);
        assert!(groups.is_empty());
    }

    #[test]
    fn test_two_duplicates_form_one_group() {
        let records = vec![
            make_record("1", "https://example.com", "2025-01-01T00:00:00.000Z"),
            make_record("2", "https://example.com", "2025-01-02T00:00:00.000Z"),
        ];
        let groups = find_duplicates(&records);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].len(), 2);
        assert_eq!(groups[0][0].id, "1");
        assert_eq!(groups[0][1].id, "2");
    }

    #[test]
    fn test_case_insensitive_url() {
        let records = vec![
            make_record("1", "https://Example.COM/Path", "2025-01-01T00:00:00.000Z"),
            make_record("2", "https://example.com/path", "2025-01-02T00:00:00.000Z"),
        ];
        let groups = find_duplicates(&records);
        assert_eq!(groups.len(), 1);
        // Original URLs are preserved in output
        let ids: Vec<&str> = groups[0].iter().map(|r| r.id.as_str()).collect();
        assert!(ids.contains(&"1"));
        assert!(ids.contains(&"2"));
    }

    #[test]
    fn test_three_duplicates_in_input_order() {
        let records = vec![
            make_record("1", "https://example.com", "2025-01-01T00:00:00.000Z"),
            make_record("2", "https://example.com", "2025-01-03T00:00:00.000Z"),
            make_record("3", "https://example.com", "2025-01-02T00:00:00.000Z"),
        ];
        let groups = find_duplicates(&records);
        assert_eq!(groups.len(), 1);
        assert_eq!(groups[0].len(), 3);
        // Input order is preserved
        assert_eq!(groups[0][0].id, "1");
        assert_eq!(groups[0][1].id, "2");
        assert_eq!(groups[0][2].id, "3");
    }

    #[test]
    fn test_multiple_groups_in_first_seen_order() {
        let records = vec![
            make_record("1", "https://alpha.example.com", "2025-01-01T00:00:00.000Z"),
            make_record("2", "https://beta.example.com", "2025-01-01T00:00:00.000Z"),
            make_record("3", "https://alpha.example.com", "2025-01-02T00:00:00.000Z"),
            make_record("4", "https://beta.example.com", "2025-01-02T00:00:00.000Z"),
        ];
        let groups = find_duplicates(&records);
        assert_eq!(groups.len(), 2);
        // alpha was seen first
        assert_eq!(groups[0][0].id, "1");
        assert_eq!(groups[0][1].id, "3");
        // beta was seen second
        assert_eq!(groups[1][0].id, "2");
        assert_eq!(groups[1][1].id, "4");
    }
}
