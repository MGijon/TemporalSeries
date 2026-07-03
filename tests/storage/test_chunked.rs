use temporalseries::storage::{ChunkedBackend, StorageBackend};

// ---------------------------------------------------------------------------
// Construction
// ---------------------------------------------------------------------------

#[test]
#[allow(non_snake_case)]
fn test__given_values__when_new__then_len_is_correct() {
    // Given & When
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0, 3.0, 4.0, 5.0], 2);
    // Then
    assert_eq!(backend.len(), 5);
}

#[test]
#[allow(non_snake_case)]
fn test__given_values_divisible_by_chunk_size__when_new__then_n_chunks_is_exact() {
    // Given & When
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0, 3.0, 4.0], 2);
    // Then — 4 values / chunk_size 2 → exactly 2 full chunks
    assert_eq!(backend.n_chunks(), 2);
}

#[test]
#[allow(non_snake_case)]
fn test__given_values_not_divisible_by_chunk_size__when_new__then_last_chunk_is_partial() {
    // Given & When
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0, 3.0, 4.0, 5.0], 2);
    // Then — 5 values / chunk_size 2 → 2 full + 1 partial chunk
    assert_eq!(backend.n_chunks(), 3);
}

#[test]
#[allow(non_snake_case)]
fn test__given_empty_values__when_new__then_is_empty() {
    // Given & When
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![], 4);
    // Then
    assert!(backend.is_empty());
    assert_eq!(backend.len(), 0);
    assert_eq!(backend.n_chunks(), 0);
}

#[test]
#[allow(non_snake_case)]
fn test__given_chunk_size_equals_len__when_new__then_single_chunk() {
    // Given & When
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0, 3.0], 3);
    // Then
    assert_eq!(backend.n_chunks(), 1);
    assert_eq!(backend.len(), 3);
}

#[test]
#[allow(non_snake_case)]
fn test__given_chunk_size_larger_than_len__when_new__then_single_partial_chunk() {
    // Given & When
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0], 10);
    // Then
    assert_eq!(backend.n_chunks(), 1);
    assert_eq!(backend.len(), 2);
}

// ---------------------------------------------------------------------------
// chunk_size accessor
// ---------------------------------------------------------------------------

#[test]
#[allow(non_snake_case)]
fn test__given_backend__when_chunk_size__then_returns_configured_size() {
    // Given & When
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0, 3.0], 2);
    // Then
    assert_eq!(backend.chunk_size(), 2);
}

// ---------------------------------------------------------------------------
// get
// ---------------------------------------------------------------------------

#[test]
#[allow(non_snake_case)]
fn test__given_backend__when_get_first_element__then_returns_correct_value() {
    // Given
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![10.0, 20.0, 30.0], 2);
    // When & Then
    assert_eq!(backend.get(0), Some(&10.0));
}

#[test]
#[allow(non_snake_case)]
fn test__given_backend__when_get_last_element__then_returns_correct_value() {
    // Given
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![10.0, 20.0, 30.0], 2);
    // When & Then
    assert_eq!(backend.get(2), Some(&30.0));
}

#[test]
#[allow(non_snake_case)]
fn test__given_backend__when_get_element_at_chunk_boundary__then_returns_correct_value() {
    // Given — chunk_size 2: chunks are [10, 20] and [30, 40]
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![10.0, 20.0, 30.0, 40.0], 2);
    // When — index 2 is the first element of the second chunk
    // Then
    assert_eq!(backend.get(2), Some(&30.0));
}

#[test]
#[allow(non_snake_case)]
fn test__given_backend__when_get_out_of_bounds__then_returns_none() {
    // Given
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0], 2);
    // When & Then
    assert!(backend.get(99).is_none());
}

// ---------------------------------------------------------------------------
// push
// ---------------------------------------------------------------------------

#[test]
#[allow(non_snake_case)]
fn test__given_backend__when_push__then_len_increases() {
    // Given
    let mut backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0], 2);
    // When
    backend.push(3.0);
    // Then
    assert_eq!(backend.len(), 3);
    assert_eq!(backend.get(2), Some(&3.0));
}

#[test]
#[allow(non_snake_case)]
fn test__given_full_last_chunk__when_push__then_new_chunk_is_allocated() {
    // Given — 2 values in chunks of 2 → last chunk is full
    let mut backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0], 2);
    assert_eq!(backend.n_chunks(), 1);
    // When
    backend.push(3.0);
    // Then — a new chunk must have been allocated
    assert_eq!(backend.n_chunks(), 2);
    assert_eq!(backend.get(2), Some(&3.0));
}

#[test]
#[allow(non_snake_case)]
fn test__given_partial_last_chunk__when_push__then_no_new_chunk_allocated() {
    // Given — 3 values in chunks of 2 → last chunk has 1 slot free
    let mut backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0, 3.0], 2);
    let chunks_before = backend.n_chunks();
    // When
    backend.push(4.0);
    // Then — same number of chunks, last chunk now full
    assert_eq!(backend.n_chunks(), chunks_before);
    assert_eq!(backend.len(), 4);
    assert_eq!(backend.get(3), Some(&4.0));
}

#[test]
#[allow(non_snake_case)]
fn test__given_empty_backend__when_push__then_first_chunk_is_created() {
    // Given
    let mut backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![], 3);
    assert_eq!(backend.n_chunks(), 0);
    // When
    backend.push(42.0);
    // Then
    assert_eq!(backend.n_chunks(), 1);
    assert_eq!(backend.len(), 1);
    assert_eq!(backend.get(0), Some(&42.0));
}

// ---------------------------------------------------------------------------
// slice
// ---------------------------------------------------------------------------

#[test]
#[allow(non_snake_case)]
fn test__given_backend__when_slice__then_returns_correct_subset() {
    // Given
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![10.0, 20.0, 30.0, 40.0], 2);
    // When
    let sliced: ChunkedBackend<f64> = backend.slice(1..3);
    // Then
    assert_eq!(sliced.len(), 2);
    assert_eq!(sliced.get(0), Some(&20.0));
    assert_eq!(sliced.get(1), Some(&30.0));
}

#[test]
#[allow(non_snake_case)]
fn test__given_backend__when_slice_preserves_chunk_size() {
    // Given
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0, 3.0, 4.0, 5.0], 3);
    // When
    let sliced: ChunkedBackend<f64> = backend.slice(0..4);
    // Then — same chunk_size, re-chunked
    assert_eq!(sliced.chunk_size(), 3);
    assert_eq!(sliced.len(), 4);
}

#[test]
#[allow(non_snake_case)]
fn test__given_backend__when_slice_does_not_mutate_source() {
    // Given
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0, 3.0, 4.0], 2);
    // When
    let _sliced = backend.slice(0..2);
    // Then — source is unchanged
    assert_eq!(backend.len(), 4);
}

// ---------------------------------------------------------------------------
// iter
// ---------------------------------------------------------------------------

#[test]
#[allow(non_snake_case)]
fn test__given_backend__when_iter__then_yields_all_values_in_order() {
    // Given
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![1.0, 2.0, 3.0, 4.0, 5.0], 2);
    // When
    let collected: Vec<&f64> = backend.iter().collect();
    // Then
    assert_eq!(collected, vec![&1.0, &2.0, &3.0, &4.0, &5.0]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_empty_backend__when_iter__then_yields_nothing() {
    // Given
    let backend: ChunkedBackend<f64> = ChunkedBackend::new(vec![], 4);
    // When
    let collected: Vec<&f64> = backend.iter().collect();
    // Then
    assert!(collected.is_empty());
}
