use anyhow::{Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
use crate::models::{Collection, Request};

pub fn create_collection(name: &str) -> Result<PathBuf> {
    let collections_dir = Path::new("collections");
    fs::create_dir_all(collections_dir).context("Failed to create collections directory")?;

    let file_name = format!("{}.yaml", name.to_lowercase().replace(' ', "_"));
    let path = collections_dir.join(&file_name);

    let collection = Collection {
        name: name.to_string(),
        description: Some(format!("{} API collection", name)),
        ..Default::default()
    };

    save_collection(&path, &collection)?;
    Ok(path)
}

pub fn save_collection(path: &Path, collection: &Collection) -> Result<()> {
    let yaml = serde_yaml::to_string(collection).context("Failed to serialize collection")?;
    fs::write(path, yaml).context("Failed to write collection file")?;
    Ok(())
}

pub fn load_collection(path: &Path) -> Result<Collection> {
    let content = fs::read_to_string(path).context("Failed to read collection file")?;
    let collection: Collection = serde_yaml::from_str(&content).context("Failed to parse collection")?;
    Ok(collection)
}

pub fn list_collections() -> Result<Vec<PathBuf>> {
    let collections_dir = Path::new("collections");
    if !collections_dir.exists() {
        return Ok(Vec::new());
    }

    let mut collections = Vec::new();
    for entry in fs::read_dir(collections_dir).context("Failed to read collections directory")? {
        let entry = entry?;
        let path = entry.path();
        if path.extension().and_then(|s| s.to_str()) == Some("yaml") {
            collections.push(path);
        }
    }

    Ok(collections)
}

pub fn add_request_to_collection(path: &Path, request: Request) -> Result<()> {
    let mut collection = load_collection(path)?;

    // Check if request with same name exists and update it
    if let Some(existing) = collection.requests.iter_mut().find(|r| r.name == request.name) {
        *existing = request;
    } else {
        collection.requests.push(request);
    }

    save_collection(path, &collection)?;
    Ok(())
}

pub fn find_request_in_collection(path: &Path, name: &str) -> Result<Request> {
    let collection = load_collection(path)?;

    collection.requests
        .into_iter()
        .find(|r| r.name.eq_ignore_ascii_case(name))
        .context(format!("Request '{}' not found in collection", name))
}

pub fn get_collection_or_create_default() -> Result<PathBuf> {
    let default_path = Path::new("collections/default.yaml");

    if !default_path.exists() {
        create_collection("default")?;
    }

    Ok(default_path.to_path_buf())
}