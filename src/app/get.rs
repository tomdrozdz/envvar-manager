use std::io::Write;

use anyhow::{Context, Result};
use clap::Args;

use crate::database::{Database, Repository};
use crate::entities::validate_name;
use crate::entities::{env_var::EnvVar, template::Template};
use crate::resolver::resolve;

#[derive(Args)]
pub struct Command {
    name: String,
}

enum Source {
    Value(String),
    Template(Template, Vec<EnvVar>),
}

fn lookup<T, D: Database<T>>(db: &D, name: &str) -> Result<Source> {
    validate_name(name)?;

    db.transaction(|transaction| {
        if let Some(var) = db.env_vars().get(transaction, name)? {
            return Ok(Source::Value(var.value));
        }

        let template = db
            .templates()
            .get(transaction, name)?
            .with_context(|| format!("Environment variable or template {name} not found"))?;

        let env_vars = db.env_vars().list(transaction)?;
        Ok(Source::Template(template, env_vars))
    })
}

impl Command {
    pub fn run<T, D: Database<T>>(self, db: &D) -> Result<()> {
        let value = match lookup(db, &self.name)? {
            Source::Value(value) => value,
            Source::Template(template, env_vars) => {
                let (_, value) = resolve(&env_vars, &[template])?
                    .pop()
                    .context("Resolver returned no value")?;

                value
            }
        };

        writeln!(std::io::stdout().lock(), "{value}")?;
        Ok(())
    }
}
