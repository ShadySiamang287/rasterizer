use crate::{maths::Float3, mesh::{Mesh, Vertex}};
use std::fs::read_to_string;

pub fn load_obj_file(path: &str) -> Mesh{
    let mut mesh: Mesh = Mesh::new();

    assert!(path.ends_with(".obj"), "file must end with .obj");

    let lines = read_lines(&path);
    for line in lines.iter(){
        if line.starts_with("v "){
            let points: Vec<&str> = line.split(" ").collect();
            mesh.vertices.push(Vertex { position: (Float3{x: points[1].parse().unwrap(), y: points[2].parse().unwrap(), z: points[3].parse().unwrap()})});
        } else if line.starts_with("f ") {
            let verticies: Vec<&str> = line.split(" ").collect();
            for vertex in &verticies[1..]{
                let data: Vec<&str> = vertex.split("/").collect();
                mesh.indices.push(data[0].parse().unwrap());
            }
        }
    }

    return mesh;
}

fn read_lines(filename: &str) -> Vec<String>{
    read_to_string(filename).unwrap().lines().map(String::from).collect()
}