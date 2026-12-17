use temporalseries::series::TimeSeries;

#[test]
#[allow(non_snake_case)]
fn test__given_valid_time_series_object__when_compute_mean__then_computes_correctly() {
    // Given
    let sut_1: TimeSeries = TimeSeries::new(vec![1], vec![0.0]).unwrap();
    let sut_2: TimeSeries = TimeSeries::new(vec![1, 2, 3], vec![0.0, 0.0, 0.0]).unwrap();
    let sut_3: TimeSeries = TimeSeries::new(vec![1, 2, 3], vec![1.0, 2.0, 3.0]).unwrap();

    // When
    let result_sut_1: f64 = sut_1.mean();
    let result_sut_2: f64 = sut_2.mean();
    let result_sut_3: f64 = sut_3.mean();

    // Then
    assert!(result_sut_1 == 0.0);
    assert!(result_sut_2 == 0.0);
    assert!(result_sut_3 == 2.0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_nan__when_compute_mean__then_skips_nan() {
    // Given
    let sut: TimeSeries =
        TimeSeries::new(vec![1, 2, 3, 4], vec![f64::NAN, 1.0, f64::NAN, 3.0]).unwrap();

    // When
    let result: f64 = sut.mean();

    // Then
    assert_eq!(result, 2.0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_all_nan__when_compute_mean__then_returns_nan() {
    // Given
    let sut: TimeSeries = TimeSeries::new(vec![1, 2], vec![f64::NAN, f64::NAN]).unwrap();

    // When
    let result: f64 = sut.mean();

    // Then
    assert!(result.is_nan());
}
