use rasterizer::loaders::load_obj_file;
use rasterizer::maths::{Float2, Float3, point_in_triangle};
use rasterizer::renderer::RenderTarget;
use rasterizer::mesh::Mesh;

//peak
fn render(model: &mut Mesh, target: &mut RenderTarget){
    for i in (0..model.indices.len()).step_by(3){
        let a: Float2 = model.vertices[model.indices[i] as usize].to_screen(target.size);
        let b: Float2 = model.vertices[model.indices[i + 1] as usize].to_screen(target.size);
        let c: Float2 = model.vertices[model.indices[i + 2] as usize].to_screen(target.size);
        let min_y = a.x.min(b.x).min(c.x);
        let min_x = a.y.min(b.y).min(c.y);
        let max_x = a.x.max(b.x).max(c.x);
        let max_y = a.y.max(b.y).max(c.y);

        let block_start_x = min_x.clamp(0.0, (target.width - 1) as f32) as i32;
        let block_start_y = min_y.clamp(0.0, (target.height - 1) as f32) as i32;
        let block_end_x = max_x.clamp(0.0, (target.width - 1) as f32) as i32;
        let block_end_y = max_y.clamp(0.0, (target.height - 1) as f32) as i32;

        for y in block_start_y..block_end_y{
            for x in block_start_x..block_end_x{
                if !point_in_triangle(a, b, c, Float2{x: x as f32, y: y as f32}){
                    continue;
                }
                target.colour_buffer[y as usize][x as usize] = Float3{x: 255.0, y: 0.0, z: 255.0};
            }
        }
    }
}

fn create_test_image(){
    let mut target: RenderTarget = RenderTarget::new(64, 64);

    let mut model = load_obj_file("resources/cube.obj");

    render(&mut model, &mut target);  

    target.write_image_to_file("art".to_string());
}

fn main() {
    create_test_image();
    println!("Hello, world!");
}
