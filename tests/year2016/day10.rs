use aoc::year2016::day10::*;

// No example data, using synthetic generated test case.
// The example from the puzzle with chip values changed to 61, 23 and 17.
const GENERATED: &str = "\
value 61 goes to bot 2
bot 2 gives low to bot 1 and high to bot 0
value 23 goes to bot 1
bot 1 gives low to output 1 and high to bot 0
bot 0 gives low to output 2 and high to output 0
value 17 goes to bot 2";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 2);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 23851);
}
