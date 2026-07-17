#![cfg(feature = "parquet")]

use temporalseries::errors::TemporalSeriesError;
use temporalseries::io::{read_parquet, write_parquet};
use temporalseries::series::TimeSeries;

#[test]
#[allow(non_snake_case)]
fn test__given_valid_time_series__when_write_parquet__then_creates_file_successfully() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3], vec![10.0, 20.0, 30.0]).unwrap();
    let path = "test_parquet_write_ok.parquet";
    // When
    let result: Result<(), TemporalSeriesError> = write_parquet(&ts, path);
    // Then
    assert!(result.is_ok());
}

#[test]
#[allow(non_snake_case)]
fn test__given_invalid_path__when_write_parquet__then_returns_io_error() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3], vec![10.0, 20.0, 30.0]).unwrap();
    let path = "/invalid_path_xyz/test.parquet";
    // When
    let result = write_parquet(&ts, path);
    // Then
    assert!(result.is_err());
    assert!(matches!(
        result.unwrap_err(),
        TemporalSeriesError::IoError(_)
    ));
}

#[test]
#[allow(non_snake_case)]
fn test__given_time_series__when_write_then_read__then_round_trip_preserves_index() {
    // Given
    let ts = TimeSeries::new(vec![10, 20, 30, 40, 50], vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    let path = "test_parquet_round_trip_index.parquet";
    // When
    write_parquet(&ts, path).unwrap();
    let loaded = read_parquet(path).unwrap();
    // Then
    assert_eq!(loaded.index, ts.index);
}

#[test]
#[allow(non_snake_case)]
fn test__given_time_series__when_write_then_read__then_round_trip_preserves_values() {
    // Given
    let ts = TimeSeries::new(vec![10, 20, 30, 40, 50], vec![1.5, 2.5, 3.5, 4.5, 5.5]).unwrap();
    let path = "test_parquet_round_trip_values.parquet";
    // When
    write_parquet(&ts, path).unwrap();
    let loaded = read_parquet(path).unwrap();
    // Then
    assert_eq!(loaded.values, ts.values);
}

#[test]
#[allow(non_snake_case)]
fn test__given_time_series__when_write_then_read__then_round_trip_preserves_length() {
    // Given
    let ts = TimeSeries::new(
        vec![1, 2, 3, 4, 5, 6, 7],
        vec![7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0],
    )
    .unwrap();
    let path = "test_parquet_round_trip_len.parquet";
    // When
    write_parquet(&ts, path).unwrap();
    let loaded = read_parquet(path).unwrap();
    // Then
    assert_eq!(loaded.index.len(), ts.index.len());
    assert_eq!(loaded.values.len(), ts.values.len());
}

#[test]
#[allow(non_snake_case)]
fn test__given_single_element_series__when_write_then_read__then_round_trip_preserves_data() {
    // Given
    let ts = TimeSeries::new(vec![42], vec![99.9]).unwrap();
    let path = "test_parquet_round_trip_single.parquet";
    // When
    write_parquet(&ts, path).unwrap();
    let loaded = read_parquet(path).unwrap();
    // Then
    assert_eq!(loaded.index, vec![42]);
    assert_eq!(loaded.values, vec![99.9]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_time_series_with_negative_indices__when_write_then_read__then_round_trip_preserves_data()
 {
    // Given
    let ts = TimeSeries::new(vec![-3, -2, -1, 0, 1], vec![10.0, 20.0, 30.0, 40.0, 50.0]).unwrap();
    let path = "test_parquet_round_trip_neg.parquet";
    // When
    write_parquet(&ts, path).unwrap();
    let loaded = read_parquet(path).unwrap();
    // Then
    assert_eq!(loaded.index, ts.index);
    assert_eq!(loaded.values, ts.values);
}
