use crate::output;

pub fn execute() {
    output::info("Oasys - Terminal Code Editor");
    output::info(concat!("Version: ", env!("CARGO_PKG_VERSION")));
    output::info("Built with Rust.");
}
