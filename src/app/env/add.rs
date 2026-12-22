use anyhow::Result;
use clap::Args;

use crate::database::{Database, Repository};
use crate::entities::env_var::EnvVar;
use crate::entities::validate_name;
use crate::input::terminal;

#[derive(Args)]
pub struct Command {
    name: String,

    #[arg(required_unless_present = "secret")]
    value: Option<String>,

    /// Mask in listings. Omit VALUE for hidden input or piped stdin
    #[clap(short, long)]
    secret: bool,
}

impl Command {
    pub fn run<T, D: Database<T>>(self, db: &D) -> Result<()> {
        validate_name(&self.name)?;

        let value = match self.value {
            Some(value) => value,
            None => terminal::get_input("Secret value: ", true)?,
        };

        let env_var = EnvVar::new(self.name, value, self.secret)?;
        db.transaction(|transaction| db.env_vars().add(transaction, env_var))
    }
}
