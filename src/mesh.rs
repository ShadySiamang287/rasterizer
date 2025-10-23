use crate::maths::Float3;

pub struct Vertex{
    pub position: Float3
}

pub struct Mesh{
    pub vertices: Vec<Vertex>,
    pub indices: Vec<u32>,
}

impl Mesh{
    pub fn new() -> Mesh{
        return Mesh{vertices: Vec::new(), indices: Vec::new()};
    }
}

