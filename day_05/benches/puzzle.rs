use divan::{Bencher, black_box};

fn main() {
    divan::main();
}

#[divan::bench]
fn part_1(bencher: Bencher) {
    let input = day_05::input();
    bencher.bench(|| day_05::part_1(black_box(&input)));
}

#[divan::bench]
fn part_2(bencher: Bencher) {
    let input = day_05::input();
    bencher.bench(|| day_05::part_2(black_box(&input)));
}
