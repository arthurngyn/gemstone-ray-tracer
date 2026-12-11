// this file contains the math used for reflected and refracted gemstone rays
use glam::Vec3;

// bounce a ray off a surface like light bouncing off a mirror
pub fn reflect(direction: Vec3, normal: Vec3) -> Vec3 {
    // flip the part of the ray that points into the facet so it bounces back 
    direction - 2.0 * direction.dot(normal) * normal
}

// bend a ray as it crosses a surface using snell's law
pub fn refract(direction: Vec3, normal: Vec3, ratio: f32) -> Option<Vec3> {
    // measure how directly the incoming ray faces the surface
    let cosine = (-direction).dot(normal).clamp(0.0, 1.0);
    // calculate the part of the new ray that runs along the surface
    let parallel = ratio * (direction + cosine * normal);
    let perpendicular_squared = 1.0 - parallel.length_squared();
    // a negative value means total internal reflection so no referacted ray can exist
    if perpendicular_squared < 0.0 {
        return None;
    }
    // combine the along-surface and into-surface parts into one bent direction
    Some((parallel - perpendicular_squared.sqrt() * normal).normalize())
}

// estimate what fraction of light reflects using schlick's fresnel approximation
pub fn fresnel(cosine: f32, incident_index: f32, transmitted_index: f32) -> f32 {
    // matching materials have no boundary so no light reflects
    if incident_index == transmitted_index {
        return 0.0;
    }
    let mut angle_cosine = cosine.clamp(0.0, 1.0);
    // when light leaves a denser mateirial check whether total internal reflection happens
    if incident_index > transmitted_index {
        let ratio = incident_index / transmitted_index;
        let sine_squared = ratio * ratio * (1.0 - angle_cosine * angle_cosine);
        if sine_squared >= 1.0 {
            return 1.0;
        }
        angle_cosine = (1.0 - sine_squared).sqrt();
    }
    // find the reflection amount when looking straight at the surface
    let head_on =
        ((incident_index - transmitted_index) / (incident_index + transmitted_index)).powi(2);
    // adjust based off angle 
    head_on + (1.0 - head_on) * (1.0 - angle_cosine).powi(5)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Dielectric;

    #[test]
    fn optical_directions_match_snells_law_and_total_internal_reflection() {
        let incoming = Vec3::new(0.6, -0.8, 0.0);
        assert!((reflect(incoming, Vec3::Y) - Vec3::new(0.6, 0.8, 0.0)).length() < 1e-6);
        let transmitted = refract(incoming, Vec3::Y, 1.0 / 1.5).unwrap();
        assert!((transmitted.x - 0.4).abs() < 1e-6);
        assert!((transmitted.length() - 1.0).abs() < 1e-6);
        assert!(refract(Vec3::new(0.8, -0.6, 0.0), Vec3::Y, 1.5).is_none());
        assert_eq!(refract(-Vec3::Y, Vec3::Y, 1.5), Some(-Vec3::Y));
    }

    #[test]
    fn fresnel_and_beer_lambert_have_expected_limits() {
        assert_eq!(fresnel(0.0, 1.0, 1.0), 0.0);
        assert!((fresnel(1.0, 1.0, 1.5) - 0.04).abs() < 1e-6);
        assert_eq!(fresnel(0.6, 1.5, 1.0), 1.0);
        assert!(fresnel(0.1, 1.0, 1.5) > fresnel(1.0, 1.0, 1.5));
        let glass = Dielectric {
            index_of_refraction: 1.5,
            absorption: Vec3::new(1.0, 0.5, 0.0),
        };
        assert_eq!(glass.transmittance(0.0), Vec3::ONE);
        let first = glass.transmittance(0.7);
        let second = glass.transmittance(1.4);
        assert!((first * first - second).length() < 1e-6);
        assert!(first.x < first.y && first.y < first.z);
    }
}
