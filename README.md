# Flight Control Core

> Embedded flight controller implementation in Rust with `no_std` support

## Overview

A lightweight, efficient quadcopter flight controller designed for embedded systems. Features fixed-point arithmetic, complementary filtering, and cascaded PID control.

**Key Specifications:**
- Control loop: 400 Hz (2.5 ms period)
- Arithmetic: Q16.16 fixed-point
- Attitude estimation: Complementary filter
- Control: Cascaded PID

## Architecture

```
IMU → Estimator → PID Controllers → Motor Mixer → Motors
                       ↑
                  Setpoints
```

**Control Modes:**
- **Roll/Pitch**: Angle mode (PID on Euler angles)
- **Yaw**: Angle mode (PID on Euler angles)

## Components

### Math Library (`src/math/`)

**Fixed-Point Arithmetic** (`fixed.rs`)
- Q16.16 format (i32 with 16 fractional bits)
- Operations: add, sub, mul, div, sqrt
- Integer square root via Newton-Raphson (10 iterations)

**Vector3** (`vector.rs`)
- 3D vector operations
- Dot product, cross product, normalization
- Magnitude calculation

**Quaternion** (`quaternion.rs`)
- Rotation representation
- Quaternion multiplication
- Conversion to/from Euler angles
- Normalization

### Sensor Abstraction (`src/sensor/`)

**Traits** (`traits.rs`)
```rust
pub trait Sensor {
    type Output;
    type Error;
    fn read(&mut self) -> Result<Self::Output, Self::Error>;
    fn calibrate(&mut self) -> Result<(), Self::Error>;
    fn is_ready(&self) -> bool;
}
```

**Implementations:**
- `GyroSensor` - Angular velocity measurement
- `AccelSensor` - Acceleration measurement
- `MagSensor` - Magnetic field measurement

**Mock IMU** (`mock.rs`)
- Physics-based simulation
- Angular acceleration from motor torque
- Angular damping (0.92 coefficient)
- Euler integration
- Gravity vector rotation
- Inertia: 0.02 kg·m²

### Control System (`src/control/`)

**PID Controller** (`pid.rs`)
- Configurable gains: Kp, Ki, Kd
- Anti-windup: Integral clamping
- Output saturation limits
- Measurement-based derivative (prevents setpoint kick)

**Motor Mixer** (`mixer.rs`)
- Quadcopter X-configuration
- Output range: 0.1 to 1.0 (clamped)

### Flight Controller (`src/flight/`)

**State Management** (`state.rs`)
- Flight state representation
- Attitude state (quaternion + Euler angles)
- Control inputs

**Attitude Estimator** (`estimator.rs`)
- Complementary filter (α = 0.02)
- Gyroscope integration
- Accelerometer correction
- Quaternion-based orientation

**Main Controller** (`control.rs`)
- 400 Hz control loop
- IMU data acquisition
- Attitude estimation
- PID computation
- Motor mixing

## Motor Mixing Matrix

Quadcopter X-configuration:

```
      FRONT
   FL      FR
      \ /
      / \
   RL      RR
```

**Mixing Equations:**
```
FL = throttle - pitch - roll - yaw
FR = throttle - pitch + roll + yaw
RL = throttle + pitch - roll + yaw
RR = throttle + pitch + roll - yaw
```

## PID Tuning

**Current Gains (optimized for simulation):**

| Axis  | Kp   | Ki    | Kd   | Output Limit | Integral Limit |
|-------|------|-------|------|--------------|----------------|
| Roll  | 0.15 | 0.005 | 0.05 | ±0.30        | ±0.10          |
| Pitch | 0.15 | 0.005 | 0.05 | ±0.30        | ±0.10          |
| Yaw   | 0.30 | 0.010 | 0.00 | ±0.20        | ±0.05          |

## Build & Run

```bash
# Development build
cargo build
cargo run

# Release build (optimized)
cargo build --release
cargo run --release
```

## Simulation Tests

The included simulation runs three test scenarios:

1. **Hover Test** (100 iterations)
   - Target: 0° roll, 0° pitch, 0° yaw
   - Validates basic stability

2. **Roll Maneuver** (150 iterations)
   - Target: 10° roll
   - Tests lateral control

3. **Pitch Maneuver** (200 iterations)
   - Target: 10° pitch
   - Tests longitudinal control

**Expected Performance:**
- Steady-state error: < 1°
- Settling time: ~300-400 ms
- Overshoot: < 10%

## Project Structure

```
src/
├── lib.rs                # Library root
├── main.rs               # Simulation entry point
├── math/
│   ├── mod.rs           # Math module
│   ├── fixed.rs         # Q16.16 fixed-point arithmetic
│   ├── vector.rs        # 3D vector operations
│   └── quaternion.rs    # Quaternion mathematics
├── sensor/
│   ├── mod.rs           # Sensor module
│   ├── traits.rs        # Sensor trait definitions
│   ├── limu.rs          # IMU data structures
│   └── mock.rs          # Physics simulation
├── control/
│   ├── mod.rs           # Control module
│   ├── pid.rs           # PID controller
│   └── mixer.rs         # Motor mixer
└── flight/
    ├── mod.rs           # Flight module
    ├── state.rs         # State structures
    ├── estimator.rs     # Attitude estimator
    └── control.rs       # Main flight controller
```

## Dependencies

**None.** Pure Rust implementation with `no_std` compatibility.

External crates:
- `libm` - Math functions for `no_std` environments (sin, cos, atan2, asin)

## Technical Notes

### Complementary Filter
- Coefficient α = 0.02 balances gyro integration vs. accelerometer correction
- High-pass on gyro (fast response, drifts over time)
- Low-pass on accelerometer (stable long-term, noisy short-term)

### PID Implementation
- Derivative term uses measurement derivative (not error derivative)
- Prevents "derivative kick" on setpoint changes
- Integral clamping prevents windup

### Physics Simulation
- First-order system model
- Time constant τ = 0.5s for realistic dynamics
- Angular damping prevents unrealistic oscillations

### Motor Saturation
- Outputs clamped to [0.1, 1.0] range
- Prevents motor stall and over-speed
- 0.1 minimum maintains motor responsiveness

## License

This project is open source.
