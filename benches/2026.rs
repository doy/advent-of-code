#[macro_use]
mod helpers;

#[path = "../src/bin/2026/day1.rs"]
mod day1;
#[path = "../src/bin/2026/day2.rs"]
mod day2;
#[path = "../src/bin/2026/day3.rs"]
mod day3;
#[path = "../src/bin/2026/day4.rs"]
mod day4;
#[path = "../src/bin/2026/day5.rs"]
mod day5;
#[path = "../src/bin/2026/day6.rs"]
mod day6;
// NEXT MOD

day!(2026, 1, day1);
day!(2026, 2, day2);
day!(2026, 3, day3);
day!(2026, 4, day4);
day!(2026, 5, day5);
day!(2026, 6, day6);
// NEXT DAY

fn bench_2026(c: &mut criterion::Criterion) {
    c.bench_function("2026", |b| {
        b.iter(|| {
            day_combined!(2026, 1, day1);
            day_combined!(2026, 2, day2);
            day_combined!(2026, 3, day3);
            day_combined!(2026, 4, day4);
            day_combined!(2026, 5, day5);
            day_combined!(2026, 6, day6);
            // NEXT DAY COMBINED
        })
    });
}
criterion::criterion_group!(benches_2026, bench_2026);

criterion::criterion_main!(
    benches_2026,
    bench_2026day1,
    bench_2026day2,
    bench_2026day3,
    bench_2026day4,
    bench_2026day5,
    bench_2026day6,
    // NEXT GROUP
);
