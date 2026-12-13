use std::path::Path;

use crate::output;

pub fn execute(path: &Path) -> Result<(), String> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("Could not access '{}': {error}", path.display()))?;

    if metadata.is_file() {
        output::success(&format!("File found: {}", path.display()));
    } else if metadata.is_dir() {
        output::success(&format!("Directory found: {}", path.display()));
    } else {
        return Err("The specified path is not a regular file or directory.".into());
    }

    output::info("The editor interface is not available yet.");

    Ok(())
}
