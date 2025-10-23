use std::fs::File;
use std::io::{Write, BufWriter};

use rasterizer::loaders::load_obj_file;
use rasterizer::maths::{Float3, point_in_triangle};


fn write_image_to_file(image: [[Float3; 64]; 64], name: String) {
    let file = File::create(name + ".bmp").expect("Cant create file");
    let mut writer = BufWriter::new(file);

    let width: u32 = image[0].len() as u32;
    let height: u32 = image.len() as u32;

    let byte_count: [u32; 3] = [14, 40, (width * height * 4) as u32];

    //headers
    let _ = writer.write_all(b"BM"); // start header

    let total_file_size = byte_count[0] + byte_count[1] + byte_count[2];
    let _ = writer.write_all(&total_file_size.to_le_bytes()); // total file size
    let _ = writer.write_all(&0u32.to_le_bytes()); //unused

    let data_offset = byte_count[0] + byte_count[1];
    let _ = writer.write_all(&data_offset.to_le_bytes()); // data offset from the start
    let _ = writer.write_all(&byte_count[1].to_le_bytes()); // DIP header size
    let _ = writer.write_all(&width.to_le_bytes()); // width
    let _ = writer.write_all(&height.to_le_bytes()); // height
    let _ = writer.write_all(&1u16.to_le_bytes()); //number of colour planes
    let _ = writer.write_all(&(8 * 4u16).to_le_bytes()); //bits per pixel RGBA
    let _ = writer.write_all(&0u32.to_le_bytes()); //nocompression
    let _ = writer.write_all(&byte_count[2].to_le_bytes());// data size
    let _ = writer.write_all(&[0u8; 16]); // resolution and pallete info & 16 bytes place holder

    //data
    for row in image.iter(){
        for col in row.iter(){
            let r = (col.z * 255.0) as u8;
            let g = (col.y * 255.0) as u8;
            let b = (col.x * 255.0) as u8;

            let _= writer.write_all(&[r, g, b, 0]);
        }
    }

    let _ = writer.flush();
}


fn create_test_image(){
    const WIDTH: usize = 64;
    const HEIGHT: usize = 64;

    let mut image: [[Float3; WIDTH]; HEIGHT]= [[Float3{x: 0.0, y: 0.0, z: 0.0}; WIDTH];HEIGHT];
    
    let p1 = Float3{x: 0.0, y: 0.0, z:0.0};
    let p2 = Float3{x: 10.0, y: 30.0, z:-10.0};   
    let p3 = Float3{x: 15.0, y: 15.0, z:0.0};
    let model = load_obj_file("resources/cube.obj");

    for y in 0..HEIGHT - 1{
        for x in 0..WIDTH - 1{
            let r: f32;
            let g: f32;
            let b: f32;
            if point_in_triangle(p1, p3, p2, Float3 { x: x as f32, y: y as f32, z: 0.0 }){
                r = 0.0;
                g = 0.0;
                b = 255.0
            } else {
                r  = x as f32 / (WIDTH as f32 - 1.0);
                g = y as f32 / (HEIGHT as f32 - 1.0);
                b = 0.0;
            }


            image[y][x] = Float3 { x: r, y: g, z: b };
        }
    }    

    write_image_to_file(image, "art".to_string());
}

fn main() {
    create_test_image();
    println!("Hello, world!");
}
