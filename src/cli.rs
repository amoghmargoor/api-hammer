use anyhow::{Context, Result};
use colored::Colorize;
use prettytable::{Table, row, Cell};
use std::path::{Path, PathBuf};
use crate::{collection, environment, git, history, http_client, models};
use crate::{CollectionAction, EnvAction, GitAction};

pub enum CliCommand {
    Request,
    Collection,
    Environment,
    History,
    Git,
}

pub async fn handle_request(
    method: &str,
    url: &str,
    data: Option<String>,
    headers: Vec<String>,
    save: Option<String>,
    output_format: &str,
) -> Result<()> {
    let client = http_client::HttpClient::new()?;

    println!("{} {} {}", "→".cyan(), method.to_uppercase().bold(), url.blue());

    let response = client.execute_raw(method, url, headers.clone(), data.clone()).await?;

    // Save to history
    history::save_request(
        method,
        url,
        response.status,
        response.time_ms,
        data.as_deref(),
        Some(&response.body),
    )?;

    // Display response
    display_response(&response, output_format)?;

    // Save to collection if requested
    if let Some(name) = save {
        let mut request = models::Request::new(name.clone(), method.to_string(), url.to_string());

        if let Some(body) = data {
            request = request.with_body(body);
        }

        for header in headers {
            if let Some((key, value)) = header.split_once(':') {
                request = request.with_header(key.trim().to_string(), value.trim().to_string());
            }
        }

        let collection_path = collection::get_collection_or_create_default()?;
        collection::add_request_to_collection(&collection_path, request)?;
        println!("\n{} Request saved as '{}'", "✓".green(), name.green());
    }

    Ok(())
}

pub fn handle_collection(action: CollectionAction) -> Result<()> {
    match action {
        CollectionAction::List => {
            let collections = collection::list_collections()?;
            if collections.is_empty() {
                println!("No collections found. Create one with: hammer collection new <name>");
            } else {
                println!("{}", "Collections:".bold());
                for path in collections {
                    if let Some(name) = path.file_stem() {
                        println!("  • {}", name.to_string_lossy().cyan());
                    }
                }
            }
        }
        CollectionAction::Show { path } => {
            let coll = collection::load_collection(&path)?;
            println!("{}: {}", "Collection".bold(), coll.name.cyan());
            if let Some(desc) = &coll.description {
                println!("{}: {}", "Description".bold(), desc);
            }
            println!("\n{}", "Requests:".bold());

            if coll.requests.is_empty() {
                println!("  No requests in this collection");
            } else {
                for request in &coll.requests {
                    println!("  • {} {} {}",
                        request.name.green(),
                        request.method.yellow(),
                        request.url.blue()
                    );
                    if let Some(desc) = &request.description {
                        println!("    {}", desc.dimmed());
                    }
                }
            }
        }
        CollectionAction::New { name } => {
            let path = collection::create_collection(&name)?;
            println!("{} Created collection: {}", "✓".green(), path.display());
        }
        CollectionAction::Diff { path, commit } => {
            git::diff_collection_with_commit(&path, &commit)?;
        }
    }
    Ok(())
}

pub async fn run_saved_request(name: &str, collection_path: &Path, output_format: &str) -> Result<()> {
    let request = collection::find_request_in_collection(collection_path, name)?;
    let client = http_client::HttpClient::new()?;

    println!("{} {} {}", "→".cyan(), request.method.bold(), request.url.blue());

    let response = client.execute(&request).await?;

    // Save to history
    history::save_request(
        &request.method,
        &request.url,
        response.status,
        response.time_ms,
        request.body.as_deref(),
        Some(&response.body),
    )?;

    display_response(&response, output_format)?;
    Ok(())
}

