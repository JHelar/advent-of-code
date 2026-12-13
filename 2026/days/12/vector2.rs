use std::{
    fmt::{Debug, Display},
    hash::Hash,
    ops::{Add, Div, Mul, Rem, Sub},
    str::FromStr,
};

pub trait Numerical:
    Add<Output = Self>
    + Sub<Output = Self>
    + Mul<Output = Self>
    + Div<Output = Self>
    + Rem<Output = Self>
    + Clone
    + Copy
    + Ord
    + Display
    + Debug
    + Hash
    + FromStr
{
    fn absolute(&self) -> Self;
    fn negate(&self) -> Self;
    fn is_zero(&self) -> bool;
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct Vector2<T>(pub T, pub T)
where
    T: Numerical;

impl<T> Vector2<T>
where
    T: Numerical,
{
    pub const fn new(x: T, y: T) -> Self {
        Self(x, y)
    }

    pub fn add_scalar(&self, scalar: T) -> Self {
        Self(self.0 + scalar, self.1 + scalar)
    }

    pub fn mul_scalar(&self, scalar: T) -> Self {
        Self(self.0 * scalar, self.1 * scalar)
    }

    pub fn div_scalar(&self, scalar: T) -> Self {
        Self(self.0 / scalar, self.1 / scalar)
    }

    pub fn dot(&self, other: &Self) -> T {
        self.0 * other.0 + self.1 * other.1
    }

    pub fn cross(&self, other: &Self) -> T {
        self.0 * other.1 - self.1 * other.0
    }

    pub fn magnitude_pow(&self) -> T {
        (self.0 * self.0) + (self.1 * self.1)
    }

    pub fn distance_manhattan(&self, other: &Self) -> T {
        (self.0 - other.0).absolute() + (self.1 - other.1).absolute()
    }

    pub fn distance_chebyshev(&self, other: &Self) -> T {
        (other.0 - self.0).max(other.1 - self.1)
    }

    pub fn rot_right_90(&self) -> Self {
        Self(self.1.negate(), self.0)
    }

    pub fn rot_left_90(&self) -> Self {
        Self(self.1, self.0.negate())
    }

    pub fn rot_180(&self) -> Self {
        self.rot_right_90().rot_right_90()
    }

    pub fn direction(&self, other: &Self) -> Self {
        Self(other.0 - self.0, other.1 - self.1)
    }

    pub fn gcd(&self) -> T {
        let mut a = self.0.absolute();
        let mut b = self.1.absolute();

        if a.is_zero() {
            return b;
        }

        while !b.is_zero() {
            let remainder = a % b;
            a = b;
            b = remainder;
        }

        b
    }

    pub fn normalize(&self) -> Option<Self> {
        let g = self.gcd();
        if g.is_zero() {
            return None;
        } else {
            Some(self.div_scalar(g))
        }
    }
}

impl<T> Add for Vector2<T>
where
    T: Numerical,
{
    type Output = Vector2<T>;

    fn add(self, rhs: Self) -> Self::Output {
        Self(self.0 + rhs.0, self.1 + rhs.1)
    }
}

impl<T> Sub for Vector2<T>
where
    T: Numerical,
{
    type Output = Vector2<T>;

    fn sub(self, rhs: Self) -> Self::Output {
        Self(self.0 - rhs.0, self.1 + rhs.1)
    }
}

impl<T> Div for Vector2<T>
where
    T: Numerical,
{
    type Output = Vector2<T>;

    fn div(self, rhs: Self) -> Self::Output {
        Self(self.0 / rhs.0, self.1 / rhs.1)
    }
}

impl<T> Div<T> for Vector2<T>
where
    T: Numerical,
{
    type Output = Vector2<T>;

    fn div(self, rhs: T) -> Self::Output {
        self.div_scalar(rhs)
    }
}

impl<T> Mul for Vector2<T>
where
    T: Numerical,
{
    type Output = Vector2<T>;

    fn mul(self, rhs: Self) -> Self::Output {
        Self(self.0 * rhs.0, self.1 * rhs.1)
    }
}

impl<T> Mul<T> for Vector2<T>
where
    T: Numerical,
{
    type Output = Vector2<T>;

    fn mul(self, rhs: T) -> Self::Output {
        self.mul_scalar(rhs)
    }
}

impl<T> Into<Vector2<T>> for (T, T)
where
    T: Numerical,
{
    fn into(self) -> Vector2<T> {
        Vector2(self.0, self.1)
    }
}

impl<T> Display for Vector2<T>
where
    T: Numerical,
{
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{},{}", self.0, self.1)
    }
}

impl Numerical for isize {
    fn absolute(&self) -> Self {
        self.abs()
    }

    fn negate(&self) -> Self {
        *self * -1
    }

    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl Numerical for usize {
    fn absolute(&self) -> Self {
        *self
    }

    fn negate(&self) -> Self {
        *self
    }

    fn is_zero(&self) -> bool {
        *self == 0
    }
}

impl TryInto<Vector2<usize>> for Vector2<isize> {
    type Error = ();

    fn try_into(self) -> Result<Vector2<usize>, Self::Error> {
        if self.0 < 0 || self.1 < 0 {
            Err(())
        } else {
            Ok(Vector2(self.0 as usize, self.1 as usize))
        }
    }
}