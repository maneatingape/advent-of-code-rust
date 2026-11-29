use aoc::year2015::day19::*;

// No example data, using synthetic generated test case.
const GENERATED: &str = "\
e => HF
e => NAl
Al => ThF
Al => ThRnFAr
Ca => CaCa
Ca => PB
Ca => SiRnFYFAr
F => CaF
H => HCa
Th => ThCa

NThCaRnSiRnFYFArCaFAr";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 8);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 6);
}
