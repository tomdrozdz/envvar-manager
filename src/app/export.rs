use std::io::{BufWriter, Write};

use anyhow::Result;
use clap::Args;

use crate::database::Database;

#[derive(Args)]
pub struct Command {}

impl Command {
    pub fn run<T, D: Database<T>>(self, db: &D) -> Result<()> {
        let variables = super::resolve_environment(db)?;

        let stdout = std::io::stdout();
        let lock = stdout.lock();
        let mut writer = BufWriter::new(lock);

        for (name, value) in variables {
            let value = value.replace('\'', "'\\''");
            writeln!(writer, "export {name}='{value}'")?;
        }

        writer.flush()?;
        Ok(())
    }
}
