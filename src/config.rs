//! Config: prose user/host, XDG config dir + optional repo-local `.blog/config.toml`.
//! Environment overrides file: `BLOG_PROSE_USER`, `BLOG_PROSE_HOST`.

use anyhow::{anyhow, Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

pub const ENV_USER: &str = "BLOG_PROSE_USER";
pub const ENV_HOST: &str = "BLOG_PROSE_HOST";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    /// Prose / pico username (SSH user for prose.sh).
    pub prose_user: String,
    /// Hostname (default `prose.sh`).
    #[serde(default = "default_host")]
    pub prose_host: String,
}

fn default_host() -> String {
    "prose.sh".to_string()
}

impl Default for Config {
    fn default() -> Self {
        Self {
            prose_user: String::new(),
            prose_host: default_host(),
        }
    }
}

impl Config {
    /// Merge: defaults → global file → local `.blog/config.toml` (wins) → env vars.
    pub fn load() -> Result<Self> {
        let mut c = Self::default();

        if let Some(p) = global_config_path() {
            if p.exists() {
                c = Self::read_file(&p).with_context(|| format!("read {}", p.display()))?;
            }
        }

        let local = local_config_path();
        if local.exists() {
            c = Self::read_file(&local).with_context(|| format!("read {}", local.display()))?;
        }

        if let Ok(v) = std::env::var(ENV_USER) {
            if !v.is_empty() {
                c.prose_user = v;
            }
        }
        if let Ok(v) = std::env::var(ENV_HOST) {
            if !v.is_empty() {
                c.prose_host = v;
            }
        }

        Ok(c)
    }

    fn read_file(path: &Path) -> Result<Self> {
        let s = fs::read_to_string(path)?;
        let c: Config = toml::from_str(&s).with_context(|| format!("parse {}", path.display()))?;
        Ok(c)
    }

    pub fn save_global(&self) -> Result<()> {
        let path = global_config_path().ok_or_else(|| anyhow!("no config directory"))?;
        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent).with_context(|| format!("create {}", parent.display()))?;
        }
        let s = toml::to_string_pretty(self).context("serialize config")?;
        fs::write(&path, s).with_context(|| format!("write {}", path.display()))?;
        Ok(())
    }

    pub fn save_local(&self, repo_root: &Path) -> Result<()> {
        let dir = repo_root.join(".blog");
        fs::create_dir_all(&dir).with_context(|| format!("create {}", dir.display()))?;
        let path = dir.join("config.toml");
        let s = toml::to_string_pretty(self).context("serialize config")?;
        fs::write(&path, s).with_context(|| format!("write {}", path.display()))?;
        Ok(())
    }

    pub fn local_config_path() -> PathBuf {
        PathBuf::from(".blog/config.toml")
    }
}

/// XDG config dir: `blog/config.toml` (e.g. `~/.config/blog/config.toml` on Linux).
pub fn global_config_path() -> Option<PathBuf> {
    dirs::config_dir().map(|p| p.join("blog").join("config.toml"))
}

fn local_config_path() -> PathBuf {
    Config::local_config_path()
}

pub fn prose_site_url(cfg: &Config) -> String {
    format!("https://{}.{}", cfg.prose_user, cfg.prose_host)
}
