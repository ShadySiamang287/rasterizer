use std::ops::{Mul, Sub};

#[derive(Copy, Clone)]
pub struct Float3 {
    pub x: f32,
    pub y: f32,
    pub z: f32
}

impl Mul for Float3{
    type Output = f32;

    // scalar product
    fn mul(self, other: Self) -> f32{
        self.x * other.x + self.y * other.y + self.z * other.z
    }
}

impl Sub for Float3{
    type Output = Self;

    fn sub(self, other: Self) -> Self{
        Self{ x: self.x - other.x, y: self.y - other.y, z: self.z - other.z}
    }
}

pub fn point_in_triangle(a: Float3, b: Float3, c: Float3, point: Float3) -> bool{
    let v0: Float3 = c - a;
    let v1: Float3 = b - a;
    let v2: Float3 = point - a;


    let d00 = v0 * v0;
    let d01 = v0 * v1;
    let d11 = v1 * v1;
    let d20 = v2 * v0;
    let d21 = v2 * v1;

    let denom = d00 * d11 - d01 * d01;

    let u = (d11 * d20 - d01 * d21) / denom;
    let v = (d00 * d21 - d01 * d20) / denom;

    return u >= 0.0 && v >= 0.0 && (u + v) <= 1.0
}