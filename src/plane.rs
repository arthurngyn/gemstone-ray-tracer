use crate::camera::Ray;
use crate::material::Material;
use crate::shape::{Intersection, Shape};
use glam::Vec3;

pub struct Plane {
    pub center: Vec3,
    pub normal: Vec3,
    pub material: Material,
}

impl Shape for Plane {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Intersection<'_>> {
        // measure the angle between the ray and the floor's normal vector
        let denominator = self.normal.dot(ray.direction);

        // if the ray is parallel it's impossible to intersect
        if denominator.abs() > 1e-6 {
            let difference = self.center - ray.origin;
            // calcualte exact distance along a line until intersection with a plane
            let t = difference.dot(self.normal) / denominator;

            // make sure the camera is in front and is the closest hit
            if t > t_min && t < t_max {
                return Some(Intersection {
                    t,
                    point: ray.evaluate(t),
                    normal: self.normal,
                    material: &self.material,
                    texture_sample: None,
                });
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_material() -> Material {
        Material {
            diffuse_color: Vec3::ONE,
            specular_color: Vec3::ONE,
            shininess: 32.0,
            dielectric: None,
        }
    }

    #[test]
    fn ray_hits_plane() {
        let plane = Plane {
            center: Vec3::new(0.0, 0.0, 0.0),
            normal: Vec3::new(0.0, 1.0, 0.0),
            material: test_material(),
        };

        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::new(0.0, -1.0, 0.0));

        let hit = plane.hit(&ray, 0.001, f32::MAX);

        assert!(hit.is_some());

        let hit = hit.unwrap();

        assert!((hit.t - 2.0).abs() < 0.0001);
        assert!((hit.point - Vec3::ZERO).length() < 0.0001);
        assert_eq!(hit.normal, Vec3::new(0.0, 1.0, 0.0));
    }

    #[test]
    fn parallel_ray_misses_plane() {
        let plane = Plane {
            center: Vec3::ZERO,
            normal: Vec3::new(0.0, 1.0, 0.0),
            material: test_material(),
        };

        let ray = Ray::new(Vec3::new(0.0, 2.0, 0.0), Vec3::new(1.0, 0.0, 0.0));

        assert!(plane.hit(&ray, 0.001, f32::MAX).is_none());
    }
}
