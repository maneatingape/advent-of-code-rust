use aoc::year2016::day17::*;

const EXAMPLE1: &str = "ihgpwlah";
const EXAMPLE2: &str = "kglvqrro";
const EXAMPLE3: &str = "ulqzkmiv";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE1)), "DDRRRD");
    assert_eq!(part1(&parse(EXAMPLE2)), "DDUDRLRRUDRD");
    assert_eq!(part1(&parse(EXAMPLE3)), "DRURDRUDDLLDLUURRDULRLDUUDDDRR");
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE1)), 370);
    assert_eq!(part2(&parse(EXAMPLE2)), 492);
    assert_eq!(part2(&parse(EXAMPLE3)), 830);
}
