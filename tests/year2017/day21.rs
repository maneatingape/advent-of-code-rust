use aoc::year2017::day21::*;

// No example data, using synthetic generated test case.
// Only the starting pattern and the 3x3 patterns produced by the 2x2 rules are ever needed.
const GENERATED: &str = "\
../.. => .##/##./#..
#./.. => ..#/#../...
##/.. => ###/.##/.#.
.#/#. => .../.#./###
##/#. => .../#../...
##/## => .##/.#./###
.#./..#/### => ####/##../.#.#/..#.
.##/##./#.. => ..##/##../...#/#...
..#/#../... => #..#/##../..##/#.#.
###/.##/.#. => ##.#/..#./#..#/.#.#
.../.#./### => ..#./####/#.#./.#..
.../#../... => ##.#/##../..#./..#.
.##/.#./### => ..#./####/..../#...";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 131);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 1565942);
}
