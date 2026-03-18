//! Core library for `dup-raindrop`.
//!
//! Provides modules for reading Raindrop.io export CSV files,
//! detecting duplicate URLs, and writing results.

pub mod duplicate_detector;
pub mod output_csv;
pub mod raindrop_csv;
