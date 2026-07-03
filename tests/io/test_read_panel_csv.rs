use std::fs;
use temporalseries::errors::TemporalSeriesError;
use temporalseries::io::read_panel_csv;

#[test]
#[allow(non_snake_case)]
fn test__given_valid_panel_csv__when_read_panel_csv__then_returns_correct_shape_and_symbols() {
    // Given
    let path = "examples/panel_input.csv";
    // When
    let panel = read_panel_csv(path).unwrap();
    // Then
    assert_eq!(panel.shape(), (5, 2));
    assert_eq!(panel.symbols(), &["AAPL", "MSFT"]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_panel_csv__when_read_panel_csv__then_values_are_correct() {
    // Given
    let path = "examples/panel_input.csv";
    // When
    let panel = read_panel_csv(path).unwrap();
    // Then
    let aapl = panel.get_series("AAPL").unwrap();
    assert_eq!(aapl.values, vec![150.0, 152.0, 149.0, 153.0, 155.0]);
    let msft = panel.get_series("MSFT").unwrap();
    assert_eq!(msft.values, vec![300.0, 305.0, 298.0, 310.0, 308.0]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_valid_panel_csv__when_read_panel_csv__then_index_is_preserved() {
    // Given
    let path = "examples/panel_input.csv";
    // When
    let panel = read_panel_csv(path).unwrap();
    // Then
    assert_eq!(panel.index(), &[1, 2, 3, 4, 5]);
}

#[test]
#[allow(non_snake_case)]
fn test__given_non_existent_file__when_read_panel_csv__then_returns_io_error() {
    // Given
    let path = "non_existent_panel.csv";
    // When
    let result = read_panel_csv(path);
    // Then
    assert!(matches!(result, Err(TemporalSeriesError::IoError(_))));
}

#[test]
#[allow(non_snake_case)]
fn test__given_single_symbol_csv__when_read_panel_csv__then_returns_one_column_panel() {
    // Given
    let path = "test_panel_single_symbol.csv";
    fs::write(path, "index,SPY\n1,430.0\n2,432.5\n3,428.0\n").unwrap();
    // When
    let panel = read_panel_csv(path).unwrap();
    // Then
    assert_eq!(panel.shape(), (3, 1));
    assert_eq!(panel.symbols(), &["SPY"]);
    assert_eq!(
        panel.get_series("SPY").unwrap().values,
        vec![430.0, 432.5, 428.0]
    );
}

#[test]
#[allow(non_snake_case)]
fn test__given_malformed_value__when_read_panel_csv__then_returns_parse_error() {
    // Given — second row has "not_a_number" where a f64 is expected
    let path = "test_panel_malformed.csv";
    fs::write(path, "index,AAPL\n1,150.0\n2,not_a_number\n").unwrap();
    // When
    let result = read_panel_csv(path);
    // Then
    assert!(matches!(result, Err(TemporalSeriesError::ParseError(_))));
}

#[test]
#[allow(non_snake_case)]
fn test__given_empty_file__when_read_panel_csv__then_returns_parse_error() {
    // Given
    let path = "test_panel_empty.csv";
    fs::write(path, "").unwrap();
    // When
    let result = read_panel_csv(path);
    // Then
    assert!(matches!(result, Err(TemporalSeriesError::ParseError(_))));
}

#[test]
#[allow(non_snake_case)]
fn test__given_header_only_no_symbols__when_read_panel_csv__then_returns_parse_error() {
    // Given — header row with only the index label, no symbol columns
    let path = "test_panel_no_symbols.csv";
    fs::write(path, "index\n1\n2\n").unwrap();
    // When
    let result = read_panel_csv(path);
    // Then
    assert!(matches!(result, Err(TemporalSeriesError::ParseError(_))));
}

#[test]
#[allow(non_snake_case)]
fn test__given_row_with_wrong_field_count__when_read_panel_csv__then_returns_parse_error() {
    // Given — data row has one more field than the header declares
    let path = "test_panel_extra_field.csv";
    fs::write(path, "index,AAPL\n1,150.0,999.0\n").unwrap();
    // When
    let result = read_panel_csv(path);
    // Then
    assert!(matches!(result, Err(TemporalSeriesError::ParseError(_))));
}
