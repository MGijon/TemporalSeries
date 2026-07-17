#![cfg(feature = "parquet")]

use temporalseries::errors::TemporalSeriesError;
use temporalseries::io::{read_parquet, write_parquet};
use temporalseries::series::TimeSeries;

#[test]
#[allow(non_snake_case)]
fn test__given_non_existent_file__when_read_parquet__then_returns_io_error() {
    // Given
    let path = "this_file_does_not_exist_at_all.parquet";
    // When
    let result = read_parquet(path);
    // Then
    assert!(result.is_err());
    assert!(matches!(
        result.unwrap_err(),
        TemporalSeriesError::IoError(_)
    ));
}

#[test]
#[allow(non_snake_case)]
fn test__given_written_parquet_file__when_read_parquet__then_returns_correct_index() {
    // Given
    let ts = TimeSeries::new(vec![100, 200, 300], vec![1.0, 2.0, 3.0]).unwrap();
    let path = "test_parquet_read_index.parquet";
    write_parquet(&ts, path).unwrap();
    // When
    let loaded = read_parquet(path).unwrap();
    // Then
    assert_eq!(loaded.index, vec![100, 200, 300]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_written_parquet_file__when_read_parquet__then_returns_correct_values() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3], vec![11.1, 22.2, 33.3]).unwrap();
    let path = "test_parquet_read_values.parquet";
    write_parquet(&ts, path).unwrap();
    // When
    let loaded = read_parquet(path).unwrap();
    // Then
    assert_eq!(loaded.values, vec![11.1, 22.2, 33.3]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_written_parquet_file__when_read_parquet__then_returns_correct_length() {
    // Given
    let n = 50_usize;
    let index: Vec<i64> = (0..n as i64).collect();
    let values: Vec<f64> = (0..n).map(|i| i as f64 * 0.5).collect();
    let ts = TimeSeries::new(index.clone(), values.clone()).unwrap();
    let path = "test_parquet_read_length.parquet";
    write_parquet(&ts, path).unwrap();
    // When
    let loaded = read_parquet(path).unwrap();
    // Then
    assert_eq!(loaded.index.len(), n);
    assert_eq!(loaded.values.len(), n);
}

#[test]
#[allow(non_snake_case)]
fn test__given_written_parquet_file__when_read_parquet__then_index_and_values_same_length() {
    // Given
    let ts = TimeSeries::new(vec![10, 20, 30, 40], vec![0.1, 0.2, 0.3, 0.4]).unwrap();
    let path = "test_parquet_read_lengths_match.parquet";
    write_parquet(&ts, path).unwrap();
    // When
    let loaded = read_parquet(path).unwrap();
    // Then
    assert_eq!(loaded.index.len(), loaded.values.len());
}

#[test]
#[allow(non_snake_case)]
fn test__given_time_series_with_float_precision__when_write_then_read__then_values_are_exact() {
    // Given — IEEE 754 doubles round-trip exactly through Parquet DOUBLE
    let ts = TimeSeries::new(
        vec![1, 2, 3, 4, 5],
        vec![1.0 / 3.0, f64::MAX, f64::MIN_POSITIVE, 0.0, -1.5],
    )
    .unwrap();
    let path = "test_parquet_read_precision.parquet";
    write_parquet(&ts, path).unwrap();
    // When
    let loaded = read_parquet(path).unwrap();
    // Then
    for (orig, got) in ts.values.iter().zip(loaded.values.iter()) {
        assert_eq!(
            orig.to_bits(),
            got.to_bits(),
            "value mismatch: {orig} vs {got}"
        );
    }
}
