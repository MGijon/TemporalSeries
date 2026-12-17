use temporalseries::errors::TemporalSeriesError;
use temporalseries::series::TemporalSeries;
use temporalseries::storage::ColumnarBackend;

type TS = TemporalSeries<f64, ColumnarBackend<f64>>;

#[test]
#[allow(non_snake_case)]
fn test__given_symmetric_series__when_compute_skewness__then_returns_zero() {
    // Given
    let sut: TS = TemporalSeries::new(
        vec![1, 2, 3, 4, 5],
        ColumnarBackend::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]),
    )
    .unwrap();

    // When
    let result: f64 = sut.skewness().unwrap();

    // Then
    assert!(result.abs() < 1e-9);
}

#[test]
#[allow(non_snake_case)]
fn test__given_right_skewed_series__when_compute_skewness__then_returns_positive_value() {
    // Given
    let sut: TS = TemporalSeries::new(
        vec![1, 2, 3, 4, 5],
        ColumnarBackend::new(vec![1.0, 1.0, 1.0, 1.0, 5.0]),
    )
    .unwrap();

    // When
    let result: f64 = sut.skewness().unwrap();

    // Then
    assert!(result > 0.0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_too_short_series__when_compute_skewness__then_returns_empty_series_error() {
    // Given
    let sut: TS = TemporalSeries::new(vec![1, 2], ColumnarBackend::new(vec![1.0, 2.0])).unwrap();

    // When
    let result: Result<f64, TemporalSeriesError> = sut.skewness();

    // Then
    assert!(matches!(result, Err(TemporalSeriesError::EmptySeries)));
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_nan__when_compute_skewness__then_matches_series_without_nan() {
    // Given
    let with_nan: TS = TemporalSeries::new(
        (1..=7).collect(),
        ColumnarBackend::new(vec![f64::NAN, 1.0, 2.0, f64::NAN, 3.0, 4.0, 10.0]),
    )
    .unwrap();
    let without_nan: TS = TemporalSeries::new(
        (1..=5).collect(),
        ColumnarBackend::new(vec![1.0, 2.0, 3.0, 4.0, 10.0]),
    )
    .unwrap();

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
    let sut: TS = TemporalSeries::new(
        (1..=3).collect(),
        ColumnarBackend::new(vec![f64::NAN, 1.0, 2.0]),
    )
    .unwrap();

    // When
    let result = sut.skewness();

    // Then
    assert!(matches!(
        result,
        Err(temporalseries::errors::TemporalSeriesError::EmptySeries)
    ));
}
