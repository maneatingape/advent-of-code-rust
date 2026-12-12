use aoc::year2026::day12::*;

const EXAMPLE: &str = r#"Room "T":

92tt9
2929t
TTt2T
ttt29
99t9t

##.##
##..#
..#..
#...#
##.##


Room "t":

t9tt9
9t2tt
t9t9t
tt22t
9tt29

##.##
##..#
..#..
#..##
##.##


Room "9":

92229
ttt9t
t2ttt
t9t29
9tt9t

##.##
###.#
..#..
#.###
##.##


Room "2":

92299
222t2
222t2
9t222
29229

##.##
#..##
..#..
##..#
##.##

"#;

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE)), 19472200);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE)), "n/a");
}
