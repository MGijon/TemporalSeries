//! Demonstrates writing and reading a [`TimeSeries`] using Parquet I/O.
//!
//! The `parquet` feature flag exposes [`write_parquet`] and [`read_parquet`],
//! which store a `TimeSeries` as a two-column Parquet file:
//!
//! | column  | physical type | content              |
//! |---------|---------------|----------------------|
//! | `index` | INT64         | timestamp index      |
//! | `value` | DOUBLE        | observed float value |
//!
//! Parquet is a columnar binary format that compresses well and preserves
//! full IEEE 754 double precision — NaN and infinite values round-trip
//! exactly, unlike JSON or CSV.
//!
//! # Run
//!
//! ```bash
//! cargo run --example parquet_io --features parquet
//! ```

use temporalseries::io::{read_parquet, write_parquet};
use temporalseries::series::TimeSeries;

fn main() {
    // -----------------------------------------------------------------------
    // Build a TimeSeries in memory
    // -----------------------------------------------------------------------

    let ts = TimeSeries::new(
        vec![1_000, 2_000, 3_000, 4_000, 5_000],
        vec![150.25, 151.80, 149.60, 153.10, 154.50],
    )
    .unwrap();

    println!("Original TimeSeries:");
    println!("  index  = {:?}", ts.index);
    println!("  values = {:?}", ts.values);

    // -----------------------------------------------------------------------
    // Write to Parquet
    // -----------------------------------------------------------------------

    let path = "examples/parquet_output.parquet";
    write_parquet(&ts, path).expect("failed to write parquet file");
    println!("\nWritten to {path}");

    // -----------------------------------------------------------------------
    // Read back and verify round-trip
    // -----------------------------------------------------------------------

    let loaded = read_parquet(path).expect("failed to read parquet file");

    println!("\nLoaded TimeSeries:");
    println!("  index  = {:?}", loaded.index);
    println!("  values = {:?}", loaded.values);

    assert_eq!(loaded.index, ts.index, "index mismatch after round-trip");
    assert_eq!(loaded.values, ts.values, "values mismatch after round-trip");
    println!("\nRound-trip OK — index and values match exactly.");

    // -----------------------------------------------------------------------
    // Parquet preserves IEEE 754 special values exactly
    // -----------------------------------------------------------------------

    let ts_special = TimeSeries::new(
        vec![1, 2, 3],
        vec![f64::NAN, f64::INFINITY, f64::NEG_INFINITY],
    )
    .unwrap();

    let special_path = "examples/parquet_special.parquet";
    write_parquet(&ts_special, special_path).expect("failed to write special parquet");
    let loaded_special = read_parquet(special_path).expect("failed to read special parquet");

    assert!(loaded_special.values[0].is_nan(), "NaN preserved");
    assert!(loaded_special.values[1].is_infinite() && loaded_special.values[1].is_sign_positive());
    assert!(loaded_special.values[2].is_infinite() && loaded_special.values[2].is_sign_negative());
    println!("IEEE 754 special values (NaN, +Inf, -Inf) preserved exactly.");
}
