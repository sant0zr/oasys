fn main() {
    if let Err(error) = oasys_cli::run() {
        oasys_cli::output::error(&error);
        std::process::exit(1);
    }
}
