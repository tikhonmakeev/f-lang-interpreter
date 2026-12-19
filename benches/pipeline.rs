use criterion::{Criterion, criterion_group, criterion_main};
use std::hint::black_box;

fn pipeline(c: &mut Criterion) {
    let source = include_str!("../programs/11_calculator.f").repeat(50);
    let program = f28::parse(&source).unwrap();
    c.bench_function("lex calculator x50", |b| {
        b.iter(|| black_box(f28::lex(black_box(&source)).unwrap()))
    });
    c.bench_function("analyze calculator x50", |b| {
        b.iter(|| black_box(black_box(&program).check()))
    });
}
criterion_group!(benches, pipeline);
criterion_main!(benches);
