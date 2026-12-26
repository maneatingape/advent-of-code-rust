//! # Peaceful Parlor
//!
//! ## Part One
//!
//! Two rules are enough to partially repair the board. Firstly, if a trace is blocked on any
//! two sides, then it must link to the other two open sides, for example:
//!
//! ```none
//! .#.    .#.    .L.    .L.    ...    ...
//! #?. => #F.    .?. => .-.    .J? => .J|
//! ...    ...    .F.    .F.    ...    ...
//! ```
//!
//! Secondly, if an unknown trace has two known traces pointing towards it, then it must link those
//! two traces together, for example:
//!
//! ```none
//! .F.    .F.    .F.    .F.    .?-    .F-
//! .?. => .|.    F?. => FJ.    .|. => .|.
//! .|.    .|.    ...    ...    ...    ...
//! ```
//!
//! As traces become known, they in turn can force their neighbors to become known, so we sweep
//! the board in multiple passes until no more changes are possible.
//!
//! ## Part Two
//!
//! We know that the traces form a single connected circuit, so we add a third rule that the two
//! ends of a partial trace cannot "short circuit" and connect to each other, for example:
//!
//! ```none
//!         (not allowed)   (one allowed possibility)
//! ....        ....        ....
//! F...   =>   F7..   =>   F-..
//! L...        LJ..        L-..
//! ....        ....        ....
//! ```
//!
//! This reduces the number of possible connections by one, allowing some traces to become known.
//! This in turn causes a chain reaction, either forcing other traces to become known or joining
//! two traces into a single trace that may also have its ends adjacent to each other, further
//! narrowing the possibilities. We alternate applying the three rules until all traces are solved,
//! for example:
//!
//! ```none
//!           Rule 3    Rules 1 and 2
//! F-7#F7    F-7#F7    F-7#F7    F-7#F7
//! L.....    L7..J|    L7|FJ|    L7|FJ|
//! F..JF.    F..JF.    FJ.JFJ    FJLJFJ
//! L..7..    L..7..    L7.7.7    L7F7L7
//! F.....    FJ...|    FJ...|    FJ|L7|
//! L-J#LJ    L-J#LJ    L-J#LJ    L-J#LJ
//! ```
use std::array::from_fn;

use crate::util::grid::*;
use crate::util::point::*;

/// Encode each direction as a single bit. Opposite directions are 4 bits apart, so that rotating
/// left or right by 4 bits swaps each direction with its opposite.
const U: u8 = 0x10; // Up
const D: u8 = 0x01; // Down
const L: u8 = 0x20; // Left
const R: u8 = 0x02; // Right

/// Combine two directions to make each shape.
const UD: u8 = U | D; // |
const LR: u8 = L | R; // -
const DR: u8 = D | R; // F
const DL: u8 = D | L; // 7
const UR: u8 = U | R; // L
const UL: u8 = U | L; // J

/// Convenience type aliases to simplify function signatures.
type Board = Grid<u8>;
type Seen = Grid<bool>;
type Links = Grid<Point>;
type Todo = Vec<Point>;

/// Apply rules 1 and 2 to the board until no more changes are possible.
pub fn parse(input: &str) -> Board {
    let mut board = parse_board(input);
    let mut next = board.same_size_with(0);

    while sweep(&board, &mut next) {
        (board, next) = (next, board);
    }

    board
}

pub fn part1(input: &Board) -> i64 {
    print_time(input)
}

pub fn part2(input: &Board) -> i64 {
    // Start with the partially repaired board.
    let mut board = input.clone();
    let mut todo = Vec::new();
    let mut seen = board.same_size_with(false);
    // Links the open ends of each trace, pointing to the *other* end of the trace.
    // Traces start out at length one, linking only to themselves.
    let mut links =
        Grid { width: board.width, height: board.height, bytes: board.points().collect() };

    // Join traces together by following the path in both directions until we hit an unknown trace.
    for point in board.points() {
        if fixed(input[point]) && !seen[point] {
            let [a, b] = directions(input[point])
                .map(|direction| follow_trace(input, &mut seen, point, direction));
            extend_trace(&mut board, &mut links, &mut todo, a, b);
        }
    }

    // Process unknown points until everything is solved.
    while let Some(point) = todo.pop() {
        // Skip points that we've solved already.
        if seen[point] {
            continue;
        }

        // Try to narrow this trace.
        let neighbors = ORTHOGONAL.map(|o| point + o);
        if broken(board[point]) {
            board[point] = narrow(board[point], neighbors.map(|next| board[next]));
        }
        if broken(board[point]) {
            continue;
        }

        // Mark ourselves as done, then push unknown neighbors to the queue as they may now be
        // solvable with the new information from this trace.
        seen[point] = true;
        todo.extend(neighbors.into_iter().filter(|&next| broken(board[next])));

        // Either extend the ends of a known trace by one, or join two previously unconnected traces
        // together. If the ends are also one apart, then apply rule 3 and enqueue those traces.
        let [first, second] = directions(board[point]).map(|direction| point + direction);
        if !(seen[first] && seen[second]) {
            let [a, b] = [first, second].map(|next| links[if seen[next] { point } else { next }]);
            extend_trace(&mut board, &mut links, &mut todo, a, b);
        }
    }

    print_time(&board)
}

