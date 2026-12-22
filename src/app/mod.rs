use anyhow::Result;
use clap::Subcommand;

use crate::config::Config;
use crate::database::{Database, Repository};
use crate::resolver::resolve;
use crate::sqlite;

mod env;
mod export;
mod get;
mod run;
mod template;

#[derive(Subcommand)]
pub enum Command {
    /// Manage environment variables
    #[clap(subcommand)]
    Env(env::Command),

    /// Write export statements with all saved environment variables to stdout
    Export(export::Command),

    /// Print one variable or resolved template, including secret values
    Get(get::Command),

    /// Run a program with saved variables, secrets and resolved templates
    Run(run::Command),

    /// Manage variable templates
    #[clap(subcommand)]
    Template(template::Command),
}

impl Command {
    pub fn run(self, config: &Config) -> Result<i32> {
        let db = sqlite::Database::from_path(&config.database_path)?;

        match self {
            Command::Env(env) => env.run(&db),
            Command::Export(export) => export.run(&db),
            Command::Get(get) => get.run(&db),
            Command::Run(run) => return run.run(&db),
            Command::Template(template) => template.run(&db),
        }?;

        Ok(0)
    }
}

fn resolve_environment<T, D: Database<T>>(db: &D) -> Result<Vec<(String, String)>> {
    let (vars, templates) =
        db.transaction(|tx| Ok((db.env_vars().list(tx)?, db.templates().list(tx)?)))?;

    let resolved = resolve(&vars, &templates)?;
    let mut variables: Vec<_> = vars.into_iter().map(|var| (var.name, var.value)).collect();
    variables.extend(resolved);

    Ok(variables)
}
