use satellite_conjunction_rust::models::Satellite;
use satellite_conjunction_rust::models::Vector;

const TIME_EPSILON: f32 = 0.001;
const VELOCITY_EPSILON: f32 = 1e-12;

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
