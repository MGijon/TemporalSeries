use temporalseries::series::TimeSeries;

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_sum_window_3__then_first_two_are_nan() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3, 4, 5], vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(3).sum().unwrap();
    // Then
    assert!(result.values[0].is_nan());
    assert!(result.values[1].is_nan());
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_sum_window_3__then_computes_correctly() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3, 4, 5], vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(3).sum().unwrap();
    // Then
    assert!((result.values[2] - 6.0).abs() < 1e-6); // 1 + 2 + 3
    assert!((result.values[3] - 9.0).abs() < 1e-6); // 2 + 3 + 4
    assert!((result.values[4] - 12.0).abs() < 1e-6); // 3 + 4 + 5
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_sum_window_1__then_equals_original() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3], vec![10.0, 20.0, 30.0]).unwrap();
    // When
    let result = ts.rolling(1).sum().unwrap();
    // Then
    assert!((result.values[0] - 10.0).abs() < 1e-6);
    assert!((result.values[1] - 20.0).abs() < 1e-6);
    assert!((result.values[2] - 30.0).abs() < 1e-6);
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_sum__then_output_length_equals_input() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3, 4, 5], vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(3).sum().unwrap();
    // Then
    assert_eq!(result.len(), ts.len());
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_sum__then_preserves_index() {
    // Given
    let index = vec![10_i64, 20, 30, 40, 50];
    let ts = TimeSeries::new(index.clone(), vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();
    // When
    let result = ts.rolling(2).sum().unwrap();
    // Then
    assert_eq!(result.index, index);
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_rolling_sum_window_2__then_computes_pairwise_sums() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3, 4], vec![1.0, 3.0, 6.0, 10.0]).unwrap();
    // When
    let result = ts.rolling(2).sum().unwrap();
    // Then
    assert!(result.values[0].is_nan());
    assert!((result.values[1] - 4.0).abs() < 1e-6); // 1 + 3
    assert!((result.values[2] - 9.0).abs() < 1e-6); // 3 + 6
    assert!((result.values[3] - 16.0).abs() < 1e-6); // 6 + 10
}
