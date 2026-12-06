use aoc::year2026::day06::*;

// Slightly modified example data, changing 7 to 2026.
const GENERATED: &str = "\
2026-8
6-9,8
1-4,6
5-2026,6,2
9-2,4
3-1
8-3";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 6);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), "47,69");
}
