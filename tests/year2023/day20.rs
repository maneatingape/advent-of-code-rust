use aoc::year2023::day20::*;

// No example data, using synthetic generated test case.
// Four 12 bit counters that reset after 3797, 3851, 4001 and 4091 presses respectively.
const GENERATED: &str = "\
&dn -> ql, he, yx, if, cx, ru, lr
%rg -> ji, xb
%uf -> rg, xb
%cx -> lr, dn
%hf -> ua, ct
%om -> ct, kt
%bg -> aw, dc
%ux -> ds
&xb -> ux, pu, sh, gt, cc, lp, em
%gf -> uz, dn
%nt -> sv, aw
%ji -> uw, xb
&mw -> rx
%qw -> dn
%lr -> he
%uw -> xb
%fi -> aw, gw
%da -> if, dn
%vi -> fi, aw
%gl -> ct
%ua -> ct, gl
%cc -> em
%ru -> da
%zd -> ct, uj
%xt -> ux, xb
%kt -> sk
%ql -> ru
%gt -> uf
&aw -> ha, wi, sv
&ct -> uj, ew, ud, jf, om, kt
%dc -> vi, aw
%sk -> ct, ud
&ew -> mw
%wr -> wq, ct
%sv -> bg
%ds -> xb, cc
&lp -> mw
%he -> ql
%pu -> gt
%bj -> bm, aw
&yx -> mw
%lm -> aw
%ud -> zd
%gw -> aw, tv
%uz -> in, dn
%em -> pu
%aj -> dn, gf
%wq -> jf, ct
%ha -> aw, nt
%bm -> lm, aw
%in -> dn, qw
%jf -> hf
%sh -> xb, xt
%tv -> aw, bj
&wi -> mw
%uj -> wr
%if -> aj
broadcaster -> om, sh, cx, ha";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(GENERATED)), 784155196);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), 239338269520477);
}
