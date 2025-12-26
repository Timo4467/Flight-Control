use super::Fixed;
use core::ops::{Add, Sub, Mul};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector3 {
    pub x: Fixed,
    pub y: Fixed,
    pub z: Fixed,
}

impl Vector3 {
    pub const fn new(x: Fixed, y: Fixed, z: Fixed) -> Self {
        Self { x, y, z }
    }

    pub const fn zero() -> Self {
        Self {
            x: Fixed::zero(),
            y: Fixed::zero(),
            z: Fixed::zero(),
        }
    }

    pub fn magnitude_squared(self) -> Fixed {
        self.x * self.x + self.y * self.y + self.z * self.z
    }

    pub fn magnitude(self) -> Fixed {
        self.magnitude_squared().sqrt()
    }

    pub fn normalize(self) -> Self {
        let mag = self. magnitude();
        if mag. raw() == 0 {
            return Self::zero();
        }
        Self {
            x: self.x / mag,
            y: self.y / mag,
            z: self.z / mag,
        }
    }

    pub fn dot(self, other: Self) -> Fixed {
        self.x * other.x + self.y * other.y + self.z * other.z
    }

    pub fn cross(self, other: Self) -> Self {
        Self {
            x: self.y * other.z - self.z * other.y,
            y: self.z * other.x - self.x * other.z,
            z: self.x * other.y - self.y * other.x,
        }
    }
}

impl Add for Vector3 {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self {
            x: self.x + rhs.x,
            y: self.y + rhs.y,
            z: self.z + rhs. z,
        }
    }
}

impl Sub for Vector3 {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self {
            x:  self.x - rhs.x,
            y: self.y - rhs.y,
            z: self.z - rhs.z,
        }
    }
}

impl Mul<Fixed> for Vector3 {
    type Output = Self;

    fn mul(self, scalar: Fixed) -> Self {
        Self {
            x: self. x * scalar,
            y:  self.y * scalar,
            z: self.z * scalar,
        }
    }
}