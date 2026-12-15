//! # Lava Flows
//!
//! The input file can be separated into "is" rules (tying a point to a specific location, no
//! further work needed), "from" rules (tying two points to a fixed delta between them, learning
//! where either point is gives a firm location for the other), and "between" rules (tying three
//! points in a line, knowing the location any two of those provides a firm location for the third).
//!
//! Part two cannot be solved by a direct topological walk; however, it has enough information
//! embedded that relationships between groups of points can detect points that have more than one
//! alias, as well as groups of parallel lines where learning the positions of one set of points
//! provides information about the location of a related point in another set. In particular, close
//! analysis of the input files shows that there are multiple instances of pairs of "between"
//! relationships that share two of their three points, meaning that the odd point out must have two
//! names for the same location (sometimes the center point, sometimes one of the two edge points),
//! which we can model as a "from" rule with a delta of 0,0. There are no instances of more than
//! four points common between two "between" rules, and no aliasing between the center of one rule
//! and the edge of another. Additionally, the input file never uses the same x,y delta more than
//! twice, and all instance where four distinct points share the same deltas (possibly by swapping
//! the order of one of the pairs to get the same signs on the delta) also coincide with two edges of
//! two "between" rules. Using this setup can locate parallelograms where the central point must also
//! share the same delta. Modeling these rules allows for a processing stack that is more direct than
//! Gaussian elimination.
//!
//! The approach taken here is to parse all rules and map incoming strings into a small integer.
use std::iter::repeat_with;
use std::mem::{swap, take};

use crate::util::hash::*;
use crate::util::parse::*;

const SHOVEL: u32 = 0;
const X: u32 = 1;

const INITIAL_CAP: usize = 1024;

type Input = (String, String);

#[derive(Clone, Copy, Debug)]
enum Rule {
    /// For input lines "`center` is between `left` and `right`":
    /// - `left, right` known => `center = ((lx + rx) / 2, (ly + ry) / 2)`
    /// - `center, left` known => `right = (2 * cx - lx, 2 * cy - ly)`
    /// - `center, right` known => `left = (2 * cx - rx, 2 * cy - ry)`
    Trio { center: u32, left: u32, right: u32, done: bool },
    /// For input lines "`to` is dx,dy from `from`", canonicalized so `dx >= 0`:
    /// - `to` known => `from = (tx - dx, ty - dy)`
    /// - `from` known => `to = (fx + dx, fy + dy)`
    /// - `(dx,dy)` of `(0, 0)` represents an alias between two points with equal coordinates.
    Pair { from: u32, to: u32, dx: i32, dy: i32, done: bool },
}

#[derive(Clone, Copy, Debug)]
struct Line {
    center: u32,
    left: u32,
    right: u32,
}

impl Line {
    fn has_unordered_edges(self, a: u32, b: u32) -> bool {
        (self.left == a && self.right == b) || (self.left == b && self.right == a)
    }
}

struct GraphState {
    pos: Vec<Option<(i32, i32)>>,
    stack: Vec<u32>,
    rules: Vec<Rule>,
    watchers: Vec<Vec<u32>>,

    // All recorded `between` lines (`center` between `left` and `right`).
    lines: Vec<Line>,

    // All recorded and generated `from` lines, grouped by canonical `(dx, dy)`.
    pairs: FastMap<(i32, i32), Vec<(u32, u32)>>,
}

impl GraphState {
    fn new() -> Self {
        Self {
            pos: vec![None; INITIAL_CAP],
            stack: Vec::with_capacity(INITIAL_CAP),
            rules: Vec::with_capacity(INITIAL_CAP * 2),
            watchers: repeat_with(|| Vec::with_capacity(4)).take(INITIAL_CAP).collect(),
            lines: Vec::with_capacity(INITIAL_CAP / 2),
            pairs: FastMap::with_capacity(INITIAL_CAP / 2),
        }
    }

    fn assign_pos(&mut self, id: u32, p: (i32, i32)) {
        let idx = id as usize;
        if self.pos[idx].is_none() {
            self.pos[idx] = Some(p);
            self.stack.push(id);
        }
    }

    fn watch_all(&mut self, rule_idx: u32, ids: &[u32]) {
        for &id in ids {
            self.watchers[id as usize].push(rule_idx);
        }
    }

    fn push_rule(&mut self, rule: Rule) {
        let idx = self.rules.len() as u32;
        match rule {
            Rule::Trio { center, left, right, .. } => {
                self.watch_all(idx, &[center, left, right]);
            }
            Rule::Pair { from, to, .. } => {
                self.watch_all(idx, &[from, to]);
            }
        }
        self.rules.push(rule);
    }

    fn find_center_for_edges(&self, a: u32, b: u32) -> Option<u32> {
        self.lines.iter().find(|line| line.has_unordered_edges(a, b)).map(|line| line.center)
    }

    fn add_line(&mut self, center: u32, left: u32, right: u32) {
        self.push_rule(Rule::Trio { center, left, right, done: false });

        // If a new line shares two of its three points with an existing line,
        // the two remaining non-shared points are aliases (`dx = 0, dy = 0`).
        let new_pts = [center, left, right];
        for &existing in &self.lines {
            let old_pts = [existing.center, existing.left, existing.right];
            let shared_count = new_pts.iter().filter(|p| old_pts.contains(p)).count();
            if shared_count == 2 {
                let new_only = new_pts.into_iter().find(|p| !old_pts.contains(p));
                let old_only = old_pts.into_iter().find(|p| !new_pts.contains(p));
                if let (Some(u), Some(v)) = (new_only, old_only) {
                    self.push_rule(Rule::Pair { from: u, to: v, dx: 0, dy: 0, done: false });
                }
                return;
            }
        }

        self.lines.push(Line { center, left, right });
    }

