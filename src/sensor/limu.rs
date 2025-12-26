use crate::math::Vector3;

#[derive(Debug, Clone, Copy)]
pub struct GyroData {
    pub angular_velocity:  Vector3,
    pub timestamp_us: u64,
}

impl GyroData {
    pub fn new(angular_velocity: Vector3, timestamp_us: u64) -> Self {
        Self {
            angular_velocity,
            timestamp_us,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct AccelData {
    pub acceleration: Vector3,
    pub timestamp_us: u64,
}

impl AccelData {
    pub fn new(acceleration: Vector3, timestamp_us: u64) -> Self {
        Self {
            acceleration,
            timestamp_us,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct MagData {
    pub magnetic_field:  Vector3,
    pub timestamp_us: u64,
}

impl MagData {
    pub fn new(magnetic_field: Vector3, timestamp_us: u64) -> Self {
        Self {
            magnetic_field,
            timestamp_us,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ImuData {
    pub gyro: GyroData,
    pub accel: AccelData,
    pub mag: Option<MagData>,
}

impl ImuData {
    pub fn new(gyro: GyroData, accel: AccelData) -> Self {
        Self {
            gyro,
            accel,
            mag: None,
        }
    }

    pub fn with_mag(mut self, mag: MagData) -> Self {
        self.mag = Some(mag);
        self
    }
}