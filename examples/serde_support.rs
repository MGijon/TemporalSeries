//! Demonstrates JSON serialization and deserialization of [`TimeSeries`] and [`Panel`].
//!
//! The `serde` feature flag adds [`serde::Serialize`] and [`serde::Deserialize`]
//! to both types via `#[derive]`, enabling integration with any serde-compatible
//! format (JSON, MessagePack, CBOR, TOML, …).
//!
//! This example uses [`serde_json`] to show the full round-trip:
//!
//! 1. Build a [`TimeSeries`] and a [`Panel`] in memory.
//! 2. Serialize them to pretty-printed JSON strings.
//! 3. Deserialize them back and verify that index, symbols, and values are all
//!    preserved.
//! 4. Demonstrate deserialization from hand-crafted JSON.
//!
//! ## JSON layout
//!
//! ```json
//! // TimeSeries
//! {"index":[1,2,3],"values":[100.0,110.0,121.0]}
//!
//! // Panel
//! {"index":[1,2,3],"symbols":["AAPL","MSFT"],"values":[[150.0,152.0,149.0],[300.0,305.0,298.0]]}
//! ```
//!
//! ## Note on `NaN`
//!
//! JSON has no native representation for `NaN`. When serializing with
//! `serde_json`, `NaN` values are mapped to `null`, making the round-trip
//! lossy — `null` cannot be deserialized back as `f64`. Use a format that
//! preserves IEEE 754 special values — such as MessagePack or bincode — when
//! the series may contain missing-value sentinels.
//!
//! # Run
//!
//! ```bash
//! cargo run --example serde_support --features serde
//! ```

use temporalseries::panel::Panel;
use temporalseries::series::TimeSeries;

fn main() {
    // -----------------------------------------------------------------------
    // TimeSeries round-trip
    // -----------------------------------------------------------------------

    let ts = TimeSeries::new(
        vec![1, 2, 3, 4, 5],
        vec![100.0, 102.5, 99.0, 104.0, 107.5],
    )
    .unwrap();

    let ts_json = serde_json::to_string_pretty(&ts).unwrap();
    println!("TimeSeries as JSON:\n{ts_json}\n");

    let ts_back: TimeSeries = serde_json::from_str(&ts_json).unwrap();
    assert_eq!(ts_back.index, ts.index);
    assert_eq!(ts_back.values, ts.values);
    println!("TimeSeries round-trip OK\n");

    // -----------------------------------------------------------------------
    // Panel round-trip
    // -----------------------------------------------------------------------

    let panel = Panel::new(
        vec![1, 2, 3],
        vec!["AAPL".into(), "MSFT".into()],
        vec![
            vec![150.0, 152.0, 149.0],
            vec![300.0, 305.0, 298.0],
        ],
    )
    .unwrap();

    let panel_json = serde_json::to_string_pretty(&panel).unwrap();
    println!("Panel as JSON:\n{panel_json}\n");

    let panel_back: Panel = serde_json::from_str(&panel_json).unwrap();
    assert_eq!(panel_back.shape(), panel.shape());
    assert_eq!(panel_back.symbols(), panel.symbols());
    assert_eq!(panel_back.index(), panel.index());
    for sym in panel.symbols() {
        let orig = panel.get_series(sym).unwrap();
        let back = panel_back.get_series(sym).unwrap();
        assert_eq!(orig.values, back.values, "value mismatch for {sym}");
    }
    println!("Panel round-trip OK\n");

    // -----------------------------------------------------------------------
    // Deserialize from hand-crafted JSON
    // -----------------------------------------------------------------------

    let raw_ts = r#"{"index":[10,20,30],"values":[1.0,2.0,3.0]}"#;
    let loaded_ts: TimeSeries = serde_json::from_str(raw_ts).unwrap();
    println!(
        "Loaded TimeSeries from raw JSON: index={:?} values={:?}",
        loaded_ts.index, loaded_ts.values
    );

    let raw_panel = r#"{"index":[1,2],"symbols":["SPY"],"values":[[430.0,432.5]]}"#;
    let loaded_panel: Panel = serde_json::from_str(raw_panel).unwrap();
    println!(
        "Loaded Panel from raw JSON: shape={:?} symbols={:?}",
        loaded_panel.shape(),
        loaded_panel.symbols()
    );

    // -----------------------------------------------------------------------
    // NaN becomes null in JSON (lossy)
    // -----------------------------------------------------------------------

    let ts_with_nan = TimeSeries::new(vec![1, 2, 3], vec![1.0, f64::NAN, 3.0]).unwrap();
    let json_with_null = serde_json::to_string(&ts_with_nan).unwrap();
    println!("\nTimeSeries with NaN serialized as JSON:");
    println!("  {json_with_null}");
    println!("  (NaN → null; round-trip is lossy — null cannot deserialize back as f64)");
}
