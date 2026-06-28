use criterion::{black_box, criterion_group, criterion_main, Criterion};

use factory_machines::{
    minimum_time_binary_search,
    minimum_time_linear_search,
};

fn sample_input() -> (Vec<u64>, u64) {
    (
        vec![2, 3, 5, 7, 11, 13, 17, 19],
        1000,
    )
}

fn benchmark_binary_search(c: &mut Criterion) {
    let (machines, target) = sample_input();

    c.bench_function("binary_search", |b| {
        b.iter(|| {
            minimum_time_binary_search(
                black_box(&machines),
                black_box(target),
            );
        })
    });
}

fn benchmark_linear_search(c: &mut Criterion) {
    let (machines, target) = sample_input();

    c.bench_function("linear_search", |b| {
        b.iter(|| {
            minimum_time_linear_search(
                black_box(&machines),
                black_box(target),
            );
        })
    });
}

criterion_group!(
    benches,
    benchmark_binary_search,
    benchmark_linear_search
);

criterion_main!(benches);