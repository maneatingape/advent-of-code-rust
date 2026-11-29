use aoc::year2023::day24::*;

const EXAMPLE: &str = "\
19, 13, 30 @ -2,  1, -2
18, 19, 22 @ -1, -1, -2
20, 25, 34 @ -2, -2, -4
12, 31, 28 @ -1, -2, -1
20, 19, 15 @  1, -5, -3";

// Partial example data, using synthetic generated test case.
// The puzzle example is too small for the test area, so use hailstones with realistic values.
const GENERATED: &str = "\
312198143624595, 189701546666000, 222175537149450 @ 88, -86, -204
312586201537365, 130428234532892, 413715484910580 @ 99, 143, -298
369396819902496, 233720507212358, 312844562159907 @ -28, -66, -196
534015017680777, 162082785497392, 279751447005200 @ -291, 90, -79
528750078706399, 74272344883812, 279016198713304 @ -271, 240, -73
273307406519797, 101753831463620, 237486147701436 @ 207, 266, -62
312097554415020, 188588359413370, 195106452263875 @ 88, -86, -4";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 8);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(EXAMPLE)), 47);
    assert_eq!(part2(&parse(GENERATED)), 661167020098037);
}
