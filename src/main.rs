struct Vector {
    x: i64,
    y: i64,
    z: i64,
}

impl Vector {
    fn new(x: i64, y: i64, z: i64) -> Self {
        Self { x, y, z }
    }
}

fn main() {
    let vector = Vector::new(100, 200, 300);

    println!("x: {}, y: {}, z: {}", vector.x, vector.y, vector.z);
}
