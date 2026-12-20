//! Publish one post folder to prose.sh by flattening filenames and uploading via scp.

use crate::components;
use crate::config::{self, Config};
use anyhow::{anyhow, bail, Context, Result};
use serde_yaml::{Mapping, Value};
use std::collections::HashMap;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::Command;
use std::time::{SystemTime, UNIX_EPOCH};

pub fn run(post_dir: &Path) -> Result<()> {
    let cwd = std::env::current_dir().context("cwd")?;
    let post_dir = if post_dir.is_absolute() {
        post_dir.to_path_buf()
    } else {
        cwd.join(post_dir)
    };
    let post_metadata = fs::symlink_metadata(&post_dir)
        .with_context(|| format!("post dir not found: {}", post_dir.display()))?;
    if post_metadata.file_type().is_symlink() {
        bail!("post directory cannot be a symlink: {}", post_dir.display());
    }
    let post_dir = post_dir
        .canonicalize()
        .with_context(|| format!("post dir not found: {}", post_dir.display()))?;
    if !post_dir.is_dir() {
        bail!("publish path is not a directory: {}", post_dir.display());
    }

    let folder_name = post_dir
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow!("invalid post directory name"))?
        .to_string();

    let index_md = post_dir.join("index.md");
    if !index_md.is_file() {
        bail!("missing index.md in {}", post_dir.display());
    }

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

    let files = collect_files(&post_dir)?;
    let upload_map = build_upload_map(&post_dir, &folder_name, &files)?;

    let original_index =
        fs::read_to_string(&index_md).with_context(|| format!("read {}", index_md.display()))?;
    let normalized_index = strip_utf8_bom(&original_index);
    let (fm, body) = parse_yaml_frontmatter(normalized_index)
        .with_context(|| format!("invalid frontmatter in {}", index_md.display()))?;
    let normalized_yaml = serialize_yaml_frontmatter(&fm)?;
    let content_root = components::content_root(&post_dir);
    let expanded_body = components::expand(&body, &content_root)
        .with_context(|| format!("expand components in {}", index_md.display()))?;
    let rewritten_body = rewrite_markdown_links(&expanded_body, &upload_map)?;
    let rewritten_index = compose_markdown(&normalized_yaml, &rewritten_body);

    let staging = build_staging_dir(&folder_name)?;
    let staged_main = staging.join(format!("{folder_name}.md"));
    fs::write(&staged_main, rewritten_index)
        .with_context(|| format!("write {}", staged_main.display()))?;

    let mut staged_files = vec![staged_main];
    for abs_path in files {
        let rel = abs_path
            .strip_prefix(&post_dir)
            .with_context(|| format!("strip prefix for {}", abs_path.display()))?;
        if rel == Path::new("index.md") {
            continue;
        }
        let name = upload_map
            .get(rel)
            .ok_or_else(|| anyhow!("missing flattened name for {}", rel.display()))?;
        let target = staging.join(name);
        fs::copy(&abs_path, &target)
            .with_context(|| format!("copy {} -> {}", abs_path.display(), target.display()))?;
        staged_files.push(target);
    }

    let remote = format!("{}@{}:{}", cfg.prose_user, cfg.prose_host, "/");
    for file in &staged_files {
        run_scp(file, &remote)?;
    }

    let base = config::prose_site_url(&cfg);
    let preview_url = format!("{base}/{folder_name}");
    println!("{preview_url}");
    Ok(())
}

pub fn run_file(file_path: &Path) -> Result<()> {
    let cwd = std::env::current_dir().context("cwd")?;
    let file_path = if file_path.is_absolute() {
        file_path.to_path_buf()
    } else {
        cwd.join(file_path)
    };
    let file_path = file_path
        .canonicalize()
        .with_context(|| format!("file not found: {}", file_path.display()))?;
    if !file_path.is_file() {
        bail!("publish path is not a file: {}", file_path.display());
    }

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

    let remote = format!("{}@{}:{}", cfg.prose_user, cfg.prose_host, "/");
    run_scp(&file_path, &remote)?;

    let base = config::prose_site_url(&cfg);
    let file_name = file_path
        .file_name()
        .and_then(|n| n.to_str())
        .ok_or_else(|| anyhow!("invalid file name"))?;
    let preview_url = format!("{base}/{file_name}");
    println!("{preview_url}");
    Ok(())
}

