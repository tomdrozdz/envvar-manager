use anyhow::Result;
use clap::Args;

use crate::database::{Database, Repository};
use crate::entities::env_var::EnvVar;
use crate::input::{gui, terminal};

#[derive(Args)]
pub struct Command {
    /// Do not show a GUI input window, use the terminal instead
    #[clap(short, long)]
    terminal: bool,
}

impl Command {
    pub fn run<T, D: Database<T>>(self, db: &D) -> Result<()> {
        let prompt = "Enter your YubiKey: ";
        let yubikey = if self.terminal {
            terminal::get_input(prompt, true)?
        } else {
            gui::get_input(prompt)?
        };

        anyhow::ensure!(!yubikey.is_empty(), "Empty YubiKey input");

        let name = "YUBIKEY".to_string();
        db.transaction(|transaction| {
            let repo = db.env_vars();

            if let Some(mut env_var) = repo.get(transaction, &name)? {
                env_var.update_secret(true);
                env_var.update_value(yubikey);
                repo.update(transaction, env_var)
            } else {
                let env_var = EnvVar::new(name, yubikey, true)?;
                repo.add(transaction, env_var)
            }
        })
    }
}
