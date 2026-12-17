use temporalseries::{errors::TemporalSeriesError, series::TimeSeries};

#[test]
#[allow(non_snake_case)]
fn test__given_symmetric_series__when_compute_skewness__then_returns_zero() {
    // Given
    // [1,2,3,4,5] is symmetric around 3; skewness = 0
    let sut: TimeSeries =
        TimeSeries::new(vec![1, 2, 3, 4, 5], vec![1.0, 2.0, 3.0, 4.0, 5.0]).unwrap();

    // When
    let result: Result<f64, TemporalSeriesError> = sut.skewness();

    // Then
    assert!(result.unwrap().abs() < 1e-9);
}

#[test]
#[allow(non_snake_case)]
fn test__given_right_skewed_series__when_compute_skewness__then_returns_positive() {
    // Given
    // [1,1,1,1,5]: heavy right tail -> positive skewness = 1.5
    // mean=1.8, m2=2.56, m3=6.144, skew=6.144/2.56^1.5=1.5
    let sut: TimeSeries =
        TimeSeries::new(vec![1, 2, 3, 4, 5], vec![1.0, 1.0, 1.0, 1.0, 5.0]).unwrap();

    // When
    let result: Result<f64, TemporalSeriesError> = sut.skewness();

    // Then
    assert!((result.unwrap() - 1.5).abs() < 1e-9);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_too_short__when_compute_skewness__then_returns_error() {
    // Given
    let sut: TimeSeries = TimeSeries::new(vec![1, 2], vec![1.0, 2.0]).unwrap();

    // When
    let result: Result<f64, TemporalSeriesError> = sut.skewness();

    // Then
    assert!(matches!(result, Err(TemporalSeriesError::EmptySeries)));
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_nan__when_compute_skewness__then_matches_series_without_nan() {
    // Given
    let with_nan: TimeSeries = TimeSeries::new(
        (1..=7).collect(),
        vec![f64::NAN, 1.0, 2.0, f64::NAN, 3.0, 4.0, 10.0],
    )
    .unwrap();
    let without_nan: TimeSeries =
        TimeSeries::new((1..=5).collect(), vec![1.0, 2.0, 3.0, 4.0, 10.0]).unwrap();

    // When
    let result: f64 = with_nan.skewness().unwrap();

    // Then
    assert!((result - without_nan.skewness().unwrap()).abs() < 1e-12);
    assert!(result.is_finite());
}

#[test]
#[allow(non_snake_case)]
fn test__given_fewer_than_three_valid_values__when_compute_skewness__then_returns_empty_series_error()
 {
    // Given
    let sut: TimeSeries = TimeSeries::new((1..=3).collect(), vec![f64::NAN, 1.0, 2.0]).unwrap();

    // When
    let result = sut.skewness();

    // Then
    assert!(matches!(
        result,
        Err(temporalseries::errors::TemporalSeriesError::EmptySeries)
    ));
}
