use aoc::year2024::day24::*;

const EXAMPLE: &str = "\
x00: 1
x01: 0
x02: 1
x03: 1
x04: 0
y00: 1
y01: 1
y02: 1
y03: 1
y04: 1

ntg XOR fgs -> mjb
y02 OR x01 -> tnw
kwq OR kpj -> z05
x00 OR x03 -> fst
tgd XOR rvg -> z01
vdt OR tnw -> bfw
bfw AND frj -> z10
ffh OR nrd -> bqk
y00 AND y03 -> djm
y03 OR y00 -> psh
bqk OR frj -> z08
tnw OR fst -> frj
gnj AND tgd -> z11
bfw XOR mjb -> z00
x03 OR x00 -> vdt
gnj AND wpb -> z02
x04 AND y00 -> kjc
djm OR pbm -> qhw
nrd AND vdt -> hwm
kjc AND fst -> rvg
y04 OR y02 -> fgs
y01 AND x02 -> pbm
ntg OR kjc -> kwq
psh XOR fgs -> tgd
qhw XOR tgd -> z09
pbm OR djm -> kpj
x03 XOR y03 -> ffh
x00 XOR y04 -> ntg
bfw OR bqk -> z06
nrd XOR fgs -> wpb
frj XOR qhw -> z04
bqk OR frj -> z07
y03 OR x01 -> nrd
hwm AND bqk -> z03
tgd XOR rvg -> z12
tnw OR pbm -> gnj";

// Partial example data, using synthetic generated test case.
// A 45 bit ripple carry adder with the output wires of four pairs of gates swapped.
const GENERATED: &str = "\
x00: 1
x01: 1
x02: 1
x03: 1
x04: 1
x05: 1
x06: 1
x07: 1
x08: 1
x09: 1
x10: 1
x11: 1
x12: 1
x13: 1
x14: 1
x15: 1
x16: 1
x17: 1
x18: 1
x19: 1
x20: 1
x21: 1
x22: 1
x23: 1
x24: 1
x25: 1
x26: 1
x27: 1
x28: 1
x29: 1
x30: 1
x31: 1
x32: 1
x33: 1
x34: 1
x35: 1
x36: 1
x37: 1
x38: 1
x39: 1
x40: 1
x41: 1
x42: 1
x43: 1
x44: 1
y00: 0
y01: 0
y02: 0
y03: 0
y04: 0
y05: 0
y06: 0
y07: 0
y08: 0
y09: 0
y10: 0
y11: 0
y12: 0
y13: 0
y14: 0
y15: 0
y16: 0
y17: 0
y18: 0
y19: 0
y20: 0
y21: 0
y22: 0
y23: 0
y24: 0
y25: 0
y26: 0
y27: 0
y28: 0
y29: 0
y30: 0
y31: 0
y32: 0
y33: 0
y34: 0
y35: 0
y36: 0
y37: 0
y38: 0
y39: 0
y40: 0
y41: 0
y42: 0
y43: 0
y44: 0

