//! Delete/unpublish a post from prose.sh.

use crate::config::{self, Config};
use anyhow::{bail, Context, Result};
use std::io::Write;
use std::path::PathBuf;
use std::process::{Command, Stdio};

pub fn run(post_name: &str) -> Result<()> {
    let cfg = Config::load().context("load config")?;
    if cfg.prose_user.trim().is_empty() {
        bail!(
            "missing prose user; run `blog init --user <name>` or set {}",
            config::ENV_USER
        );
    }
    if cfg.prose_host.trim().is_empty() {
        bail!(
            "missing prose host; run `blog init --host <host>` or set {}",
            config::ENV_HOST
        );
    }

    let folder_name = resolve_folder_name(post_name)?;
    let remote_file = format!("{}.md", folder_name);

    let sftp_dest = format!("{}@{}", cfg.prose_user, cfg.prose_host);

    let mut child = Command::new("sftp")
        .arg("-b")
        .arg("-")
        .arg(&sftp_dest)
        .stdin(Stdio::piped())
        .spawn()
        .with_context(|| format!("spawn sftp"))?;

    if let Some(ref mut stdin) = child.stdin {
        stdin.write_all(format!("rm /{remote_file}\n").as_bytes())?;
    }

    let status = child.wait().with_context(|| "wait for sftp")?;

    if !status.success() {
        bail!("sftp rm failed for /{}", remote_file);
    }

    println!("Deleted https://{}/{}", config::prose_site_url(&cfg), folder_name);
    Ok(())
}

fn resolve_folder_name(post_name: &str) -> Result<String> {
    if post_name.starts_with("posts/") {
        let path = PathBuf::from(post_name);
        if let Some(name) = path.file_name().and_then(|n| n.to_str()) {
            return Ok(name.to_string());
        }
    }
    Ok(post_name.to_string())
}