use crate::camera::Ray;
use crate::material::Material;
use glam::Vec3;

// t: distance along the ray
// point: is the 3d Coordinat that got hit
// which way the surface points
// the material of the point
// reference to the earth image, u,v  to tell the render where to look in the image
pub struct Intersection<'a> {
    pub t: f32,
    pub point: Vec3,
    pub normal: Vec3,
    pub material: &'a Material,
    pub texture_sample: Option<(&'a image::RgbImage, glam::Vec2)>,
}

pub trait Shape {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Intersection<'_>>;
}
