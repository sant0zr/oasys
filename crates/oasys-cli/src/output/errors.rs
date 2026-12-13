use clap::error::ErrorKind;

pub fn parse_error(kind: ErrorKind) -> &'static str {
    match kind {
        ErrorKind::UnknownArgument => {
            "Unknown argument. Use `oasys --help` to see available options."
        }

        ErrorKind::InvalidSubcommand => {
            "Unknown command. Use `oasys --help` to see available commands."
        }

        ErrorKind::MissingRequiredArgument => {
            "A required argument is missing. Check the command usage with `--help`."
        }

        ErrorKind::InvalidValue => "Invalid value provided. Check the command documentation.",

        _ => "Invalid command or arguments. Use `oasys --help` for assistance.",
    }
}
