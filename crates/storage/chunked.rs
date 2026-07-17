use std::ops::Range;

use super::StorageBackend;

/// A [`StorageBackend`] that stores values in fixed-size contiguous chunks.
///
/// `ChunkedBackend<T>` partitions the value sequence into a `Vec<Vec<T>>` where
/// every inner vector (chunk) holds at most `chunk_size` elements. Only the
/// final chunk may be shorter.
///
/// ## When to use this backend
///
/// | Property | Details |
/// |---|---|
/// | Append cost | Amortised O(1) — a new chunk is allocated only when the current one is full, so existing data is never reallocated |
/// | Random access | O(1) — `idx / chunk_size` gives the chunk, `idx % chunk_size` gives the offset |
/// | Iteration | Slightly more pointer-chasing than [`ColumnarBackend`](crate::storage::ColumnarBackend) because chunks are not contiguous |
/// | Best for | High-frequency append workloads where growing a single `Vec` would cause repeated reallocation |
///
/// ## Compared to the other backends
///
/// - [`ColumnarBackend<T>`](crate::storage::ColumnarBackend) — single contiguous
///   `Vec<T>`; best cache locality for scans, but reallocation on growth copies
///   the entire buffer.
/// - [`RowBackend<T>`](crate::storage::RowBackend) — values co-located with
///   timestamps; natural for record-at-a-time ingestion.
/// - `ChunkedBackend<T>` — fixed-size chunks; avoids reallocation on append at
///   the cost of slightly higher scan overhead.
///
/// # Example
///
/// ```rust
/// use temporalseries::storage::{ChunkedBackend, StorageBackend};
///
/// // Store 5 values in chunks of 2.
/// // Layout: [[1.0, 2.0], [3.0, 4.0], [5.0]]
/// let backend = ChunkedBackend::new(vec![1.0_f64, 2.0, 3.0, 4.0, 5.0], 2);
///
/// assert_eq!(backend.len(), 5);
/// assert_eq!(backend.n_chunks(), 3);
/// assert_eq!(backend.get(2), Some(&3.0));
/// ```
pub struct ChunkedBackend<T> {
    chunks: Vec<Vec<T>>,
    chunk_size: usize,
    len: usize,
}

impl<T: Clone> ChunkedBackend<T> {
    /// Creates a new `ChunkedBackend` by splitting `data` into fixed-size chunks.
    ///
    /// The last chunk may contain fewer than `chunk_size` elements if
    /// `data.len()` is not a multiple of `chunk_size`.
    ///
    /// # Panics
    ///
    /// Panics if `chunk_size` is zero.
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::storage::{ChunkedBackend, StorageBackend};
    ///
    /// let backend = ChunkedBackend::new(vec![1.0_f64, 2.0, 3.0, 4.0, 5.0], 2);
    ///
    /// // 5 values in chunks of 2 → 3 chunks: [1,2], [3,4], [5]
    /// assert_eq!(backend.n_chunks(), 3);
    /// assert_eq!(backend.len(), 5);
    /// ```
    pub fn new(data: Vec<T>, chunk_size: usize) -> Self {
        assert!(chunk_size > 0, "chunk_size must be greater than zero");
        let len = data.len();
        let chunks = data.chunks(chunk_size).map(<[T]>::to_vec).collect();
        Self {
            chunks,
            chunk_size,
            len,
        }
    }

    /// Returns the configured maximum size of each chunk.
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::storage::ChunkedBackend;
    ///
    /// let backend = ChunkedBackend::new(vec![1.0_f64, 2.0, 3.0], 2);
    /// assert_eq!(backend.chunk_size(), 2);
    /// ```
    pub fn chunk_size(&self) -> usize {
        self.chunk_size
    }

    /// Returns the number of chunks currently allocated.
    ///
    /// # Example
    ///
    /// ```rust
    /// use temporalseries::storage::ChunkedBackend;
    ///
    /// // 6 values in chunks of 2 → 3 full chunks
    /// let backend = ChunkedBackend::new(vec![1.0_f64, 2.0, 3.0, 4.0, 5.0, 6.0], 2);
    /// assert_eq!(backend.n_chunks(), 3);
    ///
    /// // 5 values in chunks of 2 → 2 full + 1 partial chunk
    /// let backend = ChunkedBackend::new(vec![1.0_f64, 2.0, 3.0, 4.0, 5.0], 2);
    /// assert_eq!(backend.n_chunks(), 3);
    /// ```
    pub fn n_chunks(&self) -> usize {
        self.chunks.len()
    }
}

impl<T: Clone + Send + Sync> StorageBackend<T> for ChunkedBackend<T> {
    /// Returns the total number of values across all chunks.
    fn len(&self) -> usize {
        self.len
    }

    /// Returns `true` if the backend contains no values.
    fn is_empty(&self) -> bool {
        self.len == 0
    }

    /// Returns a reference to the value at position `idx`, or `None` if out of bounds.
    ///
    /// Access is O(1): `chunk = idx / chunk_size`, `offset = idx % chunk_size`.
    fn get(&self, idx: usize) -> Option<&T> {
        if idx >= self.len {
            return None;
        }
        self.chunks
            .get(idx / self.chunk_size)?
            .get(idx % self.chunk_size)
    }

    /// Appends `value` to the end of the backend.
    ///
    /// A new chunk is allocated only when the current last chunk is full,
    /// so existing chunk allocations are never disturbed.
    fn push(&mut self, value: T) {
        if self.chunks.is_empty()
            || self.chunks.last().map(Vec::len).unwrap_or(0) == self.chunk_size
        {
            self.chunks.push(Vec::with_capacity(self.chunk_size));
        }
        self.chunks.last_mut().unwrap().push(value);
        self.len += 1;
    }

    /// Returns a new `ChunkedBackend` containing only the values in `range`.
    ///
    /// The result uses the same `chunk_size` as the source. The range is
    /// re-chunked from scratch, so the chunk boundaries in the result may
    /// differ from those in the source.
    fn slice(&self, range: Range<usize>) -> Self {
        let data: Vec<T> = self
            .iter()
            .skip(range.start)
            .take(range.end.saturating_sub(range.start))
            .cloned()
            .collect();
        Self::new(data, self.chunk_size)
    }

    /// Returns an iterator over references to each value in order,
    /// flattening across chunk boundaries.
    fn iter(&self) -> Box<dyn Iterator<Item = &T> + '_> {
        Box::new(self.chunks.iter().flat_map(|c| c.iter()))
    }
}
