use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;
use temporalseries::series::TemporalSeries;
use temporalseries::storage::{ColumnarBackend, RowBackend, RowRecord};

// Concrete type aliases for brevity.
type ColSeries = TemporalSeries<f64, ColumnarBackend<f64>>;
type RowSeries = TemporalSeries<f64, RowBackend<f64>>;

const N: usize = 1000;
const WINDOW: usize = 20;

fn make_columnar() -> ColSeries {
    let index: Vec<i64> = (0..N as i64).collect();
    let values: Vec<f64> = (0..N).map(|i| 100.0 + i as f64).collect();
    TemporalSeries::new(index, ColumnarBackend::new(values)).unwrap()
}

fn make_row() -> RowSeries {
    let index: Vec<i64> = (0..N as i64).collect();
    let records: Vec<RowRecord<f64>> = (0..N)
        .map(|i| RowRecord {
            timestamp: i as i64,
            value: 100.0 + i as f64,
        })
        .collect();
    TemporalSeries::new(index, RowBackend::new(records)).unwrap()
}

// -----------------------------------------------------------------------
// mean — pure iteration sum; shows raw read cost per backend
// -----------------------------------------------------------------------

fn bench_columnar_mean(c: &mut Criterion) {
    let ts = make_columnar();
    c.bench_function("TemporalSeries<Columnar>::mean 1000", |b| {
        b.iter(|| black_box(&ts).mean())
    });
}

fn bench_row_mean(c: &mut Criterion) {
    let ts = make_row();
    c.bench_function("TemporalSeries<Row>::mean 1000", |b| {
        b.iter(|| black_box(&ts).mean())
    });
}

// -----------------------------------------------------------------------
// simple_return — collects values_vec then produces a new ColSeries;
// shows backend-to-vec collection cost + diff computation
// -----------------------------------------------------------------------

fn bench_columnar_simple_return(c: &mut Criterion) {
    let ts = make_columnar();
    c.bench_function("TemporalSeries<Columnar>::simple_return 1000", |b| {
        b.iter(|| black_box(&ts).simple_return().unwrap())
    });
}

fn bench_row_simple_return(c: &mut Criterion) {
    let ts = make_row();
    c.bench_function("TemporalSeries<Row>::simple_return 1000", |b| {
        b.iter(|| black_box(&ts).simple_return().unwrap())
    });
}

// -----------------------------------------------------------------------
// moving_average — window scan over values_vec; shows window-pass cost
// -----------------------------------------------------------------------

fn bench_columnar_moving_average(c: &mut Criterion) {
    let ts = make_columnar();
    c.bench_function(
        &format!("TemporalSeries<Columnar>::moving_average window={WINDOW} 1000"),
        |b| b.iter(|| black_box(&ts).moving_average(WINDOW).unwrap()),
    );
}

fn bench_row_moving_average(c: &mut Criterion) {
    let ts = make_row();
    c.bench_function(
        &format!("TemporalSeries<Row>::moving_average window={WINDOW} 1000"),
        |b| b.iter(|| black_box(&ts).moving_average(WINDOW).unwrap()),
    );
}

// -----------------------------------------------------------------------
// rolling_standard_deviation — heaviest analytical pass (sqrt per window)
// -----------------------------------------------------------------------

fn bench_columnar_rolling_std(c: &mut Criterion) {
    let ts = make_columnar();
    c.bench_function(
        &format!("TemporalSeries<Columnar>::rolling_std window={WINDOW} 1000"),
        |b| {
            b.iter(|| {
                black_box(&ts)
                    .rolling_standard_deviation(WINDOW)
                    .unwrap()
            })
        },
    );
}

fn bench_row_rolling_std(c: &mut Criterion) {
    let ts = make_row();
    c.bench_function(
        &format!("TemporalSeries<Row>::rolling_std window={WINDOW} 1000"),
        |b| {
            b.iter(|| {
                black_box(&ts)
                    .rolling_standard_deviation(WINDOW)
                    .unwrap()
            })
        },
    );
}

criterion_group!(
    benches,
    bench_columnar_mean,
    bench_row_mean,
    bench_columnar_simple_return,
    bench_row_simple_return,
    bench_columnar_moving_average,
    bench_row_moving_average,
    bench_columnar_rolling_std,
    bench_row_rolling_std,
);
criterion_main!(benches);
