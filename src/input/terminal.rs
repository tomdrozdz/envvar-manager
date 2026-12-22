use anyhow::{Context, Result};
use std::io::{self, IsTerminal, Read, Write};

pub fn get_input(prompt: &str, secret: bool) -> Result<String> {
    let stdin = io::stdin();
    let mut value = String::new();

    if stdin.is_terminal() {
        if secret {
            return rpassword::prompt_password(prompt).context("Failed to read hidden input");
        }

        let mut stderr = io::stderr().lock();
        write!(stderr, "{prompt}")?;
        stderr.flush()?;

        stdin.read_line(&mut value)?;
    } else {
        stdin.lock().read_to_string(&mut value)?;
    }

    anyhow::ensure!(!value.is_empty(), "No input received");
    Ok(value.trim_end_matches(['\r', '\n']).to_owned())
}
