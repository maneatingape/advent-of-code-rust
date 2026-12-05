use aoc::year2026::day05::*;

const EXAMPLE: &str = "[9] [*9] [/2] [1->9] [oct] [bksp]";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE)), 4268);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE)), 35332647);
}