    fn add_pair(&mut self, mut a: u32, mut b: u32, mut dx: i32, mut dy: i32) {
        if dx < 0 {
            swap(&mut a, &mut b);
            dx = -dx;
            dy = -dy;
        }

        // From `"y is dx dy from x"` (`a = y`, `b = x`), `a = b + (dx, dy)`.
        self.push_rule(Rule::Pair { from: b, to: a, dx, dy, done: false });

        let group = self.pairs.entry((dx, dy)).or_default();
        let seen_endpoint = group.iter().any(|&(p, q)| p == a || q == a || p == b || q == b);
        if !seen_endpoint {
            group.push((a, b));
        }
    }

    fn derive_shared_pairs(&mut self) {
        let mut derived = Vec::new();

        for (&(dx, dy), pairs) in &self.pairs {
            if pairs.len() < 2 {
                continue;
            }
            for i in 0..pairs.len() {
                for j in (i + 1)..pairs.len() {
                    let (a, b) = pairs[i];
                    let (c, d) = pairs[j];

                    if a == c || a == d || b == c || b == d {
                        continue;
                    }

                    if let (Some(u), Some(v)) =
                        (self.find_center_for_edges(a, c), self.find_center_for_edges(b, d))
                    {
                        derived.push(Rule::Pair { from: v, to: u, dx, dy, done: false });
                    }
                }
            }
        }

        for rule in derived {
            self.push_rule(rule);
        }
    }

    fn eval_rule(&mut self, idx: u32) {
        let idx = idx as usize;
        let mut newly_known: Option<(u32, (i32, i32))> = None;
        let mut mark_done = false;

        match self.rules[idx] {
            Rule::Trio { done: true, .. } | Rule::Pair { done: true, .. } => return,

            Rule::Trio { center, left, right, done: false } => {
                match (self.pos[center as usize], self.pos[left as usize], self.pos[right as usize])
                {
                    (None, Some((lx, ly)), Some((rx, ry))) => {
                        newly_known =
                            Some((center, (i32::midpoint(lx, rx), i32::midpoint(ly, ry))));
                        mark_done = true;
                    }
                    (Some((cx, cy)), Some((lx, ly)), None) => {
                        newly_known = Some((right, (2 * cx - lx, 2 * cy - ly)));
                        mark_done = true;
                    }
                    (Some((cx, cy)), None, Some((rx, ry))) => {
                        newly_known = Some((left, (2 * cx - rx, 2 * cy - ry)));
                        mark_done = true;
                    }
                    (Some(_), Some(_), Some(_)) => {
                        mark_done = true;
                    }
                    _ => {}
                }
                if mark_done {
                    self.rules[idx] = Rule::Trio { center, left, right, done: true };
                }
            }

            Rule::Pair { from, to, dx, dy, done: false } => {
                match (self.pos[from as usize], self.pos[to as usize]) {
                    (Some((fx, fy)), None) => {
                        newly_known = Some((to, (fx + dx, fy + dy)));
                        mark_done = true;
                    }
                    (None, Some((tx, ty))) => {
                        newly_known = Some((from, (tx - dx, ty - dy)));
                        mark_done = true;
                    }
                    (Some(_), Some(_)) => {
                        mark_done = true;
                    }
                    (None, None) => {}
                }
                if mark_done {
                    self.rules[idx] = Rule::Pair { from, to, dx, dy, done: true };
                }
            }
        }

        if let Some((id, p)) = newly_known {
            self.assign_pos(id, p);
        }
    }

    fn propagate(&mut self) {
        while let Some(id) = self.stack.pop() {
            let watched = take(&mut self.watchers[id as usize]);
            for &rule_idx in &watched {
                self.eval_rule(rule_idx);
            }
            self.watchers[id as usize] = watched;
        }
    }

    fn fmt_pos(&self, id: u32) -> String {
        match self.pos.get(id as usize).and_then(|p| *p) {
            Some((x, y)) => format!("{x},{y}"),
            None => "no answer found".to_owned(),
        }
    }
}

pub fn parse(input: &str) -> Input {
    let mut indices = FastMap::with_capacity(INITIAL_CAP);
    indices.extend([("SHOVEL", SHOVEL), ("X", X)]);

    let mut index = |id| {
        let size = indices.len() as u32;
        *indices.entry(id).or_insert(size)
    };

    let mut state = GraphState::new();
    let mut tokens = Vec::with_capacity(8);

    for line in input.lines() {
        tokens.clear();
        tokens.extend(line.split([' ', ',']));

        match tokens.as_slice() {
            [x, "is", "at", t, u] => {
                state.assign_pos(index(x), (t.signed(), u.signed()));
            }
            [y, "is", t, u, "from", x] => {
                state.add_pair(index(y), index(x), t.signed(), u.signed());
            }
            [z, "is", "between", x, "and", y] => {
                state.add_line(index(z), index(x), index(y));
            }
            _ => unreachable!(),
        }
    }

    state.derive_shared_pairs();
    state.propagate();

    (state.fmt_pos(SHOVEL), state.fmt_pos(X))
}

pub fn part1(input: &Input) -> &str {
    &input.0
}

pub fn part2(input: &Input) -> &str {
    &input.1
}
