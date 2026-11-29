use aoc::year2018::day16::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
Before: [3, 3, 2, 3]
4 3 1 1
After:  [3, 0, 2, 3]

Before: [3, 2, 1, 1]
6 0 3 1
After:  [3, 4, 1, 1]

Before: [2, 2, 0, 0]
5 0 3 2
After:  [2, 2, 6, 0]

Before: [3, 3, 3, 3]
15 1 0 1
After:  [3, 3, 3, 3]

Before: [1, 1, 1, 3]
7 2 1 2
After:  [1, 1, 1, 3]

Before: [3, 3, 3, 1]
13 2 2 2
After:  [3, 3, 5, 1]

Before: [2, 3, 1, 3]
4 3 0 0
After:  [0, 3, 1, 3]

Before: [1, 3, 0, 0]
1 1 3 1
After:  [1, 3, 0, 0]

Before: [1, 2, 0, 0]
7 0 2 0
After:  [1, 2, 0, 0]

Before: [3, 1, 3, 1]
14 0 0 2
After:  [3, 1, 3, 1]

Before: [0, 2, 3, 1]
0 3 1 1
After:  [0, 1, 3, 1]

Before: [2, 1, 2, 3]
9 0 0 2
After:  [2, 1, 4, 3]

Before: [3, 2, 2, 0]
11 1 0 2
After:  [3, 2, 3, 0]

Before: [2, 0, 0, 3]
8 1 2 2
After:  [2, 0, 0, 3]

Before: [3, 0, 1, 1]
3 2 2 1
After:  [3, 2, 1, 1]

Before: [1, 0, 3, 1]
14 2 0 1
After:  [1, 1, 3, 1]

Before: [0, 3, 3, 0]
2 1 3 2
After:  [0, 3, 1, 0]

Before: [0, 2, 2, 0]
12 0 3 3
After:  [0, 2, 2, 0]


3 7 0 0
3 3 0 1
9 0 1 2
13 2 5 3
11 3 0 0
5 0 3 1
1 1 12 2
12 1 50 3
6 1 2 0
8 1 3 3
6 0 3 0
7 0 0 2
2 2 1 1
15 0 64 0
14 0 2 3
10 3 0 1
6 0 1 0
0 200 0 2
4 2 0 3
5 0 2 0";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 13);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 214);
}
