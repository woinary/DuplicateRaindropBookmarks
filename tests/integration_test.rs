use std::io::Write as _;
use std::path::Path;
use tempfile::NamedTempFile;

const TESTDATA_WITH_DUPS: &str = "testdata/with_duplicates.csv";
const TESTDATA_NO_DUPS: &str = "testdata/no_duplicates.csv";

fn manifest_path(relative: &str) -> std::path::PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(relative)
}

fn bin() -> std::process::Command {
    std::process::Command::new(env!("CARGO_BIN_EXE_dup-raindrop"))
}

// No file specified → clap shows help and exits with error
#[test]
fn test_no_args_exits_with_error() {
    let output = bin().output().unwrap();
    assert!(
        !output.status.success(),
        "missing args should exit with error"
    );
    assert_eq!(output.status.code(), Some(2), "missing args should exit with code 2");
}

// Wrong file name → exits with error
#[test]
fn test_nonexistent_file_exits_with_error() {
    let output = bin().arg("/nonexistent/file.csv").output().unwrap();
    assert!(
        !output.status.success(),
        "nonexistent file should exit with error"
    );
    assert_eq!(output.status.code(), Some(2), "nonexistent file should exit with code 2");
}

// Empty file → exits with error
#[test]
fn test_empty_file_exits_with_error() {
    let f = NamedTempFile::new().unwrap();
    let output = bin().arg(f.path()).output().unwrap();
    assert!(
        !output.status.success(),
        "empty file should exit with error"
    );
    assert_eq!(output.status.code(), Some(2), "empty file should exit with code 2");
}

// Wrong CSV format → exits with error
#[test]
fn test_invalid_csv_format_exits_with_error() {
    let mut f = NamedTempFile::new().unwrap();
    f.write_all(b"col1,col2\nval1,val2\n").unwrap();
    let output = bin().arg(f.path()).output().unwrap();
    assert!(
        !output.status.success(),
        "invalid CSV format should exit with error"
    );
    assert_eq!(output.status.code(), Some(2), "invalid CSV format should exit with code 2");
}

// Header-only CSV (no data rows) → exits successfully with no stdout output
#[test]
fn test_header_only_csv_exits_with_no_duplicates() {
    let mut f = NamedTempFile::new().unwrap();
    f.write_all(b"id,title,note,excerpt,url,folder,tags,created,cover,highlights,favorite\n")
        .unwrap();
    let output = bin().arg(f.path()).output().unwrap();
    assert!(
        output.status.success(),
        "header-only CSV should exit successfully"
    );
    assert_eq!(output.status.code(), Some(0), "no duplicates should exit with code 0");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.is_empty(),
        "no stdout output expected for header-only CSV: {:?}",
        stdout
    );
}

// No duplicates → exits successfully with no stdout output
#[test]
fn test_no_duplicates_exits_success_with_no_output() {
    let path = manifest_path(TESTDATA_NO_DUPS);
    let output = bin().arg(&path).output().unwrap();
    assert!(
        output.status.success(),
        "no duplicates should still exit OK"
    );
    assert_eq!(output.status.code(), Some(0), "no duplicates should exit with code 0");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        stdout.is_empty(),
        "no stdout output expected when no duplicates: {:?}",
        stdout
    );
}

// No duplicates → stderr shows "No duplicate URLs found."
#[test]
fn test_no_duplicates_stderr_message() {
    let path = manifest_path(TESTDATA_NO_DUPS);
    let output = bin().arg(&path).output().unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("No duplicate URLs found."),
        "stderr should contain 'No duplicate URLs found.', got: {:?}",
        stderr
    );
}

// Duplicates present → exits with code 1 and stderr shows "Duplicate entries: N (M groups)"
#[test]
fn test_duplicates_stderr_shows_count() {
    let path = manifest_path(TESTDATA_WITH_DUPS);
    let output = bin().arg(&path).output().unwrap();
    assert_eq!(output.status.code(), Some(1), "duplicates found should exit with code 1");
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert!(
        stderr.contains("Duplicate entries: 9 (4 groups)"),
        "stderr should contain 'Duplicate entries: 9 (4 groups)', got: {:?}",
        stderr
    );
}

