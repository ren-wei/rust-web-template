use std::{env, fs, path::Path};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut openapi = server_api::app::openapi();
    openapi.merge(server_api::admin::openapi());
    let json = serde_json::to_string_pretty(&openapi)?;

    match env::args().nth(1) {
        Some(output_path) => {
            if let Some(parent) = Path::new(&output_path).parent()
                && !parent.as_os_str().is_empty()
            {
                fs::create_dir_all(parent)?;
            }
            fs::write(output_path, json)?;
        },
        None => {
            println!("{json}");
        },
    }

    Ok(())
}
