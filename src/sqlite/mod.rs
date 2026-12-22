use std::{cell::RefCell, path::Path, sync::LazyLock};

use anyhow::Result;
use include_dir::{Dir, include_dir};
use rusqlite::Connection;
use rusqlite_migration::Migrations;

use crate::database;

mod env_var;
mod template;

static MIGRATIONS_DIR: Dir<'static> = include_dir!("$CARGO_MANIFEST_DIR/migrations");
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

    fn token() -> Result<EnvVar> {
        EnvVar::new("TOKEN".into(), "original".into(), true)
    }

    fn token_template() -> Result<Template> {
        Template::new("TOKEN".into(), "{SOURCE}".into())
    }

    #[test]
    fn missing_variable_returns_none() -> Result<()> {
        let db = Database::in_memory()?;

        let missing = db.transaction(|tx| db.env_vars().get(tx, "TOKEN"))?;

        assert!(missing.is_none());
        Ok(())
    }

    #[test]
    fn saving_a_variable_preserves_its_secret_flag() -> Result<()> {
        let db = Database::in_memory()?;
        db.transaction(|tx| db.env_vars().add(tx, token()?))?;

        let saved = db.transaction(|tx| db.env_vars().get(tx, "TOKEN"))?;

        assert!(saved.expect("TOKEN should exist").secret);
        Ok(())
    }

    #[test]
    fn template_cannot_take_an_existing_variable_name() -> Result<()> {
        let db = Database::in_memory()?;
        db.transaction(|tx| db.env_vars().add(tx, token()?))?;

        let result = db.transaction(|tx| db.templates().add(tx, token_template()?));

        let error = result.expect_err("TOKEN is already a variable");
        assert!(error.to_string().contains("already exists"));
        Ok(())
    }

    #[test]
    fn removing_a_variable_frees_its_name_for_a_template() -> Result<()> {
        let db = Database::in_memory()?;
        db.transaction(|tx| db.env_vars().add(tx, token()?))?;

        db.transaction(|tx| db.env_vars().remove(tx, "TOKEN"))?;

        db.transaction(|tx| db.templates().add(tx, token_template()?))
    }

    #[test]
    fn rollback_releases_a_reserved_name() -> Result<()> {
        let db = Database::in_memory()?;

        let result: Result<()> = db.transaction(|tx| {
            reserve_name(tx, "TOKEN")?;
            anyhow::bail!("cancel write")
        });

        assert_eq!(result.unwrap_err().to_string(), "cancel write");
        db.transaction(|tx| reserve_name(tx, "TOKEN"))
    }

    #[test]
    fn missing_table_is_a_lookup_error() -> Result<()> {
        let db = Database::in_memory()?;
        db.transaction(|tx| Ok(tx.execute_batch("DROP TABLE env_vars")?))?;

        let result = db.transaction(|tx| db.env_vars().get(tx, "TOKEN"));

        assert!(result.is_err());
        Ok(())
    }

    #[test]
    fn reserving_a_name_preserves_sqlite_errors() -> Result<()> {
        let db = Database::in_memory()?;
        db.transaction(|tx| Ok(tx.execute_batch("DROP TABLE names")?))?;

        let result = db.transaction(|tx| reserve_name(tx, "TOKEN"));

        let error = result.expect_err("names table is missing");
        assert!(error.is::<rusqlite::Error>());
        Ok(())
    }

    fn legacy_database() -> Result<Connection> {
        let mut connection = Connection::open_in_memory()?;
        MIGRATIONS.to_version(&mut connection, 1)?;

        connection.execute_batch(
            "INSERT INTO names (name) VALUES ('TOKEN');
             INSERT INTO env_vars (name, value, updated_at)
             VALUES ('TOKEN', 'original', CURRENT_TIMESTAMP);",
        )?;

        Ok(connection)
    }

    #[test]
    fn upgrading_preserves_existing_values_and_defaults_to_non_secret() -> Result<()> {
        let connection = legacy_database()?;

        let db = Database::from_connection(connection)?;
        let saved = db.transaction(|tx| db.env_vars().get(tx, "TOKEN"))?;

        let token = saved.expect("TOKEN should survive the upgrade");
        assert_eq!(token.value, "original");
        assert!(!token.secret);
        Ok(())
    }

    #[test]
    fn migrations_can_run_twice() -> Result<()> {
        let mut connection = legacy_database()?;
        MIGRATIONS.to_latest(&mut connection)?;

        MIGRATIONS.to_latest(&mut connection)?;
        Ok(())
    }
}