// Duplicates present → 4 groups (9 entries total) detected and grouped correctly.
//
// with_duplicates.csv layout (input order):
//   idx 0: 1001  https://example.com          ┐ group 1 (exact match ×2)
//   idx 1: 1002  https://example.com          ┘
//   idx 2: 1003  https://unique.example.com     (unique – not in output)
//   idx 3: 1004  https://example.com/page      ┐ group 2 (URL case ×2)
//   idx 4: 1005  https://triple.example.com   ─┐
//   idx 5: 1006  https://Example.COM/page      ┘ group 2 continued
//   idx 6: 1007  https://triple.example.com   ─┤ group 3 (triple ×3)
//   idx 7: 1008  https://example.com/%E3%81%82 ┐ group 4 (percent-encoding case ×2)
//   idx 8: 1009  https://example.com/%e3%81%82 ┘
//   idx 9: 1010  https://triple.example.com   ─┘ group 3 continued
#[test]
fn test_with_duplicates_detects_all_groups() {
    let path = manifest_path(TESTDATA_WITH_DUPS);
    let records = dup_raindrop::raindrop_csv::load_records(&path).expect("failed to load CSV");
    let groups = dup_raindrop::duplicate_detector::find_duplicates(&records);

    assert_eq!(groups.len(), 4, "expected 4 duplicate groups");
    let total: usize = groups.iter().map(|g| g.len()).sum();
    assert_eq!(total, 9, "expected 9 duplicate entries in total");

    let all: Vec<_> = groups.iter().flat_map(|g| g.iter()).collect();
    let ids: Vec<&str> = all.iter().map(|r| r.id.as_str()).collect();

    // Unique entry must not appear in output
    assert!(!ids.contains(&"1003"), "unique entry 1003 must not appear");

    // Group 1: https://example.com (exact match ×2), in input order
    let grp1 = &groups[0];
    assert_eq!(grp1.len(), 2);
    assert_eq!(grp1[0].id, "1001");
    assert_eq!(grp1[1].id, "1002");

    // Group 2: https://example.com/page (URL path case ×2)
    let grp2 = &groups[1];
    assert_eq!(grp2.len(), 2);
    let grp2_ids: Vec<&str> = grp2.iter().map(|r| r.id.as_str()).collect();
    assert!(grp2_ids.contains(&"1004"));
    assert!(grp2_ids.contains(&"1006"));

    // Group 3: https://triple.example.com (×3), in input order
    let grp3 = &groups[2];
    assert_eq!(grp3.len(), 3);
    assert_eq!(grp3[0].id, "1005");
    assert_eq!(grp3[1].id, "1007");
    assert_eq!(grp3[2].id, "1010");

    // Group 4: percent-encoding case (×2)
    let grp4 = &groups[3];
    assert_eq!(grp4.len(), 2);
    let grp4_ids: Vec<&str> = grp4.iter().map(|r| r.id.as_str()).collect();
    assert!(grp4_ids.contains(&"1008"));
    assert!(grp4_ids.contains(&"1009"));
}

// Separator behaviour:
//   - file output (--output): no `--` separators (plain CSV)
//   - stdout output (default): `--` separators between groups
//   - stdout + --no-separator: no `--` separators
#[test]
fn test_output_has_separators_between_groups() {
    let input = manifest_path(TESTDATA_WITH_DUPS);

    // File output: no separators
    let out = NamedTempFile::new().unwrap();
    bin()
        .arg(&input)
        .arg("--output")
        .arg(out.path())
        .status()
        .unwrap();
    let content = std::fs::read_to_string(out.path()).unwrap();
    assert!(
        !content.contains("\n--\n"),
        "file output must not contain separator lines"
    );

    // stdout output: separators present (4 groups → 3 separators)
    let output = bin().arg(&input).output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert_eq!(
        stdout.matches("\n--\n").count(),
        3,
        "stdout output must have 3 separators for 4 groups"
    );

    // stdout + --no-separator: no separators
    let output = bin().arg(&input).arg("--no-separator").output().unwrap();
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        !stdout.contains("\n--\n"),
        "--no-separator must suppress separator lines"
    );
}

// --output writes results to a file; exits with code 1 when duplicates found
#[test]
fn test_output_to_file() {
    let input = manifest_path(TESTDATA_WITH_DUPS);
    let out = NamedTempFile::new().unwrap();

    let status = bin()
        .arg(&input)
        .arg("--output")
        .arg(out.path())
        .status()
        .unwrap();

    assert_eq!(status.code(), Some(1), "duplicates found should exit with code 1");
    let content = std::fs::read_to_string(out.path()).unwrap();
    assert!(content.contains("id,title,url,created,folder,tags"));
    assert!(content.contains("https://example.com"));
    assert!(content.contains("1001"));
}
