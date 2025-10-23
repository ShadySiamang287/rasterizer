use crate::maths::{Float3, Float2};

use std::fs::File;
use std::io::{Write, BufWriter};

pub struct RenderTarget {
    pub width: i32,
    pub height: i32,
    pub colour_buffer: Vec<Vec<Float3>>,
    pub size: Float2
}

impl RenderTarget{
    pub fn new(w: i32, h: i32) -> Self{
        let colour_buffer = vec![vec![Float3 { x: 0.0, y: 0.0, z: 0.0 }; w as usize]; h as usize];
        Self{
            width: w,
            height: h,
            colour_buffer: colour_buffer,
            size: Float2{x: w as f32, y: h as f32}
        }
    }

    pub fn write_image_to_file(&mut self, name: String) {
        let file = File::create(name + ".bmp").expect("Cant create file");
        let mut writer = BufWriter::new(file);

        let byte_count: [u32; 3] = [14, 40, (self.width * self.height * 4) as u32];

        //headers
        let _ = writer.write_all(b"BM"); // start header

        let total_file_size = byte_count[0] + byte_count[1] + byte_count[2];
        let _ = writer.write_all(&total_file_size.to_le_bytes()); // total file size
        let _ = writer.write_all(&0u32.to_le_bytes()); //unused

        let data_offset = byte_count[0] + byte_count[1];
        let _ = writer.write_all(&data_offset.to_le_bytes()); // data offset from the start
        let _ = writer.write_all(&byte_count[1].to_le_bytes()); // DIP header size
        let _ = writer.write_all(&self.width.to_le_bytes()); // width
        let _ = writer.write_all(&self.height.to_le_bytes()); // height
        let _ = writer.write_all(&1u16.to_le_bytes()); //number of colour planes
        let _ = writer.write_all(&(8 * 4u16).to_le_bytes()); //bits per pixel RGBA
        let _ = writer.write_all(&0u32.to_le_bytes()); //nocompression
        let _ = writer.write_all(&byte_count[2].to_le_bytes());// data size
        let _ = writer.write_all(&[0u8; 16]); // resolution and pallete info & 16 bytes place holder

        //data
        for row in self.colour_buffer.iter(){
            for col in row.iter(){
                let r = (col.z * 255.0) as u8;
                let g = (col.y * 255.0) as u8;
                let b = (col.x * 255.0) as u8;

                let _= writer.write_all(&[r, g, b, 0]);
            }
        }

        let _ = writer.flush();
    }
}