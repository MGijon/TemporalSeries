use temporalseries::series::TimeSeries;

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_interior_nans__when_forward_fill__then_propagates_last_value() {
    // Given
    let ts = TimeSeries::new(
        vec![1, 2, 3, 4],
        vec![1.0, f64::NAN, f64::NAN, 4.0],
    )
    .unwrap();
    // When
    let result = ts.forward_fill().unwrap();
    // Then
    assert_eq!(result.values, vec![1.0, 1.0, 1.0, 4.0]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_trailing_nans__when_forward_fill__then_propagates_to_end() {
    // Given
    let ts = TimeSeries::new(
        vec![1, 2, 3, 4],
        vec![1.0, 2.0, f64::NAN, f64::NAN],
    )
    .unwrap();
    // When
    let result = ts.forward_fill().unwrap();
    // Then
    assert_eq!(result.values, vec![1.0, 2.0, 2.0, 2.0]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_leading_nans__when_forward_fill__then_leading_nans_are_preserved() {
    // Given — no prior value exists before the first non-NaN
    let ts = TimeSeries::new(
        vec![1, 2, 3, 4],
        vec![f64::NAN, f64::NAN, 3.0, 4.0],
    )
    .unwrap();
    // When
    let result = ts.forward_fill().unwrap();
    // Then
    assert!(result.values[0].is_nan());
    assert!(result.values[1].is_nan());
    assert_eq!(result.values[2], 3.0);
    assert_eq!(result.values[3], 4.0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_no_nans__when_forward_fill__then_values_are_unchanged() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3], vec![10.0, 20.0, 30.0]).unwrap();
    // When
    let result = ts.forward_fill().unwrap();
    // Then
    assert_eq!(result.values, vec![10.0, 20.0, 30.0]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_all_nans__when_forward_fill__then_all_remain_nan() {
    // Given — no valid value to propagate
    let ts = TimeSeries::new(
        vec![1, 2, 3],
        vec![f64::NAN, f64::NAN, f64::NAN],
    )
    .unwrap();
    // When
    let result = ts.forward_fill().unwrap();
    // Then
    assert!(result.values.iter().all(|v| v.is_nan()));
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_forward_fill__then_output_length_and_index_preserved() {
    // Given
    let index = vec![10_i64, 20, 30, 40];
    let ts = TimeSeries::new(
        index.clone(),
        vec![1.0, f64::NAN, 3.0, f64::NAN],
    )
    .unwrap();
    // When
    let result = ts.forward_fill().unwrap();
    // Then
    assert_eq!(result.len(), ts.len());
    assert_eq!(result.index, index);
}
