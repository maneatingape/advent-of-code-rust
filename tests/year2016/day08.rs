use aoc::year2016::day08::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
rect 3x2
rotate column x=1 by 1
rotate row y=0 by 4
rotate column x=1 by 1
rotate row y=1 by 45
rotate column x=45 by 5
rect 1x1
rotate column x=4 by 3
rotate row y=2 by 20";

const EXPECTED: &str = "
#.....#......................................#...
...............................................#.
.....................#...........................
.#..#............................................
.................................................
.................................................";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 7);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), EXPECTED);
}