fn collect_files(post_dir: &Path) -> Result<Vec<PathBuf>> {
    let mut files = Vec::new();
    collect_files_rec(post_dir, post_dir, &mut files)?;
    Ok(files)
}

fn collect_files_rec(root: &Path, dir: &Path, out: &mut Vec<PathBuf>) -> Result<()> {
    for entry in fs::read_dir(dir).with_context(|| format!("read_dir {}", dir.display()))? {
        let entry = entry?;
        let path = entry.path();
        let file_type = entry
            .file_type()
            .with_context(|| format!("read file type for {}", path.display()))?;
        if file_type.is_symlink() {
            bail!("symlinks are not supported in post folders: {}", path.display());
        }
        if file_type.is_dir() {
            collect_files_rec(root, &path, out)?;
            continue;
        }
        if !file_type.is_file() {
            continue;
        }
        let rel = path
            .strip_prefix(root)
            .with_context(|| format!("strip prefix for {}", path.display()))?;
        if rel
            .components()
            .any(|c| matches!(c, Component::Normal(s) if s == ".DS_Store"))
        {
            continue;
        }
        out.push(path);
    }
    Ok(())
}

fn build_upload_map(
    post_dir: &Path,
    folder_name: &str,
    files: &[PathBuf],
) -> Result<HashMap<PathBuf, String>> {
    let mut upload_map = HashMap::new();
    let mut remote_names = HashMap::<String, PathBuf>::new();
    for abs_path in files {
        let rel = abs_path
            .strip_prefix(post_dir)
            .with_context(|| format!("strip prefix for {}", abs_path.display()))?;
        let remote_name = flattened_name(folder_name, rel)?;
        if let Some(previous) = remote_names.insert(remote_name.clone(), rel.to_path_buf()) {
            bail!(
                "name collision after flattening: {} and {} -> {}",
                previous.display(),
                rel.display(),
                remote_name
            );
        }
        upload_map.insert(rel.to_path_buf(), remote_name);
    }
    Ok(upload_map)
}

fn flattened_name(folder_name: &str, rel: &Path) -> Result<String> {
    let rel_str = rel
        .to_str()
        .ok_or_else(|| anyhow!("non-utf8 path not supported: {}", rel.display()))?;
    if rel_str == "index.md" {
        return Ok(format!("{folder_name}.md"));
    }
    let replaced = rel_str.replace('/', "-");
    Ok(format!("{folder_name}-{replaced}"))
}

fn build_staging_dir(folder_name: &str) -> Result<PathBuf> {
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .context("system time")?
        .as_millis();
    let pid = std::process::id();
    let dir = std::env::temp_dir().join(format!("blog-publish-{folder_name}-{pid}-{now}"));
    fs::create_dir_all(&dir).with_context(|| format!("create {}", dir.display()))?;
    Ok(dir)
}

fn run_scp(local_file: &Path, remote: &str) -> Result<()> {
    let status = Command::new("scp")
        .arg(local_file)
        .arg(remote)
        .status()
        .with_context(|| format!("run scp for {}", local_file.display()))?;
    if !status.success() {
        bail!("scp failed for {}", local_file.display());
    }
    Ok(())
}

fn strip_utf8_bom(s: &str) -> &str {
    s.strip_prefix('\u{feff}').unwrap_or(s)
}

