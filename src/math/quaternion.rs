use super::{Fixed, Vector3};
use libm::{atan2f, asinf};

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Quaternion {
    pub w: Fixed,
    pub x:  Fixed,
    pub y: Fixed,
    pub z: Fixed,
}

impl Quaternion {
    pub const fn new(w: Fixed, x: Fixed, y: Fixed, z: Fixed) -> Self {
        Self { w, x, y, z }
    }

    pub const fn identity() -> Self {
        Self {
            w: Fixed::one(),
            x: Fixed::zero(),
            y: Fixed::zero(),
            z: Fixed::zero(),
        }
    }

    pub fn magnitude_squared(self) -> Fixed {
        self.w * self. w + self.x * self. x + self.y * self. y + self.z * self. z
    }

    pub fn magnitude(self) -> Fixed {
        self.magnitude_squared().sqrt()
    }

    pub fn normalize(self) -> Self {
        let mag = self.magnitude();
        if mag.raw() == 0 {
            return Self::identity();
        }
        Self {
            w: self. w / mag,
            x:  self.x / mag,
            y: self.y / mag,
            z: self.z / mag,
        }
    }

    pub fn conjugate(self) -> Self {
        Self {
            w: self.w,
            x: -self.x,
            y: -self. y,
            z: -self.z,
        }
    }

    pub fn multiply(self, other: Self) -> Self {
        Self {
            w: self.w * other.w - self.x * other.x - self.y * other.y - self.z * other.z,
            x: self.w * other.x + self.x * other.w + self.y * other.z - self.z * other.y,
            y: self.w * other.y - self.x * other.z + self.y * other.w + self.z * other.x,
            z: self.w * other.z + self.x * other.y - self.y * other.x + self.z * other.w,
        }
    }

    pub fn rotate_vector(self, v: Vector3) -> Vector3 {
        let qv = Quaternion::new(Fixed::zero(), v.x, v.y, v.z);
        let result = self.multiply(qv).multiply(self.conjugate());
        Vector3::new(result.x, result.y, result.z)
    }

    pub fn to_euler(self) -> Vector3 {
        let two = Fixed::from_int(2);
        
        let sinr_cosp = two * (self.w * self.x + self.y * self.z);
        let cosr_cosp = Fixed::one() - two * (self.x * self.x + self.y * self.y);
        let roll = Fixed::from_float(
            atan2f(sinr_cosp.to_float(), cosr_cosp.to_float())
        );

        let sinp = two * (self.w * self.y - self.z * self.x);
        let pitch = if sinp.abs() >= Fixed::one() {
            Fixed::from_float(core::f32::consts::FRAC_PI_2 * sinp.to_float().signum())
        } else {
            Fixed::from_float(asinf(sinp.to_float()))
        };

        let siny_cosp = two * (self.w * self.z + self.x * self.y);
        let cosy_cosp = Fixed::one() - two * (self.y * self.y + self.z * self.z);
        let yaw = Fixed::from_float(
            atan2f(siny_cosp.to_float(), cosy_cosp.to_float())
        );

        Vector3::new(roll, pitch, yaw)
    }
}