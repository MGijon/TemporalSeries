use temporalseries::panel::Panel;

fn sample_panel() -> Panel {
    Panel::new(
        vec![1, 2, 3],
        vec!["AAPL".into(), "MSFT".into()],
        vec![vec![150.0, 152.0, 149.0], vec![300.0, 305.0, 298.0]],
    )
    .unwrap()
}

#[test]
#[allow(non_snake_case)]
fn test__given_panel__when_serialized_to_json__then_contains_expected_fields() {
    // Given
    let panel = sample_panel();
    // When
    let json = serde_json::to_string(&panel).unwrap();
    // Then
    assert!(json.contains("\"index\""));
    assert!(json.contains("\"symbols\""));
    assert!(json.contains("\"values\""));
}

#[test]
#[allow(non_snake_case)]
fn test__given_panel__when_round_trip_via_json__then_shape_is_preserved() {
    // Given
    let panel = sample_panel();
    // When
    let json = serde_json::to_string(&panel).unwrap();
    let loaded: Panel = serde_json::from_str(&json).unwrap();
    // Then
    assert_eq!(loaded.shape(), panel.shape());
}

#[test]
#[allow(non_snake_case)]
fn test__given_panel__when_round_trip_via_json__then_symbols_are_preserved() {
    // Given
    let panel = Panel::new(
        vec![1, 2],
        vec!["X".into(), "Y".into(), "Z".into()],
        vec![vec![1.0, 2.0], vec![3.0, 4.0], vec![5.0, 6.0]],
    )
    .unwrap();
    // When
    let json = serde_json::to_string(&panel).unwrap();
    let loaded: Panel = serde_json::from_str(&json).unwrap();
    // Then
    assert_eq!(loaded.symbols(), panel.symbols());
}

#[test]
#[allow(non_snake_case)]
fn test__given_panel__when_round_trip_via_json__then_values_are_preserved() {
    // Given
    let panel = sample_panel();
    // When
    let json = serde_json::to_string(&panel).unwrap();
    let loaded: Panel = serde_json::from_str(&json).unwrap();
    // Then
    for sym in panel.symbols() {
        let orig = panel.get_series(sym).unwrap();
        let back = loaded.get_series(sym).unwrap();
        assert_eq!(orig.values, back.values, "value mismatch for {sym}");
    }
}

#[test]
#[allow(non_snake_case)]
fn test__given_panel__when_round_trip_via_json__then_index_is_preserved() {
    // Given
    let panel = Panel::new(
        vec![100, 200, 300],
        vec!["A".into()],
        vec![vec![1.0, 2.0, 3.0]],
    )
    .unwrap();
    // When
    let json = serde_json::to_string(&panel).unwrap();
    let loaded: Panel = serde_json::from_str(&json).unwrap();
    // Then
    assert_eq!(loaded.index(), panel.index());
}

#[test]
#[allow(non_snake_case)]
fn test__given_raw_json__when_deserialize_panel__then_produces_correct_panel() {
    // Given — compact JSON as a downstream consumer might produce it
    let json = r#"{"index":[1,2],"symbols":["SPY"],"values":[[430.0,432.5]]}"#;
    // When
    let panel: Panel = serde_json::from_str(json).unwrap();
    // Then
    assert_eq!(panel.shape(), (2, 1));
    assert_eq!(panel.symbols(), &["SPY"]);
    assert_eq!(panel.index(), &[1, 2]);
    assert_eq!(
        panel.get_series("SPY").unwrap().values,
        vec![430.0, 432.5]
    );
}
