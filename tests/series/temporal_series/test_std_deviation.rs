use temporalseries::series::TemporalSeries;
use temporalseries::storage::ColumnarBackend;

type TS = TemporalSeries<f64, ColumnarBackend<f64>>;

#[test]
#[allow(non_snake_case)]
fn test__given_single_element__when_compute_std_deviation__then_returns_zero() {
    // Given
    let sut: TS = TemporalSeries::new(vec![1], ColumnarBackend::new(vec![42.0])).unwrap();

    // When
    let result: f64 = sut.std_deviation();

    // Then
    assert_eq!(result, 0.0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_constant_series__when_compute_std_deviation__then_returns_zero() {
    // Given
    let sut: TS =
        TemporalSeries::new(vec![1, 2, 3], ColumnarBackend::new(vec![5.0, 5.0, 5.0])).unwrap();

    // When
    let result: f64 = sut.std_deviation();

    // Then
    assert_eq!(result, 0.0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_two_element_series__when_compute_std_deviation__then_returns_bessel_corrected_std() {
    // Given
    // mean = 1.5, deviations = [-0.5, 0.5], variance = (0.25+0.25)/(2-1) = 0.5
    let sut: TS = TemporalSeries::new(vec![1, 2], ColumnarBackend::new(vec![1.0, 2.0])).unwrap();

    // When
    let result: f64 = sut.std_deviation();

    // Then
    assert!((result - 0.5_f64.sqrt()).abs() < 1e-12);
}

#[test]
#[allow(non_snake_case)]
fn test__given_series_with_nan__when_compute_std_deviation__then_skips_nan() {
    // Given
    // valid values [2, 4, 4, 4, 5, 5, 7, 9]: mean = 5, sum of squares = 32, n - 1 = 7
    let sut: TS = TemporalSeries::new(
        (1..=10).collect(),
        ColumnarBackend::new(vec![
            f64::NAN,
            2.0,
            4.0,
            4.0,
            f64::NAN,
            4.0,
            5.0,
            5.0,
            7.0,
            9.0,
        ]),
    )
    .unwrap();

    // When
    let result: f64 = sut.std_deviation();

    // Then
    assert!((result - (32.0_f64 / 7.0).sqrt()).abs() < 1e-12);
}

#[test]
#[allow(non_snake_case)]
fn test__given_single_valid_value_among_nan__when_compute_std_deviation__then_returns_zero() {
    // Given
    let sut: TS =
        TemporalSeries::new(vec![1, 2], ColumnarBackend::new(vec![f64::NAN, 3.0])).unwrap();

    // When
    let result: f64 = sut.std_deviation();

    // Then
    assert_eq!(result, 0.0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_all_nan__when_compute_std_deviation__then_returns_nan() {
    // Given
    let sut: TS =
        TemporalSeries::new(vec![1, 2], ColumnarBackend::new(vec![f64::NAN, f64::NAN])).unwrap();

    // When
    let result: f64 = sut.std_deviation();

    // Then
    assert!(result.is_nan());
}
