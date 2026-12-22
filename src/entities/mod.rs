use anyhow::{Result, ensure};

pub mod env_var;
pub mod template;

pub fn validate_name(name: &str) -> Result<()> {
    ensure!(!name.is_empty(), "Name cannot be empty");
    ensure!(
        !name.starts_with(|c: char| c.is_ascii_digit()),
        "Name {name:?} cannot start with a digit"
    );
    ensure!(
        name.chars().all(|c| c.is_ascii_alphanumeric() || c == '_'),
        "Invalid name {name:?}. Use only ASCII letters, digits and underscores"
    );

    Ok(())
}
