use crate::camera::Ray;
use crate::shape::{Intersection, Shape};
use glam::Vec3;

// store one point light with a position and color
pub struct PointLight {
    pub position: Vec3,
    pub color: Vec3,
}

// store everything a ray can interact with in one scene
pub struct Scene {
    // list of objects that rays can hit
    pub shapes: Vec<Box<dyn Shape>>,
    pub lights: Vec<PointLight>,
    pub ambient_light: Vec3,
    // turn the old star background on or off
    pub starfield: bool,
    // Enable the procedural studio surroundings used in gemstone reflections.
    pub studio: bool,
}

impl Scene {
    // make a new empty scene with a small amount of ambient light
    pub fn new() -> Self {
        Self {
            shapes: Vec::new(),
            lights: Vec::new(),
            ambient_light: Vec3::new(0.05, 0.05, 0.05),
            starfield: false,
            studio: false,
        }
    }

    // return the closest object hit by this ray in the allowed distance range
    pub fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Intersection<'_>> {
        let mut closest_hit: Option<Intersection> = None;
        // start by allowing hits anywhere up to the maximum distance
        let mut closest_so_far = t_max;

        // test every object and keep replacing the result when we find a closer hit
        for shape in &self.shapes {
            if let Some(hit) = shape.hit(ray, t_min, closest_so_far) {
                closest_so_far = hit.t;
                closest_hit = Some(hit);
            }
        }

        closest_hit
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::material::Material;
    use crate::sphere::Sphere;

    fn test_material() -> Material {
        Material {
            diffuse_color: Vec3::ONE,
            specular_color: Vec3::ONE,
            shininess: 32.0,
            dielectric: None,
        }
    }

    #[test]
    fn scene_returns_closest_hit() {
        let mut scene = Scene::new();

        scene.shapes.push(Box::new(Sphere {
            center: Vec3::new(0.0, 0.0, -10.0),
            radius: 1.0,
            material: test_material(),
            texture: None,
        }));

        scene.shapes.push(Box::new(Sphere {
            center: Vec3::new(0.0, 0.0, -5.0),
            radius: 1.0,
            material: test_material(),
            texture: None,
        }));

        let ray = Ray::new(Vec3::ZERO, Vec3::new(0.0, 0.0, -1.0));

        let hit = scene.hit(&ray, 0.001, f32::MAX).unwrap();

        assert!((hit.t - 4.0).abs() < 0.0001);
    }
}
