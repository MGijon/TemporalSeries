use temporalseries::series::TimeSeries;

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_min_window_3__then_first_two_are_nan() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3, 4, 5], vec![3.0, 1.0, 4.0, 1.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(3).min().unwrap();
    // Then
    assert!(result.values[0].is_nan());
    assert!(result.values[1].is_nan());
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_min_window_3__then_computes_correctly() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3, 4, 5], vec![3.0, 1.0, 4.0, 1.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(3).min().unwrap();
    // Then
    assert!((result.values[2] - 1.0).abs() < 1e-6); // min(3, 1, 4)
    assert!((result.values[3] - 1.0).abs() < 1e-6); // min(1, 4, 1)
    assert!((result.values[4] - 1.0).abs() < 1e-6); // min(4, 1, 5)
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_min_window_1__then_equals_original() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3], vec![5.0, 2.0, 8.0]).unwrap();
    // When
    let result = ts.rolling(1).min().unwrap();
    // Then
    assert!((result.values[0] - 5.0).abs() < 1e-6);
    assert!((result.values[1] - 2.0).abs() < 1e-6);
    assert!((result.values[2] - 8.0).abs() < 1e-6);
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_min__then_output_length_equals_input() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3, 4, 5], vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(3).min().unwrap();
    // Then
    assert_eq!(result.len(), ts.len());
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_min__then_preserves_index() {
    // Given
    let index = vec![10_i64, 20, 30, 40, 50];
    let ts = TimeSeries::new(index.clone(), vec![5.0, 3.0, 8.0, 1.0, 6.0]).unwrap();
    // When
    let result = ts.rolling(2).min().unwrap();
    // Then
    assert_eq!(result.index, index);
}

#[test]
#[allow(non_snake_case)]
fn test__given_descending_series__when_rolling_min_window_2__then_always_second_value() {
    // Given — strictly descending: each new value is always the minimum
    let ts = TimeSeries::new(vec![1, 2, 3, 4], vec![10.0, 8.0, 6.0, 4.0]).unwrap();
    // When
    let result = ts.rolling(2).min().unwrap();
    // Then
    assert!(result.values[0].is_nan());
    assert!((result.values[1] - 8.0).abs() < 1e-6);
    assert!((result.values[2] - 6.0).abs() < 1e-6);
    assert!((result.values[3] - 4.0).abs() < 1e-6);
}
