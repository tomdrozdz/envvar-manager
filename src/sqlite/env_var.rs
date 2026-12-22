use anyhow::{bail, Result};
use rusqlite::{params, Connection, OptionalExtension, Row};

use crate::{database, entities::env_var::EnvVar};

#[derive(Debug, Default)]
pub struct Repository;

fn from_row(row: &Row) -> Result<EnvVar, rusqlite::Error> {
    Ok(EnvVar {
        name: row.get(0)?,
        value: row.get(1)?,
        secret: row.get(2)?,
        updated_at: row.get(3)?,
    })
}

macro_rules! to_row {
    ($env_var:expr) => {
        params![
            $env_var.name,
            $env_var.value,
            $env_var.secret,
            $env_var.updated_at
        ]
    };
}

impl database::Repository<str, EnvVar, Connection> for Repository {
    fn add(&self, connection: &Connection, env_var: EnvVar) -> Result<()> {
        super::reserve_name(connection, &env_var.name)?;

        connection.execute(
            "INSERT INTO env_vars (name, value, secret, updated_at) VALUES (?1, ?2, ?3, ?4)",
            to_row!(env_var),
        )?;

        Ok(())
    }

    fn get(&self, connection: &Connection, name: &str) -> Result<Option<EnvVar>> {
        let mut stmt = connection
            .prepare("SELECT name, value, secret, updated_at FROM env_vars WHERE name = ?1")?;

        Ok(stmt.query_row([name], from_row).optional()?)
    }

    fn list(&self, connection: &Connection) -> Result<Vec<EnvVar>> {
        let mut stmt =
            connection.prepare("SELECT name, value, secret, updated_at FROM env_vars")?;

        let rows = stmt.query_map([], from_row)?;
        Ok(rows.collect::<Result<_, _>>()?)
    }

    fn remove(&self, connection: &Connection, name: &str) -> Result<()> {
        let removed = connection.execute("DELETE FROM env_vars WHERE name = ?1", params![name])?;
        if removed == 0 {
            bail!("Environment variable {name} not found");
        }

        connection.execute("DELETE FROM names WHERE name = ?1", params![name])?;
        Ok(())
    }

    fn update(&self, connection: &Connection, env_var: EnvVar) -> Result<()> {
        let updated = connection.execute(
            "UPDATE env_vars SET value = ?2, secret = ?3, updated_at = ?4 WHERE name = ?1",
            to_row!(env_var),
        )?;

        if updated == 0 {
            bail!("Environment variable {} not found", env_var.name);
        }

        Ok(())
    }
}
