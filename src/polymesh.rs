use glam::Vec3;

use crate::camera::Ray;
use crate::material::Material;
use crate::shape::{Intersection, Shape};

#[derive(Debug, Clone, Copy)]
// tirangle stores 3 numbers that point into the main vertex array
// avoid duplicate vertex data since triangles can reuse the same vertex
pub struct Triangle {
    pub vertex_indices: [usize; 3],
    pub normal_indices: [usize; 3],
}
// verticies: store 3d position, normals for lighting, tirangles tell me which face
pub struct PolyMesh {
    pub vertices: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    pub triangles: Vec<Triangle>,
    pub material: Material,
}

impl PolyMesh {
    pub fn new(
        vertices: Vec<Vec3>,
        normals: Vec<Vec3>,
        triangles: Vec<Triangle>,
        material: Material,
    ) -> Self {
        Self {
            vertices,
            normals,
            triangles,
            material,
        }
    }

    // helper functions take and fetch
    pub fn triangle_vertices(&self, triangle: &Triangle) -> [Vec3; 3] {
        [
            self.vertices[triangle.vertex_indices[0]],
            self.vertices[triangle.vertex_indices[1]],
            self.vertices[triangle.vertex_indices[2]],
        ]
    }

    pub fn triangle_normals(&self, triangle: &Triangle) -> [Vec3; 3] {
        [
            self.normals[triangle.normal_indices[0]],
            self.normals[triangle.normal_indices[1]],
            self.normals[triangle.normal_indices[2]],
        ]
    }

    //get triangle verticies
    // create two edges -> run intersection math
    // get barycentric coordinates and check if hit is inside triangle
    // calculate hit point interpolate normal then return hit
    fn hit_triangle(
        &self,
        ray: &Ray,
        triangle: &Triangle,
        t_min: f32,
        t_max: f32,
    ) -> Option<(f32, Vec3, Vec3)> {
        let [v0, v1, v2] = self.triangle_vertices(triangle);

        // create two edge vectors from the triangle
        // molleter-trumbore gives me t, which is the distance along the ray
        // and u and v which tell me where hte hit lies inside the triangle
        let edge1 = v1 - v0;
        let edge2 = v2 - v0;

        // moller-trumbore intersection
        let h = ray.direction.cross(edge2);
        let a = edge1.dot(h);

        // ray is parallel to triangle
        if a.abs() < 1e-6 {
            return None;
        }

        let f = 1.0 / a;
        let s = ray.origin - v0;

        // barycentric coordinate u
        let u = f * s.dot(h);

        if u < 0.0 || u > 1.0 {
            return None;
        }

        let q = s.cross(edge1);

        // barycentric coordinate v
        let v = f * ray.direction.dot(q);

        if v < 0.0 || u + v > 1.0 {
            return None;
        }

        // distance along the ray
        let t = f * edge2.dot(q);

        if t < t_min || t > t_max {
            return None;
        }

        let point = ray.evaluate(t);

        // weights to tell me how close the hit point is to each triangle corner
        let w = 1.0 - u - v;

        let [n0, n1, n2] = self.triangle_normals(triangle);

        // blend 3 vertex normals based on where the ray hit the triangle to create smooth transition
        let normal = (n0 * w + n1 * u + n2 * v).normalize();

        Some((t, point, normal))
    }
}

impl Shape for PolyMesh {
    fn hit(&self, ray: &Ray, t_min: f32, t_max: f32) -> Option<Intersection<'_>> {
        let mut closest_hit: Option<Intersection> = None;
        let mut closest_so_far = t_max;

        // linear search through every triangle
        for triangle in &self.triangles {
            if let Some((t, point, normal)) =
                self.hit_triangle(ray, triangle, t_min, closest_so_far)
            {
                closest_so_far = t;

                closest_hit = Some(Intersection {
                    t,
                    point,
                    normal,
                    material: &self.material,
                    texture_sample: None,
                });
            }
        }

        closest_hit
    }
}