fn parse_yaml_frontmatter(content: &str) -> Result<(Mapping, String)> {
    let content = content.replace("\r\n", "\n");
    if !content.starts_with("---\n") {
        bail!("frontmatter must start at the first line with `---`");
    }
    let rest = &content["---\n".len()..];
    let close = rest
        .find("\n---\n")
        .ok_or_else(|| anyhow!("missing closing `---` line in frontmatter"))?;
    let yaml_text = &rest[..close];
    let body = rest[close + "\n---\n".len()..].to_string();
    let parsed: Value = match serde_yaml::from_str(yaml_text) {
        Ok(v) => v,
        Err(_) => {
            let sanitized = sanitize_yaml_frontmatter(yaml_text);
            serde_yaml::from_str(&sanitized).context("parse YAML frontmatter")?
        }
    };
    let mapping = parsed
        .as_mapping()
        .cloned()
        .ok_or_else(|| anyhow!("frontmatter must be a YAML mapping/object"))?;
    Ok((mapping, body))
}

pub(crate) fn sanitize_yaml_frontmatter(yaml_text: &str) -> String {
    let mut out = String::new();
    for line in yaml_text.lines() {
        let trimmed = line.trim_start();
        if trimmed.starts_with('#') || trimmed.is_empty() {
            out.push_str(line);
            out.push('\n');
            continue;
        }
        if let Some((k, v)) = line.split_once(':') {
            let key = k.trim();
            let value = v.trim_start();
            if key.is_empty() || value.is_empty() {
                out.push_str(line);
                out.push('\n');
                continue;
            }
            let needs_quote = value.contains(": ")
                && !value.starts_with('"')
                && !value.starts_with('\'')
                && !value.starts_with('[')
                && !value.starts_with('{')
                && !value.starts_with('|')
                && !value.starts_with('>');
            if needs_quote {
                let escaped = value.replace('\"', "\\\"");
                out.push_str(k);
                out.push_str(": \"");
                out.push_str(&escaped);
                out.push_str("\"\n");
                continue;
            }
        }
        out.push_str(line);
        out.push('\n');
    }
    out
}

fn serialize_yaml_frontmatter(mapping: &Mapping) -> Result<String> {
    let mut s = serde_yaml::to_string(mapping).context("serialize YAML frontmatter")?;
    if let Some(stripped) = s.strip_prefix("---\n") {
        s = stripped.to_string();
    }
    if !s.ends_with('\n') {
        s.push('\n');
    }
    Ok(s)
}

fn compose_markdown(frontmatter_yaml: &str, body: &str) -> String {
    format!("---\n{frontmatter_yaml}---\n{body}")
}

fn rewrite_markdown_links(content: &str, upload_map: &HashMap<PathBuf, String>) -> Result<String> {
    let mut out = String::new();
    for line in content.lines() {
        let rewritten = rewrite_line(line, upload_map)?;
        out.push_str(&rewritten);
        out.push('\n');
    }
    if !content.ends_with('\n') {
        out.pop();
    }
    Ok(out)
}

fn rewrite_line(line: &str, upload_map: &HashMap<PathBuf, String>) -> Result<String> {
    let mut out = String::with_capacity(line.len());
    let mut rest = line;
    while let Some(start) = rest.find("](") {
        let before = &rest[..start + 2];
        out.push_str(before);
        rest = &rest[start + 2..];
        if let Some(end) = rest.find(')') {
            let target = &rest[..end];
            let rewritten = rewrite_target(target, upload_map)?;
            out.push_str(&rewritten);
            out.push(')');
            rest = &rest[end + 1..];
        } else {
            out.push_str(rest);
            rest = "";
        }
    }
    out.push_str(rest);
    Ok(out)
}

fn rewrite_target(target: &str, upload_map: &HashMap<PathBuf, String>) -> Result<String> {
    let clean = target.trim();
    if clean.is_empty()
        || clean.starts_with("http://")
        || clean.starts_with("https://")
        || clean.starts_with("mailto:")
        || clean.starts_with('#')
        || clean.starts_with('/')
    {
        return Ok(target.to_string());
    }

    let (path_part, suffix) = split_suffix(clean);
    let rel = normalize_rel(path_part)?;
    if let Some(flat) = upload_map.get(&rel) {
        return Ok(format!("{flat}{suffix}"));
    }
    Ok(target.to_string())
}

