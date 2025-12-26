use crate::math::{Vector3, Quaternion, Fixed};

#[derive(Debug, Clone, Copy)]
pub struct AttitudeState {
    pub orientation: Quaternion,
    pub angular_velocity: Vector3,
    pub euler_angles: Vector3,
}

impl AttitudeState {
    pub fn new() -> Self {
        Self {
            orientation: Quaternion::identity(),
            angular_velocity: Vector3::zero(),
            euler_angles: Vector3::zero(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FlightState {
    pub attitude: AttitudeState,
    pub armed: bool,
    pub timestamp_us: u64,
}

impl FlightState {
    pub fn new() -> Self {
        Self {
            attitude: AttitudeState::new(),
            armed: false,
            timestamp_us: 0,
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub struct ControlInput {
    pub throttle: Fixed,
    pub roll: Fixed,
    pub pitch:  Fixed,
    pub yaw:  Fixed,
}

impl ControlInput {
    pub const fn new() -> Self {
        Self {
            throttle: Fixed::zero(),
            roll: Fixed::zero(),
            pitch: Fixed::zero(),
            yaw: Fixed:: zero(),
        }
    }
}