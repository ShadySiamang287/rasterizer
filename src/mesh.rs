use crate::maths::{Float3, Float2};

pub struct Vertex{
    pub position: Float3
}

impl Vertex{
    pub fn to_screen(&mut self, number_of_pixels: Float2) -> Float2{
        let scale: f32 = 5.0;
        let pixels_per_world_unit = number_of_pixels.y / scale;

        let pixel_offset:Float2 = Float2 { x: self.position.x, y: self.position.y }  * pixels_per_world_unit;
        return number_of_pixels / 2.0 + pixel_offset;
    }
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

