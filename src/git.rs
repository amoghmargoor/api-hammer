use anyhow::{Context, Result};
use git2::{Repository, StatusOptions, DiffOptions, Oid};
use std::path::Path;
use colored::Colorize;

pub fn init_repository() -> Result<()> {
    let collections_dir = Path::new("collections");
    std::fs::create_dir_all(collections_dir)?;

    let repo = Repository::init(".")?;

    // Create .gitignore
    let gitignore_content = r#"# API Hammer
*.log
.env
environments/*.local.yaml
history.db
history.db-shm
history.db-wal
.DS_Store
"#;

    std::fs::write(".gitignore", gitignore_content)?;

    // Add initial files
    let mut index = repo.index()?;
    index.add_path(Path::new(".gitignore"))?;
    index.write()?;

    println!("{}", "Git repository initialized for API collections".green());
    Ok(())
}

pub fn get_status() -> Result<()> {
    let repo = Repository::open(".")?;
    let mut status_opts = StatusOptions::new();
    status_opts.include_untracked(true);
    status_opts.include_ignored(false);

    let statuses = repo.statuses(Some(&mut status_opts))?;

    if statuses.is_empty() {
        println!("{}", "No changes in collections".green());
        return Ok(());
    }

    println!("{}", "Collection changes:".bold());
    for entry in statuses.iter() {
        let path = entry.path().unwrap_or("unknown");

        // Only show collection and environment files
        if !path.starts_with("collections/") && !path.starts_with("environments/") {
            continue;
        }

        let status = entry.status();
        let status_str = if status.is_wt_new() {
            "new:     ".green()
        } else if status.is_wt_modified() {
            "modified:".yellow()
        } else if status.is_wt_deleted() {
            "deleted: ".red()
        } else if status.is_index_new() {
            "staged:  ".cyan()
        } else {
            "unknown: ".white()
        };

        println!("  {} {}", status_str, path);
    }

    Ok(())
}

pub fn show_diff() -> Result<()> {
    let repo = Repository::open(".")?;
    let head = repo.head()?.target().context("No HEAD commit found")?;
    let head_commit = repo.find_commit(head)?;
    let head_tree = head_commit.tree()?;

    let mut diff_opts = DiffOptions::new();
    diff_opts.pathspec("collections/*");
    diff_opts.pathspec("environments/*");

    let diff = repo.diff_tree_to_workdir_with_index(Some(&head_tree), Some(&mut diff_opts))?;

    diff.print(git2::DiffFormat::Patch, |_delta, _hunk, line| {
        let content = std::str::from_utf8(line.content()).unwrap_or("");

        match line.origin() {
            '+' => print!("{}{}", "+".green(), content.green()),
            '-' => print!("{}{}", "-".red(), content.red()),
            '@' => print!("{}", content.cyan()),
            _ => print!("{}", content),
        }

        true
    })?;

    Ok(())
}

pub fn diff_collection_with_commit(path: &Path, commit_ref: &str) -> Result<()> {
    let repo = Repository::open(".")?;

    // Resolve the commit
    let object = repo.revparse_single(commit_ref)?;
    let commit = object.peel_to_commit()?;
    let tree = commit.tree()?;

    // Get the file from the commit
    let entry = tree.get_path(path)?;
    let blob = repo.find_blob(entry.id())?;
    let old_content = std::str::from_utf8(blob.content())?;

    // Get current file content
    let current_content = std::fs::read_to_string(path)?;

    // Parse both as YAML and show structured diff
    let old_collection: crate::models::Collection = serde_yaml::from_str(old_content)?;
    let current_collection: crate::models::Collection = serde_yaml::from_str(&current_content)?;

    println!("{}", format!("Comparing {} with {}", path.display(), commit_ref).bold());
    println!();

    // Compare requests
    let old_requests: std::collections::HashSet<_> = old_collection.requests.iter().map(|r| &r.name).collect();
    let new_requests: std::collections::HashSet<_> = current_collection.requests.iter().map(|r| &r.name).collect();

    // Added requests
    for name in new_requests.difference(&old_requests) {
        println!("{} Request: {}", "+".green(), name.green());
    }

    // Removed requests
    for name in old_requests.difference(&new_requests) {
        println!("{} Request: {}", "-".red(), name.red());
    }

    // Modified requests
    for name in old_requests.intersection(&new_requests) {
        let old_req = old_collection.requests.iter().find(|r| r.name == **name).unwrap();
        let new_req = current_collection.requests.iter().find(|r| r.name == **name).unwrap();

        if old_req.url != new_req.url || old_req.method != new_req.method {
            println!("{} Request: {}", "~".yellow(), name.yellow());
            if old_req.url != new_req.url {
                println!("    URL: {} -> {}", old_req.url.red(), new_req.url.green());
            }
            if old_req.method != new_req.method {
                println!("    Method: {} -> {}", old_req.method.red(), new_req.method.green());
            }
        }
    }

    Ok(())
}

pub fn get_collection_history(path: &Path, limit: usize) -> Result<()> {
    let repo = Repository::open(".")?;
    let mut revwalk = repo.revwalk()?;
    revwalk.push_head()?;

    let mut count = 0;
    for oid in revwalk {
        if count >= limit {
            break;
        }

        let oid = oid?;
        let commit = repo.find_commit(oid)?;

        // Check if this commit modified the collection file
        if commit_modifies_path(&repo, &commit, path)? {
            let timestamp = commit.time().seconds();
            let datetime = chrono::NaiveDateTime::from_timestamp_opt(timestamp, 0)
                .context("Invalid timestamp")?;

            println!(
                "{} {} - {}",
                datetime.format("%Y-%m-%d %H:%M:%S").to_string().cyan(),
                &oid.to_string()[..8].yellow(),
                commit.summary().unwrap_or("No message")
            );

            count += 1;
        }
    }

    Ok(())
}

fn commit_modifies_path(repo: &Repository, commit: &git2::Commit, path: &Path) -> Result<bool> {
    let tree = commit.tree()?;

    if commit.parent_count() == 0 {
        // Initial commit - check if file exists
        return Ok(tree.get_path(path).is_ok());
    }

    let parent = commit.parent(0)?;
    let parent_tree = parent.tree()?;

    let mut diff_opts = DiffOptions::new();
    diff_opts.pathspec(path.to_str().unwrap());

    let diff = repo.diff_tree_to_tree(Some(&parent_tree), Some(&tree), Some(&mut diff_opts))?;

    Ok(diff.stats()?.files_changed() > 0)
}