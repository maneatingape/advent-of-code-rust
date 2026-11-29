use aoc::year2016::day16::*;

const EXAMPLE: &str = "10000";

#[test]
fn part1_test() {
    assert_eq!(checksum(&parse(EXAMPLE), 20), "01100");
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE)), "10111110011110111");
}
