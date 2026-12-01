use std::hint::black_box;

use criterion::{Criterion, criterion_group, criterion_main};

fn benches(c: &mut Criterion) {
    let input = aoc_common::read_input(env!("CARGO_MANIFEST_DIR")).unwrap();
    c.bench_function("parse", |b| b.iter(|| day_00::parse(black_box(&input))));
    c.bench_function("part1", |b| b.iter(|| day_00::part1(black_box(&input))));
    c.bench_function("part2", |b| b.iter(|| day_00::part2(black_box(&input))));
}

criterion_group!(group, benches);
criterion_main!(group);