x00 XOR y00 -> z00
x00 AND y00 -> c01
x01 XOR y01 -> a01
x01 AND y01 -> b01
a01 XOR c01 -> z01
a01 AND c01 -> d01
b01 OR d01 -> c02
x02 XOR y02 -> a02
x02 AND y02 -> b02
a02 XOR c02 -> z02
a02 AND c02 -> d02
b02 OR d02 -> c03
x03 XOR y03 -> a03
x03 AND y03 -> b03
a03 XOR c03 -> z03
a03 AND c03 -> d03
b03 OR d03 -> c04
x04 XOR y04 -> a04
x04 AND y04 -> b04
a04 XOR c04 -> z04
a04 AND c04 -> d04
b04 OR d04 -> c05
x05 XOR y05 -> a05
x05 AND y05 -> b05
a05 XOR c05 -> c06
a05 AND c05 -> d05
b05 OR d05 -> z05
x06 XOR y06 -> a06
x06 AND y06 -> b06
a06 XOR c06 -> z06
a06 AND c06 -> d06
b06 OR d06 -> c07
x07 XOR y07 -> a07
x07 AND y07 -> b07
a07 XOR c07 -> z07
a07 AND c07 -> d07
b07 OR d07 -> c08
x08 XOR y08 -> a08
x08 AND y08 -> b08
a08 XOR c08 -> z08
a08 AND c08 -> d08
b08 OR d08 -> c09
x09 XOR y09 -> a09
x09 AND y09 -> b09
a09 XOR c09 -> z09
a09 AND c09 -> d09
b09 OR d09 -> c10
x10 XOR y10 -> a10
x10 AND y10 -> b10
a10 XOR c10 -> z10
a10 AND c10 -> d10
b10 OR d10 -> c11
x11 XOR y11 -> a11
x11 AND y11 -> b11
a11 XOR c11 -> z11
a11 AND c11 -> d11
b11 OR d11 -> c12
x12 XOR y12 -> a12
x12 AND y12 -> b12
a12 XOR c12 -> d12
a12 AND c12 -> z12
b12 OR d12 -> c13
x13 XOR y13 -> a13
x13 AND y13 -> b13
a13 XOR c13 -> z13
a13 AND c13 -> d13
b13 OR d13 -> c14
x14 XOR y14 -> a14
x14 AND y14 -> b14
a14 XOR c14 -> z14
a14 AND c14 -> d14
b14 OR d14 -> c15
x15 XOR y15 -> a15
x15 AND y15 -> b15
a15 XOR c15 -> z15
a15 AND c15 -> d15
b15 OR d15 -> c16
x16 XOR y16 -> a16
x16 AND y16 -> b16
a16 XOR c16 -> z16
a16 AND c16 -> d16
b16 OR d16 -> c17
x17 XOR y17 -> a17
x17 AND y17 -> b17
a17 XOR c17 -> z17
a17 AND c17 -> d17
b17 OR d17 -> c18
x18 XOR y18 -> a18
x18 AND y18 -> b18
a18 XOR c18 -> z18
a18 AND c18 -> d18
b18 OR d18 -> c19
x19 XOR y19 -> a19
x19 AND y19 -> b19
a19 XOR c19 -> z19
a19 AND c19 -> d19
b19 OR d19 -> c20
x20 XOR y20 -> a20
x20 AND y20 -> z20
a20 XOR c20 -> b20
a20 AND c20 -> d20
b20 OR d20 -> c21
x21 XOR y21 -> a21
x21 AND y21 -> b21
a21 XOR c21 -> z21
a21 AND c21 -> d21
b21 OR d21 -> c22
x22 XOR y22 -> a22
x22 AND y22 -> b22
a22 XOR c22 -> z22
a22 AND c22 -> d22
b22 OR d22 -> c23
x23 XOR y23 -> a23
x23 AND y23 -> b23
a23 XOR c23 -> z23
a23 AND c23 -> d23
b23 OR d23 -> c24
x24 XOR y24 -> a24
x24 AND y24 -> b24
a24 XOR c24 -> z24
a24 AND c24 -> d24
b24 OR d24 -> c25
x25 XOR y25 -> a25
x25 AND y25 -> b25
a25 XOR c25 -> z25
a25 AND c25 -> d25
b25 OR d25 -> c26
x26 XOR y26 -> a26
x26 AND y26 -> b26
a26 XOR c26 -> z26
a26 AND c26 -> d26
b26 OR d26 -> c27
x27 XOR y27 -> a27
x27 AND y27 -> b27
a27 XOR c27 -> z27
a27 AND c27 -> d27
b27 OR d27 -> c28
x28 XOR y28 -> a28
x28 AND y28 -> b28
a28 XOR c28 -> z28
a28 AND c28 -> d28
b28 OR d28 -> c29
x29 XOR y29 -> a29
x29 AND y29 -> b29
a29 XOR c29 -> z29
a29 AND c29 -> d29
b29 OR d29 -> c30
x30 XOR y30 -> a30
x30 AND y30 -> b30
a30 XOR c30 -> z30
a30 AND c30 -> d30
b30 OR d30 -> c31
x31 XOR y31 -> a31
x31 AND y31 -> b31
a31 XOR c31 -> z31
a31 AND c31 -> d31
b31 OR d31 -> c32
x32 XOR y32 -> a32
x32 AND y32 -> b32
a32 XOR c32 -> z32
a32 AND c32 -> d32
b32 OR d32 -> c33
x33 XOR y33 -> b33
x33 AND y33 -> a33
a33 XOR c33 -> z33
a33 AND c33 -> d33
b33 OR d33 -> c34
x34 XOR y34 -> a34
x34 AND y34 -> b34
a34 XOR c34 -> z34
a34 AND c34 -> d34
b34 OR d34 -> c35
x35 XOR y35 -> a35
x35 AND y35 -> b35
a35 XOR c35 -> z35
a35 AND c35 -> d35
b35 OR d35 -> c36
x36 XOR y36 -> a36
x36 AND y36 -> b36
a36 XOR c36 -> z36
a36 AND c36 -> d36
b36 OR d36 -> c37
x37 XOR y37 -> a37
x37 AND y37 -> b37
a37 XOR c37 -> z37
a37 AND c37 -> d37
b37 OR d37 -> c38
x38 XOR y38 -> a38
x38 AND y38 -> b38
a38 XOR c38 -> z38
a38 AND c38 -> d38
b38 OR d38 -> c39
x39 XOR y39 -> a39
x39 AND y39 -> b39
a39 XOR c39 -> z39
a39 AND c39 -> d39
b39 OR d39 -> c40
x40 XOR y40 -> a40
x40 AND y40 -> b40
a40 XOR c40 -> z40
a40 AND c40 -> d40
b40 OR d40 -> c41
x41 XOR y41 -> a41
x41 AND y41 -> b41
a41 XOR c41 -> z41
a41 AND c41 -> d41
b41 OR d41 -> c42
x42 XOR y42 -> a42
x42 AND y42 -> b42
a42 XOR c42 -> z42
a42 AND c42 -> d42
b42 OR d42 -> c43
x43 XOR y43 -> a43
x43 AND y43 -> b43
a43 XOR c43 -> z43
a43 AND c43 -> d43
b43 OR d43 -> c44
x44 XOR y44 -> a44
x44 AND y44 -> b44
a44 XOR c44 -> z44
a44 AND c44 -> d44
b44 OR d44 -> z45";

#[test]
fn part1_test() {
    assert_eq!(part1(&parse(EXAMPLE)), 2024);
}

#[test]
fn part2_test() {
    assert_eq!(part2(&parse(GENERATED)), "a33,b20,b33,c06,d12,z05,z12,z20");
}
