use aoc::year2015::day16::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
Sue 1: goldfish: 9, cars: 0, samoyeds: 9
Sue 2: cats: 8, pomeranians: 2, vizslas: 0
Sue 3: trees: 2, goldfish: 6, cars: 2
Sue 4: children: 3, trees: 3, goldfish: 5
Sue 5: akitas: 0, perfumes: 1, cats: 6";

#[test]
fn part1_test() {
    assert_eq!(part1(parse(GENERATED)), 4);
}

#[test]
fn part2_test() {
    assert_eq!(part2(parse(GENERATED)), 2);
}
