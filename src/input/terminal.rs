use anyhow::{Context, Result};
use std::io::{self, IsTerminal};

pub fn get_input(prompt: &str) -> Result<String> {
    let stdin = io::stdin();
    if stdin.is_terminal() {
        return rpassword::prompt_password(prompt).context("Failed to read hidden input");
    }

    stdin
        .lines()
        .next()
        .context("No input received")?
        .context("Failed to read stdin")
}
