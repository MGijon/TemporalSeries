use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use temporalseries::series::TimeSeries;

fn make_ts(n: usize) -> TimeSeries {
    let index: Vec<i64> = (0..n as i64).collect();
    let values: Vec<f64> = (0..n).map(|i| 100.0 + i as f64).collect();
    TimeSeries::new(index, values).unwrap()
}

fn bench_pct_change(c: &mut Criterion) {
    let ts = make_ts(1000);
    c.bench_function("pct_change 1000", |b| {
        b.iter(|| black_box(&ts).pct_change().unwrap())
    });
}

fn bench_rolling_mean(c: &mut Criterion) {
    let ts = make_ts(1000);
    c.bench_function("rolling mean window=20 1000", |b| {
        b.iter(|| black_box(&ts).rolling(20).mean().unwrap())
    });
}

fn bench_rolling_sum(c: &mut Criterion) {
    let ts = make_ts(1000);
    c.bench_function("rolling sum window=20 1000", |b| {
        b.iter(|| black_box(&ts).rolling(20).sum().unwrap())
    });
}

fn bench_rolling_min(c: &mut Criterion) {
    let ts = make_ts(1000);
    c.bench_function("rolling min window=20 1000", |b| {
        b.iter(|| black_box(&ts).rolling(20).min().unwrap())
    });
}

fn bench_rolling_max(c: &mut Criterion) {
    let ts = make_ts(1000);
    c.bench_function("rolling max window=20 1000", |b| {
        b.iter(|| black_box(&ts).rolling(20).max().unwrap())
    });
}

fn bench_rolling_std(c: &mut Criterion) {
    let ts = make_ts(1000);
    c.bench_function("rolling std window=20 1000", |b| {
        b.iter(|| black_box(&ts).rolling(20).std().unwrap())
    });
}

criterion_group!(
    benches,
    bench_pct_change,
    bench_rolling_mean,
    bench_rolling_sum,
    bench_rolling_min,
    bench_rolling_max,
    bench_rolling_std,
);
criterion_main!(benches);
