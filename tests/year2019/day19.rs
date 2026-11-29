use aoc::year2019::day19::*;

// No example data, using synthetic generated test case.
// Point `(x, y)` is in the beam when `0.61 * y <= x <= 0.83 * y`.
const GENERATED: &str = "\
3,47,3,48,1002,47,100,49,1002,48,-61,50,1,49,50,49,1002,48,83,51,1002,47,-100,52,1,51,52,51,1007,
49,0,49,1007,51,0,51,1,49,51,49,1008,49,0,49,4,49,99,0,0,0,0,0,0";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 270);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 5040727);
}
