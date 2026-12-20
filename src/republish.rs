//! Re-publish posts that have uncommitted or recently committed changes.

use crate::publish;
use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};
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
    let unique_posts = changed_post_dirs(&changed_files, &posts_dir)?;

    if unique_posts.is_empty() {
        println!("No changed posts found.");
        return Ok(());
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

    let mut failed = 0usize;
    for post in &unique_posts {
        if let Some(name) = post.file_name().and_then(|n| n.to_str()) {
            println!("Publishing {}...", name);
            if let Err(e) = publish::run(post) {
                failed += 1;
                eprintln!("Failed to publish {}: {}", name, e);
            }
        }
    }

    if failed > 0 {
        bail!("failed to publish {failed} post(s)");
    }

    Ok(())
}

fn changed_post_dirs(changed_files: &[PathBuf], posts_dir: &Path) -> Result<Vec<PathBuf>> {
    if changed_files
        .iter()
        .any(|path| path.starts_with("components/"))
    {
        return all_post_dirs(posts_dir);
    }

    let mut posts = Vec::new();
    for file in changed_files
        .iter()
        .filter(|path| path.starts_with("posts/"))
    {
        let mut components = file.components();
        components.next();
        let Some(post_dir) = components.next() else {
            continue;
        };
        let post = posts_dir.join(post_dir);
        if !posts.contains(&post) {
            posts.push(post);
        }
    }
    Ok(posts)
}

fn all_post_dirs(posts_dir: &Path) -> Result<Vec<PathBuf>> {
    let mut posts = Vec::new();
    for entry in fs::read_dir(posts_dir).with_context(|| format!("read_dir {}", posts_dir.display()))?
    {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .with_context(|| format!("read file type for {}", path.display()))?;
        if file_type.is_symlink() {
            bail!("post directory cannot be a symlink: {}", path.display());
        }
        if file_type.is_dir() && path.join("index.md").is_file() {
            posts.push(path);
        }
    }
    posts.sort();
    Ok(posts)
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
    let mut files: Vec<PathBuf> = stdout
        .lines()
        .filter(|l| !l.is_empty())
        .map(PathBuf::from)
        .collect();

    if !opts.staged && opts.since.is_none() {
        let untracked = Command::new("git")
            .args(["ls-files", "--others", "--exclude-standard"])
            .output()
            .context("failed to list untracked files")?;
        if !untracked.status.success() {
            bail!("git ls-files failed");
        }
        files.extend(
            String::from_utf8_lossy(&untracked.stdout)
                .lines()
                .filter(|line| !line.is_empty())
                .map(PathBuf::from),
        );
    }

    Ok(files)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    #[test]
    fn component_changes_republish_all_posts() {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "blog-republish-{}-{nonce}",
            std::process::id()
        ));
        let posts_dir = root.join("posts");
        fs::create_dir_all(posts_dir.join("a")).expect("post a");
        fs::create_dir_all(posts_dir.join("b")).expect("post b");
        fs::write(posts_dir.join("a/index.md"), "a").expect("index a");
        fs::write(posts_dir.join("b/index.md"), "b").expect("index b");

        let got = changed_post_dirs(
            &[PathBuf::from("components/toptal-badge.html")],
            &posts_dir,
        )
        .expect("changed posts");

        assert_eq!(got, vec![posts_dir.join("a"), posts_dir.join("b")]);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_post_directories() {
        use std::os::unix::fs::symlink;

        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "blog-republish-symlink-{}-{nonce}",
            std::process::id()
        ));
        let posts_dir = root.join("posts");
        let external_post = root.join("external");
        fs::create_dir_all(&posts_dir).expect("posts");
        fs::create_dir(&external_post).expect("external post");
        fs::write(external_post.join("index.md"), "post").expect("index");
        symlink(&external_post, posts_dir.join("linked")).expect("symlink");

        let error = all_post_dirs(&posts_dir)
            .expect_err("symlink")
            .to_string();

        assert!(error.contains("post directory cannot be a symlink"));
        fs::remove_dir_all(root).expect("cleanup");
    }
}
