mod framebuffer;
mod line;
mod obj_parser;

use raylib::prelude::*;
use framebuffer::Framebuffer;
use line::line;
use obj_parser::ObjData;

fn main() {
    // First, try to load and display OBJ file information
    println!("🔍 Buscando archivos OBJ...\n");
    
    // Check for OBJ files in assets folder first, then current directory
    let mut obj_files = find_obj_files("assets");
    if obj_files.is_empty() {
        obj_files = find_obj_files(".");
    }
    
    let obj_filename = if !obj_files.is_empty() {
        println!("✅ Encontrado archivo OBJ: {}", obj_files[0]);
        obj_files[0].clone()
    } else {
        println!("❌ No se encontraron archivos .obj en assets/ ni en el directorio actual.");
        println!("💡 Creando archivo de ejemplo...\n");
        
        // Create a sample OBJ file for demonstration
        create_sample_obj_file("sample.obj");
        println!("✅ Se creó un archivo de ejemplo 'sample.obj' para demostración.\n");
        "sample.obj".to_string()
    };
    
    println!("📂 Cargando archivo: {}\n", obj_filename);
    
    match ObjData::load_from_file(&obj_filename) {
        Ok(obj_data) => {
            obj_data.print_summary();
        }
        Err(e) => {
            println!("❌ Error al cargar el archivo OBJ: {}", e);
            return;
        }
    }
    
    println!("\n🎮 Iniciando aplicación gráfica...\n");

    let window_width = 800;
    let window_height = 600;

    let framebuffer_width = 800;
    let framebuffer_height = 600;

    let (mut window, raylib_thread) = raylib::init()
        .size(window_width, window_height)
        .title("OBJ Viewer - Graficas")
        .log_level(TraceLogLevel::LOG_WARNING)
        .resizable()  // Enable window resizing
        .build();
        

    let mut framebuffer = Framebuffer::new(framebuffer_width, framebuffer_height, Color::BLACK);

    framebuffer.set_background_color(Color::new(50,50,100,255));
    framebuffer.clear();
    
    // Function to draw the lines
    let draw_lines = |fb: &mut Framebuffer| {
        fb.set_current_color(Color::GREEN);
        line(fb, Vector2::new(100.0, 100.0), Vector2::new(fb.width() as f32 - 100.0, fb.height() as f32 - 100.0));

        fb.set_current_color(Color::RED);
        line(fb, Vector2::new(100.0, fb.height() as f32 - 100.0), Vector2::new(fb.width() as f32 - 100.0, 100.0));

        fb.set_current_color(Color::BLUE);
        line(fb, Vector2::new(200.0, fb.height() as f32 - 200.0), Vector2::new(fb.width() as f32 + 100.0, 200.0));
    };
    
    draw_lines(&mut framebuffer);

    while !window.window_should_close(){
        // Check if window was resized
        let current_width = window.get_screen_width();
        let current_height = window.get_screen_height();
        
        if current_width != framebuffer.width() || current_height != framebuffer.height() {
            // Resize the framebuffer to match the new window size
            framebuffer.resize(current_width as u32, current_height as u32);
            framebuffer.clear();
            draw_lines(&mut framebuffer);
        }
        
        framebuffer.swap_buffers(&mut window, &raylib_thread);
    }
}

// Helper function to find OBJ files in a directory
fn find_obj_files(dir_path: &str) -> Vec<String> {
    use std::fs;
    let mut obj_files = Vec::new();
    
    if let Ok(entries) = fs::read_dir(dir_path) {
        for entry in entries {
            if let Ok(entry) = entry {
                let path = entry.path();
                if let Some(extension) = path.extension() {
                    if extension == "obj" {
                        if let Some(path_str) = path.to_str() {
                            obj_files.push(path_str.to_string());
                        }
                    }
                }
            }
        }
    }
    
    obj_files
}

// Create a sample OBJ file for demonstration
fn create_sample_obj_file(filename: &str) {
    use std::fs::File;
    use std::io::Write;
    
    let sample_content = r#"# Sample OBJ file - Simple cube
# Created for demonstration purposes

# Material library
mtllib sample.mtl

# Object name
o Cube

# Vertices (8 vertices of a cube)
v -1.0 -1.0  1.0
v  1.0 -1.0  1.0
v  1.0  1.0  1.0
v -1.0  1.0  1.0
v -1.0 -1.0 -1.0
v  1.0 -1.0 -1.0
v  1.0  1.0 -1.0
v -1.0  1.0 -1.0

# Texture coordinates
vt 0.0 0.0
vt 1.0 0.0
vt 1.0 1.0
vt 0.0 1.0

# Vertex normals
vn  0.0  0.0  1.0
vn  0.0  0.0 -1.0
vn  0.0  1.0  0.0
vn  0.0 -1.0  0.0
vn  1.0  0.0  0.0
vn -1.0  0.0  0.0

# Use material
usemtl Red

# Faces (6 faces of the cube)
# Front face
f 1/1/1 2/2/1 3/3/1 4/4/1
# Back face
f 8/1/2 7/2/2 6/3/2 5/4/2
# Top face
f 4/1/3 3/2/3 7/3/3 8/4/3
# Bottom face
f 1/1/4 5/2/4 6/3/4 2/4/4
# Right face
f 2/1/5 6/2/5 7/3/5 3/4/5
# Left face
f 5/1/6 1/2/6 4/3/6 8/4/6

# Group
g CubeGroup
"#;

    if let Ok(mut file) = File::create(filename) {
        let _ = file.write_all(sample_content.as_bytes());
    }
    
    // Also create a sample MTL file
    let mtl_content = r#"# Sample MTL file - Materials for the cube

newmtl Red
Ka 0.2 0.0 0.0
Kd 0.8 0.0 0.0
Ks 1.0 1.0 1.0
Ns 32.0
d 1.0
illum 2

newmtl Blue  
Ka 0.0 0.0 0.2
Kd 0.0 0.0 0.8
Ks 1.0 1.0 1.0
Ns 32.0
d 1.0
illum 2

newmtl Green
Ka 0.0 0.2 0.0
Kd 0.0 0.8 0.0
Ks 1.0 1.0 1.0
Ns 32.0
d 1.0
illum 2
"#;

    if let Ok(mut file) = File::create("sample.mtl") {
        let _ = file.write_all(mtl_content.as_bytes());
    }
}
