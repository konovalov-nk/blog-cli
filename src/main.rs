//! Blog CLI: `new`, `format`, `validate`, `publish`, `init`, `config` for prose.sh.

mod components;
mod config;
mod delete;
mod format;
mod mdlint_common;
mod new;
mod publish;
mod republish;
mod validate;

use anyhow::{anyhow, Context, Result};
use clap::{CommandFactory, Parser, Subcommand};
use config::Config;
use republish::RepublishOpts;
use std::path::PathBuf;

#[derive(Parser)]
#[command(name = "blog")]
#[command(
    about = "CLI for a folder-per-post markdown blog (posts/, index.md).",
    long_about = "Run from your blog content repository root. Prose.sh is the main target today; more backends may be added later.\n\
Content layout and workflows live in that repo (README, docs/flows/). Config: blog init, or env BLOG_PROSE_USER / BLOG_PROSE_HOST (see blog config show)."
)]
#[command(version)]
#[command(subcommand_required = false)]
struct Cli {
    #[command(subcommand)]
    command: Option<Commands>,
}

#[derive(Subcommand)]
enum Commands {
    /// Write global config (~/.config/blog/config.toml on Linux; see `blog config path`)
    Init {
        /// Prose / pico username (SSH user). Same as env `BLOG_PROSE_USER`.
        #[arg(long, env = "BLOG_PROSE_USER")]
        user: String,
        #[arg(long, default_value = "prose.sh", env = "BLOG_PROSE_HOST")]
        host: String,
        /// Also write `.blog/config.toml` in the current directory (repo-local)
        #[arg(long)]
        local: bool,
        #[arg(long)]
        force: bool,
    },
    /// Show config file location or contents
    #[command(subcommand)]
    Config(ConfigCmd),
    /// Create `posts/YYYY-MM-DD-<slug>/` with `index.md` from `templates/post.md` and `img/`
    New {
        /// e.g. `my-post-slug` → folder `posts/2026-03-22-my-post-slug/`
        slug: String,
    },
    /// Format Markdown under cwd (embedded mdlint formatter; same as `mdlint format`)
    Format {
        /// Exit with error if any file would change (no writes)
        #[arg(long)]
        check: bool,
        /// Reflow plain paragraph text to target width (conservative mode)
        #[arg(long)]
        reflow: bool,
        /// Target width for `--reflow`
        #[arg(long, default_value_t = 72)]
        line_length: usize,
    },
    /// Run mdlint + lychee on the repo (embedded; no separate install)
    Validate {
        /// Skip markdownlint rules
        #[arg(long)]
        no_mdlint: bool,
        /// Skip HTTP link checks
        #[arg(long)]
        no_lychee: bool,
    },
    /// Upload one post folder to prose.sh (flatten names, print preview URL)
    Publish {
        /// Path to post directory, e.g. `posts/2026-03-22-my-post-slug`
        path: PathBuf,
    },
    /// Upload a single file to prose.sh root (no flatten, for _readme.md etc.)
    PublishFile {
        /// Path to file, e.g. `_readme.md`
        path: PathBuf,
    },
    /// Re-publish posts with uncommitted or recently committed changes
    Republish {
        /// Specific post path to republish, e.g. `posts/2026-03-23-my-post`
        #[arg(long)]
        post: Option<PathBuf>,
        /// Use staged changes instead of unstaged
        #[arg(long)]
        staged: bool,
        /// Re-publish posts changed in the last N commits
        #[arg(long)]
        since: Option<String>,
        /// Show what would be re-published without publishing
        #[arg(long)]
        dry_run: bool,
    },
    /// Delete/unpublish a post from prose.sh
    Delete {
        /// Post name or path, e.g. `2026-04-01-my-post` or `posts/2026-04-01-my-post`
        post: String,
    },
}

#[derive(Subcommand)]
enum ConfigCmd {
    /// Print path to the global config file (if known)
    Path,
    /// Print path to repo-local `.blog/config.toml` (relative to cwd)
    PathLocal,
    /// Print merged config (env overrides file)
    Show,
}

#[tokio::main]
async fn main() {
    if let Err(e) = run().await {
        eprintln!("{e:#}");
        std::process::exit(1);
    }
}

async fn run() -> Result<()> {
    let cli = Cli::parse();
    let command = match cli.command {
        Some(c) => c,
        None => {
            use std::io::Write;
            let mut cmd = Cli::command();
            cmd.print_help()?;
            std::io::stdout().write_all(b"\n")?;
            return Ok(());
        }
    };

    match command {
        Commands::Init {
            user,
            host,
            local,
            force,
        } => {
            let cfg = Config {
                prose_user: user,
                prose_host: host,
            };
            let global = config::global_config_path().ok_or_else(|| {
                anyhow!("could not resolve global config directory (set XDG_CONFIG_HOME or equivalent)")
            })?;
            if global.exists() && !force {
                return Err(anyhow!(
                    "config already exists at {} (use --force to overwrite)",
                    global.display()
                ));
            }
            cfg.save_global()?;
            println!("Wrote {}", global.display());
            if local {
                let cwd = std::env::current_dir().context("cwd")?;
                cfg.save_local(&cwd)?;
                println!(
                    "Wrote {}",
                    cwd.join(".blog/config.toml").display()
                );
            }
            println!(
                "Override with env: {} and {} (see README).",
                config::ENV_USER,
                config::ENV_HOST
            );
        }
        Commands::Config(cmd) => match cmd {
            ConfigCmd::Path => {
                if let Some(p) = config::global_config_path() {
                    println!("{}", p.display());
                } else {
                    return Err(anyhow!("could not resolve global config dir"));
                }
            }
            ConfigCmd::PathLocal => {
                println!("{}", Config::local_config_path().display());
            }
            ConfigCmd::Show => {
                let cfg = Config::load()?;
                println!("prose_user = {:?}", cfg.prose_user);
                println!("prose_host = {:?}", cfg.prose_host);
                if !cfg.prose_user.is_empty() {
                    println!("site = {}", config::prose_site_url(&cfg));
                }
            }
        },
        Commands::New { slug } => {
            new::run(&slug)?;
        }
        Commands::Format {
            check,
            reflow,
            line_length,
        } => {
            let reflow_width = if reflow { Some(line_length) } else { None };
            format::run(check, reflow_width)?;
        }
        Commands::Validate {
            no_mdlint,
            no_lychee,
        } => {
            validate::run(&validate::ValidateOpts {
                no_mdlint,
                no_lychee,
            })
            .await?;
        }
        Commands::Publish { path } => {
            publish::run(&path)?;
        }
        Commands::PublishFile { path } => {
            publish::run_file(&path)?;
        }
        Commands::Republish {
            post,
            staged,
            since,
            dry_run,
        } => {
            republish::run(&RepublishOpts {
                post,
                staged,
                since,
                dry_run,
            })?;
        }
        Commands::Delete { post } => {
            delete::run(&post)?;
        }
    }
    Ok(())
}
