use crate::math::Fixed;

#[derive(Debug, Clone, Copy)]
pub struct MotorOutputs {
    pub front_left: Fixed,
    pub front_right: Fixed,
    pub rear_left: Fixed,
    pub rear_right: Fixed,
}

impl MotorOutputs {
    pub const fn new() -> Self {
        Self {
            front_left: Fixed:: zero(),
            front_right:  Fixed::zero(),
            rear_left: Fixed::zero(),
            rear_right: Fixed::zero(),
        }
    }

    pub fn as_array(&self) -> [Fixed; 4] {
        [self.front_left, self.front_right, self.rear_left, self.rear_right]
    }
}

pub struct MotorMixer {
    min_throttle: Fixed,
    max_throttle: Fixed,
}

impl MotorMixer {
    pub fn new(min_throttle: Fixed, max_throttle: Fixed) -> Self {
        Self {
            min_throttle,
            max_throttle,
        }
    }

    pub fn mix(&self, throttle: Fixed, roll: Fixed, pitch: Fixed, yaw: Fixed) -> MotorOutputs {
        let fl = throttle - pitch - roll - yaw;
        let fr = throttle - pitch + roll + yaw;
        let rl = throttle + pitch - roll + yaw;
        let rr = throttle + pitch + roll - yaw;

        MotorOutputs {
            front_left: self.clamp(fl),
            front_right: self.clamp(fr),
            rear_left: self.clamp(rl),
            rear_right: self.clamp(rr),
        }
    }

    fn clamp(&self, value: Fixed) -> Fixed {
        if value < self.min_throttle {
            self.min_throttle
        } else if value > self. max_throttle {
            self.max_throttle
        } else {
            value
        }
    }
}