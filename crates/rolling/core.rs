use crate::errors::TemporalSeriesError;
use crate::series::TimeSeries;

/// A sliding-window view over a [`TimeSeries`].
///
/// `RollingSeries` is a lazy handle — it holds a reference to the original
/// series and a window size, but performs no computation until a terminal
/// method (`mean`, `sum`, `min`, `max`, `std`) is called.
///
/// The lifetime parameter `'a` ties the `RollingSeries` to the [`TimeSeries`]
/// it was created from: the view cannot outlive the original series.
///
/// Construct a `RollingSeries` via [`TimeSeries::rolling`] rather than directly.
///
/// # NaN convention
///
/// All methods fill the first `window - 1` positions with `NaN` because there
/// are not enough preceding observations to fill the window. This keeps the
/// output length equal to the input length and preserves index alignment.
///
/// # Example
///
/// ```rust
/// use temporalseries::series::TimeSeries;
///
/// let ts = TimeSeries::new(
///     vec![1, 2, 3, 4, 5],
///     vec![1.0, 2.0, 3.0, 4.0, 5.0],
/// ).unwrap();
///
/// let rolling = ts.rolling(3);
/// let mean = rolling.mean().unwrap();
/// let sum  = rolling.sum().unwrap();
/// ```
#[derive(Debug, Clone)]
pub struct RollingSeries<'a> {
    series: &'a TimeSeries,
    window: usize,
}

impl<'a> RollingSeries<'a> {
    /// Creates a new `RollingSeries` wrapping a reference to a [`TimeSeries`].
    ///
    /// This is not meant to be called directly — use [`TimeSeries::rolling`] instead,
    /// which constructs this for you.
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::series::TimeSeries;
    ///
    /// let ts = TimeSeries::new(vec![1, 2, 3], vec![1.0, 2.0, 3.0]).unwrap();
    /// let rolling = ts.rolling(2);
    /// ```
    pub fn new(series: &'a TimeSeries, window: usize) -> Self {
        Self { series, window }
    }

