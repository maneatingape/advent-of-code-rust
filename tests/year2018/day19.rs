use aoc::year2018::day19::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
#ip 4
addi 4 16 4
seti 1 5 1
seti 1 2 2
mulr 1 2 3
eqrr 3 5 3
addr 3 4 4
addi 4 1 4
addr 1 0 0
addi 2 1 2
gtrr 2 5 3
addr 4 3 4
seti 2 7 4
addi 1 1 1
gtrr 1 5 3
addr 3 4 4
seti 1 9 4
mulr 4 4 4
addi 5 2 5
mulr 5 5 5
mulr 4 5 5
muli 5 11 5
addi 3 4 3
mulr 3 4 3
addi 3 21 3
addr 5 3 5
addr 4 0 4
seti 0 0 4
setr 4 5 3
mulr 3 4 3
addr 4 3 3
mulr 4 3 3
muli 3 14 3
mulr 3 4 3
addr 5 3 5
seti 0 9 0
seti 0 6 4";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 1920);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 19354944);
}
