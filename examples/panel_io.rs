//! Demonstrates reading and writing a [`Panel`] via wide-format CSV.
//!
//! The wide-format used by this library places one symbol per column, with a
//! shared `index` column as the first field:
//!
//! ```text
//! index,AAPL,MSFT
//! 1,150.0,300.0
//! 2,152.0,305.0
//! 3,149.0,298.0
//! ```
//!
//! This example exercises the full round-trip:
//!
//! 1. Build a `Panel` in memory with two symbols over five timestamps.
//! 2. [`write_panel_csv`] — serialize it to `examples/panel_output.csv`.
//! 3. [`read_panel_csv`] — parse the file back into a `Panel`.
//! 4. Verify that shape, symbols, index, and values are all preserved.
//!
//! # Files
//!
//! - **`examples/panel_input.csv`** — pre-existing fixture (five observations,
//!   two symbols) used by integration tests.
//! - **`examples/panel_output.csv`** — created by this example at runtime;
//!   safe to delete.
//!
//! # Run
//!
//! ```bash
//! cargo run --example panel_io
//! ```

use temporalseries::io::{read_panel_csv, write_panel_csv};
use temporalseries::panel::Panel;

fn main() {
    // -----------------------------------------------------------------------
    // Build a panel in memory
    // -----------------------------------------------------------------------

    let panel = Panel::new(
        vec![1, 2, 3, 4, 5],
        vec!["AAPL".into(), "MSFT".into()],
        vec![
            vec![150.0, 152.0, 149.0, 153.0, 155.0],
            vec![300.0, 305.0, 298.0, 310.0, 308.0],
        ],
    )
    .unwrap();

    println!("Original panel");
    println!("  shape:   {:?}", panel.shape());
    println!("  symbols: {:?}", panel.symbols());
    println!("  index:   {:?}", panel.index());

    // -----------------------------------------------------------------------
    // Write to CSV
    // -----------------------------------------------------------------------

    let out_path = "examples/panel_output.csv";
    write_panel_csv(&panel, out_path).unwrap();
    println!("\nWrote panel to '{out_path}'");

    // -----------------------------------------------------------------------
    // Read back and verify
    // -----------------------------------------------------------------------

    let loaded = read_panel_csv(out_path).unwrap();
    println!("\nLoaded panel from '{out_path}'");
    println!("  shape:   {:?}", loaded.shape());
    println!("  symbols: {:?}", loaded.symbols());
    println!("  index:   {:?}", loaded.index());

    for sym in loaded.symbols() {
        let orig = panel.get_series(sym).unwrap();
        let back = loaded.get_series(sym).unwrap();
        assert_eq!(orig.values, back.values, "round-trip mismatch for {sym}");
        println!("  {sym}: {:?}", back.values);
    }

    println!("\nRound-trip OK — all values match.");

    // -----------------------------------------------------------------------
    // Read from the committed fixture
    // -----------------------------------------------------------------------

    let fixture = read_panel_csv("examples/panel_input.csv").unwrap();
    println!("\nLoaded fixture 'examples/panel_input.csv'");
    println!("  shape:   {:?}", fixture.shape());
    println!(
        "  AAPL:   {:?}",
        fixture.get_series("AAPL").unwrap().values
    );
    println!(
        "  MSFT:   {:?}",
        fixture.get_series("MSFT").unwrap().values
    );
}
