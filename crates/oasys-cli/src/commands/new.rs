use std::{
    fs::{self, OpenOptions},
    path::Path,
};

use crate::output;

pub fn execute(path: &Path) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent)
                .map_err(|error| format!("Could not create directory: {error}"))?;
        }
    }

    let file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)
        .map_err(|error| match error.kind() {
            std::io::ErrorKind::AlreadyExists => {
                format!("File already exists: {}", path.display())
            }
            _ => format!("Could not create file: {error}"),
        })?;

    drop(file);

    output::success(&format!("File created: {}", path.display()));

    Ok(())
}
