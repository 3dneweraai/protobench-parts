//! The field of the Earth, as a compass that lies flat finds it.

/// The field along X, Y and Z of the chip, in gauss, by which way its X points,
/// in degrees from the north, clockwise; by how strong the field is along the
/// ground, and by how strong it is upwards, both in microteslas.
///
/// X points ahead, Y to its left and Z up, so the angle from X to Y is the way
/// it points, as every sketch works it out.
#[must_use]
pub fn field(heading: f64, level: f64, up: f64) -> [f64; 3] {
    let (sin, cos) = libm::sincos(heading.to_radians());
    [level * cos, level * sin, up].map(|microteslas| microteslas / 100.0)
}

#[cfg(test)]
mod tests {
    use super::field;

    #[test]
    fn the_angle_from_x_to_y_is_the_way_it_points() {
        for heading in [0.0, 45.0, 90.0, 179.0] {
            let [x, y, z] = field(heading, 25.0, -40.0);
            assert!((y.atan2(x).to_degrees() - heading).abs() < 1e-9);
            assert!((x.hypot(y) - 0.25).abs() < 1e-9);
            assert!((z + 0.4).abs() < 1e-9);
        }
    }
}
