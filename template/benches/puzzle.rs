use divan::{Bencher, black_box};

fn main() {
    divan::main();
}

#[divan::bench]
fn part_1(bencher: Bencher) {
    let input = day_::input();
    bencher.bench(|| day_::part_1(black_box(&input)));
}

#[divan::bench]
fn part_2(bencher: Bencher) {
    let input = day_::input();
    bencher.bench(|| day_::part_2(black_box(&input)));
}
