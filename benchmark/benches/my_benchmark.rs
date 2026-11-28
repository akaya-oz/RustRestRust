use benchmark::{first, second};
use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn criterion_benchmark(c: &mut Criterion) {
    let mut group = c.benchmark_group("fib 20");
    group.bench_function("first", |b| b.iter(|| first::fibonacci(black_box(20))));
    group.bench_function("second", |b| b.iter(|| second::fibonacci(black_box(20))));
    group.finish();
}

criterion_group!(benches, criterion_benchmark);
criterion_main!(benches);