fn split_suffix(target: &str) -> (&str, &str) {
    let mut cut = target.len();
    if let Some(i) = target.find('#') {
        cut = cut.min(i);
    }
    if let Some(i) = target.find('?') {
        cut = cut.min(i);
    }
    target.split_at(cut)
}

fn normalize_rel(path_str: &str) -> Result<PathBuf> {
    let p = Path::new(path_str);
    let mut parts = Vec::<String>::new();
    for c in p.components() {
        match c {
            Component::CurDir => {}
            Component::Normal(s) => parts.push(s.to_string_lossy().to_string()),
            Component::ParentDir => {
                if parts.pop().is_none() {
                    bail!("unsupported parent-dir reference in link: {path_str}");
                }
            }
            Component::RootDir | Component::Prefix(_) => {
                bail!("unsupported absolute path in link: {path_str}");
            }
        }
    }
    Ok(parts.into_iter().collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn flatten_names() {
        let name = flattened_name("2026-03-23-test", Path::new("img/a.png")).expect("name");
        assert_eq!(name, "2026-03-23-test-img-a.png");
    }

    #[test]
    fn detects_flattened_name_collisions() {
        let root = Path::new("/tmp/post");
        let files = vec![root.join("a/b.png"), root.join("a-b.png")];

        let error = build_upload_map(root, "post", &files)
            .expect_err("collision")
            .to_string();

        assert!(error.contains("name collision after flattening"));
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_post_files() {
        use std::os::unix::fs::symlink;

        let root = build_staging_dir("symlink-test").expect("root");
        fs::write(root.join("index.md"), "post").expect("index");
        symlink(root.join("index.md"), root.join("linked.md")).expect("symlink");

        let error = collect_files(&root).expect_err("symlink").to_string();

        assert!(error.contains("symlinks are not supported"));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[cfg(unix)]
    #[test]
    fn rejects_symlinked_post_directories() {
        use std::os::unix::fs::symlink;

        let root = build_staging_dir("symlinked-post-test").expect("root");
        let post = root.join("post");
        fs::create_dir(&post).expect("post");
        fs::write(post.join("index.md"), "post").expect("index");
        let linked_post = root.join("linked-post");
        symlink(&post, &linked_post).expect("symlink");

        let error = run(&linked_post).expect_err("symlink").to_string();

        assert!(error.contains("post directory cannot be a symlink"));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn rewrite_relative_image() {
        let mut map = HashMap::new();
        map.insert(
            PathBuf::from("img/01.png"),
            "2026-03-23-test-img-01.png".to_string(),
        );
        let got = rewrite_line("![x](./img/01.png)", &map).expect("rewrite");
        assert_eq!(got, "![x](2026-03-23-test-img-01.png)");
    }

    #[test]
    fn keeps_external_links() {
        let map = HashMap::new();
        let got = rewrite_line("[x](https://example.com)", &map).expect("rewrite");
        assert_eq!(got, "[x](https://example.com)");
    }

    #[test]
    fn strips_utf8_bom() {
        let src = "\u{feff}---\ntitle: x\n---\n";
        assert_eq!(strip_utf8_bom(src), "---\ntitle: x\n---\n");
    }

    #[test]
    fn parses_and_keeps_title_with_colon() {
        let src = "---\ntitle: Solving X, Part 1: Y\ndate: 2026-03-23\ndraft: true\n---\n# T\n";
        let (fm, body) = parse_yaml_frontmatter(src).expect("parse");
        let yaml = serialize_yaml_frontmatter(&fm).expect("serialize");
        let out = compose_markdown(&yaml, &body);
        assert!(out.starts_with("---\n"));
        assert!(out.contains("title: 'Solving X, Part 1: Y'") || out.contains("title: Solving X, Part 1: Y"));
    }

    #[test]
    fn sanitize_quotes_plain_value_with_inner_colon() {
        let s = sanitize_yaml_frontmatter("title: Part 1: Intro\ndraft: true\n");
        assert!(s.contains("title: \"Part 1: Intro\""));
        assert!(s.contains("draft: true"));
    }
}
