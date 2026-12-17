use temporalseries::panel::Panel;
use temporalseries::series::TimeSeries;

fn main() {
    // A single series: an integer index (e.g. Unix seconds) and its values.
    let index: Vec<i64> = (1..=6).collect();
    let prices = TimeSeries::new(
        index.clone(),
        vec![100.0, 101.5, 99.8, 102.3, 103.1, 104.0],
    )
    .unwrap();

    let returns = prices.pct_change().unwrap(); // value[t] / value[t-1] - 1
    let momentum = returns.rolling(3).mean().unwrap(); // lazy rolling window
    println!("momentum: {:?}", momentum.values);
    println!("volatility: {:.4}", returns.std_deviation());

    // Several series sharing one index: every method works the same way.
    let panel = Panel::new(
        index,
        vec!["AAPL".into(), "MSFT".into()],
        vec![
            vec![150.0, 152.0, 149.0, 153.0, 155.0, 154.0],
            vec![300.0, 305.0, 298.0, 310.0, 308.0, 312.0],
        ],
    )
    .unwrap();
    println!("mean price per symbol: {:?}", panel.mean());
}
