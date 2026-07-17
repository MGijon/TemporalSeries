use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use temporalseries::panel::Panel;

const N_TIMESTAMPS: usize = 1000;
const N_SYMBOLS: usize = 10;

fn make_panel() -> Panel {
    let index: Vec<i64> = (0..N_TIMESTAMPS as i64).collect();
    let symbols: Vec<String> = (0..N_SYMBOLS).map(|i| format!("SYM{i}")).collect();
    let values: Vec<Vec<f64>> = (0..N_SYMBOLS)
        .map(|s| {
            (0..N_TIMESTAMPS)
                .map(|t| (s * N_TIMESTAMPS + t) as f64)
                .collect()
        })
        .collect();
    Panel::new(index, symbols, values).unwrap()
}

fn bench_panel_new(c: &mut Criterion) {
    c.bench_function("Panel::new 1000x10", |b| {
        b.iter(|| {
            let index: Vec<i64> = (0..N_TIMESTAMPS as i64).collect();
            let symbols: Vec<String> = (0..N_SYMBOLS).map(|i| format!("SYM{i}")).collect();
            let values: Vec<Vec<f64>> = (0..N_SYMBOLS)
                .map(|s| {
                    (0..N_TIMESTAMPS)
                        .map(|t| (s * N_TIMESTAMPS + t) as f64)
                        .collect()
                })
                .collect();
            Panel::new(black_box(index), black_box(symbols), black_box(values)).unwrap()
        })
    });
}

fn bench_panel_get_series(c: &mut Criterion) {
    let panel = make_panel();

    c.bench_function("Panel::get_series last symbol 1000x10", |b| {
        // Last symbol is the worst case for the linear scan.
        b.iter(|| black_box(&panel).get_series("SYM9").unwrap())
    });
}

fn bench_panel_shape(c: &mut Criterion) {
    let panel = make_panel();

    c.bench_function("Panel::shape 1000x10", |b| {
        b.iter(|| black_box(&panel).shape())
    });
}

// -----------------------------------------------------------------------
// Analytical methods — one representative per category
// -----------------------------------------------------------------------

fn bench_panel_mean(c: &mut Criterion) {
    let panel = make_panel();
    c.bench_function("Panel::mean 1000x10", |b| {
        b.iter(|| black_box(&panel).mean())
    });
}

fn bench_panel_std_deviation(c: &mut Criterion) {
    let panel = make_panel();
    c.bench_function("Panel::std_deviation 1000x10", |b| {
        b.iter(|| black_box(&panel).std_deviation())
    });
}

fn bench_panel_simple_return(c: &mut Criterion) {
    let panel = make_panel();
    c.bench_function("Panel::simple_return 1000x10", |b| {
        b.iter(|| black_box(&panel).simple_return().unwrap())
    });
}

fn bench_panel_pct_change(c: &mut Criterion) {
    let panel = make_panel();
    c.bench_function("Panel::pct_change 1000x10", |b| {
        b.iter(|| black_box(&panel).pct_change().unwrap())
    });
}

fn bench_panel_moving_average(c: &mut Criterion) {
    let panel = make_panel();
    c.bench_function("Panel::moving_average window=20 1000x10", |b| {
        b.iter(|| black_box(&panel).moving_average(20).unwrap())
    });
}

fn bench_panel_rolling_standard_deviation(c: &mut Criterion) {
    let panel = make_panel();
    c.bench_function("Panel::rolling_standard_deviation window=20 1000x10", |b| {
        b.iter(|| black_box(&panel).rolling_standard_deviation(20).unwrap())
    });
}

criterion_group!(
    benches,
    bench_panel_new,
    bench_panel_get_series,
    bench_panel_shape,
    bench_panel_mean,
    bench_panel_std_deviation,
    bench_panel_simple_return,
    bench_panel_pct_change,
    bench_panel_moving_average,
    bench_panel_rolling_standard_deviation,
);
criterion_main!(benches);
