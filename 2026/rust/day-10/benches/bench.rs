use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

fn benches(c: &mut Criterion) {
    let input = aoc_common::read_input(env!("CARGO_MANIFEST_DIR")).unwrap();
    let mut group = c.benchmark_group(env!("CARGO_PKG_NAME"));
    group.bench_function("parse", |b| b.iter(|| day_10::parse(black_box(&input))));
    group.bench_function("part1", |b| b.iter(|| day_10::part1(black_box(&input))));
    group.bench_function("part2", |b| b.iter(|| day_10::part2(black_box(&input))));
    group.finish();
}

criterion_group!(all, benches);
criterion_main!(all);
