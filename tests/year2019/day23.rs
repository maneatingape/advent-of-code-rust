use aoc::year2019::day23::*;

// No example data, using synthetic generated test case.
// Computer 0 starts a packet that each computer passes to the next, adding its address to x and y.
// Computer 49 sends to the NAT, then computer 0 averages incoming y values with a constant so the
// NAT eventually sends the same value twice.
const GENERATED: &str = "\
3,87,1005,87,11,104,1,104,43,104,89523,3,88,1008,88,-1,89,1006,89,23,1105,1,11,3,90,1005,87,54,
1001,90,14119,91,1101,0,0,90,1007,91,2,92,1005,92,54,1001,91,-2,91,1001,90,1,90,1105,1,36,1001,87,
1,93,1008,87,49,94,1006,94,69,1101,255,0,93,1,88,87,88,1,90,87,90,4,93,4,88,4,90,1105,1,11,99,0,0,
0,0,0,0,0,0";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 90748);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 16569);
}
