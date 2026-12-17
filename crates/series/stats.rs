//! NaN-skipping summary statistics shared by `TimeSeries` and `TemporalSeries`.
//!
//! Many series methods (`pct_change`, `shift`, rolling windows) emit leading
//! `NaN`s, so statistics computed on their output must ignore missing values
//! instead of propagating them.

/// Arithmetic mean of the non-`NaN` values; `NaN` if there are none.
pub(crate) fn nan_skipping_mean(values: impl Iterator<Item = f64>) -> f64 {
    let (sum, count) = values
        .filter(|v| !v.is_nan())
        .fold((0.0, 0usize), |(sum, count), v| (sum + v, count + 1));
    if count == 0 {
        return f64::NAN;
    }
    sum / count as f64
}

/// Bessel-corrected sample standard deviation of the non-`NaN` values.
///
/// Two passes (mean first, then squared deviations) instead of a running sum
/// of squares, which loses precision when the mean is large relative to the
/// spread — the common case for price series.
/// `values` is called once per pass so callers can hand over a borrowing
/// iterator without collecting it.
pub(crate) fn nan_skipping_std_deviation<I: Iterator<Item = f64>>(values: impl Fn() -> I) -> f64 {
    let mean = nan_skipping_mean(values());
    let (sum_sq, count) = values()
        .filter(|v| !v.is_nan())
        .fold((0.0, 0usize), |(sum_sq, count), v| {
            (sum_sq + (v - mean).powi(2), count + 1)
        });
    match count {
        0 => f64::NAN,
        1 => 0.0,
        n => (sum_sq / (n - 1) as f64).sqrt(),
    }
}
