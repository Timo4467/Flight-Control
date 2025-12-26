use core::ops::{Add, Sub, Mul, Div, Neg};

const FRACTIONAL_BITS: i32 = 16;
const SCALE: i32 = 1 << FRACTIONAL_BITS;

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub struct Fixed(i32);

impl Fixed {
    pub const fn from_raw(raw: i32) -> Self {
        Self(raw)
    }

    pub const fn from_int(val: i32) -> Self {
        Self(val. saturating_mul(SCALE))
    }

    pub fn from_float(val: f32) -> Self {
        Self((val * SCALE as f32) as i32)
    }

    pub fn to_float(self) -> f32 {
        self.0 as f32 / SCALE as f32
    }

    pub const fn raw(self) -> i32 {
        self.0
    }

    pub fn abs(self) -> Self {
        Self(self.0.abs())
    }

    pub fn sqrt(self) -> Self {
        if self.0 <= 0 {
            return Self(0);
        }

        let mut x = self.0 as i64;
        let mut result = x;
        let mut prev;

        for _ in 0..10 {
            prev = result;
            result = (result + (x << FRACTIONAL_BITS) / result) >> 1;
            if (result - prev).abs() <= 1 {
                break;
            }
        }

        Self(result as i32)
    }

    pub const fn zero() -> Self {
        Self(0)
    }

    pub const fn one() -> Self {
        Self(SCALE)
    }
}

impl Add for Fixed {
    type Output = Self;

    fn add(self, rhs: Self) -> Self {
        Self(self.0.saturating_add(rhs. 0))
    }
}

impl Sub for Fixed {
    type Output = Self;

    fn sub(self, rhs: Self) -> Self {
        Self(self.0.saturating_sub(rhs.0))
    }
}

impl Mul for Fixed {
    type Output = Self;

    fn mul(self, rhs: Self) -> Self {
        let a = self.0 as i64;
        let b = rhs.0 as i64;
        let result = (a * b) >> FRACTIONAL_BITS;
        Self(result. clamp(i32::MIN as i64, i32::MAX as i64) as i32)
    }
}

impl Div for Fixed {
    type Output = Self;

    fn div(self, rhs: Self) -> Self {
        if rhs.0 == 0 {
            return if self.0 >= 0 {
                Self(i32::MAX)
            } else {
                Self(i32:: MIN)
            };
        }
        let a = self.0 as i64;
        let b = rhs.0 as i64;
        let result = (a << FRACTIONAL_BITS) / b;
        Self(result. clamp(i32::MIN as i64, i32::MAX as i64) as i32)
    }
}

impl Neg for Fixed {
    type Output = Self;

    fn neg(self) -> Self {
        Self(self.0.saturating_neg())
    }
}