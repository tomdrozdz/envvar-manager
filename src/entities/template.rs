use super::validate_name;
use anyhow::{ensure, Context, Result};
use chrono::{DateTime, Utc};
use tabled::Tabled;

use crate::output::format_date;

pub enum Part<'a> {
    Literal(&'a str),
    Variable(&'a str),
}

fn push_literal<'a>(parts: &mut Vec<Part<'a>>, text: &'a str) -> Result<()> {
    ensure!(!text.contains('}'), "Unexpected closing brace");

    if !text.is_empty() {
        parts.push(Part::Literal(text));
    }

    Ok(())
}

fn parse_pattern(pattern: &str) -> Result<Vec<Part<'_>>> {
    let (prefix, rest) = pattern
        .split_once('{')
        .context("Pattern must contain a variable")?;

    let mut parts = Vec::new();
    push_literal(&mut parts, prefix)?;

    for segment in rest.split('{') {
        let (name, literal) = segment.split_once('}').context("Missing closing brace")?;
        validate_name(name)?;

        parts.push(Part::Variable(name));
        push_literal(&mut parts, literal)?;
    }

    Ok(parts)
}

#[derive(Tabled)]
pub struct Template {
    pub name: String,
    pub pattern: String,

    #[tabled(display_with = "format_date")]
    pub updated_at: DateTime<Utc>,
}

impl Template {
    pub fn new(name: String, pattern: String) -> Result<Self> {
        validate_name(&name)?;
        parse_pattern(&pattern)?;

        Ok(Self {
            name,
            pattern,
            updated_at: Utc::now(),
        })
    }

    pub fn update_pattern(&mut self, pattern: String) -> Result<()> {
        parse_pattern(&pattern)?;

        self.pattern = pattern;
        self.updated_at = Utc::now();

        Ok(())
    }

    pub fn parts(&self) -> Result<Vec<Part<'_>>> {
        parse_pattern(&self.pattern).with_context(|| format!("Invalid template {}", self.name))
    }
}

#[test]
fn rejects_invalid_patterns() {
    for pattern in [
        "", "text", "{A", "A}", "{}", "{{A}}", "{1A}", "{A-B}", "{A}{B", "a}{B}", "{A}}", "{A{B}",
    ] {
        assert!(
            Template::new("X".into(), pattern.into()).is_err(),
            "{pattern}"
        );
    }
}
