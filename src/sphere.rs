use crate::camera::Ray;
use crate::material::Material;
use crate::shape::{Intersection, Shape};
use glam::Vec3;

pub struct Sphere {
    pub center: Vec3,
    pub radius: f32,
    pub material: Material,
    // earth sphere gets the earth image but is optional
    pub texture: Option<image::RgbImage>,
}

impl Shape for Sphere {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Intersection<'_>> {
        // the vector pointing from the sphere's center to where the ray started
        let oc = ray.origin - self.center;
        let a = ray.direction.length_squared();
        let half_b = oc.dot(ray.direction);
        let c = oc.length_squared() - self.radius * self.radius;
        let discriminant = half_b * half_b - a * c;

        // square root of a negative number = no solution
        if discriminant < 0.0 {
            return None;
        }

        let sqrt_d = discriminant.sqrt();
        // solving for the collision distance
        let mut root = (-half_b - sqrt_d) / a;
        // if the first hit is behind the camera or behind another closer object check the second solution and if neither discard
        if root < t_min || t_max < root {
            root = (-half_b + sqrt_d) / a;
            if root < t_min || t_max < root {
                return None;
            }
        }

        // calculate hit point
        let point = ray.evaluate(root);
        let normal = (point - self.center) / self.radius;

        // we now have the line and the direction relative to the sphere so we can map whether the Earth is moved or resized

        // u goes around the sphere
        // v goes from north to south
        let texture_sample = self.texture.as_ref().map(|texture| {
            use std::f32::consts::{PI, TAU};

            // find the angle around the sphere
            let longitude = normal.x.atan2(normal.z);
            // find the angle down from the north pole
            let angle_from_north = normal.y.clamp(-1.0, 1.0).acos();

            // convert longitude into a fraction of a full turn with side facing positve Z mapping to the middle of the image
            // .rem_euclid warps the horizontal coordinate where the left and right edges of the map meet
            let u = (0.5 + longitude / TAU).rem_euclid(1.0);
            let v = angle_from_north / PI;

            (texture, glam::Vec2::new(u, v))
        });

        Some(Intersection {
            t: root,
            point,
            normal,
            material: &self.material,
            texture_sample,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn test_material() -> Material {
        Material {
            diffuse_color: Vec3::new(1.0, 0.0, 0.0),
            specular_color: Vec3::ONE,
            shininess: 32.0,
            dielectric: None,
        }
    }

    #[test]
    fn ray_hits_sphere() {
        let sphere = Sphere {
            center: Vec3::new(0.0, 0.0, -5.0),
            radius: 1.0,
            material: test_material(),
            texture: None,
        };

        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));

        let hit = sphere.hit(&ray, 0.001, f32::MAX);

        assert!(hit.is_some());

        let hit = hit.unwrap();

        assert!((hit.t - 4.0).abs() < 0.0001);
        assert!((hit.point - Vec3::new(0.0, 0.0, -4.0)).length() < 0.0001);
        assert!((hit.normal - Vec3::new(0.0, 0.0, 1.0)).length() < 0.0001);
    }

    #[test]
    fn ray_misses_sphere() {
        let sphere = Sphere {
            center: Vec3::new(0.0, 0.0, -5.0),
            radius: 1.0,
            material: test_material(),
            texture: None,
        };

        let ray = Ray::new(Vec3::new(2.0, 0.0, 0.0), Vec3::new(0.0, 0.0, -1.0));

        assert!(sphere.hit(&ray, 0.001, f32::MAX).is_none());
    }

    #[test]
    fn sphere_respects_t_range() {
        let sphere = Sphere {
            center: Vec3::new(0.0, 0.0, -5.0),
            radius: 1.0,
            material: test_material(),
            texture: None,
        };

        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));

        // Sphere's first intersection is t = 4.
        // Search stops before 4, so there should be no hit.
        assert!(sphere.hit(&ray, 0.001, 3.0).is_none());
    }
}
