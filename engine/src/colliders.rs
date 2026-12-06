use nalgebra::{Vector3, vector};

#[derive(Debug)]
pub struct ContactInfo {
    pub position: Vector3<f32>,
    pub normal: Vector3<f32>,
    pub fractional_position: f32,
}

#[derive(Default)]
pub struct Sphere {
    pub radius: f32,
    pub position: Vector3<f32>,
}

#[derive(Default)]
pub struct Capsule {
    pub radius: f32,
    pub start: Vector3<f32>,
    pub end: Vector3<f32>,
}

impl Capsule {
    pub fn check_collision(&self, sphere: &Sphere) -> Option<ContactInfo> {
        let to_end = self.end - self.start;
        let to_sphere = sphere.position - self.start;

        let fractional_position = to_end.dot(&to_sphere) / to_end.magnitude_squared();
        let projected = self.start + fractional_position * to_end;

        let distance_sq = (projected - sphere.position).magnitude_squared();
        let net_radius_sq = (self.radius + sphere.radius).powi(2);

        if distance_sq > net_radius_sq || fractional_position < 0.0 || fractional_position > 1.0 {
            return None;
        }

        let distance = (projected - sphere.position).magnitude();
        let net_radius = self.radius + sphere.radius;

        let normal = if distance != 0.0 {
            (sphere.position - projected).normalize()
        } else {
            vector![0.0, 0.0, 0.0]
        } * (distance - net_radius);

        Some(ContactInfo {
            position: projected,
            normal,
            fractional_position,
        })
    }
}

#[cfg(test)]
mod tests {
    use std::assert_matches;

    use super::*;
    use nalgebra::vector;

    #[test]
    fn test_collision() {
        let sphere = Sphere {
            radius: 1.0,
            position: vector![0.0, 0.0, 0.0],
        };

        let capsule = Capsule {
            radius: 1.0,
            start: vector![1.0, 0.0, 0.0],
            end: vector![-1.0, 0.0, 0.0],
        };

        let query = capsule.check_collision(&sphere);
        assert_matches!(query, Some(_));

        let contact = query.unwrap();
        assert_eq!(contact.position, vector![0.0, 0.0, 0.0]);
        assert_eq!(contact.normal, vector![0.0, 0.0, 0.0]);
        assert_eq!(contact.fractional_position, 0.5);
    }

    #[test]
    fn test_miss() {
        let sphere = Sphere {
            radius: 1.0,
            position: vector![0.0, 3.0, 0.0],
        };

        let capsule = Capsule {
            radius: 1.0,
            start: vector![1.0, 0.0, 0.0],
            end: vector![-1.0, 0.0, 0.0],
        };

        let query = capsule.check_collision(&sphere);
        assert_matches!(query, None);
    }
}
