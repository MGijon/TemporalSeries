use temporalseries::series::TimeSeries;

#[test]
#[allow(non_snake_case)]
fn test__given_valid_time_series_object__when_compute_std__then_computes_it_correctly() {
    // Given
    let sut_1: TimeSeries = TimeSeries::new(vec![1], vec![0.0]).unwrap();
    let sut_2: TimeSeries = TimeSeries::new(vec![1, 2, 3], vec![0.0, 0.0, 0.0]).unwrap();
    // mean = 2, sum of squares = 2, n - 1 = 2, variance = 1
    let sut_3: TimeSeries = TimeSeries::new(vec![1, 2, 3], vec![1.0, 2.0, 3.0]).unwrap();
    // mean = 5, sum of squares = 32, n - 1 = 7
    let sut_4: TimeSeries = TimeSeries::new(
        (1..=8).collect(),
        vec![2.0, 4.0, 4.0, 4.0, 5.0, 5.0, 7.0, 9.0],
    )
    .unwrap();

    // When
    let result_sut_1: f64 = sut_1.std_deviation();
    let result_sut_2: f64 = sut_2.std_deviation();
    let result_sut_3: f64 = sut_3.std_deviation();
    let result_sut_4: f64 = sut_4.std_deviation();

    // Then
    assert!(result_sut_1 == 0.0);
    assert!(result_sut_2 == 0.0);
    assert!((result_sut_3 - 1.0).abs() < 1e-12);
    assert!((result_sut_4 - (32.0_f64 / 7.0).sqrt()).abs() < 1e-12);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_nan__when_compute_std__then_skips_nan() {
    // Given
    // pct_change-style leading NaN; valid values [1, 2, 3] have std = 1
    let sut: TimeSeries = TimeSeries::new(vec![1, 2, 3, 4], vec![f64::NAN, 1.0, 2.0, 3.0]).unwrap();

    // When
    let result: f64 = sut.std_deviation();

    // Then
    assert!((result - 1.0).abs() < 1e-12);
}

#[test]
#[allow(non_snake_case)]
fn test__given_all_nan__when_compute_std__then_returns_nan() {
    // Given
    let sut: TimeSeries = TimeSeries::new(vec![1, 2], vec![f64::NAN, f64::NAN]).unwrap();

    // When
    let result: f64 = sut.std_deviation();

    // Then
    assert!(result.is_nan());
}
