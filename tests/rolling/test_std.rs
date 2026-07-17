use temporalseries::{errors::TemporalSeriesError, series::TimeSeries};

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_std_window_3__then_first_two_are_nan() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3, 4, 5], vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(3).std().unwrap();
    // Then
    assert!(result.values[0].is_nan());
    assert!(result.values[1].is_nan());
}

#[test]
#[allow(non_snake_case)]
fn test__given_linear_series__when_rolling_std_window_3__then_computes_correctly() {
    // Given — equally spaced values: std of any window of 3 is 1.0
    let ts = TimeSeries::new(vec![1, 2, 3, 4, 5], vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(3).std().unwrap();
    // Then
    assert!((result.values[2] - 1.0).abs() < 1e-6); // std(1, 2, 3) = 1.0
    assert!((result.values[3] - 1.0).abs() < 1e-6); // std(2, 3, 4) = 1.0
    assert!((result.values[4] - 1.0).abs() < 1e-6); // std(3, 4, 5) = 1.0
}

#[test]
#[allow(non_snake_case)]
fn test__given_constant_series__when_rolling_std_window_2__then_returns_zero() {
    // Given — constant series has zero deviation
    let ts = TimeSeries::new(vec![1, 2, 3, 4], vec![5.0, 5.0, 5.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(2).std().unwrap();
    // Then
    assert!(result.values[0].is_nan());
    assert!((result.values[1] - 0.0).abs() < 1e-10);
    assert!((result.values[2] - 0.0).abs() < 1e-10);
    assert!((result.values[3] - 0.0).abs() < 1e-10);
}

#[test]
#[allow(non_snake_case)]
fn test__given_window_of_2__when_rolling_std__then_computes_correctly() {
    // Given — std([1, 3]) = sqrt(((1-2)^2 + (3-2)^2) / 1) = sqrt(2) ≈ 1.4142
    let ts = TimeSeries::new(vec![1, 2, 3], vec![1.0, 3.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(2).std().unwrap();
    // Then
    assert!(result.values[0].is_nan());
    assert!((result.values[1] - 2_f64.sqrt()).abs() < 1e-6); // std(1, 3)
    assert!((result.values[2] - 2_f64.sqrt()).abs() < 1e-6); // std(3, 5)
}

#[test]
#[allow(non_snake_case)]
fn test__given_window_1__when_rolling_std__then_returns_invalid_window_error() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3], vec![1.0, 2.0, 3.0]).unwrap();
    // When
    let result = ts.rolling(1).std();
    // Then — window=1 gives 0 degrees of freedom; must be rejected
    assert!(matches!(
        result,
        Err(TemporalSeriesError::InvalidWindow { .. })
    ));
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_std__then_output_length_equals_input() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3, 4, 5], vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(3).std().unwrap();
    // Then
    assert_eq!(result.len(), ts.len());
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_std__then_preserves_index() {
    // Given
    let index = vec![10_i64, 20, 30, 40, 50];
    let ts = TimeSeries::new(index.clone(), vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(2).std().unwrap();
    // Then
    assert_eq!(result.index, index);
}
