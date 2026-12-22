use anyhow::{Context, Result};
use clap::Args;

use crate::database::{Database, Repository};
use crate::input::terminal;

#[derive(Args)]
pub struct Command {
    name: String,

    /// Omit both value and --secret to read stdin. Secret input is hidden in terminals.
    value: Option<String>,

    /// Change whether the value is masked in listings
    #[clap(short, long)]
    secret: Option<bool>,
}

impl Command {
    pub fn run<T, D: Database<T>>(self, db: &D) -> Result<()> {
        db.transaction(|transaction| {
            let repo = db.env_vars();
            let mut env_var = repo
                .get(transaction, &self.name)?
                .with_context(|| format!("Environment variable {} not found", self.name))?;

            if let Some(value) = self.value {
                env_var.update_value(value);
            } else if self.secret.is_none() {
                let value = terminal::get_input("Value: ", env_var.secret)?;
                env_var.update_value(value);
            }

            if let Some(secret) = self.secret {
                env_var.update_secret(secret);
            }

            repo.update(transaction, env_var)
        })
    }
}
