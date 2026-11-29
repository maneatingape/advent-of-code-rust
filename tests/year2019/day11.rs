use aoc::year2019::day11::*;

// No example data, using synthetic generated test case.
// Runs [Langton's ant](https://en.wikipedia.org/wiki/Langton%27s_ant) for 202 steps.
const GENERATED: &str = "\
1101,202,0,25,3,26,1008,26,0,27,4,27,4,27,1001,25,-1,25,1006,25,24,1105,1,4,99,0,0,0";

const EXPECTED: &str = "
.....##..
..######.
.#.#..#.#
#..#.#..#
#..##.#.#
#..#..#.#
#.###.##.
.#####.#.
..##..##.";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 62);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), EXPECTED);
}
