use aoc::year2016::day23::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
cpy a b
dec b
cpy a d
cpy 0 a
cpy b c
inc a
dec c
jnz c -2
dec d
jnz d -5
dec b
cpy b c
cpy c d
dec d
inc c
jnz d -2
tgl c
cpy -16 c
jnz 1 c
cpy 87 c
jnz 84 d
inc a
inc d
jnz d -2
inc c
jnz c -5";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 12348);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 479008908);
}
