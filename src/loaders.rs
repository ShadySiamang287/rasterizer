use crate::{maths::Float3, mesh::{Mesh, Vertex}};
use std::fs::read_to_string;

pub fn load_obj_file(path: &str) -> Mesh{
let mut mesh: Mesh = Mesh::new();

assert!(path.ends_with(".obj"), "file must end with .obj");

let lines = read_lines(&path);
for line in lines {
    if line.starts_with("v ") {
        let points: Vec<&str> = line.split_whitespace().collect();
        mesh.vertices.push(Vertex { 
            position: Float3 {
                x: points[1].parse().unwrap(),
                y: points[2].parse().unwrap(),
                z: points[3].parse().unwrap()
            }
        });
    } else if line.starts_with("f ") {
        let vertices: Vec<&str> = line.split_whitespace().collect();
        let face_indices: Vec<usize> = vertices[1..]
            .iter()
            .map(|v| {
                let data: Vec<&str> = v.split('/').collect();
                data[0].parse::<usize>().unwrap() - 1  // OBJ indices are 1-based
            })
            .collect();
        
        // Triangulate polygon (fan triangulation from first vertex)
        for i in 1..face_indices.len() - 1 {
            mesh.indices.push(face_indices[0] as u32);
            mesh.indices.push(face_indices[i] as u32);
            mesh.indices.push(face_indices[i + 1] as u32);
        }
    }
}

    return mesh;
}

fn read_lines(filename: &str) -> Vec<String>{
    read_to_string(filename).unwrap().lines().map(String::from).collect()
}