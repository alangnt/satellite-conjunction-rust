pub struct Vector {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}

impl Vector {
    pub fn new(x: f64, y: f64, z: f64) -> Self {
        Self { x, y, z }
    }
}

pub struct Satellite {
    pub position: Vector,
    pub velocity: Vector,
}

impl Satellite {
    pub fn new(position: Vector, velocity: Vector) -> Self {
        Self { position, velocity }
    }
}
