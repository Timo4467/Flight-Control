use super::traits::{Sensor, GyroSensor, AccelSensor};
use super::limu::{ImuData, GyroData, AccelData};
use crate::math::{Vector3, Fixed};
use crate::control::MotorOutputs;
use libm::{sinf, cosf};

#[derive(Debug)]
pub enum MockError {
    NotReady,
    CalibrationFailed,
}

pub struct MockImu {
    current_angle: Vector3,
    angular_velocity: Vector3,
    accel_bias: Vector3,
    ready: bool,
    timestamp:  u64,
    noise_amplitude: Fixed,
}

impl MockImu {
    pub fn new() -> Self {
        Self {
            current_angle: Vector3::zero(),
            angular_velocity: Vector3::zero(),
            accel_bias: Vector3::new(
                Fixed::zero(),
                Fixed::zero(),
                Fixed::from_float(9.81),
            ),
            ready:  true,
            timestamp: 0,
            noise_amplitude: Fixed:: from_float(0.0005),
        }
    }

    pub fn read_imu(&mut self) -> Result<ImuData, MockError> {
        if !self.ready {
            return Err(MockError::NotReady);
        }

        self.timestamp += 2500;

        let gyro = self.read_gyro()?;
        let accel = self. read_accel()?;

        Ok(ImuData:: new(
            GyroData::new(gyro, self.timestamp),
            AccelData::new(accel, self.timestamp),
        ))
    }

    pub fn apply_motor_torque(&mut self, motors: MotorOutputs) {
        let dt = Fixed::from_float(0.0025);
        let inertia = Fixed::from_float(0.01);

        let roll_torque = (motors.front_left + motors.rear_left)
            - (motors.front_right + motors.rear_right);

        let pitch_torque = (motors.front_left + motors. front_right)
            - (motors.rear_left + motors. rear_right);

        let yaw_torque = (motors.front_left + motors.rear_right)
            - (motors.front_right + motors.rear_left);

        let damping = Fixed::from_float(0.95);

        self.angular_velocity. x = (self.angular_velocity.x + roll_torque * dt / inertia) * damping;
        self. angular_velocity.y = (self.angular_velocity.y + pitch_torque * dt / inertia) * damping;
        self.angular_velocity.z = (self.angular_velocity.z + yaw_torque * dt / inertia) * damping;

        self.current_angle.x = self.current_angle.x + self.angular_velocity.x * dt;
        self.current_angle.y = self.current_angle.y + self.angular_velocity.y * dt;
        self.current_angle.z = self.current_angle.z + self.angular_velocity.z * dt;

        let sin_roll = Fixed::from_float(sinf(self.current_angle.x.to_float()));
        let cos_roll = Fixed::from_float(cosf(self.current_angle.x.to_float()));
        let sin_pitch = Fixed::from_float(sinf(self.current_angle.y.to_float()));
        let cos_pitch = Fixed::from_float(cosf(self.current_angle.y.to_float()));

        let gravity = Fixed::from_float(9.81);

        self.accel_bias = Vector3::new(
            gravity * sin_pitch,
            -gravity * sin_roll * cos_pitch,
            gravity * cos_roll * cos_pitch,
        );
    }

    fn generate_noise(&self, seed: u64) -> Fixed {
        let noise = ((seed * 1103515245 + 12345) % 65536) as i32;
        let normalized = Fixed::from_raw(noise) / Fixed::from_int(65536);
        (normalized - Fixed::from_float(0.5)) * self.noise_amplitude
    }
}

impl Sensor for MockImu {
    type Output = ImuData;
    type Error = MockError;

    fn read(&mut self) -> Result<Self::Output, Self::Error> {
        self.read_imu()
    }

    fn calibrate(&mut self) -> Result<(), Self::Error> {
        self.current_angle = Vector3::zero();
        self.angular_velocity = Vector3::zero();
        self.accel_bias = Vector3::new(
            Fixed:: zero(),
            Fixed::zero(),
            Fixed::from_float(9.81),
        );
        self.ready = true;
        Ok(())
    }

    fn is_ready(&self) -> bool {
        self.ready
    }
}

impl GyroSensor for MockImu {
    fn read_gyro(&mut self) -> Result<Vector3, Self::Error> {
        let noise_x = self.generate_noise(self.timestamp);
        let noise_y = self.generate_noise(self.timestamp + 1);
        let noise_z = self.generate_noise(self.timestamp + 2);

        Ok(Vector3:: new(
            self.angular_velocity.x + noise_x,
            self.angular_velocity.y + noise_y,
            self.angular_velocity.z + noise_z,
        ))
    }

    fn set_scale(&mut self, _dps: u16) -> Result<(), Self::Error> {
        Ok(())
    }
}

impl AccelSensor for MockImu {
    fn read_accel(&mut self) -> Result<Vector3, Self::Error> {
        let noise_x = self.generate_noise(self.timestamp + 3);
        let noise_y = self.generate_noise(self.timestamp + 4);
        let noise_z = self. generate_noise(self.timestamp + 5);

        Ok(Vector3::new(
            self. accel_bias.x + noise_x,
            self.accel_bias.y + noise_y,
            self.accel_bias.z + noise_z,
        ))
    }

    fn set_range(&mut self, _g: u8) -> Result<(), Self::Error> {
        Ok(())
    }
}