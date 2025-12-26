use crate::math::Vector3;

pub trait Sensor {
    type Output;
    type Error;

    fn read(&mut self) -> Result<Self::Output, Self::Error>;
    fn calibrate(&mut self) -> Result<(), Self::Error>;
    fn is_ready(&self) -> bool;
}

pub trait GyroSensor:  Sensor {
    fn read_gyro(&mut self) -> Result<Vector3, Self::Error>;
    fn set_scale(&mut self, dps: u16) -> Result<(), Self::Error>;
}

pub trait AccelSensor: Sensor {
    fn read_accel(&mut self) -> Result<Vector3, Self::Error>;
    fn set_range(&mut self, g:  u8) -> Result<(), Self::Error>;
}

pub trait MagSensor: Sensor {
    fn read_mag(&mut self) -> Result<Vector3, Self::Error>;
}