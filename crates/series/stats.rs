//! NaN-skipping summary statistics shared by `TimeSeries` and `TemporalSeries`.
//!
//! Many series methods (`pct_change`, `shift`, rolling windows) emit leading
//! `NaN`s, so statistics computed on their output must ignore missing values
//! instead of propagating them.

use crate::errors::TemporalSeriesError;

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

/// Population central moments (`1/n` normalisation) of the non-`NaN` values.
struct CentralMoments {
    count: usize,
    m2: f64,
    m3: f64,
    m4: f64,
}

fn nan_skipping_central_moments<I: Iterator<Item = f64>>(values: impl Fn() -> I) -> CentralMoments {
    let mean = nan_skipping_mean(values());
    let (count, s2, s3, s4) =
        values()
            .filter(|v| !v.is_nan())
            .fold((0usize, 0.0, 0.0, 0.0), |(count, s2, s3, s4), v| {
                let d = v - mean;
                let d2 = d * d;
                (count + 1, s2 + d2, s3 + d2 * d, s4 + d2 * d2)
            });
    let nf = count as f64;
    CentralMoments {
        count,
        m2: s2 / nf,
        m3: s3 / nf,
        m4: s4 / nf,
    }
}

/// Fisher-Pearson skewness of the non-`NaN` values.
///
/// Errors with `EmptySeries` when fewer than 3 valid values remain.
pub(crate) fn nan_skipping_skewness<I: Iterator<Item = f64>>(
    values: impl Fn() -> I,
) -> Result<f64, TemporalSeriesError> {
    let m = nan_skipping_central_moments(values);
    if m.count < 3 {
        return Err(TemporalSeriesError::EmptySeries);
    }
    if m.m2 < f64::EPSILON {
        return Ok(0.0);
    }
    Ok(m.m3 / m.m2.powf(1.5))
}

/// Excess kurtosis of the non-`NaN` values.
///
/// Errors with `EmptySeries` when fewer than 4 valid values remain.
pub(crate) fn nan_skipping_excess_kurtosis<I: Iterator<Item = f64>>(
    values: impl Fn() -> I,
) -> Result<f64, TemporalSeriesError> {
    let m = nan_skipping_central_moments(values);
    if m.count < 4 {
        return Err(TemporalSeriesError::EmptySeries);
    }
    if m.m2 < f64::EPSILON {
        return Ok(-3.0);
    }
    Ok(m.m4 / m.m2.powi(2) - 3.0)
}

/// Jarque-Bera statistic of the non-`NaN` values; `n` is the valid count, since
/// the statistic's χ²(2) distribution depends on the number of observations
/// that actually entered the moments.
pub(crate) fn nan_skipping_jarque_bera<I: Iterator<Item = f64>>(
    values: impl Fn() -> I,
) -> Result<f64, TemporalSeriesError> {
    let s = nan_skipping_skewness(&values)?;
    let k = nan_skipping_excess_kurtosis(&values)?;
    let n = values().filter(|v| !v.is_nan()).count() as f64;
    Ok(n * (s.powi(2) / 6.0 + k.powi(2) / 24.0))
}

/// Autocorrelation at `lag` with pairwise deletion of `NaN`s.
///
/// Order matters for autocorrelation, so `NaN`s cannot simply be dropped (that
/// would shift every later observation and misalign the lag). Instead the mean
/// and variance use all valid values and the covariance sums only over pairs
/// `(x_t, x_{t-lag})` where both are valid — statsmodels' `missing='conservative'`.
///
/// Errors with `EmptySeries` if there are no valid values and with
/// `ParameterRangeError` if `lag >= values.len()`. Returns `NaN` for zero variance.
pub(crate) fn nan_skipping_autocorrelation(
    values: &[f64],
    lag: usize,
) -> Result<f64, TemporalSeriesError> {
    let n = values.len();
    if lag >= n {
        return Err(TemporalSeriesError::ParameterRangeError(format!(
            "lag ({lag}) must be less than series length ({n})"
        )));
    }
    if values.iter().all(|v| v.is_nan()) {
        return Err(TemporalSeriesError::EmptySeries);
    }
    let mean = nan_skipping_mean(values.iter().copied());
    let variance: f64 = values
        .iter()
        .filter(|v| !v.is_nan())
        .map(|x| (x - mean).powi(2))
        .sum();
    if variance == 0.0 {
        return Ok(f64::NAN);
    }
    let covariance: f64 = values[lag..]
        .iter()
        .zip(values)
        .filter(|(a, b)| !a.is_nan() && !b.is_nan())
        .map(|(a, b)| (a - mean) * (b - mean))
        .sum();
    Ok(covariance / variance)
}
