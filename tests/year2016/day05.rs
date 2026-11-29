use aoc::year2016::day05::*;

const EXAMPLE: &str = "abc";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE)), "18f47a30");
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE)), "05ace8e3");
}
