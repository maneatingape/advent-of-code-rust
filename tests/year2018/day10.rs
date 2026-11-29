use aoc::year2018::day10::*;

// No example data, using synthetic generated test case.
// Each star has a velocity so that they all align into the expected message after exactly
// 10,391 seconds.
const GENERATED: &str = "\
position=<51956, 10391> velocity=<-5, -1>
position=<20784, 51955> velocity=<-2, -5>
position=<-10388, -20782> velocity=<1, 2>
position=<-41560, 20782> velocity=<4, -2>
position=<41572, -51955> velocity=<-4, 5>
position=<10400, -10391> velocity=<-1, 1>
position=<-20772, 31173> velocity=<2, -3>
position=<-51944, -41564> velocity=<5, 4>
position=<31185, 0> velocity=<-3, 0>
position=<18, 41564> velocity=<0, -4>
position=<-31154, -31173> velocity=<3, 3>
position=<51979, 10391> velocity=<-5, -1>
position=<20807, 51955> velocity=<-2, -5>
position=<-10365, -20782> velocity=<1, 2>
position=<-41537, 20782> velocity=<4, -2>
position=<41592, -51955> velocity=<-4, 5>
position=<10424, -10391> velocity=<-1, 1>
position=<-20748, 31173> velocity=<2, -3>
position=<-51920, -41564> velocity=<5, 4>
position=<31209, 0> velocity=<-3, 0>
position=<42, 41564> velocity=<0, -4>
position=<-31130, -31173> velocity=<3, 3>
position=<52003, 10391> velocity=<-5, -1>
position=<20835, 51955> velocity=<-2, -5>
position=<-10335, -20782> velocity=<1, 2>
position=<-41507, 20782> velocity=<4, -2>
position=<41622, -51955> velocity=<-4, 5>
position=<10450, -10391> velocity=<-1, 1>
position=<-20722, 31173> velocity=<2, -3>
position=<-51894, -41564> velocity=<5, 4>
position=<31173, 1> velocity=<-3, 0>
position=<5, 41565> velocity=<0, -4>
position=<-31165, -31172> velocity=<3, 3>
position=<51968, 10392> velocity=<-5, -1>
position=<20799, 51956> velocity=<-2, -5>
position=<-10371, -20781> velocity=<1, 2>
position=<-41540, 20783> velocity=<4, -2>
position=<41593, -51954> velocity=<-4, 5>
position=<10423, -10390> velocity=<-1, 1>
position=<-20745, 31174> velocity=<2, -3>
position=<-51914, -41563> velocity=<5, 4>
position=<31217, 1> velocity=<-3, 0>
position=<48, 41565> velocity=<0, -4>
position=<-31121, -31172> velocity=<3, 3>
position=<52011, 10392> velocity=<-5, -1>
position=<20782, 51957> velocity=<-2, -5>
position=<-10383, -20780> velocity=<1, 2>
position=<-41551, 20784> velocity=<4, -2>
position=<41580, -51953> velocity=<-4, 5>
position=<10412, -10389> velocity=<-1, 1>
position=<-20758, 31175> velocity=<2, -3>
position=<-51926, -41562> velocity=<5, 4>
position=<31205, 2> velocity=<-3, 0>
position=<40, 41566> velocity=<0, -4>
position=<-31128, -31171> velocity=<3, 3>
position=<52003, 10393> velocity=<-5, -1>
position=<20833, 51957> velocity=<-2, -5>
position=<-10335, -20780> velocity=<1, 2>
position=<-41564, 20785> velocity=<4, -2>
position=<41572, -51952> velocity=<-4, 5>
position=<10404, -10388> velocity=<-1, 1>
position=<-20766, 31176> velocity=<2, -3>
position=<-51934, -41561> velocity=<5, 4>
position=<31197, 3> velocity=<-3, 0>
position=<29, 41567> velocity=<0, -4>
position=<-31141, -31170> velocity=<3, 3>
position=<51995, 10394> velocity=<-5, -1>
position=<20827, 51958> velocity=<-2, -5>
position=<-10343, -20779> velocity=<1, 2>
position=<-41514, 20785> velocity=<4, -2>
position=<41620, -51952> velocity=<-4, 5>
position=<10391, -10387> velocity=<-1, 1>
position=<-20774, 31177> velocity=<2, -3>
position=<-51946, -41560> velocity=<5, 4>
position=<31183, 4> velocity=<-3, 0>
position=<11, 41568> velocity=<0, -4>
position=<-31161, -31169> velocity=<3, 3>
position=<51971, 10395> velocity=<-5, -1>
position=<20803, 51959> velocity=<-2, -5>
position=<-10367, -20778> velocity=<1, 2>
position=<-41539, 20786> velocity=<4, -2>
position=<41590, -51951> velocity=<-4, 5>
position=<10418, -10387> velocity=<-1, 1>
position=<-20754, 31177> velocity=<2, -3>
position=<-51923, -41560> velocity=<5, 4>
position=<31213, 4> velocity=<-3, 0>
position=<45, 41568> velocity=<0, -4>
position=<-31125, -31169> velocity=<3, 3>
position=<52004, 10395> velocity=<-5, -1>
position=<20838, 51959> velocity=<-2, -5>
position=<-10334, -20778> velocity=<1, 2>
position=<-41506, 20786> velocity=<4, -2>
position=<41623, -51951> velocity=<-4, 5>
position=<10451, -10387> velocity=<-1, 1>
position=<-20782, 31178> velocity=<2, -3>
position=<-51947, -41559> velocity=<5, 4>
position=<31184, 5> velocity=<-3, 0>
position=<16, 41569> velocity=<0, -4>
position=<-31156, -31168> velocity=<3, 3>
position=<51973, 10396> velocity=<-5, -1>
position=<20801, 51960> velocity=<-2, -5>
position=<-10371, -20777> velocity=<1, 2>
position=<-41543, 20787> velocity=<4, -2>
position=<41588, -51950> velocity=<-4, 5>
position=<10420, -10386> velocity=<-1, 1>
position=<-20750, 31178> velocity=<2, -3>
position=<-51915, -41559> velocity=<5, 4>
position=<31214, 5> velocity=<-3, 0>
position=<42, 41569> velocity=<0, -4>
position=<-31130, -31168> velocity=<3, 3>
position=<51999, 10396> velocity=<-5, -1>
position=<20827, 51960> velocity=<-2, -5>
position=<-10343, -20777> velocity=<1, 2>
position=<-41515, 20787> velocity=<4, -2>
position=<41620, -51950> velocity=<-4, 5>
position=<10391, -10385> velocity=<-1, 1>
position=<-20774, 31179> velocity=<2, -3>
position=<-51943, -41558> velocity=<5, 4>
position=<31189, 6> velocity=<-3, 0>
position=<21, 41570> velocity=<0, -4>
position=<-31149, -31167> velocity=<3, 3>
position=<51984, 10397> velocity=<-5, -1>
position=<20814, 51961> velocity=<-2, -5>
position=<-10351, -20776> velocity=<1, 2>
position=<-41519, 20788> velocity=<4, -2>
position=<41612, -51949> velocity=<-4, 5>
position=<10441, -10385> velocity=<-1, 1>
position=<-20726, 31179> velocity=<2, -3>
position=<-51955, -41557> velocity=<5, 4>
position=<31181, 7> velocity=<-3, 0>
position=<12, 41571> velocity=<0, -4>
position=<-31157, -31166> velocity=<3, 3>
position=<51976, 10398> velocity=<-5, -1>
position=<20806, 51962> velocity=<-2, -5>
position=<-10362, -20775> velocity=<1, 2>
position=<-41532, 20789> velocity=<4, -2>
position=<41604, -51948> velocity=<-4, 5>
position=<10436, -10384> velocity=<-1, 1>
position=<-20734, 31180> velocity=<2, -3>
position=<-51904, -41557> velocity=<5, 4>
position=<31229, 7> velocity=<-3, 0>
position=<0, 41572> velocity=<0, -4>
position=<-31168, -31165> velocity=<3, 3>
position=<51963, 10399> velocity=<-5, -1>
position=<20795, 51963> velocity=<-2, -5>
position=<-10375, -20774> velocity=<1, 2>
position=<-41543, 20790> velocity=<4, -2>
position=<41588, -51947> velocity=<-4, 5>
position=<10420, -10383> velocity=<-1, 1>
position=<-20750, 31181> velocity=<2, -3>
position=<-51918, -41556> velocity=<5, 4>
position=<31213, 8> velocity=<-3, 0>
position=<45, 41572> velocity=<0, -4>
position=<-31125, -31165> velocity=<3, 3>
position=<52007, 10399> velocity=<-5, -1>
position=<20838, 51963> velocity=<-2, -5>
position=<-10390, -20773> velocity=<1, 2>
position=<-41562, 20791> velocity=<4, -2>
position=<41567, -51946> velocity=<-4, 5>
position=<10395, -10382> velocity=<-1, 1>
position=<-20774, 31182> velocity=<2, -3>
position=<-51942, -41555> velocity=<5, 4>
position=<31189, 9> velocity=<-3, 0>
position=<21, 41573> velocity=<0, -4>
position=<-31149, -31164> velocity=<3, 3>
position=<51980, 10400> velocity=<-5, -1>
position=<20808, 51964> velocity=<-2, -5>
position=<-10364, -20773> velocity=<1, 2>
position=<-41536, 20791> velocity=<4, -2>
position=<41597, -51946> velocity=<-4, 5>
position=<10425, -10382> velocity=<-1, 1>
position=<-20747, 31182> velocity=<2, -3>
position=<-51919, -41555> velocity=<5, 4>
position=<31213, 9> velocity=<-3, 0>
position=<45, 41573> velocity=<0, -4>
position=<-31125, -31164> velocity=<3, 3>
position=<52008, 10400> velocity=<-5, -1>
position=<20838, 51964> velocity=<-2, -5>
position=<-10334, -20773> velocity=<1, 2>
position=<-41506, 20791> velocity=<4, -2>
position=<41623, -51946> velocity=<-4, 5>
position=<10451, -10382> velocity=<-1, 1>
position=<-20721, 31182> velocity=<2, -3>";

const EXPECTED: &str = "
.####...#####.....##....#####....####.....##....#....#..######
#....#..#....#...#..#...#....#..#....#...#..#...#...#...#.....
#.......#....#..#....#..#....#..#.......#....#..#..#....#.....
#.......#....#..#....#..#....#..#.......#....#..#.#.....#.....
#.......#####...#....#..#####...#.......#....#..##......#####.
#.......#..#....######..#....#..#.......######..##......#.....
#.......#...#...#....#..#....#..#.......#....#..#.#.....#.....
#.......#...#...#....#..#....#..#.......#....#..#..#....#.....
#....#..#....#..#....#..#....#..#....#..#....#..#...#...#.....
.####...#....#..#....#..#####....####...#....#..#....#..######";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), EXPECTED);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 10391);
}
