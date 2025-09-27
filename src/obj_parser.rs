use std::fs::File;
use std::io::{BufRead, BufReader};
use std::collections::HashMap;

#[derive(Debug, Clone)]
pub struct Vector3 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Vector3 {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Vector3 { x, y, z }
    }
}

#[derive(Debug, Clone)]
pub struct Vector2 {
    pub u: f32,
    pub v: f32,
}

impl Vector2 {
    pub fn new(u: f32, v: f32) -> Self {
        Vector2 { u, v }
    }
}

#[derive(Debug, Clone)]
pub struct Normal {
    pub x: f32,
    pub y: f32,
    pub z: f32,
}

impl Normal {
    pub fn new(x: f32, y: f32, z: f32) -> Self {
        Normal { x, y, z }
    }
}

#[derive(Debug, Clone)]
pub struct Material {
    pub name: String,
    pub ambient: Option<Vector3>,    // Ka
    pub diffuse: Option<Vector3>,    // Kd
    pub specular: Option<Vector3>,   // Ks
    pub shininess: Option<f32>,      // Ns
    pub transparency: Option<f32>,   // d or Tr
    pub illumination_model: Option<i32>, // illum
    pub texture_map: Option<String>, // map_Kd
}

impl Material {
    pub fn new(name: String) -> Self {
        Material {
            name,
            ambient: None,
            diffuse: None,
            specular: None,
            shininess: None,
            transparency: None,
            illumination_model: None,
            texture_map: None,
        }
    }
}

#[derive(Debug)]
pub struct Face {
    pub vertices: Vec<usize>,
    pub normals: Vec<Option<usize>>,
    pub texture_coords: Vec<Option<usize>>,
}

impl Face {
    pub fn new() -> Self {
        Face {
            vertices: Vec::new(),
            normals: Vec::new(),
            texture_coords: Vec::new(),
        }
    }
}

#[derive(Debug)]
pub struct ObjData {
    pub vertices: Vec<Vector3>,
    pub normals: Vec<Normal>,
    pub texture_coords: Vec<Vector2>,
    pub faces: Vec<Face>,
    pub materials: HashMap<String, Material>,
    pub groups: Vec<String>,
    pub objects: Vec<String>,
    pub current_material: Option<String>,
}

impl ObjData {
    pub fn new() -> Self {
        ObjData {
            vertices: Vec::new(),
            normals: Vec::new(),
            texture_coords: Vec::new(),
            faces: Vec::new(),
            materials: HashMap::new(),
            groups: Vec::new(),
            objects: Vec::new(),
            current_material: None,
        }
    }

    pub fn load_from_file(filename: &str) -> Result<Self, Box<dyn std::error::Error>> {
        let file = File::open(filename)?;
        let reader = BufReader::new(file);
        let mut obj_data = ObjData::new();

        for line in reader.lines() {
            let line = line?;
            let line = line.trim();

            if line.is_empty() || line.starts_with('#') {
                continue;
            }

            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.is_empty() {
                continue;
            }

            match parts[0] {
                "v" => {
                    // Vertex
                    if parts.len() >= 4 {
                        let x = parts[1].parse::<f32>()?;
                        let y = parts[2].parse::<f32>()?;
                        let z = parts[3].parse::<f32>()?;
                        obj_data.vertices.push(Vector3::new(x, y, z));
                    }
                }
                "vn" => {
                    // Vertex normal
                    if parts.len() >= 4 {
                        let x = parts[1].parse::<f32>()?;
                        let y = parts[2].parse::<f32>()?;
                        let z = parts[3].parse::<f32>()?;
                        obj_data.normals.push(Normal::new(x, y, z));
                    }
                }
                "vt" => {
                    // Texture coordinate
                    if parts.len() >= 3 {
                        let u = parts[1].parse::<f32>()?;
                        let v = parts[2].parse::<f32>()?;
                        obj_data.texture_coords.push(Vector2::new(u, v));
                    }
                }
                "f" => {
                    // Face
                    let mut face = Face::new();
                    for i in 1..parts.len() {
                        let vertex_data: Vec<&str> = parts[i].split('/').collect();
                        
                        // Vertex index (1-based, convert to 0-based)
                        if let Ok(v_idx) = vertex_data[0].parse::<usize>() {
                            face.vertices.push(v_idx - 1);
                        }
                        
                        // Texture coordinate index
                        if vertex_data.len() > 1 && !vertex_data[1].is_empty() {
                            if let Ok(vt_idx) = vertex_data[1].parse::<usize>() {
                                face.texture_coords.push(Some(vt_idx - 1));
                            } else {
                                face.texture_coords.push(None);
                            }
                        } else {
                            face.texture_coords.push(None);
                        }
                        
                        // Normal index
                        if vertex_data.len() > 2 && !vertex_data[2].is_empty() {
                            if let Ok(vn_idx) = vertex_data[2].parse::<usize>() {
                                face.normals.push(Some(vn_idx - 1));
                            } else {
                                face.normals.push(None);
                            }
                        } else {
                            face.normals.push(None);
                        }
                    }
                    obj_data.faces.push(face);
                }
                "g" => {
                    // Group
                    if parts.len() > 1 {
                        obj_data.groups.push(parts[1].to_string());
                    }
                }
                "o" => {
                    // Object
                    if parts.len() > 1 {
                        obj_data.objects.push(parts[1].to_string());
                    }
                }
                "usemtl" => {
                    // Use material
                    if parts.len() > 1 {
                        obj_data.current_material = Some(parts[1].to_string());
                    }
                }
                "mtllib" => {
                    // Material library - we'll load materials from MTL file
                    if parts.len() > 1 {
                        let mtl_filename = parts[1];
                        // Try to load MTL file from the same directory
                        if let Some(parent_dir) = std::path::Path::new(filename).parent() {
                            let mtl_path = parent_dir.join(mtl_filename);
                            if let Ok(materials) = load_mtl_file(mtl_path.to_str().unwrap()) {
                                for (name, material) in materials {
                                    obj_data.materials.insert(name, material);
                                }
                            }
                        }
                    }
                }
                _ => {
                    // Ignore unknown commands
                }
            }
        }

        Ok(obj_data)
    }

