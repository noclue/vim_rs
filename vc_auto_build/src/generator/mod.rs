use anyhow::Result;
use std::{io::Read, path::Path};

pub use dirs::DirectoryGenerator;
pub use enums::EnumGenerator;
pub use structs::StructGenerator;
pub use proxies::ProxyGenerator;

mod dirs;
mod enums;
mod structs;
mod proxies;


pub fn load_openapi<P: AsRef<Path>>(path: P) -> Result<openapi30::OpenAPI> {
    let mut file = std::fs::File::open(path)?;
    let mut data = String::new();
    file.read_to_string(&mut data)?;
    let openapi: openapi30::OpenAPI = serde_json::from_str(&data)?;
    Ok(openapi)
}

pub fn emit_bindings(vi_json_spec_path: &Path, root_folder: &Path) -> Result<()> {
    // let start_load = Instant::now();
    // let model = load_openapi(vi_json_spec_path)?;
    // println!("Time to load OpenAPI: {:?}", start_load.elapsed());
    // let vim_model = transform_model(&model)?;
    // generate_bindings(&vim_model, &*root_folder.join("vim_rs/src/"))?;
    // generate_field_data(&vim_model, &*root_folder.join("vim_macros/src/field_data.rs"))?;
    Ok(())
}
