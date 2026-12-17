use temporalseries::errors::TemporalSeriesError;
use temporalseries::series::TemporalSeries;
use temporalseries::storage::ColumnarBackend;

type TS = TemporalSeries<f64, ColumnarBackend<f64>>;

#[test]
#[allow(non_snake_case)]
fn test__given_any_series__when_compute_acf_at_lag_0__then_returns_one() {
    // Given
    let sut: TS = TemporalSeries::new(
        vec![1, 2, 3, 4, 5],
        ColumnarBackend::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]),
    )
    .unwrap();

    // When
    let result: f64 = sut.autocorrelation_function(0).unwrap();

    // Then
    assert_eq!(result, 1.0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_linear_series__when_compute_acf_at_lag_1__then_returns_correct_value() {
    // Given
    let sut: TS = TemporalSeries::new(
        vec![1, 2, 3, 4, 5],
        ColumnarBackend::new(vec![1.0, 2.0, 3.0, 4.0, 5.0]),
    )
    .unwrap();

    // When
    let result: f64 = sut.autocorrelation_function(1).unwrap();

    // Then
    assert!((result - 0.4).abs() < 1e-9);
}

#[test]
#[allow(non_snake_case)]
fn test__given_lag_out_of_range__when_compute_acf__then_returns_parameter_range_error() {
    // Given
    let sut: TS =
        TemporalSeries::new(vec![1, 2, 3], ColumnarBackend::new(vec![1.0, 2.0, 3.0])).unwrap();

    // When
    let result: Result<f64, TemporalSeriesError> = sut.autocorrelation_function(10);

    // Then
    assert!(matches!(
        result,
        Err(TemporalSeriesError::ParameterRangeError(_))
    ));
}

#[test]
#[allow(non_snake_case)]
fn test__given_leading_nan__when_compute_acf__then_skips_nan_pairs() {
    // Given
    // valid [1,2,3,4,5]: mean = 3, variance sum = 10, lag-1 pairs (2,1) and (5,4) give 4
    let sut: TS = TemporalSeries::new(
        (1..=6).collect(),
        ColumnarBackend::new(vec![f64::NAN, 1.0, 2.0, 3.0, 4.0, 5.0]),
    )
    .unwrap();

    // When
    let result: f64 = sut.autocorrelation_function(1).unwrap();

    // Then
    assert!((result - 0.4).abs() < 1e-12);
}

#[test]
#[allow(non_snake_case)]
fn test__given_interior_nan__when_compute_acf__then_keeps_lag_alignment() {
    // Given
    // mean = 3, variance sum = 10; only lag-1 pairs (2,1) and (5,4) are both valid: 2 + 2 = 4.
    // Dropping the NaN instead would pair 4 with 2 and give a different result.
    let sut: TS = TemporalSeries::new(
        (1..=5).collect(),
        ColumnarBackend::new(vec![1.0, 2.0, f64::NAN, 4.0, 5.0]),
    )
    .unwrap();

    // When
    let result: f64 = sut.autocorrelation_function(1).unwrap();

    // Then
    assert!((result - 0.4).abs() < 1e-12);
}

#[test]
#[allow(non_snake_case)]
fn test__given_all_nan__when_compute_acf__then_returns_empty_series_error() {
    // Given
    let sut: TS = TemporalSeries::new(
        (1..=3).collect(),
        ColumnarBackend::new(vec![f64::NAN, f64::NAN, f64::NAN]),
    )
    .unwrap();

    // When
    let result = sut.autocorrelation_function(1);

    // Then
    assert!(matches!(
        result,
        Err(temporalseries::errors::TemporalSeriesError::EmptySeries)
    ));
}
