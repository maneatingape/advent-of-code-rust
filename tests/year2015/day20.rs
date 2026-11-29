use aoc::year2015::day20::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "34000000";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 786240);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 831600);
}