    pub fn print_summary(&self) {
        println!("=== INFORMACIÓN DEL ARCHIVO OBJ ===\n");
        
        println!("VECTORES ({} elementos):", self.vertices.len());
        for (i, vertex) in self.vertices.iter().enumerate() {
            println!("  v{}: ({:.3}, {:.3}, {:.3})", i + 1, vertex.x, vertex.y, vertex.z);
        }
        println!();

        if !self.normals.is_empty() {
            println!("NORMALES ({} elementos):", self.normals.len());
            for (i, normal) in self.normals.iter().enumerate() {
                println!("  vn{}: ({:.3}, {:.3}, {:.3})", i + 1, normal.x, normal.y, normal.z);
            }
            println!();
        }

        if !self.texture_coords.is_empty() {
            println!("COORDENADAS DE TEXTURA ({} elementos):", self.texture_coords.len());
            for (i, tex_coord) in self.texture_coords.iter().enumerate() {
                println!("  vt{}: ({:.3}, {:.3})", i + 1, tex_coord.u, tex_coord.v);
            }
            println!();
        }

        if !self.materials.is_empty() {
            println!("MATERIALES ({} elementos):", self.materials.len());
            for (name, material) in &self.materials {
                println!("  Material: {}", name);
                if let Some(ambient) = &material.ambient {
                    println!("    Ambiente (Ka): ({:.3}, {:.3}, {:.3})", ambient.x, ambient.y, ambient.z);
                }
                if let Some(diffuse) = &material.diffuse {
                    println!("    Difuso (Kd): ({:.3}, {:.3}, {:.3})", diffuse.x, diffuse.y, diffuse.z);
                }
                if let Some(specular) = &material.specular {
                    println!("    Especular (Ks): ({:.3}, {:.3}, {:.3})", specular.x, specular.y, specular.z);
                }
                if let Some(shininess) = material.shininess {
                    println!("    Brillo (Ns): {:.3}", shininess);
                }
                if let Some(transparency) = material.transparency {
                    println!("    Transparencia (d): {:.3}", transparency);
                }
                if let Some(texture) = &material.texture_map {
                    println!("    Textura: {}", texture);
                }
            }
            println!();
        }

        if !self.faces.is_empty() {
            println!("CARAS ({} elementos):", self.faces.len());
            for (i, face) in self.faces.iter().take(10).enumerate() { // Show only first 10 faces
                print!("  f{}: vertices [", i + 1);
                for (j, &v_idx) in face.vertices.iter().enumerate() {
                    if j > 0 { print!(", "); }
                    print!("{}", v_idx + 1);
                }
                print!("]");
                
                if face.normals.iter().any(|n| n.is_some()) {
                    print!(", normales [");
                    for (j, &n_idx) in face.normals.iter().enumerate() {
                        if j > 0 { print!(", "); }
                        match n_idx {
                            Some(idx) => print!("{}", idx + 1),
                            None => print!("-"),
                        }
                    }
                    print!("]");
                }
                
                if face.texture_coords.iter().any(|t| t.is_some()) {
                    print!(", texturas [");
                    for (j, &t_idx) in face.texture_coords.iter().enumerate() {
                        if j > 0 { print!(", "); }
                        match t_idx {
                            Some(idx) => print!("{}", idx + 1),
                            None => print!("-"),
                        }
                    }
                    print!("]");
                }
                println!();
            }
            if self.faces.len() > 10 {
                println!("  ... y {} caras más", self.faces.len() - 10);
            }
            println!();
        }

        if !self.groups.is_empty() {
            println!("GRUPOS ({} elementos):", self.groups.len());
            for group in &self.groups {
                println!("  {}", group);
            }
            println!();
        }

        if !self.objects.is_empty() {
            println!("OBJETOS ({} elementos):", self.objects.len());
            for object in &self.objects {
                println!("  {}", object);
            }
            println!();
        }

        println!("=== RESUMEN ===");
        println!("Vértices: {}", self.vertices.len());
        println!("Normales: {}", self.normals.len());
        println!("Coordenadas de textura: {}", self.texture_coords.len());
        println!("Caras: {}", self.faces.len());
        println!("Materiales: {}", self.materials.len());
        println!("Grupos: {}", self.groups.len());
        println!("Objetos: {}", self.objects.len());
    }
}

