use temporalseries::series::TimeSeries;

#[test]
#[allow(non_snake_case)]
fn test__given_time_series__when_serialized_to_json__then_contains_index_and_values_fields() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3], vec![10.0, 20.0, 30.0]).unwrap();
    // When
    let json = serde_json::to_string(&ts).unwrap();
    // Then
    assert!(json.contains("\"index\""));
    assert!(json.contains("\"values\""));
}

#[test]
#[allow(non_snake_case)]
fn test__given_time_series__when_round_trip_via_json__then_index_is_preserved() {
    // Given
    let ts = TimeSeries::new(vec![10, 20, 30], vec![1.0, 2.0, 3.0]).unwrap();
    // When
    let json = serde_json::to_string(&ts).unwrap();
    let loaded: TimeSeries = serde_json::from_str(&json).unwrap();
    // Then
    assert_eq!(loaded.index, ts.index);
}

#[test]
#[allow(non_snake_case)]
fn test__given_time_series__when_round_trip_via_json__then_values_are_preserved() {
    // Given
    let ts = TimeSeries::new(
        vec![1, 2, 3, 4, 5],
        vec![1.5, 2.5, 3.5, 4.5, 5.5],
    )
    .unwrap();
    // When
    let json = serde_json::to_string(&ts).unwrap();
    let loaded: TimeSeries = serde_json::from_str(&json).unwrap();
    // Then
    assert_eq!(loaded.values, ts.values);
}

#[test]
#[allow(non_snake_case)]
fn test__given_raw_json__when_deserialize_time_series__then_produces_correct_series() {
    // Given — JSON as a downstream consumer might produce it
    let json = r#"{"index":[1,2,3],"values":[100.0,110.0,121.0]}"#;
    // When
    let ts: TimeSeries = serde_json::from_str(json).unwrap();
    // Then
    assert_eq!(ts.index, vec![1, 2, 3]);
    assert_eq!(ts.values, vec![100.0, 110.0, 121.0]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_time_series_with_nan__when_serialize_to_json__then_nan_becomes_null() {
    // Given — JSON has no native NaN; serde_json maps NaN → null
    let ts = TimeSeries::new(vec![1, 2], vec![1.0, f64::NAN]).unwrap();
    // When
    let json = serde_json::to_string(&ts).unwrap();
    // Then — the NaN position is represented as null in the output
    assert!(json.contains("null"));
}

#[test]
#[allow(non_snake_case)]
fn test__given_time_series__when_round_trip_via_json__then_length_is_preserved() {
    // Given
    let ts = TimeSeries::new(vec![1, 2, 3, 4], vec![10.0, 20.0, 30.0, 40.0]).unwrap();
    // When
    let json = serde_json::to_string(&ts).unwrap();
    let loaded: TimeSeries = serde_json::from_str(&json).unwrap();
    // Then
    assert_eq!(loaded.len(), ts.len());
}
