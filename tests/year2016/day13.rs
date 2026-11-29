use aoc::year2016::day13::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "1364";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 86);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 127);
}
