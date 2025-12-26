use flight_control_core::{
    FlightController,
    flight::ControlInput,
    Fixed,
};

fn main() {
    println!("=== Flight Control Core v0.1.0 ===\n");

    let mut fc = FlightController::new();

    match fc.init() {
        Ok(_) => println!("[INIT] IMU calibrated successfully"),
        Err(_) => {
            println!("[ERROR] IMU initialization failed");
            return;
        }
    }

    println!("[INIT] Flight controller ready\n");

    simulate_hover(&mut fc);
    simulate_roll_maneuver(&mut fc);
    simulate_pitch_maneuver(&mut fc);
}

fn simulate_hover(fc:  &mut FlightController) {
    println!("--- Simulation:  Hover ---");

    fc.arm();
    println!("[ARM] Flight controller armed");

    let hover_input = ControlInput {
        throttle: Fixed::from_float(0.5),
        roll: Fixed::zero(),
        pitch: Fixed::zero(),
        yaw: Fixed:: zero(),
    };

    for i in 0..100 {
        match fc.update(hover_input) {
            Ok(motors) => {
                if i % 25 == 0 {
                    print_telemetry(i, fc, motors);
                }
            }
            Err(_) => {
                println!("[ERROR] Update failed at iteration {}", i);
                break;
            }
        }
    }

    fc.disarm();
    println!("[DISARM] Flight controller disarmed\n");
}

fn simulate_roll_maneuver(fc:  &mut FlightController) {
    println!("--- Simulation:  Roll Right (10°) ---");

    fc.arm();

    let roll_input = ControlInput {
        throttle: Fixed::from_float(0.5),
        roll: Fixed::from_float(0.17),
        pitch: Fixed::zero(),
        yaw: Fixed::zero(),
    };

    for i in 0..150 {
        match fc.update(roll_input) {
            Ok(motors) => {
                if i % 37 == 0 {
                    print_telemetry(i, fc, motors);
                }
            }
            Err(_) => {
                println!("[ERROR] Update failed at iteration {}", i);
                break;
            }
        }
    }

    fc.disarm();
    println!("[DISARM] Flight controller disarmed\n");
}

fn simulate_pitch_maneuver(fc: &mut FlightController) {
    println!("--- Simulation: Pitch Forward (10°) ---");

    fc.arm();

    let pitch_input = ControlInput {
        throttle: Fixed::from_float(0.55),
        roll: Fixed::zero(),
        pitch: Fixed::from_float(0.17),
        yaw: Fixed::zero(),
    };

    for i in 0..200 {
        match fc.update(pitch_input) {
            Ok(motors) => {
                if i % 50 == 0 {
                    print_telemetry(i, fc, motors);
                }
            }
            Err(_) => {
                println!("[ERROR] Update failed at iteration {}", i);
                break;
            }
        }
    }

    fc. disarm();
    println!("[DISARM] Flight controller disarmed\n");
}

fn print_telemetry(iteration: usize, fc: &FlightController, motors: flight_control_core::control::MotorOutputs) {
    let state = fc.get_state();
    let euler = state.attitude.euler_angles;

    println!(
        "[{:04}] Roll: {:6.2}° | Pitch: {:6.2}° | Yaw: {:6.2}° | Motors: [{:.2}, {:.2}, {:.2}, {:.2}]",
        iteration,
        to_degrees(euler.x),
        to_degrees(euler.y),
        to_degrees(euler.z),
        motors.front_left. to_float(),
        motors.front_right.to_float(),
        motors.rear_left.to_float(),
        motors.rear_right.to_float(),
    );
}

fn to_degrees(radians: Fixed) -> f32 {
    radians. to_float() * 57.2958
}