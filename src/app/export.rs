use std::io::Write;

use anyhow::Result;
use clap::Args;

use crate::database::{Database, Repository};
use crate::entities::validate_name;
use crate::resolver::resolve;

#[derive(Args)]
pub struct Command {}

fn append_export(output: &mut String, name: &str, value: &str) -> Result<()> {
    use std::fmt::Write;

    // Check existing databases too, before sending any commands to the shell.
    validate_name(name)?;
    anyhow::ensure!(!value.contains('\0'), "NUL in value for {name}");
    let quoted = value.replace('\'', "'\\''");
    writeln!(output, "export {name}='{quoted}'")?;
    Ok(())
}

impl Command {
    pub fn run<T, D: Database<T>>(self, db: &D) -> Result<()> {
        let (env_vars, templates) = db.transaction(|transaction| {
            let env_vars = db.env_vars().list(transaction)?;
            let templates = db.templates().list(transaction)?;
            Ok((env_vars, templates))
        })?;

        let template_vars = resolve(&env_vars, &templates)?;

        let mut output = String::new();
        for var in env_vars {
            append_export(&mut output, &var.name, &var.value)?;
        }
        for (name, value) in template_vars {
            append_export(&mut output, &name, &value)?;
        }

        std::io::stdout().lock().write_all(output.as_bytes())?;
        Ok(())
    }
}

#[test]
fn quotes_shell_values() -> Result<()> {
    let mut output = String::new();
    append_export(&mut output, "_A1", "O'Brien\n$HOME")?;
    append_export(&mut output, "EMPTY", "")?;
    assert_eq!(output, "export _A1='O'\\''Brien\n$HOME'\nexport EMPTY=''\n");
    Ok(())
}

#[test]
fn rejects_invalid_legacy_data() {
    let mut output = String::new();
    for name in ["", "1A", "A-B", "A B", "A=B", "A;B", "A\n"] {
        assert!(append_export(&mut output, name, "value").is_err());
    }
    assert!(append_export(&mut output, "A", "a\0b").is_err());
    assert!(output.is_empty());
}
