use aoc::year2015::day23::*;

// No example data, using synthetic generated test case.
// Counts the steps in the Collatz sequence for 3 when `a` starts at 0 or 7 when `a` starts at 1.
const GENERATED: &str = "\
jio a, +4
inc a
tpl a
jmp +4
inc a
tpl a
inc a
jio a, +8
inc b
jie a, +4
tpl a
inc a
jmp +2
hlf a
jmp -7";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 7);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 16);
}
