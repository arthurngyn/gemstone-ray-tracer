use std::fs::File;
use std::io::{BufRead, BufReader};

use glam::Vec3;

use crate::material::Material;
use crate::polymesh::{PolyMesh, Triangle};

pub fn load_obj(path: &str, material: Material) -> PolyMesh {
    let file = File::open(path)
        .expect("Failed to open OBJ file");

    let reader = BufReader::new(file);

    let mut vertices: Vec<Vec3> = Vec::new();
    let mut normals: Vec<Vec3> = Vec::new();
    let mut triangles: Vec<Triangle> = Vec::new();

    for line in reader.lines() {
        let line = line.expect("Failed to read OBJ line");

        let parts: Vec<&str> = line.split_whitespace().collect();

        if parts.is_empty() {
            continue;
        }

        
        match parts[0] {

            // vertices 
            "v" => {
                let x: f32 = parts[1].parse().unwrap();
                let y: f32 = parts[2].parse().unwrap();
                let z: f32 = parts[3].parse().unwrap();

                vertices.push(Vec3::new(x, y, z));
            }
            // normals
            "vn" => {
                let x: f32 = parts[1].parse().unwrap();
                let y: f32 = parts[2].parse().unwrap();
                let z: f32 = parts[3].parse().unwrap();

                normals.push(Vec3::new(x, y, z).normalize());
            }
            // triangle indicies 
            "f" => {
                if parts.len() != 4 {
                    panic!("Only triangle faces are supported");
                }

                let mut vertex_indices = [0usize; 3];
                let mut normal_indices = [0usize; 3];

                for i in 0..3 {
                    let face_parts: Vec<&str> =
                        parts[i + 1].split('/').collect();

                    let vertex_index: usize =
                        face_parts[0].parse().unwrap();

                    let normal_index: usize =
                        face_parts[2].parse().unwrap();
                    
                        // obj indexing starts at 1 while rust vectors start at 0
                    vertex_indices[i] = vertex_index - 1;
                    normal_indices[i] = normal_index - 1;
                }

                triangles.push(Triangle {
                    vertex_indices,
                    normal_indices,
                });
            }

            _ => {
                
            }
        }
    }

    PolyMesh::new(
        vertices,
        normals,
        triangles,
        material,
    )
}