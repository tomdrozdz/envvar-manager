use std::{ffi::OsString, process};

use anyhow::{Context, Result};
use clap::Args;

use crate::database::Database;

#[derive(Args)]
pub struct Command {
    #[arg(last = true, required = true, num_args = 1..)]
    command: Vec<OsString>,
}

impl Command {
    pub fn run<T, D: Database<T>>(self, db: &D) -> Result<i32> {
        let (program, args) = self.command.split_first().context("Missing command")?;
        let status = process::Command::new(program)
            .args(args)
            .envs(super::resolve_environment(db)?)
            .status()
            .with_context(|| format!("Failed to run {}", program.to_string_lossy()))?;

        Ok(status.code().unwrap_or(1))
    }
}
