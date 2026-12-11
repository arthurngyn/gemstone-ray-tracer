use crate::material::Material;
use crate::polymesh::{PolyMesh, Triangle};
use glam::Vec3;
use std::f32::consts::TAU;

// definte the settings we need for a stone
#[derive(Clone, Copy)]
pub struct BrilliantCut {
    // we want to place corners of the gemstone around a cricle
    pub radius: f32,
    // flat top's size
    pub table_ratio: f32,
    // angle between the flat top and the widest edge
    pub crown_angle_degrees: f32,
    // angle between widest edge and bottom point
    pub pavilion_angle_degrees: f32,
    // turns the gemstone around the Y axis
    pub rotation_degrees: f32,
}

impl BrilliantCut {
    // build a closed stone at a specific position
    pub fn mesh(self, bottom: Vec3, material: Material) -> PolyMesh {
        // check if bottom contains valid finite coordinates
        assert!(bottom.is_finite());
        // check if radius is finite and greater than 0
        assert!(self.radius.is_finite() && self.radius > 0.0);
        // keep the flat top larger than 0 and smaller than the widest part
        assert!(self.table_ratio > 0.0 && self.table_ratio < 1.0);
        // both slopes must be positive and below 80 deg to avoid sharp vertical slopes
        assert!(self.crown_angle_degrees > 0.0 && self.crown_angle_degrees < 80.0);
        assert!(self.pavilion_angle_degrees > 0.0 && self.pavilion_angle_degrees < 80.0);
        // make sure teh rotation is a finite angle
        assert!(self.rotation_degrees.is_finite());

        // calculate the lower section's height
        let pavilion_height = self.radius * self.pavilion_angle_degrees.to_radians().tan();
        // girdle = thin band around the gemstone's widest part
        let girdle_thickness = self.radius * 0.035;
        // calculate the height between edge of flat top to widest edge
        let crown_height =
            self.radius * (1.0 - self.table_ratio) * self.crown_angle_degrees.to_radians().tan();
        let girdle_bottom = pavilion_height;
        let girdle_top = girdle_bottom + girdle_thickness;
        let table_height = girdle_top + crown_height;
        let rotation = self.rotation_degrees.to_radians();

        let mut vertices = Vec::new();
        // SECTION OUT ALL THE CORNERS
        // build the top ring and the upper and lower edges of the girdle
        for (count, radius, height) in [
            (8, self.radius * self.table_ratio, table_height),
            (16, self.radius, girdle_top),
            (16, self.radius, girdle_bottom),
        ] {
            // create each corner around the current ring
            for index in 0..count {
                // 360 / count create even spacing between corners
                let angle = rotation + TAU * index as f32 / count as f32;
                vertices
                    .push(bottom + Vec3::new(radius * angle.cos(), height, radius * angle.sin()));
            }
        }

        // remember the index where the bottom tip will be stored
        let tip = vertices.len();
        // add the bottom tip as the gemstone's final corner
        vertices.push(bottom);

        let mut faces = Vec::new();
        // create a triangle fan from corner 0 across the octagon
        for index in 1..7 {
            faces.push([0, index + 1, index]);
        }

        // BUILT TOP OF GEMSTONE
        // divide the crown into 8 sections, each section uses 2 table corners and 3 upper griddle corners
        // make 3 triangles faces
        for index in 0..8 {
            let next = (index + 1) % 8;
            // find the outer corner corresponding to the current top corner
            let edge = 8 + index * 2;
            // find the outer corner between the section's two end corners
            let middle = edge + 1;
            let next_edge = 8 + (index * 2 + 2) % 16;
            faces.push([index, next, middle]);
            faces.push([index, middle, edge]);
            faces.push([next, next_edge, middle]);
        }

        // BUILDING GIRDLE AND BOTTOM OF GEMSTONE
        for index in 0..16 {
            let next = (index + 1) % 16;
            // create a rectangle with two triangles to create padding for the girdle
            faces.push([8 + index, 8 + next, 24 + next]);
            faces.push([8 + index, 24 + next, 24 + index]);
            // connect this lower ring edge to the bottom tip
            faces.push([24 + index, 24 + next, tip]);
        }

        // SETTING UP NORMALS
        let interior = bottom + Vec3::Y * (table_height * 0.5);
        // store direction each face points
        let mut normals = Vec::new();
        // store the completed triangle with corners and normal indices
        let mut triangles = Vec::new();

        for mut face in faces {
            // get 3 corner positions for face
            let [a, b, c] = face.map(|index| vertices[index]);
            // calculate normal
            let mut normal = (b - a).cross(c - a).normalize();

            // check if the normal is facing inside the gem if inside then reverse
            if normal.dot((a + b + c) / 3.0 - interior) < 0.0 {
                face.swap(1, 2);
                normal = -normal;
            }

            let normal_index = normals.len();
            normals.push(normal);
            // create the completed triangle
            triangles.push(Triangle {
                vertex_indices: face,
                // give every corner the same normal
                normal_indices: [normal_index; 3],
            });
        }
        PolyMesh::new(vertices, normals, triangles, material)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::camera::Ray;
    use crate::shape::Shape;
    use std::collections::HashMap;
    #[test]
    fn gemstone_is_closed_and_has_outward_flat_normals() {
        let mesh = BrilliantCut {
            radius: 1.0,
            table_ratio: 0.55,
            crown_angle_degrees: 34.5,
            pavilion_angle_degrees: 40.75,
            rotation_degrees: 13.0,
        }
        .mesh(Vec3::ZERO, Material::gemstone(Vec3::ONE, 2.42, Vec3::ZERO));
        assert_eq!(mesh.vertices.len(), 41);
        assert_eq!(mesh.triangles.len(), 78);
        let mut edges = HashMap::new();
        let mut signed_volume = 0.0;
        for triangle in &mesh.triangles {
            let indices = triangle.vertex_indices;
            let [a, b, c] = mesh.triangle_vertices(triangle);
            let geometric_normal = (b - a).cross(c - a).normalize();
            let [first, second, third] = mesh.triangle_normals(triangle);
            assert!(geometric_normal.dot(first) > 0.999);
            assert_eq!(first, second);
            assert_eq!(second, third);
            signed_volume += a.dot(b.cross(c)) / 6.0;
            for (start, end) in [
                (indices[0], indices[1]),
                (indices[1], indices[2]),
                (indices[2], indices[0]),
            ] {
                let key = (start.min(end), start.max(end));
                let edge = edges.entry(key).or_insert((0, 0));
                edge.0 += 1;
                edge.1 += if start < end { 1 } else { -1 };
            }
        }
        assert!(
            edges
                .values()
                .all(|&(count, direction)| count == 2 && direction == 0)
        );
        assert!(signed_volume > 0.0);
        let entering = Ray::new(Vec3::new(0.1, 3.0, 0.1), -Vec3::Y);
        let top = mesh.hit(&entering, 0.0001, f32::MAX).unwrap();
        assert!(entering.direction.dot(top.normal) < 0.0);
        let leaving = Ray::new(Vec3::new(0.1, 0.6, 0.1), Vec3::Y);
        let exit = mesh.hit(&leaving, 0.0001, f32::MAX).unwrap();
        assert!(leaving.direction.dot(exit.normal) > 0.0);
    }
}
