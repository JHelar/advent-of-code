#![allow(dead_code)]
use std::fmt::Display;

pub const UP: Vector2 = Vector2(0, -1);
pub const RIGHT: Vector2 = Vector2(1, 0);
pub const DOWN: Vector2 = Vector2(0, 1);
pub const LEFT: Vector2 = Vector2(-1, 0);
pub const ZERO: Vector2 = Vector2(0, 0);
pub const DIRECTIONS: [Vector2; 4] = [UP, DOWN, LEFT, RIGHT];

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct Vector2(pub isize, pub isize);
impl Vector2 {
    pub fn zero() -> Self {
        Self(0, 0)
    }

    pub fn new(x: usize, y: usize) -> Self {
        Self(x as isize, y as isize)
    }

    pub fn add(&self, other: &Vector2) -> Self {
        Self(self.0 + other.0, self.1 + other.1)
    }

    pub fn sub(&self, other: &Vector2) -> Self {
        Self(self.0 - other.0, self.1 - other.1)
    }

    pub fn add_scalar(&self, scalar: isize) -> Self {
        Self(self.0 + scalar, self.1 + scalar)
    }

    pub fn mul(&self, other: &Vector2) -> Self {
        Self(self.0 * other.0, self.1 * other.1)
    }

    pub fn dot(&self, other: &Self) -> isize {
        self.0 * other.0 + self.1 * other.1
    }

    pub fn determinant(&self, other: &Self) -> isize {
        self.0 * other.1 - self.1 * other.0
    }

    pub fn mul_scalar(&self, scalar: isize) -> Self {
        Self(self.0 * scalar, self.1 * scalar)
    }

    pub fn div_scalar(&self, scalar: isize) -> Self {
        Self(self.0 / scalar, self.1 / scalar)
    }

    pub fn magnitude_sqr(&self) -> isize {
        (self.0 * self.0) + (self.1 * self.1)
    }

    pub fn distance_manhattan(&self, other: &Vector2) -> isize {
        (self.0 - other.0).abs() + (self.1 - other.1).abs()
    }

    pub fn distance_chebyshev(&self, other: &Self) -> isize {
        (other.0 - self.0).max(other.1 - self.1)
    }

    pub fn rot_right_90(&self) -> Self {
        Self(self.1 * -1, self.0)
    }

    pub fn rot_left_90(&self) -> Self {
        Self(self.1, self.0 * -1)
    }

    pub fn rot_180(&self) -> Self {
        self.rot_right_90().rot_right_90()
    }

    pub fn gcd(&self) -> isize {
        let mut a = self.0.abs();
        let mut b = self.1.abs();

        if a == 0 {
            return b;
        }

        while b != 0 {
            let remainder = a % b;
            a = b;
            b = remainder;
        }

        b
    }

    pub fn direction(&self, other: &Self) -> Self {
        Self(other.0 - self.0, other.1 - self.1)
    }

    pub fn normalize(&self) -> Option<Self> {
        let g = self.gcd();
        if g == 0 {
            return None
        } else {
            Some(self.div_scalar(g))
        }
    }
}

impl Display for Vector2 {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "({},{})", self.0, self.1)
    }
}
