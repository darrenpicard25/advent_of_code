use divan::black_box;
use {{crate_name}} as day;

fn main() {
    divan::main();
}

#[divan::bench]
fn part1() {
    let _ = day::part1(black_box(day::INPUT)).unwrap();
}

#[divan::bench]
fn part2() {
    let _ = day::part2(black_box(day::INPUT)).unwrap();
}