/// Processing every point may seem inefficient, but the code is structured so that the compiler
/// auto-vectorizes it using SIMD instructions, making it 4 times as fast as the scalar version.
/// The non-short-circuiting `|` is deliberate, as `||` can prevent vectorization.
#[expect(clippy::needless_bitwise_bool)]
fn sweep(board: &Board, next: &mut Board) -> bool {
    // Each window spans from the row above to the row below.
    let stride = board.width as usize;
    let windows = board.bytes[1..].windows(2 * stride + 1);

    // Zip traces together with their neighbors.
    next.bytes[stride + 1..].iter_mut().zip(windows).fold(false, |changed, (trace, w)| {
        let center = w[stride];
        *trace = narrow(center, [w[0], w[2 * stride], w[stride - 1], w[stride + 1]]);
        changed | (*trace != center)
    })
}

/// Apply rules 1 and 2.
fn narrow(trace: u8, neighbors: [u8; 4]) -> u8 {
    let (can, must) =
        [U, D, L, R].into_iter().zip(neighbors).fold((0, 0), |(can, must), (bit, neighbor)| {
            // Rotating by 4 bits reverses the direction, e.g. up becomes down.
            let link = neighbor.rotate_left(4) & bit;
            (can | link, if fixed(neighbor) { must | link } else { must })
        });
    if fixed(must) { must } else { trace & can }
}

/// Follow a trace as far as possible, returning the point of the *open* trace at the end.
/// For example, going from left to right, this function returns the point marked with an asterisk:
///
/// ```none
/// -7.. => >v..
/// .L-.    .>>*
/// ```
fn follow_trace(board: &Board, seen: &mut Seen, mut point: Point, mut direction: Point) -> Point {
    loop {
        seen[point] = true;
        point += direction;
        direction = match board[point] {
            UD | LR => direction,
            DL | UR => Point::new(direction.y, direction.x),
            DR | UL => Point::new(-direction.y, -direction.x),
            _ => break point,
        };
    }
}

/// Update the ends of a trace to point towards each other. If the ends are adjacent, then
/// possibly narrow the unknown traces and queue them for processing.
fn extend_trace(board: &mut Board, links: &mut Links, todo: &mut Todo, a: Point, b: Point) {
    // Link open ends to each other.
    links[a] = b;
    links[b] = a;

    let bit = match b - a {
        UP => U,
        DOWN => D,
        LEFT => L,
        RIGHT => R,
        _ => return, // Ends more than one apart don't give any new information.
    };

    // Adjacent open ends can't link to each other, as that would "short circuit" the trace into
    // a loop.
    if broken(board[a]) && broken(board[b]) {
        for (point, bit) in [(a, bit), (b, bit.rotate_left(4))] {
            board[point] &= !bit;
            if fixed(board[point]) {
                todo.push(point);
            }
        }
    }
}

/// Each direction uses 1 bit, so known traces will always have 2 bits set.
fn fixed(trace: u8) -> bool {
    trace.count_ones() == 2
}

/// Each direction uses 1 bit, so broken traces will have either 3 or 4 bits set.
fn broken(trace: u8) -> bool {
    trace.count_ones() > 2
}

/// Return the two directions that the ends of a trace point towards.
fn directions(trace: u8) -> [Point; 2] {
    match trace {
        UD => [UP, DOWN],
        LR => [LEFT, RIGHT],
        DR => [DOWN, RIGHT],
        DL => [DOWN, LEFT],
        UR => [UP, RIGHT],
        UL => [UP, LEFT],
        _ => unreachable!(),
    }
}

/// Precompute a small 256-entry lookup table that is much faster than matching every one of the
/// roughly 20,000 bytes in the full grid.
fn parse_board(input: &str) -> Board {
    let lut: [u8; 256] = from_fn(|trace| match trace as u8 {
        b'.' => U | D | L | R,
        b'|' => UD,
        b'-' => LR,
        b'F' => DR,
        b'7' => DL,
        b'L' => UR,
        b'J' => UL,
        _ => 0,
    });

    let mut board = Grid::parse_with_border(input);
    board.bytes.iter_mut().for_each(|b| *b = lut[*b as usize]);
    board
}

/// Reuse the lookup table approach to speed up the score calculation.
fn print_time(board: &Board) -> i64 {
    let lut: [i64; 256] = from_fn(|trace| match trace as u8 {
        UD => 2,
        LR => 3,
        DR => 5,
        DL => 7,
        UR => 11,
        UL => 13,
        _ => 0,
    });

    board
        .points()
        .map(|point| lut[board[point] as usize] * i64::from(1000 * (point.x - 1) + point.y))
        .sum()
}
