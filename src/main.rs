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
