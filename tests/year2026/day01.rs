use aoc::year2026::day01::*;

const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE)), 186276);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE)), 193050);
}
