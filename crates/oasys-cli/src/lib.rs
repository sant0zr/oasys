pub mod args;
pub mod commands;
pub mod output;

use args::{Cli, Commands};
use clap::{Parser, error::ErrorKind};

pub fn run() -> Result<(), String> {
    let cli = match Cli::try_parse() {
        Ok(cli) => cli,

        Err(error) => match error.kind() {
            ErrorKind::DisplayHelp | ErrorKind::DisplayVersion => {
                print!("{error}");
                return Ok(());
            }

            _ => {
                return Err(output::errors::parse_error(error.kind()).to_string());
            }
        },
    };

    match cli.command {
        Some(Commands::New { path }) => {
            commands::new::execute(&path)?;
        }

        Some(Commands::Doctor) => {
            commands::doctor::execute();
        }

        Some(Commands::Info) => {
            commands::info::execute();
        }

        None => {
            if let Some(path) = cli.path {
                commands::open::execute(&path)?;
            } else {
                output::banner();

                output::info("Welcome to Oasys.");
                output::info("Use `oasys --help` to see available commands.");
            }
        }
    }

    Ok(())
}
