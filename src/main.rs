//! Entry point for the `dup-raindrop` CLI.
//!
//! Parses command-line arguments, loads the input CSV, finds duplicate URLs,
//! and writes the results to stdout or a file.
//!
//! Exit codes:
//! - 0: No duplicates found
//! - 1: Duplicates found
//! - 2: Error (invalid file, wrong format, etc.)

use anyhow::Result;
use clap::Parser;
use dup_raindrop::{duplicate_detector, output_csv, raindrop_csv};
use output_csv::OutputDest;
use std::path::PathBuf;
use std::process;

/// Command-line arguments.
#[derive(Parser)]
#[command(
    name = "dup-raindrop",
    about = "Detect and extract duplicate URLs from a Raindrop.io export CSV",
    arg_required_else_help = true
)]
struct Cli {
    /// Path to the Raindrop.io export CSV file
    input: PathBuf,

    /// Write output to a file instead of stdout
    #[arg(long, short)]
    output: Option<PathBuf>,

    /// Do not print group separators in stdout output (useful for pipe-friendly output)
    #[arg(long, short = 'n')]
    no_separator: bool,
}

fn run() -> Result<()> {
    let cli = Cli::parse();

    let records = raindrop_csv::load_records(&cli.input)?;
    let groups = duplicate_detector::find_duplicates(&records);

    if groups.is_empty() {
        eprintln!("No duplicate URLs found.");
        return Ok(());
    }

    let total: usize = groups.iter().map(|g| g.len()).sum();
    eprintln!("Duplicate entries: {} ({} groups)", total, groups.len());

    let use_separator = cli.output.is_none() && !cli.no_separator;

    let dest = match cli.output {
        Some(path) => OutputDest::File(path),
        None => OutputDest::Stdout,
    };

    output_csv::write_csv(&groups, dest, use_separator)?;

    process::exit(1);
}

fn main() {
    if let Err(e) = run() {
        eprintln!("Error: {e:#}");
        process::exit(2);
    }
}
