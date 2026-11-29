use aoc::year2017::day06::*;

// No example data, using synthetic generated test case.
// Banks with three joint highest values of 15 exercise the overflow case.
const GENERATED: &str = "15 15 9 2 4 3 10 8 15 5 0 6 11 4 0 9";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 12018);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 383);
}
