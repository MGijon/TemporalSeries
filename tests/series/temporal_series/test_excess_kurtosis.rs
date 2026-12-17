use temporalseries::errors::TemporalSeriesError;
use temporalseries::series::TemporalSeries;
use temporalseries::storage::ColumnarBackend;

type TS = TemporalSeries<f64, ColumnarBackend<f64>>;

#[test]
#[allow(non_snake_case)]
fn test__given_linear_series__when_compute_excess_kurtosis__then_returns_correct_value() {
    // Given
    // [1,2,3,4,5]: m2=2.0, m4=6.8 => 6.8/4.0 - 3 = -1.3
    let sut: TS = TemporalSeries::new(
        vec![1, 2, 3, 4, 5],
        ColumnarBackend::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]),
    )
    .unwrap();

    // When
    let result: f64 = sut.excess_kurtosis().unwrap();

    // Then
    assert!((result - (-1.3)).abs() < 1e-9);
}

#[test]
#[allow(non_snake_case)]
fn test__given_too_short_series__when_compute_excess_kurtosis__then_returns_empty_series_error() {
    // Given
    let sut: TS =
        TemporalSeries::new(vec![1, 2, 3], ColumnarBackend::new(vec![1.0, 2.0, 3.0])).unwrap();

    // When
    let result: Result<f64, TemporalSeriesError> = sut.excess_kurtosis();

    // Then
    assert!(matches!(result, Err(TemporalSeriesError::EmptySeries)));
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_nan__when_compute_excess_kurtosis__then_matches_series_without_nan() {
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
    let result: f64 = with_nan.excess_kurtosis().unwrap();

    // Then
    assert!((result - without_nan.excess_kurtosis().unwrap()).abs() < 1e-12);
    assert!(result.is_finite());
}

#[test]
#[allow(non_snake_case)]
fn test__given_fewer_than_four_valid_values__when_compute_excess_kurtosis__then_returns_empty_series_error()
 {
    // Given
    let sut: TS = TemporalSeries::new(
        (1..=4).collect(),
        ColumnarBackend::new(vec![f64::NAN, 1.0, 2.0, 3.0]),
    )
    .unwrap();

    // When
    let result = sut.excess_kurtosis();

    // Then
    assert!(matches!(
        result,
        Err(temporalseries::errors::TemporalSeriesError::EmptySeries)
    ));
}
