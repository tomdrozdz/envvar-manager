use anyhow::{Context, Result};
use std::io::{self, IsTerminal, Write};

pub fn get_input(prompt: &str, secret: bool) -> Result<String> {
    let stdin = io::stdin();

    if stdin.is_terminal() {
        if secret {
            return rpassword::prompt_password(prompt).context("Failed to read hidden input");
        }

        let mut stderr = io::stderr().lock();
        write!(stderr, "{prompt}")?;
        stderr.flush()?;
    }

    stdin
        .lines()
        .next()
        .context("No input received")?
        .context("Failed to read stdin")
}
