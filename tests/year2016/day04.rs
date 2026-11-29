use aoc::year2016::day04::*;

const EXAMPLE1: &str = "\
aaaaa-bbb-z-y-x-123[abxyz]
a-b-c-d-e-f-g-h-987[abcde]
not-a-real-room-404[oarel]
totally-real-room-200[decoy]";

// The problem merely states "five most common letters in the encrypted name, in order, with
// ties broken by alphabetization". This is ambiguous on whether the tie must have been broken
// by the first such letter, or whether we merely need the letters present in the checksum in
// order regardless of the order of skipped letters. Go with the looser interpretation, since
// it gives slightly faster code, and no one has reported an input file where it fails. However,
// when there is more than one higher-frequency letter, both should be in the checksum.
const EXAMPLE2: &str = "\
a-b-c-d-e-f-g-h-001[bcdef]
aa-bb-c-d-e-f-g-h-002[acdef]";

// Partial example data, using synthetic generated test case.
// The first room decrypts to the correct name but is a decoy. The second room is real and has
// the correct word lengths but the wrong name. The third room is "very encrypted name".
const GENERATED: &str = "\
lmprfnmjc-mzhcar-qrmpyec-132[decoy]
uqwvjrqng-qdlgev-uvqtcig-284[qgvuc]
qzmt-zixmtkozy-ivhz-343[zimth]
uvyaowvsl-viqlja-zavyhnl-721[valyh]";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE1)), 1514);
    assert_eq!(part1(&parse(EXAMPLE2)), 1);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 721);
}