    /// Computes the rolling mean over a sliding window.
    ///
    /// $$MA_t^{(w)} = \frac{1}{w} \sum_{i=0}^{w-1} x_{t-i}$$
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::series::TimeSeries;
    ///
    /// let ts = TimeSeries::new(
    ///     vec![1, 2, 3, 4, 5],
    ///     vec![1.0, 2.0, 3.0, 4.0, 5.0],
    /// ).unwrap();
    ///
    /// let result = ts.rolling(3).mean().unwrap();
    ///
    /// assert!(result.values[0].is_nan());
    /// assert!(result.values[1].is_nan());
    /// assert!((result.values[2] - 2.0).abs() < 1e-6); // (1 + 2 + 3) / 3
    /// assert!((result.values[4] - 4.0).abs() < 1e-6); // (3 + 4 + 5) / 3
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`TemporalSeriesError`] if the resulting series cannot be constructed.
    pub fn mean(&self) -> Result<TimeSeries, TemporalSeriesError> {
        let n: usize = self.series.len();
        let mut result = vec![f64::NAN; n];

        for (i, item) in result.iter_mut().enumerate().skip(self.window - 1) {
            let slice: &[f64] = &self.series.values[i + 1 - self.window..=i];
            *item = slice.iter().sum::<f64>() / self.window as f64;
        }

        TimeSeries::new(self.series.index.clone(), result)
    }

    /// Computes the rolling sum over a sliding window.
    ///
    /// $$S_t^{(w)} = \sum_{i=0}^{w-1} x_{t-i}$$
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::series::TimeSeries;
    ///
    /// let ts = TimeSeries::new(
    ///     vec![1, 2, 3, 4, 5],
    ///     vec![1.0, 2.0, 3.0, 4.0, 5.0],
    /// ).unwrap();
    ///
    /// let result = ts.rolling(3).sum().unwrap();
    ///
    /// assert!(result.values[0].is_nan());
    /// assert!(result.values[1].is_nan());
    /// assert!((result.values[2] - 6.0).abs() < 1e-6);  // 1 + 2 + 3
    /// assert!((result.values[4] - 12.0).abs() < 1e-6); // 3 + 4 + 5
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`TemporalSeriesError`] if the resulting series cannot be constructed.
    pub fn sum(&self) -> Result<TimeSeries, TemporalSeriesError> {
        let n = self.series.len();
        let mut result = vec![f64::NAN; n];

        for (i, val) in result.iter_mut().enumerate().skip(self.window - 1) {
            *val = self.series.values[i + 1 - self.window..=i]
                .iter()
                .sum::<f64>();
        }

        TimeSeries::new(self.series.index.clone(), result)
    }

    /// Computes the rolling minimum over a sliding window.
    ///
    /// $$\min_t^{(w)} = \min_{i=0}^{w-1} x_{t-i}$$
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::series::TimeSeries;
    ///
    /// let ts = TimeSeries::new(
    ///     vec![1, 2, 3, 4, 5],
    ///     vec![3.0, 1.0, 4.0, 1.0, 5.0],
    /// ).unwrap();
    ///
    /// let result = ts.rolling(3).min().unwrap();
    ///
    /// assert!(result.values[0].is_nan());
    /// assert!(result.values[1].is_nan());
    /// assert!((result.values[2] - 1.0).abs() < 1e-6); // min(3, 1, 4)
    /// assert!((result.values[3] - 1.0).abs() < 1e-6); // min(1, 4, 1)
    /// assert!((result.values[4] - 1.0).abs() < 1e-6); // min(4, 1, 5)
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`TemporalSeriesError`] if the resulting series cannot be constructed.
    pub fn min(&self) -> Result<TimeSeries, TemporalSeriesError> {
        let n = self.series.len();
        let mut result = vec![f64::NAN; n];

        for (i, val) in result.iter_mut().enumerate().skip(self.window - 1) {
            *val = self.series.values[i + 1 - self.window..=i]
                .iter()
                .cloned()
                .fold(f64::INFINITY, f64::min);
        }

        TimeSeries::new(self.series.index.clone(), result)
    }

    /// Computes the rolling maximum over a sliding window.
    ///
    /// $$\max_t^{(w)} = \max_{i=0}^{w-1} x_{t-i}$$
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::series::TimeSeries;
    ///
    /// let ts = TimeSeries::new(
    ///     vec![1, 2, 3, 4, 5],
    ///     vec![3.0, 1.0, 4.0, 1.0, 5.0],
    /// ).unwrap();
    ///
    /// let result = ts.rolling(3).max().unwrap();
    ///
    /// assert!(result.values[0].is_nan());
    /// assert!(result.values[1].is_nan());
    /// assert!((result.values[2] - 4.0).abs() < 1e-6); // max(3, 1, 4)
    /// assert!((result.values[3] - 4.0).abs() < 1e-6); // max(1, 4, 1)
    /// assert!((result.values[4] - 5.0).abs() < 1e-6); // max(4, 1, 5)
    /// ```
    ///
    /// # Errors
    ///
    /// Returns [`TemporalSeriesError`] if the resulting series cannot be constructed.
    pub fn max(&self) -> Result<TimeSeries, TemporalSeriesError> {
        let n = self.series.len();
        let mut result = vec![f64::NAN; n];

        for (i, val) in result.iter_mut().enumerate().skip(self.window - 1) {
            *val = self.series.values[i + 1 - self.window..=i]
                .iter()
                .cloned()
                .fold(f64::NEG_INFINITY, f64::max);
        }

        TimeSeries::new(self.series.index.clone(), result)
    }

    /// Computes the rolling sample standard deviation (Bessel-corrected) over a
    /// sliding window.
    ///
    /// $$\sigma_t^{(w)} = \sqrt{\frac{1}{w-1} \sum_{i=0}^{w-1} \left(x_{t-i} - \bar{x}_t^{(w)}\right)^2}$$
    ///
    /// Requires `window >= 2` because Bessel's correction divides by `w - 1`.
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::series::TimeSeries;
    ///
    /// let ts = TimeSeries::new(
    ///     vec![1, 2, 3, 4, 5],
    ///     vec![1.0, 2.0, 3.0, 4.0, 5.0],
    /// ).unwrap();
    ///
    /// let result = ts.rolling(3).std().unwrap();
    ///
    /// assert!(result.values[0].is_nan());
    /// assert!(result.values[1].is_nan());
    /// assert!((result.values[2] - 1.0).abs() < 1e-6); // std(1, 2, 3) = 1.0
    /// assert!((result.values[4] - 1.0).abs() < 1e-6); // std(3, 4, 5) = 1.0
    /// ```
    ///
    /// # Errors
    ///
    /// - [`TemporalSeriesError::InvalidWindow`] if `window < 2`.
    /// - [`TemporalSeriesError`] if the resulting series cannot be constructed.
    pub fn std(&self) -> Result<TimeSeries, TemporalSeriesError> {
        if self.window < 2 {
            return Err(TemporalSeriesError::InvalidWindow {
                window: self.window,
                series_len: self.series.len(),
            });
        }

        let n = self.series.len();
        let mut result = vec![f64::NAN; n];

        for (i, val) in result.iter_mut().enumerate().skip(self.window - 1) {
            let slice = &self.series.values[i + 1 - self.window..=i];
            let mean = slice.iter().sum::<f64>() / self.window as f64;
            let variance = slice.iter().map(|x| (x - mean).powi(2)).sum::<f64>()
                / (self.window - 1) as f64;
            *val = variance.sqrt();
        }

        TimeSeries::new(self.series.index.clone(), result)
    }

    /// Returns the number of elements in the underlying series.
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::series::TimeSeries;
    ///
    /// let ts = TimeSeries::new(vec![1, 2, 3], vec![1.0, 2.0, 3.0]).unwrap();
    /// assert_eq!(ts.rolling(2).len(), 3);
    /// ```
    pub fn len(&self) -> usize {
        self.series.len()
    }

    /// Returns `true` if the underlying series contains no elements.
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::series::TimeSeries;
    ///
    /// let empty = TimeSeries::new(vec![], vec![]).unwrap();
    /// assert!(empty.rolling(1).is_empty());
    ///
    /// let ts = TimeSeries::new(vec![1], vec![1.0]).unwrap();
    /// assert!(!ts.rolling(1).is_empty());
    /// ```
    pub fn is_empty(&self) -> bool {
        self.series.is_empty()
    }
}
