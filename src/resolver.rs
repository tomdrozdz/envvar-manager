use std::collections::HashMap;

use crate::entities::{
    env_var::EnvVar,
    template::{Part, Template},
};
use anyhow::{Context, Result};

fn resolve_template(
    sources: &HashMap<&str, &str>,
    template: &Template,
) -> Result<(String, String)> {
    let mut result = String::new();
    for part in template.parts()? {
        match part {
            Part::Literal(text) => result.push_str(text),
            Part::Variable(key) => result.push_str(sources.get(key).with_context(|| {
                format!(
                    "Could not resolve variable {key} from template {}",
                    template.name
                )
            })?),
        }
    }

    Ok((template.name.clone(), result))
}

pub fn resolve(env_vars: &[EnvVar], templates: &[Template]) -> Result<Vec<(String, String)>> {
    let sources: HashMap<_, _> = env_vars
        .iter()
        .map(|env_var| (env_var.name.as_str(), env_var.value.as_str()))
        .collect();

    templates
        .iter()
        .map(|template| resolve_template(&sources, template))
        .collect()
}

#[test]
fn resolves_repeated_references_once() -> Result<()> {
    let template = Template::new("X".into(), "α{_A1}{_A1}!".into())?;
    assert!(resolve(&[], std::slice::from_ref(&template)).is_err());
    let var = EnvVar::new("_A1".into(), "{Z}".into(), true)?;
    assert_eq!(resolve(&[var], &[template])?[0].1, "α{Z}{Z}!");
    Ok(())
}
