# OBJ File Reader - Graphics Project

A Rust-based OBJ file reader and graphics application built with Raylib.

## Features

- **Complete OBJ File Parser**: Reads and parses Wavefront OBJ files with support for:
  - Vertices (v)
  - Vertex normals (vn) 
  - Texture coordinates (vt)
  - Faces (f) with vertex/texture/normal indices
  - Materials from MTL files
  - Groups (g) and objects (o)

- **Console Output**: Displays comprehensive information about loaded OBJ files:
  - List of vertices with coordinates
  - Surface normals
  - Texture coordinates
  - Material properties (ambient, diffuse, specular, shininess, transparency)
  - Face connectivity information
  - Summary statistics

- **Graphics Display**: Basic graphics window using Raylib with line drawing capabilities

## Project Structure

```
src/
├── main.rs          # Main application entry point
├── obj_parser.rs    # OBJ file parsing logic
├── framebuffer.rs   # Framebuffer management
└── line.rs          # Line drawing functions

assets/
└── Tree1.obj        # Sample OBJ file (tree model)

Cargo.toml           # Project configuration
```

## Usage

1. **Run with provided sample**:
   ```bash
   cargo run
   ```
   This will automatically load `Tree1.obj` from the `assets/` folder.

2. **Use your own OBJ file**:
   - Place your `.obj` file in the `assets/` folder
   - Run `cargo run` - it will automatically detect and load the file

3. **Sample output format**:
   ```
   === INFORMACIÓN DEL ARCHIVO OBJ ===

   VECTORES (8 elementos):
     v1: (-1.000, -1.000, 1.000)
     v2: (1.000, -1.000, 1.000)
     ...

   MATERIALES (3 elementos):
     Material: Red
       Ambiente (Ka): (0.200, 0.000, 0.000)
       Difuso (Kd): (0.800, 0.000, 0.000)
       ...

   NORMALES: ...
   CARAS: ...
   ```

## Dependencies

- **raylib**: Graphics library for window management and rendering
- **std**: Standard Rust libraries for file I/O and collections

## Building

```bash
# Build the project
cargo build

# Run the project
cargo run

# Build for release
cargo build --release
```

## Supported OBJ Features

- ✅ Vertices (v x y z)
- ✅ Vertex normals (vn x y z)  
- ✅ Texture coordinates (vt u v)
- ✅ Faces (f v1/vt1/vn1 v2/vt2/vn2 ...)
- ✅ Material libraries (mtllib filename.mtl)
- ✅ Material usage (usemtl material_name)
- ✅ Groups (g group_name)
- ✅ Objects (o object_name)
- ✅ Comments (# comment text)

## MTL Material Properties

- ✅ Ambient color (Ka r g b)
- ✅ Diffuse color (Kd r g b)
- ✅ Specular color (Ks r g b)
- ✅ Shininess (Ns value)
- ✅ Transparency (d value)
- ✅ Illumination model (illum value)
- ✅ Texture maps (map_Kd filename)

## Example Files

The project includes a sample tree model (`Tree1.obj`) created in Blender, demonstrating a complex 3D object with multiple vertices, faces, and materials.

## License

This project is for educational purposes.