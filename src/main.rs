use satellite_conjunction_rust::models::Satellite;
use satellite_conjunction_rust::models::Vector;

const TIME_EPSILON: f64 = 0.001;
const VELOCITY_EPSILON: f64 = 1e-12;

fn define_closest_approach_status(time_to_closest_approach: &f64) -> &str {
    match *time_to_closest_approach {
        time_to_closest_approach if time_to_closest_approach < -TIME_EPSILON => {
            "Oh... you missed it!"
        }
        time_to_closest_approach if time_to_closest_approach.abs() < TIME_EPSILON => {
            "They are at their closest approach!"
        }
        _ => "You're too early!",
    }
}

fn calculate_relative_position_at_closest_approach(
    relative_position: &Vector,
    relative_velocity: &Vector,
    time_to_closest_approach: f64,
) -> Vector {
    let position_x = relative_position.x + (relative_velocity.x * time_to_closest_approach);
    let position_y = relative_position.y + (relative_velocity.y * time_to_closest_approach);
    let position_z = relative_position.z + (relative_velocity.z * time_to_closest_approach);

    Vector::new(position_x, position_y, position_z)
}

fn calculate_magnitude(relative_position: &Vector) -> f64 {
    let rel_position_x_squared = relative_position.x * relative_position.x;
    let rel_position_y_squared = relative_position.y * relative_position.y;
    let rel_position_z_squared = relative_position.z * relative_position.z;

    (rel_position_x_squared + rel_position_y_squared + rel_position_z_squared).sqrt()
}

fn calculate_dot_product(vector_a: &Vector, vector_b: &Vector) -> f64 {
    (vector_a.x * vector_b.x) + (vector_a.y * vector_b.y) + (vector_a.z * vector_b.z)
}

fn calculate_relative_vector(vector_a: &Vector, vector_b: &Vector) -> Vector {
    Vector::new(
        vector_b.x - vector_a.x,
        vector_b.y - vector_a.y,
        vector_b.z - vector_a.z,
    )
}

fn main() {
    let satellite_a = Satellite::new(Vector::new(7000.0, 0.0, 0.0), Vector::new(0.0, 7.5, 0.0));
    let satellite_b = Satellite::new(
        Vector::new(7005.0, 10.0, 1.0),
        Vector::new(0.0, 7.49, -0.001),
    );

    // r = r2 - r1 (delta r)
    let relative_position = calculate_relative_vector(&satellite_a.position, &satellite_b.position);

    // v = v2 - v1 (delta v)
    let relative_velocity = calculate_relative_vector(&satellite_a.velocity, &satellite_b.velocity);

    /* Dot Product
     * dot product -> relative position * relative velocity
     * tells us if the velocity is pointing toward or away from
     * the current separation vector
     */
    let dot_product = calculate_dot_product(&relative_position, &relative_velocity);

    // Will be needed to calculate the time of closest approach
    let squared_relative_velocity = calculate_dot_product(&relative_velocity, &relative_velocity);

    /*
     * If squared_relative_velocity = 0,
     * that means their relative velocity is small
     * enough to treat as 0
     * -> we skip time to closest approach because their
     * relative position never changes anyway
     */
    if squared_relative_velocity < VELOCITY_EPSILON {
        // We calculate their constant separation (in km)
        let separation = calculate_magnitude(&relative_position);

        /*
         * Now that we have all the data we need,
         * we can output the results
         */
        println!("Conjunction Analysis");
        println!("--------------------");
        println!("No relative motion detected");
        println!("Separation remains constant at {separation} km");
    } else {
        // Find time to closest approach (in seconds): t(ca)
        // t(ca) = - (r * v / v * v)
        let time_to_closest_approach = -(dot_product / squared_relative_velocity);

        /*
         * Assuming a constant velocity (acceleration = 0),
         * we can find the position at closest approach with
         * r(ca) = r + v * t(ca)
         */
        let relative_position_at_closest_approach = calculate_relative_position_at_closest_approach(
            &relative_position,
            &relative_velocity,
            time_to_closest_approach,
        );

        /*
         * Now that we have our relative position at time of closest approach,
         * we can calculate its magnitude, so we can answer:
         * "How far apart are they actually"
         * -> the magnitude d(min) is a scalar distance that gives
         * the minimum separation between the two objects (in km)
         */
        let minimun_separation = calculate_magnitude(&relative_position_at_closest_approach);

        /*
         * Thanks to the t(ca) (time to closest approach),
         * we can define whether the closest approach already
         * happened, is happening, or when it will happen
         */
        let closest_approach_status = define_closest_approach_status(&time_to_closest_approach);

        /*
         * Now that we have all the data we need,
         * we can output the results
         */
        println!("Conjunction Analysis");
        println!("--------------------");

        println!("Time to closest approach: {time_to_closest_approach} s");
        println!("Minimum separation: {minimun_separation} km");
        println!("Status: {:?}", closest_approach_status);
    }
}
