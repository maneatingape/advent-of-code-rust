use aoc::year2016::day18::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = ".^^.^.^^^^";

#[test]
fn part1_test() {
    assert_eq!(part1(parse(GENERATED)), 185);
}

#[test]
fn part2_test() {
    assert_eq!(part2(parse(GENERATED)), 1935478);
}
