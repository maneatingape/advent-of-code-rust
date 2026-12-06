use aoc::year2026::day07::*;

// Slightly modified example data, adding row for X.
const EXAMPLE: &str = "\
A is at 10606,13707
B is +17,-161 from A
C is -91,+60 from D
E is at 10379,13888
G is +0,-0 from H
SHOVEL is between F and C
F is at 9960,13817
D is between E and B
X is -10378,-13261 from D";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE)), "10185,13797");
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE)), "123,456");
}
