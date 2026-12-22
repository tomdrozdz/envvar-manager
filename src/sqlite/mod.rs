use std::{cell::RefCell, path::Path, sync::LazyLock};

use anyhow::Result;
use include_dir::{include_dir, Dir};
use rusqlite::Connection;
use rusqlite_migration::Migrations;

use crate::database;

mod env_var;
mod template;

static MIGRATIONS_DIR: Dir = include_dir!("$CARGO_MANIFEST_DIR/migrations");
static MIGRATIONS: LazyLock<Migrations<'static>> = LazyLock::new(|| {
    Migrations::from_directory(&MIGRATIONS_DIR).expect("Invalid embedded migrations")
});

#[derive(Debug)]
pub struct Database {
    connection: RefCell<Connection>,
    env_vars: env_var::Repository,
    templates: template::Repository,
}

impl Database {
    fn from_connection(mut connection: Connection) -> Result<Self> {
        MIGRATIONS.to_latest(&mut connection)?;
        connection.pragma_update(None, "foreign_keys", "ON")?;

        Ok(Self {
            connection: RefCell::new(connection),
            env_vars: env_var::Repository,
            templates: template::Repository,
        })
    }

    pub fn from_path(path: &Path) -> Result<Self> {
        if let Some(directory) = path.parent() {
            std::fs::create_dir_all(directory)?;
        }

        let connection = Connection::open(path)?;
        Self::from_connection(connection)
    }
}

impl database::Database<Connection> for Database {
    type EnvVarRepository = env_var::Repository;
    type TemplateRepository = template::Repository;

    fn env_vars(&self) -> &Self::EnvVarRepository {
        &self.env_vars
    }

    fn templates(&self) -> &Self::TemplateRepository {
        &self.templates
    }

    fn transaction<V, F>(&self, f: F) -> Result<V>
    where
        F: FnOnce(&Connection) -> Result<V>,
    {
        let mut connection = self.connection.borrow_mut();
        let transaction = connection.transaction()?;

        let result = f(&transaction);
        match result {
            Ok(_) => transaction.commit(),
            Err(_) => transaction.rollback(),
        }?;

        result
    }
}

fn reserve_name(connection: &Connection, name: &str) -> Result<()> {
    let inserted = connection.execute(
        "INSERT INTO names (name) VALUES (?1) ON CONFLICT(name) DO NOTHING",
        [name],
    )?;

    anyhow::ensure!(
        inserted == 1,
        "Environment variable or template {name} already exists"
    );

    Ok(())
}

#[cfg(test)]
impl Database {
    pub fn in_memory() -> Result<Self> {
        let connection = Connection::open_in_memory()?;
        Self::from_connection(connection)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::database::{Database as _, Repository};
    use crate::entities::{env_var::EnvVar, template::Template};

    #[test]
    fn names_are_shared_and_reusable() -> Result<()> {
        let db = Database::in_memory()?;
        db.transaction(|tx| {
            let vars = db.env_vars();
            assert!(vars.get(tx, "KEY")?.is_none());
            vars.add(
                tx,
                EnvVar::new("KEY".into(), "hidden-payload".into(), true)?,
            )?;
            let var = vars.get(tx, "KEY")?.unwrap();
            assert!(var.secret);
            assert!(!tabled::Table::new([var])
                .to_string()
                .contains("hidden-payload"));
            let template = || Template::new("KEY".into(), "{SOURCE}".into());
            let err = db.templates().add(tx, template()?).unwrap_err();
            assert!(err.to_string().contains("already exists"));
            vars.remove(tx, "KEY")?;
            db.templates().add(tx, template()?)
        })
    }

    #[test]
    fn failed_write_rolls_back_name() -> Result<()> {
        let db = Database::in_memory()?;
        let result: Result<()> = db.transaction(|tx| {
            reserve_name(tx, "KEY")?;
            anyhow::bail!("abort")
        });
        assert!(result.is_err());
        db.transaction(|tx| reserve_name(tx, "KEY"))
    }

    #[test]
    fn sql_errors_are_preserved() -> Result<()> {
        let db = Database::in_memory()?;
        db.transaction(|tx| {
            tx.execute_batch("DROP TABLE env_vars; DROP TABLE names;")?;
            assert!(db.env_vars().get(tx, "KEY").is_err());
            assert!(reserve_name(tx, "KEY").unwrap_err().is::<rusqlite::Error>());
            Ok(())
        })
    }
}
