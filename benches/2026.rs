#[macro_use]
mod helpers;

#[path = "../src/bin/2026/day1.rs"]
mod day1;
// NEXT MOD

day!(2026, 1, day1);
// NEXT DAY

fn bench_2026(c: &mut criterion::Criterion) {
    c.bench_function("2026", |b| {
        b.iter(|| {
            day_combined!(2026, 1, day1);
            // NEXT DAY COMBINED
        })
    });
}
criterion::criterion_group!(benches_2026, bench_2026);

criterion::criterion_main!(
    benches_2026,
    bench_2026day1,
    // NEXT GROUP
);
