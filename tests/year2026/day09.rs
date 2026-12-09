use aoc::year2026::day09::*;

const EXAMPLE1: &str = "\
...#..
......
F...F.
L..7..
......
...#..";

const EXAMPLE2: &str = "\
..........
.|.F..|...
..|....-..
...L.F-..J
L...#...-.
.....-...|
..7#L..|..
|.........
..||..-.-.
..........";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE1)), 290521);
    assert_eq!(part1(&parse(EXAMPLE2)), 1853455);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE1)), 662985);
    assert_eq!(part2(&parse(EXAMPLE2)), 2663193);
}
