use aoc::year2026::day08::*;

const EXAMPLE: &str = "\
Seed: abcde
Password start: 60
Password length: 8";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE)), "dceacbed");
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE)), "edebcaac");
}
