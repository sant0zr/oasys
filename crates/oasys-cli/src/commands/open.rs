use std::path::Path;

use crate::output;

pub fn execute(path: &Path) -> Result<(), String> {
    let metadata = std::fs::metadata(path)
        .map_err(|error| format!("Could not open '{}': {error}", path.display()))?;

    if metadata.is_file() {
        output::success(&format!("File detected: {}", path.display()));

        output::info("Preparing file for editing...");
    } else if metadata.is_dir() {
        output::success(&format!("Directory detected: {}", path.display()));

        output::info("Preparing project workspace...");
    } else {
        return Err(format!(
            "'{}' is not a supported file or directory.",
            path.display()
        ));
    }

    output::info("Editor interface is not available yet.");

    Ok(())
}
