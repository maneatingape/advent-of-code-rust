use aoc::year2017::day16::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
x15/7,x13/3,x0/6,pi/d,ph/a,x9/13,x4/11,pj/a,s10,x0/14,s13,pa/h,x9/3,x11/4,x2/5,x13/8,pf/j,x1/4,\
s14,s9,x7/15,s5,x10/7,x2/15,pp/l,s8,x0/14,x3/7,pc/h,pa/c,ph/o,x11/0,pb/k,pm/j,x15/8,pc/d,x3/11,\
s9,s4,s7";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), "ijmbgkanpdhcleof");
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), "bgnjheoicmplakfd");
}
