use temporalseries::series::TimeSeries;

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_nans__when_fill_with_zero__then_nans_become_zero() {
    // Given
    let ts = TimeSeries::new(
        vec![1, 2, 3, 4],
        vec![1.0, f64::NAN, 3.0, f64::NAN],
    )
    .unwrap();
    // When
    let result = ts.fill_with(0.0).unwrap();
    // Then
    assert_eq!(result.values, vec![1.0, 0.0, 3.0, 0.0]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_nans__when_fill_with_custom_value__then_nans_become_that_value() {
    // Given
    let ts = TimeSeries::new(
        vec![1, 2, 3],
        vec![f64::NAN, 2.0, f64::NAN],
    )
    .unwrap();
    // When
    let result = ts.fill_with(-99.0).unwrap();
    // Then
    assert_eq!(result.values[0], -99.0);
    assert_eq!(result.values[1], 2.0);
    assert_eq!(result.values[2], -99.0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_no_nans__when_fill_with__then_values_are_unchanged() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3], vec![1.0, 2.0, 3.0]).unwrap();
    // When
    let result = ts.fill_with(0.0).unwrap();
    // Then
    assert_eq!(result.values, vec![1.0, 2.0, 3.0]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_all_nans__when_fill_with__then_all_become_fill_value() {
    // Given
    let ts = TimeSeries::new(
        vec![1, 2, 3],
        vec![f64::NAN, f64::NAN, f64::NAN],
    )
    .unwrap();
    // When
    let result = ts.fill_with(5.0).unwrap();
    // Then
    assert_eq!(result.values, vec![5.0, 5.0, 5.0]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_nans__when_fill_with_nan__then_nans_are_unchanged() {
    // Given — filling with NaN is a valid no-op
    let ts = TimeSeries::new(
        vec![1, 2, 3],
        vec![1.0, f64::NAN, 3.0],
    )
    .unwrap();
    // When
    let result = ts.fill_with(f64::NAN).unwrap();
    // Then
    assert_eq!(result.values[0], 1.0);
    assert!(result.values[1].is_nan());
    assert_eq!(result.values[2], 3.0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_series__when_fill_with__then_output_length_and_index_preserved() {
    // Given
    let index = vec![10_i64, 20, 30];
    let ts = TimeSeries::new(
        index.clone(),
        vec![f64::NAN, 2.0, f64::NAN],
    )
    .unwrap();
    // When
    let result = ts.fill_with(0.0).unwrap();
    // Then
    assert_eq!(result.len(), ts.len());
    assert_eq!(result.index, index);
}
