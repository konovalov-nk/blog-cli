//! Shared [mdlint](https://crates.io/crates/markdownlint-rs) config + file discovery (same rules as `mdlint check` / `mdlint format`).

use anyhow::{anyhow, Result};
use mdlint::config::loader::find_all_configs;
use mdlint::config::{merge_many_configs, Config as MdlintConfig};
use mdlint::glob::FileWalker;
use std::path::{Path, PathBuf};

/// Match `mdlint.toml` `exclude` against discovered paths.
pub fn is_excluded_from_config(path: &Path, excludes: &[PathBuf]) -> bool {
    excludes.iter().any(|exclude| {
        if let Ok(canonical) = exclude.canonicalize() {
            path == canonical || path.starts_with(&canonical)
        } else {
            path == exclude.as_path() || path.starts_with(exclude)
        }
    })
}

/// If cwd has no `mdlint.toml` in its ancestor chain, use sibling `../blog-cli/mdlint.toml`
/// (typical layout: `…/blog` + `…/blog-cli`).
fn mdlint_configs_for_cwd(cwd: &Path) -> Result<Vec<(PathBuf, MdlintConfig)>> {
    let mut configs = find_all_configs(cwd).map_err(|e| anyhow!("{e}"))?;
    if configs.is_empty() {
        if let Some(parent) = cwd.parent() {
            let sibling = parent.join("blog-cli");
            let mdlint = sibling.join("mdlint.toml");
            if mdlint.is_file() {
                configs = find_all_configs(&sibling).map_err(|e| anyhow!("{e}"))?;
            }
        }
    }
    Ok(configs)
}

/// Merged `mdlint` config for the current working tree (defaults if no config found).
pub fn merged_config_for_cwd(cwd: &Path) -> Result<MdlintConfig> {
    let configs = mdlint_configs_for_cwd(cwd)?;
    if configs.is_empty() {
        Ok(MdlintConfig::default())
    } else {
        Ok(merge_many_configs(
            configs.into_iter().map(|(_, c)| c).collect(),
        ))
    }
}

/// All `.md` files under `root` (e.g. cwd), respecting `config.gitignore` and `config.exclude`.
pub fn markdown_files_under(root: &Path, config: &MdlintConfig) -> Result<Vec<PathBuf>> {
    let walker = FileWalker::new(config.gitignore);
    let mut files = walker
        .find_markdown_files(root)
        .map_err(|e| anyhow!("{e}"))?;
    let exclude_paths: Vec<PathBuf> = config.exclude.iter().map(PathBuf::from).collect();
    if !exclude_paths.is_empty() {
        files.retain(|p| !is_excluded_from_config(p, &exclude_paths));
    }
    Ok(files)
}
