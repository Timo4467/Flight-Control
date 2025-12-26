use crate::math::Fixed;

#[derive(Debug, Clone, Copy)]
pub struct PidConfig {
    pub kp: Fixed,
    pub ki: Fixed,
    pub kd: Fixed,
    pub output_limit: Fixed,
    pub integral_limit: Fixed,
}

impl PidConfig {
    pub const fn new(kp: Fixed, ki: Fixed, kd: Fixed) -> Self {
        Self {
            kp,
            ki,
            kd,
            output_limit: Fixed::from_int(1),
            integral_limit: Fixed:: from_int(1),
        }
    }

    pub const fn with_limits(mut self, output_limit: Fixed, integral_limit: Fixed) -> Self {
        self.output_limit = output_limit;
        self.integral_limit = integral_limit;
        self
    }
}

#[derive(Debug, Clone, Copy)]
pub struct PidController {
    config: PidConfig,
    integral: Fixed,
    last_error: Fixed,
}

impl PidController {
    pub const fn new(config: PidConfig) -> Self {
        Self {
            config,
            integral:  Fixed::zero(),
            last_error: Fixed::zero(),
        }
    }

    pub fn update(&mut self, setpoint: Fixed, measurement: Fixed, dt: Fixed) -> Fixed {
        let error = setpoint - measurement;

        self.integral = self.integral + error * dt;
        self.integral = self.clamp(self.integral, self. config.integral_limit);

        let derivative = if dt. raw() > 0 {
            (error - self. last_error) / dt
        } else {
            Fixed::zero()
        };

        self. last_error = error;

        let output = self.config.kp * error
            + self.config.ki * self.integral
            + self. config.kd * derivative;

        self.clamp(output, self.config. output_limit)
    }

    pub fn reset(&mut self) {
        self.integral = Fixed::zero();
        self.last_error = Fixed::zero();
    }

    fn clamp(&self, value: Fixed, limit: Fixed) -> Fixed {
        if value > limit {
            limit
        } else if value < -limit {
            -limit
        } else {
            value
        }
    }

    pub fn set_config(&mut self, config: PidConfig) {
        self.config = config;
    }
}