// Function to load MTL (Material Template Library) files
fn load_mtl_file(filename: &str) -> Result<HashMap<String, Material>, Box<dyn std::error::Error>> {
    let file = File::open(filename)?;
    let reader = BufReader::new(file);
    let mut materials = HashMap::new();
    let mut current_material: Option<Material> = None;

    for line in reader.lines() {
        let line = line?;
        let line = line.trim();

        if line.is_empty() || line.starts_with('#') {
            continue;
        }

        let parts: Vec<&str> = line.split_whitespace().collect();
        if parts.is_empty() {
            continue;
        }

        match parts[0] {
            "newmtl" => {
                // Save previous material
                if let Some(material) = current_material.take() {
                    materials.insert(material.name.clone(), material);
                }
                // Start new material
                if parts.len() > 1 {
                    current_material = Some(Material::new(parts[1].to_string()));
                }
            }
            "Ka" => {
                // Ambient color
                if let Some(ref mut material) = current_material {
                    if parts.len() >= 4 {
                        let r = parts[1].parse::<f32>().unwrap_or(0.0);
                        let g = parts[2].parse::<f32>().unwrap_or(0.0);
                        let b = parts[3].parse::<f32>().unwrap_or(0.0);
                        material.ambient = Some(Vector3::new(r, g, b));
                    }
                }
            }
            "Kd" => {
                // Diffuse color
                if let Some(ref mut material) = current_material {
                    if parts.len() >= 4 {
                        let r = parts[1].parse::<f32>().unwrap_or(0.0);
                        let g = parts[2].parse::<f32>().unwrap_or(0.0);
                        let b = parts[3].parse::<f32>().unwrap_or(0.0);
                        material.diffuse = Some(Vector3::new(r, g, b));
                    }
                }
            }
            "Ks" => {
                // Specular color
                if let Some(ref mut material) = current_material {
                    if parts.len() >= 4 {
                        let r = parts[1].parse::<f32>().unwrap_or(0.0);
                        let g = parts[2].parse::<f32>().unwrap_or(0.0);
                        let b = parts[3].parse::<f32>().unwrap_or(0.0);
                        material.specular = Some(Vector3::new(r, g, b));
                    }
                }
            }
            "Ns" => {
                // Shininess
                if let Some(ref mut material) = current_material {
                    if parts.len() >= 2 {
                        material.shininess = parts[1].parse::<f32>().ok();
                    }
                }
            }
            "d" | "Tr" => {
                // Transparency
                if let Some(ref mut material) = current_material {
                    if parts.len() >= 2 {
                        material.transparency = parts[1].parse::<f32>().ok();
                    }
                }
            }
            "illum" => {
                // Illumination model
                if let Some(ref mut material) = current_material {
                    if parts.len() >= 2 {
                        material.illumination_model = parts[1].parse::<i32>().ok();
                    }
                }
            }
            "map_Kd" => {
                // Texture map
                if let Some(ref mut material) = current_material {
                    if parts.len() >= 2 {
                        material.texture_map = Some(parts[1].to_string());
                    }
                }
            }
            _ => {
                // Ignore unknown commands
            }
        }
    }

    // Save the last material
    if let Some(material) = current_material {
        materials.insert(material.name.clone(), material);
    }

    Ok(materials)
}