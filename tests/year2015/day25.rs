use aoc::year2015::day25::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
To continue, please consult the code grid in the manual.  Enter the code at row 2981, column 3075.";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 9132360);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), "n/a");
}
