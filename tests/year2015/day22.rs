use aoc::year2015::day22::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
Hit Points: 58
Damage: 9";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 1269);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 1309);
}
