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

fn main() {
    let vector = Vector::new(100.0, 200.0, 300.0);

    println!("x: {}, y: {}, z: {}", vector.x, vector.y, vector.z);
}
