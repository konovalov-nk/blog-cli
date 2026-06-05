//! Re-publish posts that have uncommitted or recently committed changes.

use crate::publish;
use anyhow::{bail, Context, Result};
use std::path::PathBuf;
use std::process::Command;

pub struct RepublishOpts {
    pub post: Option<PathBuf>,
    pub staged: bool,
    pub since: Option<String>,
    pub dry_run: bool,
}

pub fn run(opts: &RepublishOpts) -> Result<()> {
    if let Some(ref post_path) = opts.post {
        let cwd = std::env::current_dir().context("cwd")?;
        let full_path = if post_path.is_absolute() {
            post_path.clone()
        } else {
            cwd.join(post_path)
        };

        if opts.dry_run {
            if let Some(name) = full_path.file_name().and_then(|n| n.to_str()) {
                println!("Would republish: {}", name);
            }
            return Ok(());
        }

        if let Some(name) = full_path.file_name().and_then(|n| n.to_str()) {
            println!("Publishing {}...", name);
            publish::run(&full_path)?;
        }
        return Ok(());
    }

    let posts_dir = std::env::current_dir()
        .context("cwd")?
        .join("posts");

    if !posts_dir.is_dir() {
        bail!("posts/ directory not found in current directory");
    }

    let changed_files = get_changed_files(opts)?;
    let changed_files: Vec<PathBuf> = changed_files
        .into_iter()
        .filter(|p| p.starts_with("posts/"))
        .collect();

    if changed_files.is_empty() {
        println!("No changed posts found.");
        return Ok(());
    }

    let changed_posts: Vec<PathBuf> = changed_files
        .into_iter()
        .filter_map(|f| {
            let mut components = f.components();
            components.next();
            let post_dir = components.next()?;
            Some(posts_dir.join(post_dir))
        })
        .collect();

    let mut unique_posts: Vec<PathBuf> = Vec::new();
    for post in changed_posts {
        if !unique_posts.contains(&post) {
            unique_posts.push(post);
        }
    }

    if opts.dry_run {
        println!("Would republish {} post(s):", unique_posts.len());
        for post in &unique_posts {
            if let Some(name) = post.file_name().and_then(|n| n.to_str()) {
                println!("  - {}", name);
            }
        }
        return Ok(());
    }

    for post in &unique_posts {
        if let Some(name) = post.file_name().and_then(|n| n.to_str()) {
            println!("Publishing {}...", name);
            if let Err(e) = publish::run(post) {
                eprintln!("Failed to publish {}: {}", name, e);
            }
        }
    }

    Ok(())
}

fn get_changed_files(opts: &RepublishOpts) -> Result<Vec<PathBuf>> {
    let mut cmd = Command::new("git");

    if opts.staged {
        cmd.arg("diff").arg("--cached").arg("--name-only");
    } else if let Some(ref since) = opts.since {
        cmd.arg("diff").arg(format!("HEAD~{}", since)).arg("--name-only");
    } else {
        cmd.arg("diff").arg("HEAD").arg("--name-only");
    }

    let output = cmd
        .output()
        .context("failed to run git diff")?;

    if !output.status.success() {
        bail!("git diff failed");
    }

    let stdout = String::from_utf8_lossy(&output.stdout);
    let files: Vec<PathBuf> = stdout
        .lines()
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();

    Ok(files)
}