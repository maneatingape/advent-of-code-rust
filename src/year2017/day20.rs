//! # Particle Swarm
//!
//! ## Part One
//!
//! The particle that remains closest to the origin as time goes to infinity has the lowest
//! acceleration, measured via its Manhattan value. If more than one particle shares the same
//! lowest acceleration then ties are broken by velocity then by position.
//!
//! ## Part Two
//!
//! The input is constructed so that all collisions happen within 40 ticks so a simple brute force
//! solution is much faster than more elegant alternatives, for example solving the quadratic
//! equation describing each particle's position.
use std::ops::AddAssign;

use crate::util::hash::*;
use crate::util::iter::*;
use crate::util::parse::*;

#[derive(Clone, Copy, Eq, Hash, PartialEq)]
struct Vector {
    x: i32,
    y: i32,
    z: i32,
}

impl Vector {
    #[inline]
    fn new([x, y, z]: [i32; 3]) -> Self {
        Self { x, y, z }
    }

    #[inline]
    fn manhattan(self) -> i32 {
        self.x.abs() + self.y.abs() + self.z.abs()
    }
}

impl AddAssign for Vector {
    #[inline]
    fn add_assign(&mut self, rhs: Self) {
        self.x += rhs.x;
        self.y += rhs.y;
        self.z += rhs.z;
    }
}

#[derive(Clone, Copy)]
pub struct Particle {
    id: usize,
    position: Vector,
    velocity: Vector,
    acceleration: Vector,
}

impl Particle {
    #[inline]
    fn tick(&mut self) {
        self.velocity += self.acceleration;
        self.position += self.velocity;
    }

    // Perform a tick on the particle, and return true if it is aligned.
    #[inline]
    fn align(&mut self) -> bool {
        let oldp = self.position.manhattan();
        let oldv = self.velocity.manhattan();
        self.tick();
        oldp <= self.position.manhattan() && oldv <= self.velocity.manhattan()
    }
}

pub fn parse(input: &str) -> Vec<Particle> {
    input
        .iter_signed()
        .chunk::<3>()
        .map(Vector::new)
        .chunk::<3>()
        .enumerate()
        .map(|(id, [position, velocity, acceleration])| Particle {
            id,
            position,
            velocity,
            acceleration,
        })
        .collect()
}

pub fn part1(input: &[Particle]) -> usize {
    // Find particles with the lowest acceleration.
    let min = input.iter().map(|p| p.acceleration.manhattan()).min().unwrap();
    let mut candidates: Vec<_> =
        input.iter().copied().filter(|p| p.acceleration.manhattan() == min).collect();

    // Ensure all acceleration, velocity and position vectors are "aligned", that is, the
    // particles are moving away from the origin.
    while !candidates.iter_mut().fold(true, |acc, particle| acc & particle.align()) {}

    // Tie break by velocity then by position.
    candidates.iter().min_by_key(|p| (p.velocity.manhattan(), p.position.manhattan())).unwrap().id
}

pub fn part2(input: &[Particle]) -> usize {
    let mut particles = input.to_vec();
    let mut collisions = FastMap::with_capacity(input.len());
    let mut alive = vec![true; input.len()];

    for _ in 1..40 {
        for (i, particle) in particles.iter_mut().enumerate() {
            // Only consider particles that haven't collided in a previous tick.
            // Multiple particles can collide in the same tick.
            if alive[i] {
                particle.tick();

                if let Some(j) = collisions.insert(particle.position, i) {
                    alive[i] = false;
                    alive[j] = false;
                }
            }
        }

        collisions.clear();
    }

    alive.iter().filter(|&&a| a).count()
}
