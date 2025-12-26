use crate::math::{Vector3, Quaternion, Fixed};
use crate::sensor::ImuData;
use crate::flight::state::AttitudeState;
use libm::{sinf, cosf};

pub struct AttitudeEstimator {
    alpha: Fixed,
}

impl AttitudeEstimator {
    pub fn new(alpha: Fixed) -> Self {
        Self { alpha }
    }

    pub fn update(&self, state: &mut AttitudeState, imu:  &ImuData, dt: Fixed) {
        self.integrate_gyro(state, imu. gyro. angular_velocity, dt);
        self.correct_with_accel(state, imu.accel.acceleration);
        
        state.orientation = state.orientation. normalize();
        state.euler_angles = state.orientation.to_euler();
    }

    fn integrate_gyro(&self, state: &mut AttitudeState, gyro: Vector3, dt: Fixed) {
        state.angular_velocity = gyro;

        let half_dt = dt * Fixed::from_float(0.5);
        let angle = gyro. magnitude() * half_dt;
        
        if angle. raw() == 0 {
            return;
        }

        let axis = gyro.normalize();
        let sin_half = Fixed::from_float(sinf(angle.to_float()));
        let cos_half = Fixed::from_float(cosf(angle.to_float()));

        let delta_q = Quaternion::new(
            cos_half,
            axis.x * sin_half,
            axis.y * sin_half,
            axis.z * sin_half,
        );

        state.orientation = state.orientation. multiply(delta_q);
    }

    fn correct_with_accel(&self, state: &mut AttitudeState, accel: Vector3) {
        let accel_norm = accel.normalize();
        let gravity = Vector3::new(Fixed::zero(), Fixed::zero(), Fixed::one());

        let error = accel_norm. cross(gravity);
        
        let correction = Quaternion::new(
            Fixed::one(),
            error.x * self.alpha,
            error.y * self.alpha,
            error.z * self.alpha,
        ).normalize();

        state.orientation = state.orientation.multiply(correction);
    }
}