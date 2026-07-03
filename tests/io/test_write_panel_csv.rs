use std::fs;
use temporalseries::errors::TemporalSeriesError;
use temporalseries::io::{read_panel_csv, write_panel_csv};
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
fn test__given_valid_panel__when_write_panel_csv__then_writes_successfully() {
    // Given
    let panel = sample_panel();
    let path = "test_panel_output.csv";
    // When
    let result = write_panel_csv(&panel, path);
    // Then
    assert!(result.is_ok());
}

#[test]
#[allow(non_snake_case)]
fn test__given_invalid_path__when_write_panel_csv__then_returns_io_error() {
    // Given
    let panel = sample_panel();
    let path = "/invalid_path/test_panel_output.csv";
    // When
    let result = write_panel_csv(&panel, path);
    // Then
    assert!(matches!(result, Err(TemporalSeriesError::IoError(_))));
}

#[test]
#[allow(non_snake_case)]
fn test__given_panel__when_write_then_read__then_round_trip_preserves_values() {
    // Given
    let original = sample_panel();
    let path = "test_panel_round_trip.csv";
    write_panel_csv(&original, path).unwrap();
    // When
    let loaded = read_panel_csv(path).unwrap();
    // Then — shape, symbols, index, and values are all preserved
    assert_eq!(loaded.shape(), original.shape());
    assert_eq!(loaded.symbols(), original.symbols());
    assert_eq!(loaded.index(), original.index());
    for sym in original.symbols() {
        let orig_ts = original.get_series(sym).unwrap();
        let load_ts = loaded.get_series(sym).unwrap();
        assert_eq!(orig_ts.values, load_ts.values, "values mismatch for {sym}");
    }
}

#[test]
#[allow(non_snake_case)]
fn test__given_panel__when_write_panel_csv__then_header_matches_symbols() {
    // Given
    let panel = sample_panel();
    let path = "test_panel_header_check.csv";
    write_panel_csv(&panel, path).unwrap();
    // When
    let content = fs::read_to_string(path).unwrap();
    let header = content.lines().next().unwrap();
    // Then
    assert_eq!(header, "index,AAPL,MSFT");
}

#[test]
#[allow(non_snake_case)]
fn test__given_panel__when_write_panel_csv__then_row_count_equals_index_len() {
    // Given
    let panel = sample_panel();
    let path = "test_panel_row_count.csv";
    write_panel_csv(&panel, path).unwrap();
    // When
    let content = fs::read_to_string(path).unwrap();
    let data_rows = content.lines().skip(1).filter(|l| !l.is_empty()).count();
    // Then — one data row per timestamp (3 rows for a 3-point panel)
    assert_eq!(data_rows, panel.len());
}

#[test]
#[allow(non_snake_case)]
fn test__given_single_symbol_panel__when_write_then_read__then_round_trip_is_correct() {
    // Given
    let panel = Panel::new(
        vec![10, 20, 30],
        vec!["SPY".into()],
        vec![vec![430.0, 432.5, 428.0]],
    )
    .unwrap();
    let path = "test_panel_single_sym_rt.csv";
    write_panel_csv(&panel, path).unwrap();
    // When
    let loaded = read_panel_csv(path).unwrap();
    // Then
    assert_eq!(loaded.shape(), (3, 1));
    assert_eq!(loaded.symbols(), &["SPY"]);
    assert_eq!(
        loaded.get_series("SPY").unwrap().values,
        vec![430.0, 432.5, 428.0]
    );
}
