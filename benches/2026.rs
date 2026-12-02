#[macro_use]
mod helpers;

// NEXT MOD

// NEXT DAY

fn bench_2026(c: &mut criterion::Criterion) {
    c.bench_function("2026", |b| {
        b.iter(|| {
            // NEXT DAY COMBINED
        })
    });
}
criterion::criterion_group!(benches_2026, bench_2026);

criterion::criterion_main!(
    benches_2026,
    // NEXT GROUP
);
