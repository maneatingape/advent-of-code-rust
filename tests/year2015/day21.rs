use aoc::year2015::day21::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
Hit Points: 104
Damage: 8
Armor: 1";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 78);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 148);
}
