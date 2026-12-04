use aoc::year2026::day03::*;

const EXAMPLE1: &str = "\
#.#.#
.....
#.#.#
.....
#.#.#";

const EXAMPLE2: &str = "\
#####
#####
#####
#####
#####";

const EXAMPLE3: &str = "\
..#....
....#..
.#....#
...#...
#....#.
..#....
....#..";

const EXAMPLE4: &str = "\
#######
#######
#######
#######
#######
#######
#######";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE1)), 5);
    assert_eq!(part1(&parse(EXAMPLE2)), 30);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE3)), 6);
    assert_eq!(part2(&parse(EXAMPLE4)), 196);
}
