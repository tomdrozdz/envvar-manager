use super::validate_name;
use anyhow::Result;
use chrono::{DateTime, Utc};
use tabled::Tabled;

use crate::output::format_date;

#[derive(Tabled)]
pub struct EnvVar {
    pub name: String,

    #[tabled(display("Self::format_value", self.secret))]
    pub value: String,

    pub secret: bool,

    #[tabled(display("format_date"))]
    pub updated_at: DateTime<Utc>,
}

impl EnvVar {
    pub fn new(name: String, value: String, secret: bool) -> Result<Self> {
        validate_name(&name)?;

        Ok(Self {
            name,
            value,
            secret,
            updated_at: Utc::now(),
        })
    }

    pub fn update_value(&mut self, value: String) {
        self.value = value;
        self.updated_at = Utc::now();
    }

    pub fn update_secret(&mut self, secret: bool) {
        self.secret = secret;
        self.updated_at = Utc::now();
    }

    fn format_value(value: &str, secret: bool) -> &str {
        if secret { "<SECRET>" } else { value }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tabled::Table;

    #[test]
    fn listing_masks_secret_values() -> Result<()> {
        let token = EnvVar::new("TOKEN".into(), "hidden-payload".into(), true)?;

        let listing = Table::new([token]).to_string();

        assert!(listing.contains("<SECRET>"));
        assert!(!listing.contains("hidden-payload"));
        Ok(())
    }
}
