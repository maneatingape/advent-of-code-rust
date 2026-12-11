use aoc::year2026::day11::*;

const EXAMPLE: &str = "\
acc = acc + 48 if acc < 460
acc = 1538 - acc
acc = 2109 - acc if acc > 1055
acc = acc + 513
acc = acc + -8 if acc > 1554
acc = 3937 - acc
acc = 4773 - acc if acc > 2385
acc = acc + 1 if acc > 2380
acc = 4765 - acc if acc < 2382
acc = acc + -1 if acc < 2384
acc = 4769 - acc if acc < 2385
acc = acc + -359";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE)), 3545);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE)), 40);
}
