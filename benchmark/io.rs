use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use temporalseries::io::{read_parquet, write_parquet};
use temporalseries::series::TimeSeries;

const N: usize = 1_000;

fn make_ts(n: usize) -> TimeSeries {
    let index: Vec<i64> = (0..n as i64).collect();
    let values: Vec<f64> = (0..n).map(|i| 100.0 + i as f64 * 0.1).collect();
    TimeSeries::new(index, values).unwrap()
}

// -----------------------------------------------------------------------
// write_parquet — measures file creation + column serialization cost
// -----------------------------------------------------------------------

fn bench_write_parquet(c: &mut Criterion) {
    let ts = make_ts(N);
    c.bench_function("write_parquet 1000", |b| {
        b.iter(|| {
            write_parquet(black_box(&ts), "bench_parquet_write.parquet").unwrap();
        })
    });
}

// -----------------------------------------------------------------------
// read_parquet — measures file open + column deserialization cost
// -----------------------------------------------------------------------

fn bench_read_parquet(c: &mut Criterion) {
    let ts = make_ts(N);
    write_parquet(&ts, "bench_parquet_read.parquet").expect("bench setup failed");

    c.bench_function("read_parquet 1000", |b| {
        b.iter(|| {
            read_parquet(black_box("bench_parquet_read.parquet")).unwrap();
        })
    });
}

criterion_group!(benches, bench_write_parquet, bench_read_parquet);
criterion_main!(benches);
