use aoc::year2024::day14::*;

// No example data, using synthetic generated test case.
// Seventeen of the robots form a small Christmas tree after 6875 seconds.
const GENERATED: &str = "\
p=69,66 v=-92,-78
p=45,61 v=-29,-47
p=58,50 v=-2,4
p=42,22 v=50,13
p=69,45 v=56,-75
p=94,64 v=65,76
p=35,84 v=-71,49
p=89,63 v=51,64
p=4,98 v=63,-6
p=11,53 v=-53,-75
p=9,80 v=92,25
p=23,92 v=32,73
p=60,19 v=-50,-30
p=99,99 v=16,60
p=48,79 v=-44,25
p=70,100 v=-27,29
p=79,4 v=-34,-73
p=13,3 v=-68,-77
p=39,40 v=-28,-28
p=24,24 v=-69,-92
p=47,17 v=-58,90
p=96,24 v=6,-70
p=17,31 v=76,35
p=40,13 v=51,-76
p=84,28 v=9,23";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 1176);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 6875);
}
