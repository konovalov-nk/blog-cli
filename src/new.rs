//! Create `posts/YYYY-MM-DD-<slug>/` with `index.md` from the crate template and `img/`.

use anyhow::{anyhow, Context, Result};
use chrono::Utc;
use std::fs;

pub fn run(slug: &str) -> Result<()> {
    validate_slug(slug)?;
    let today = Utc::now().format("%Y-%m-%d").to_string();
    let folder_name = format!("{today}-{slug}");
    let cwd = std::env::current_dir().context("cwd")?;
    let post_dir = cwd.join("posts").join(&folder_name);

    if post_dir.exists() {
        return Err(anyhow!(
            "refusing to overwrite existing directory {}",
            post_dir.display()
        ));
    }

    let template = include_str!(concat!(env!("CARGO_MANIFEST_DIR"), "/templates/post.md"));
    let index_md = apply_today_to_frontmatter(template, &today);

    fs::create_dir_all(&post_dir).with_context(|| format!("create {}", post_dir.display()))?;
    fs::write(post_dir.join("index.md"), index_md)
        .with_context(|| format!("write {}", post_dir.join("index.md").display()))?;
    fs::create_dir(post_dir.join("img"))
        .with_context(|| format!("create {}", post_dir.join("img").display()))?;

    println!("{}", post_dir.display());
    Ok(())
}

fn validate_slug(slug: &str) -> Result<()> {
    if slug.is_empty() {
        return Err(anyhow!("slug must not be empty"));
    }
    if slug != slug.trim() {
        return Err(anyhow!("slug must not have leading or trailing whitespace"));
    }
    if slug.contains('/') || slug.contains('\\') {
        return Err(anyhow!("slug must be a single path segment (no slashes)"));
    }
    if slug.contains("..") {
        return Err(anyhow!("invalid slug"));
    }
    let mut prev_hyphen = false;
    for (i, c) in slug.char_indices() {
        let ok = c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-';
        if !ok {
            return Err(anyhow!(
                "slug may only contain lowercase ASCII letters, digits, and hyphens"
            ));
        }
        if c == '-' {
            if i == 0 {
                return Err(anyhow!("slug must not start with a hyphen"));
            }
            if prev_hyphen {
                return Err(anyhow!("slug must not contain consecutive hyphens"));
            }
            prev_hyphen = true;
        } else {
            prev_hyphen = false;
        }
    }
    if slug.ends_with('-') {
        return Err(anyhow!("slug must not end with a hyphen"));
    }
    Ok(())
}

/// Set `date:` in the YAML frontmatter to `today` (YYYY-MM-DD).
fn apply_today_to_frontmatter(template: &str, today: &str) -> String {
    let mut in_frontmatter = false;
    let mut frontmatter_closed = false;
    let mut out = String::with_capacity(template.len() + 8);

    for line in template.lines() {
        if !frontmatter_closed && line == "---" {
            if !in_frontmatter {
                in_frontmatter = true;
                out.push_str(line);
                out.push('\n');
                continue;
            }
            in_frontmatter = false;
            frontmatter_closed = true;
            out.push_str(line);
            out.push('\n');
            continue;
        }

        if in_frontmatter && line.trim_start().starts_with("date:") {
            out.push_str(&format!("date: {today}\n"));
        } else {
            out.push_str(line);
            out.push('\n');
        }
    }

    if !out.ends_with('\n') {
        out.push('\n');
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn apply_today_replaces_date_line() {
        let t = "---\ntitle: x\ndate: 2000-01-01\n---\n";
        assert_eq!(
            apply_today_to_frontmatter(t, "2026-03-23"),
            "---\ntitle: x\ndate: 2026-03-23\n---\n"
        );
    }
}
