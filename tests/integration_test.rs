use satellite_conjunction_rust::models::Satellite;
use satellite_conjunction_rust::models::Vector;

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