pub fn handle_environment(action: EnvAction) -> Result<()> {
    match action {
        EnvAction::List => {
            let environments = environment::list_environments()?;
            if environments.is_empty() {
                println!("No environments found. Create one with: hammer env set <env> <key> <value>");
            } else {
                println!("{}", "Environments:".bold());
                for path in environments {
                    if let Some(name) = path.file_stem() {
                        println!("  • {}", name.to_string_lossy().cyan());
                    }
                }
            }
        }
        EnvAction::Show { name } => {
            let path = PathBuf::from(format!("environments/{}.yaml", name.to_lowercase().replace(' ', "_")));
            let env = environment::load_environment(&path)?;

            println!("{}: {}", "Environment".bold(), env.name.cyan());
            println!("\n{}", "Variables:".bold());

            if env.variables.is_empty() {
                println!("  No variables defined");
            } else {
                for (key, value) in &env.variables {
                    println!("  {} = {}", key.green(), value.blue());
                }
            }
        }
        EnvAction::Set { env, key, value } => {
            environment::set_environment_variable(&env, &key, &value)?;
            println!("{} Set {}={} in environment '{}'",
                "✓".green(), key.green(), value.blue(), env.cyan());
        }
        EnvAction::Use { name } => {
            environment::use_environment(&name)?;
        }
    }
    Ok(())
}

pub fn show_history(limit: usize) -> Result<()> {
    let entries = history::get_history(limit)?;

    if entries.is_empty() {
        println!("No request history found");
        return Ok(());
    }

    let mut table = Table::new();
    table.add_row(row!["Time", "Method", "URL", "Status", "Duration"]);

    for entry in entries {
        let status_cell = match entry.status {
            200..=299 => Cell::new(&entry.status.to_string()).style_spec("Fg"),
        300..=399 => Cell::new(&entry.status.to_string()).style_spec("Fy"),
            400..=499 => Cell::new(&entry.status.to_string()).style_spec("Fr"),
            500..=599 => Cell::new(&entry.status.to_string()).style_spec("FR"),
            _ => Cell::new(&entry.status.to_string()),
        };

        table.add_row(row![
            entry.timestamp.format("%Y-%m-%d %H:%M:%S"),
            entry.method,
            entry.url,
            status_cell,
            format!("{}ms", entry.time_ms)
        ]);
    }

    table.printstd();

    let (total, unique) = history::get_history_stats()?;
    println!("\n{} requests to {} unique URLs", total, unique);

    Ok(())
}

pub fn handle_git(action: GitAction) -> Result<()> {
    match action {
        GitAction::Init => {
            git::init_repository()?;
        }
        GitAction::Status => {
            git::get_status()?;
        }
        GitAction::Diff => {
            git::show_diff()?;
        }
    }
    Ok(())
}

fn display_response(response: &models::Response, format: &str) -> Result<()> {
    // Status line
    let status_color = match response.status {
        200..=299 => "green",
        300..=399 => "yellow",
        400..=499 => "red",
        500..=599 => "red",
        _ => "white",
    };

    let status_text = format!("← {} {}", response.status, status_text_for_code(response.status));
    match status_color {
        "green" => println!("{}", status_text.green()),
        "yellow" => println!("{}", status_text.yellow()),
        "red" => println!("{}", status_text.red()),
        _ => println!("{}", status_text),
    }

    // Metadata
    println!("{}: {}ms", "Time".dimmed(), response.time_ms);
    println!("{}: {} bytes", "Size".dimmed(), response.size_bytes);

    // Headers (if verbose)
    if std::env::var("HAMMER_VERBOSE").is_ok() {
        println!("\n{}", "Headers:".bold());
        for (key, value) in &response.headers {
            println!("  {}: {}", key.cyan(), value);
        }
    }

    // Body
    println!("\n{}", "Response:".bold());
    match format {
        "json" => {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&response.body) {
                println!("{}", serde_json::to_string_pretty(&json)?);
            } else {
                println!("{}", response.body);
            }
        }
        "yaml" => {
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&response.body) {
                println!("{}", serde_yaml::to_string(&json)?);
            } else {
                println!("{}", response.body);
            }
        }
        _ => {
            // Pretty print JSON if possible
            if let Ok(json) = serde_json::from_str::<serde_json::Value>(&response.body) {
                println!("{}", serde_json::to_string_pretty(&json)?);
            } else {
                println!("{}", response.body);
            }
        }
    }

    Ok(())
}

fn status_text_for_code(code: u16) -> &'static str {
    match code {
        200 => "OK",
        201 => "Created",
        204 => "No Content",
        301 => "Moved Permanently",
        302 => "Found",
        304 => "Not Modified",
        400 => "Bad Request",
        401 => "Unauthorized",
        403 => "Forbidden",
        404 => "Not Found",
        405 => "Method Not Allowed",
        500 => "Internal Server Error",
        502 => "Bad Gateway",
        503 => "Service Unavailable",
        _ => "",
    }
}