use crate::math::Fixed;
use crate::control::{PidController, PidConfig, MotorMixer, MotorOutputs};
use crate::sensor::{Sensor, MockImu};
use crate::flight::{FlightState, AttitudeEstimator, ControlInput};

pub struct FlightController {
    imu: MockImu,
    estimator: AttitudeEstimator,
    pid_roll: PidController,
    pid_pitch: PidController,
    pid_yaw: PidController,
    mixer: MotorMixer,
    state: FlightState,
    dt: Fixed,
}

impl FlightController {
    pub fn new() -> Self {
        let roll_config = PidConfig::new(
            Fixed::from_float(0.15),
            Fixed::from_float(0.005),
            Fixed::from_float(0.05),
        ).with_limits(Fixed::from_float(0.3), Fixed::from_float(0.1));

        let pitch_config = PidConfig::new(
            Fixed::from_float(0.15),
            Fixed::from_float(0.005),
            Fixed::from_float(0.05),
        ).with_limits(Fixed::from_float(0.3), Fixed::from_float(0.1));

        let yaw_config = PidConfig::new(
            Fixed::from_float(0.3),
            Fixed::from_float(0.01),
            Fixed::from_float(0.0),
        ).with_limits(Fixed::from_float(0.2), Fixed::from_float(0.05));

        Self {
            imu: MockImu::new(),
            estimator: AttitudeEstimator:: new(Fixed::from_float(0.02)),
            pid_roll: PidController::new(roll_config),
            pid_pitch: PidController::new(pitch_config),
            pid_yaw:  PidController::new(yaw_config),
            mixer: MotorMixer::new(Fixed::from_float(0.1), Fixed::from_int(1)),
            state: FlightState::new(),
            dt: Fixed::from_float(0.0025),
        }
    }

    pub fn init(&mut self) -> Result<(), ()> {
        self.imu.calibrate().map_err(|_| ())?;
        Ok(())
    }

    pub fn arm(&mut self) {
        self.state.armed = true;
        self.pid_roll.reset();
        self.pid_pitch.reset();
        self.pid_yaw.reset();
    }

    pub fn disarm(&mut self) {
        self.state.armed = false;
    }

    pub fn update(&mut self, input: ControlInput) -> Result<MotorOutputs, ()> {
        let imu_data = self.imu.read().map_err(|_| ())?;

        self.estimator.update(&mut self.state.attitude, &imu_data, self.dt);
        self.state.timestamp_us = imu_data.gyro. timestamp_us;

        if ! self.state.armed {
            return Ok(MotorOutputs::new());
        }

        let roll_output = self.pid_roll.update(
            input.roll,
            self.state.attitude.euler_angles.x,
            self.dt,
        );

        let pitch_output = self.pid_pitch.update(
            input.pitch,
            self.state.attitude.euler_angles.y,
            self.dt,
        );

        let yaw_output = self.pid_yaw.update(
            input.yaw,
            self.state.attitude.euler_angles.z,
            self.dt,
        );

        let motors = self.mixer.mix(input.throttle, roll_output, pitch_output, yaw_output);

        self.imu.apply_motor_torque(motors);

        Ok(motors)
    }

    pub fn get_state(&self) -> &FlightState {
        &self. state
    }
}