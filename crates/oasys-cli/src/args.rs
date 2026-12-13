use clap::{Parser, Subcommand};
use std::path::PathBuf;

#[derive(Debug, Parser)]
#[command(
    name = "oasys",
    version,
    about = "A modern, fast, and customizable code editor for the terminal.",
    long_about = "Oasys is a modern, fast, and customizable terminal-based code editor, developed in Rust.",
    after_help = "Run `oasys <COMMAND> --help` for more information about a command."
)]
pub struct Cli {
    /// File or directory to open
    #[arg(value_name = "PATH")]
    pub path: Option<PathBuf>,

    #[command(subcommand)]
    pub command: Option<Commands>,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    New {
        #[arg(value_name = "PATH")]
        path: PathBuf,
    },

    Doctor,

    Info,
}
