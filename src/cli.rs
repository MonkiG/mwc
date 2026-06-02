use std::path;
use std::env;

pub struct Cli {}

impl Cli {
    pub fn parse() -> Result<path::PathBuf, String> {
        let raw_path = env::args().nth(1).expect("No path given");
        let path= path::Path::new(&raw_path);


        if !path.exists() {
            return Err(format!("The path '{}' does not exist", raw_path));
        }

        Ok(path.to_path_buf())
    }
}