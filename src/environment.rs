use anyhow::{Context, Result};
use handlebars::Handlebars;
use serde_json::json;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::Mutex;
use crate::models::Environment;

lazy_static::lazy_static! {
    static ref CURRENT_ENV: Mutex<Option<Environment>> = Mutex::new(None);
    static ref HANDLEBARS: Handlebars<'static> = {
        let mut hb = Handlebars::new();
        hb.set_strict_mode(false);
        hb
    };
}

pub fn load_env_file(path: &Path) -> Result<()> {
    let content = fs::read_to_string(path).context("Failed to read environment file")?;
    let env: Environment = serde_yaml::from_str(&content).context("Failed to parse environment file")?;

    let mut current = CURRENT_ENV.lock().unwrap();
    *current = Some(env);

    Ok(())
}

pub fn create_environment(name: &str) -> Result<PathBuf> {
    let env_dir = Path::new("environments");
    fs::create_dir_all(env_dir).context("Failed to create environments directory")?;

    let file_name = format!("{}.yaml", name.to_lowercase().replace(' ', "_"));
    let path = env_dir.join(&file_name);

    let environment = Environment {
        name: name.to_string(),
        variables: HashMap::new(),
    };

    save_environment(&path, &environment)?;
    Ok(path)
}

pub fn save_environment(path: &Path, environment: &Environment) -> Result<()> {
    let yaml = serde_yaml::to_string(environment).context("Failed to serialize environment")?;
    fs::write(path, yaml).context("Failed to write environment file")?;
    Ok(())
}

pub fn load_environment(path: &Path) -> Result<Environment> {
    let content = fs::read_to_string(path).context("Failed to read environment file")?;
    let environment: Environment = serde_yaml::from_str(&content).context("Failed to parse environment")?;
    Ok(environment)
}

pub fn list_environments() -> Result<Vec<PathBuf>> {
    let env_dir = Path::new("environments");
    if !env_dir.exists() {
        return Ok(Vec::new());
    }

    let mut environments = Vec::new();
    for entry in fs::read_dir(env_dir).context("Failed to read environments directory")? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("yaml") {
            environments.push(path);
        }
    }

    Ok(environments)
}

pub fn set_environment_variable(env_name: &str, key: &str, value: &str) -> Result<()> {
    let env_path = PathBuf::from(format!("environments/{}.yaml", env_name.to_lowercase().replace(' ', "_")));

    let mut environment = if env_path.exists() {
        load_environment(&env_path)?
    } else {
        Environment {
            name: env_name.to_string(),
            variables: HashMap::new(),
        }
    };

    environment.variables.insert(key.to_string(), value.to_string());
    save_environment(&env_path, &environment)?;

    Ok(())
}

pub fn substitute_variables(text: &str) -> Result<String> {
    // Get current environment variables
    let current_env = CURRENT_ENV.lock().unwrap();

    let mut context = HashMap::new();

    // Add environment variables if an environment is loaded
    if let Some(env) = current_env.as_ref() {
        for (key, value) in &env.variables {
            context.insert(key.clone(), value.clone());
        }
    }

    // Also add system environment variables with ENV_ prefix
    for (key, value) in std::env::vars() {
        context.insert(format!("ENV_{}", key), value);
    }

    // Use handlebars for variable substitution
    let result = HANDLEBARS
        .render_template(text, &json!(context))
        .context("Failed to substitute variables")?;

    Ok(result)
}

pub fn use_environment(name: &str) -> Result<()> {
    let env_path = PathBuf::from(format!("environments/{}.yaml", name.to_lowercase().replace(' ', "_")));

    if !env_path.exists() {
        anyhow::bail!("Environment '{}' not found", name);
    }

    load_env_file(&env_path)?;
    println!("Switched to environment: {}", name);

    Ok(())
}

pub fn get_current_environment() -> Option<Environment> {
    CURRENT_ENV.lock().unwrap().clone()
}