use aoc::year2025::day12::*;

// No example data, using synthetic generated test case.
// Like the real input, each region either trivially fits every present in its own 3x3 space or
// has fewer tiles than the presents need. The puzzle example needs real packing so is not used.
const GENERATED: &str = "\
0:
###
#..
###

1:
##.
.##
..#

2:
###
.#.
###

3:
#.#
###
#.#

4:
.##
##.
#..

5:
###
#.#
#..

50x43: 41 36 41 31 24 32
41x37: 34 40 49 42 46 46
46x38: 23 30 28 27 42 30
43x50: 35 30 20 23 22 32
35x38: 47 50 27 45 39 28
48x44: 34 30 40 50 34 33
37x35: 23 40 41 42 36 47
36x35: 48 46 23 33 32 34";

#[test]
fn part1_test() {
    assert_eq!(part1(parse(GENERATED)), 4);
}

#[test]
fn part2_test() {
    assert_eq!(part2(parse(GENERATED)), "n/a");
}
