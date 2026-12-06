const TIME_EPSILON: f32 = 0.001;
const VELOCITY_EPSILON: f32 = 1e-12;

struct Vector {
    x: f64,
    y: f64,
    z: f64,
}

impl Vector {
    fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

struct Satellite {
    position: Vector,
    velocity: Vector,
}

impl Satellite {
    fn new(position: Vector, velocity: Vector) -> Self {
        Self { position, velocity }
    }
}

fn main() {
    let satellite = Satellite::new(Vector::new(0.0, 0.0, 0.0), Vector::new(0.0, 0.0, 0.0));

    println!(
        "Position x: {}, Position y: {}, Position z: {}",
        satellite.position.x, satellite.position.y, satellite.position.z
    );
    println!(
        "Velocity x: {}, Velocity y: {}, Velocity z: {}",
        satellite.velocity.x, satellite.velocity.y, satellite.velocity.z
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn init_satellite() {
        let position_vector = Vector {
            x: 1.0,
            y: 2.0,
            z: 3.0,
        };
        let velocity_vector = Vector {
            x: 4.0,
            y: 5.0,
            z: 6.0,
        };

        let satellite = Satellite {
            position: position_vector,
            velocity: velocity_vector,
        };

        assert_eq!(satellite.position.x, 1.0);
        assert_eq!(satellite.position.y, 2.0);
        assert_eq!(satellite.position.z, 3.0);

        assert_eq!(satellite.velocity.x, 4.0);
        assert_eq!(satellite.velocity.y, 5.0);
        assert_eq!(satellite.velocity.z, 6.0);
    }
}
