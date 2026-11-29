use aoc::year2018::day21::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
#ip 1
seti 123 0 3
bani 3 456 3
eqri 3 72 3
addr 3 1 1
seti 0 0 1
seti 0 9 3
bori 3 65536 5
seti 1505483 4 3
bani 5 255 2
addr 3 2 3
bani 3 16777215 3
muli 3 65899 3
bani 3 16777215 3
gtir 256 5 2
addr 2 1 1
addi 1 1 1
seti 27 3 1
seti 0 9 2
addi 2 1 4
muli 4 256 4
gtrr 4 5 4
addr 4 1 1
addi 1 1 1
seti 25 1 1
addi 2 1 2
seti 17 8 1
setr 2 2 5
seti 7 9 1
eqrr 3 0 2
addr 2 1 1
seti 5 3 1";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 7216956);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 14596916);
}
