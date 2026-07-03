//! Demonstrates building a [`TemporalSeries`] with a [`ChunkedBackend`].
//!
//! A `ChunkedBackend` stores values in fixed-size chunks (`Vec<Vec<T>>`) rather
//! than a single contiguous buffer. The key trade-off versus [`ColumnarBackend`]
//! is:
//!
//! - **Append cost** — a new chunk is allocated only when the current one is
//!   full, so no existing data is ever copied on growth.
//! - **Access cost** — O(1) via `chunk = idx / chunk_size`, `offset = idx % chunk_size`.
//! - **Scan cost** — slightly more pointer-chasing than columnar because chunks
//!   are not contiguous in memory.
//!
//! Use `ChunkedBackend` when you build the series incrementally (record-by-record
//! from a stream or cursor) and want to avoid the periodic full-buffer
//! reallocation that a single `Vec` incurs as it grows.
//!
//! # Layout
//!
//! ```text
//! values: [10.0, 20.0, 30.0, 40.0, 50.0]   chunk_size = 2
//! chunks: [[10.0, 20.0], [30.0, 40.0], [50.0]]
//! ```
//!
//! # Run
//!
//! ```bash
//! cargo run --example temporal_series_with_chunked_backend
//! ```

use temporalseries::series::TemporalSeries;
use temporalseries::storage::ChunkedBackend;

fn main() {
    // -----------------------------------------------------------------------
    // Construction from existing data
    // -----------------------------------------------------------------------

    let index = vec![1_i64, 2, 3, 4, 5];
    let values = vec![10.0_f64, 20.0, 30.0, 40.0, 50.0];
    let backend = ChunkedBackend::new(values, 2);

    println!("chunk_size : {}", backend.chunk_size());
    println!("n_chunks   : {}", backend.n_chunks()); // 3: [10,20], [30,40], [50]

    let series = TemporalSeries::new(index, backend).unwrap();

    println!("len        : {}", series.len());
    println!("get(0)     : {:?}", series.get(0)); // Some(10.0)
    println!("get(2)     : {:?}", series.get(2)); // Some(30.0) — first element of second chunk
    println!("get(4)     : {:?}", series.get(4)); // Some(50.0) — partial last chunk
    println!("get(99)    : {:?}", series.get(99)); // None

    // -----------------------------------------------------------------------
    // Iteration — flattens across chunk boundaries
    // -----------------------------------------------------------------------

    let values_collected: Vec<f64> = series.iter().copied().collect();
    println!("\nall values : {:?}", values_collected);

    // -----------------------------------------------------------------------
    // Incremental appends — core strength of ChunkedBackend
    // -----------------------------------------------------------------------

    let mut growing_backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![], 3);
    for v in [1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0] {
        growing_backend.push(v);
    }
    println!("\nafter 7 pushes with chunk_size=3:");
    println!("  n_chunks : {}", growing_backend.n_chunks()); // 3: [1,2,3],[4,5,6],[7]
    println!("  len      : {}", growing_backend.len());
    println!("  get(6)   : {:?}", growing_backend.get(6)); // Some(7.0)

    // -----------------------------------------------------------------------
    // Slice — returns a new ChunkedBackend with the same chunk_size
    // -----------------------------------------------------------------------

    use temporalseries::storage::StorageBackend;
    let sliced: ChunkedBackend<f64> = growing_backend.slice(2..5);
    println!("\nslice(2..5):");
    println!("  len      : {}", sliced.len()); // 3
    let sliced_values: Vec<f64> = sliced.iter().copied().collect();
    println!("  values   : {:?}", sliced_values); // [3.0, 4.0, 5.0]
}
