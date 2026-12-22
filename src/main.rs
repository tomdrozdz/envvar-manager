use anyhow::Result;
use clap::{CommandFactory, Parser, Subcommand};
use clap_complete::{Shell, generate};
use config::Config;
use std::path::PathBuf;

mod app;
mod config;
mod database;
mod entities;
mod input;
mod output;
mod resolver;
mod sqlite;

#[derive(Parser)]
#[command(version, about, long_about = None)]
struct Cli {
    /// Sets a custom config file
    #[arg(short, long, value_name = "FILE")]
    config: Option<PathBuf>,

    #[command(subcommand)]
    command: Command,
}

#[derive(Subcommand)]
enum Command {
    #[clap(flatten)]
    AppCommand(app::Command),

    /// Generate shell completions
    Completion {
        /// Shell to generate completions for
        #[arg(value_enum)]
        shell: Shell,
    },
}

fn run(cli: Cli) -> Result<i32> {
    match cli.command {
        Command::AppCommand(command) => {
            let config = Config::new(cli.config)?;
            command.run(&config)
        }
        Command::Completion { shell } => {
            let command = &mut Cli::command();
            generate(
                shell,
                command,
                command.get_name().to_string(),
                &mut std::io::stdout(),
            );
            Ok(0)
        }
    }
}

fn main() {
    let cli = Cli::parse();

    let code = run(cli).unwrap_or_else(|e| {
        eprintln!("Error: {e:#}");
        1
    });

    std::process::exit(code);
}

#[test]
fn cli_input_modes() {
    Cli::command().debug_assert();
    for args in [
        "add TOKEN --secret",
        "add TOKEN x",
        "update TOKEN x",
        "update TOKEN",
        "update TOKEN --secret true",
        "update TOKEN --secret false",
        "update TOKEN x --secret true",
    ] {
        assert!(
            Cli::try_parse_from(["em", "env"].into_iter().chain(args.split_whitespace())).is_ok(),
            "{args}"
        );
    }

    for args in [
        "add TOKEN",
        "update TOKEN --secret",
        "update TOKEN x --secret invalid",
    ] {
        assert!(
            Cli::try_parse_from(["em", "env"].into_iter().chain(args.split_whitespace())).is_err(),
            "{args}"
        );
    }
}
