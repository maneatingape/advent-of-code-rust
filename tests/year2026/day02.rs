use aoc::year2026::day02::*;

#[test]
fn part1_test() {
    let cases = [("obbvb", 16), ("roygbv", 11), ("vbgyor", 30), ("vvvvvv", 35)];

    for (program, expected) in cases {
        assert_eq!(part1(&parse(program)), expected);
    }
}

#[test]
fn part2_test() {
    let cases = [("rybryb", 32), ("vrvbvg", 33), ("groovyyoyo", 55), ("roygbvroygbvroygbv", 103)];

    for (program, expected) in cases {
        assert_eq!(part2(&parse(program)), expected);
    }
}
