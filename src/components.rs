//! Expand reusable components in Markdown before publishing.

use anyhow::{bail, Context, Result};
use std::fs;
use std::path::{Path, PathBuf};

const COMPONENTS_DIR: &str = "components";
const MAX_DEPTH: usize = 16;
const MAX_EXPANDED_BYTES: usize = 16 * 1024 * 1024;

pub fn content_root(start: &Path) -> PathBuf {
    start
        .ancestors()
        .find(|dir| dir.join(".git").exists() && dir.join("posts").is_dir())
        .or_else(|| start.ancestors().find(|dir| dir.join("posts").is_dir()))
        .unwrap_or(start)
        .to_path_buf()
}

pub fn expand(content: &str, root: &Path) -> Result<String> {
    expand_inner(content, &root.join(COMPONENTS_DIR), &mut Vec::new())
}

fn expand_inner(content: &str, components_dir: &Path, stack: &mut Vec<String>) -> Result<String> {
    let mut out = String::with_capacity(content.len());
    let mut fence: Option<(char, usize)> = None;

    for line in content.split_inclusive('\n') {
        let line_without_newline = line.strip_suffix('\n').unwrap_or(line);
        let line_content = line_without_newline
            .strip_suffix('\r')
            .unwrap_or(line_without_newline);

        if let Some((marker, length)) = fence {
            append_limited(&mut out, line)?;
            if is_closing_fence(line_content, marker, length) {
                fence = None;
            }
            continue;
        }

        if let Some(marker) = fence_marker(line_content) {
            fence = Some(marker);
            append_limited(&mut out, line)?;
            continue;
        }

        if is_indented_code(line_content) {
            append_limited(&mut out, line)?;
            continue;
        }

        let Some(name) = parse_directive(line_content)? else {
            append_limited(&mut out, line)?;
            continue;
        };

        if stack.len() >= MAX_DEPTH {
            bail!("component nesting exceeds {MAX_DEPTH} levels");
        }
        if stack.iter().any(|item| item == name) {
            let mut cycle = stack.clone();
            cycle.push(name.to_string());
            bail!("component cycle: {}", cycle.join(" -> "));
        }

        let component = read_component(name, components_dir)?;
        stack.push(name.to_string());
        let expanded = expand_inner(&component, components_dir, stack)
            .with_context(|| format!("expand component `{name}`"))?;
        stack.pop();

        append_limited(&mut out, &expanded)?;
        if line.ends_with('\n') && !expanded.ends_with('\n') {
            append_limited(&mut out, "\n")?;
        }
    }

    Ok(out)
}

fn append_limited(out: &mut String, value: &str) -> Result<()> {
    let expanded_len = out
        .len()
        .checked_add(value.len())
        .context("expanded component size overflow")?;
    if expanded_len > MAX_EXPANDED_BYTES {
        bail!("expanded content exceeds {MAX_EXPANDED_BYTES} bytes");
    }
    out.push_str(value);
    Ok(())
}

fn read_component(name: &str, components_dir: &Path) -> Result<String> {
    let root = components_dir
        .parent()
        .context("components directory has no parent")?
        .canonicalize()
        .context("resolve content root")?;
    let canonical_dir = components_dir
        .canonicalize()
        .with_context(|| format!("resolve components directory {}", components_dir.display()))?;
    if !canonical_dir.starts_with(&root) {
        bail!(
            "components directory escapes content root: {}",
            components_dir.display()
        );
    }

    let path = components_dir.join(format!("{name}.html"));
    let canonical_path = path
        .canonicalize()
        .with_context(|| format!("resolve component `{name}` at {}", path.display()))?;
    if !canonical_path.starts_with(&canonical_dir) {
        bail!("component `{name}` escapes components directory");
    }
    fs::read_to_string(&canonical_path)
        .with_context(|| format!("read component `{name}` from {}", canonical_path.display()))
}

fn parse_directive(line: &str) -> Result<Option<&str>> {
    let trimmed = line.trim();
    let Some(rest) = trimmed.strip_prefix("{{ component") else {
        return Ok(None);
    };

    if !rest.starts_with(char::is_whitespace) {
        bail!("invalid component directive: {trimmed}");
    }
    let rest = rest.trim_start();
    let Some(rest) = rest.strip_prefix('"') else {
        bail!("component name must be double-quoted: {trimmed}");
    };
    let Some(quote) = rest.find('"') else {
        bail!("unterminated component name: {trimmed}");
    };
    let name = &rest[..quote];
    if rest[quote + 1..].trim() != "}}" {
        bail!("invalid component directive: {trimmed}");
    }
    if name.is_empty()
        || !name
            .chars()
            .all(|ch| ch.is_ascii_alphanumeric() || ch == '-' || ch == '_')
    {
        bail!("invalid component name `{name}`; use letters, numbers, `-`, or `_`");
    }

    Ok(Some(name))
}

fn fence_marker(line: &str) -> Option<(char, usize)> {
    if is_indented_code(line) {
        return None;
    }
    let trimmed = line.trim_start_matches(' ');
    let marker = trimmed.chars().next()?;
    if marker != '`' && marker != '~' {
        return None;
    }
    let length = trimmed.chars().take_while(|ch| *ch == marker).count();
    if length < 3 || (marker == '`' && trimmed[length..].contains('`')) {
        return None;
    }
    Some((marker, length))
}

fn is_closing_fence(line: &str, marker: char, opening_length: usize) -> bool {
    if is_indented_code(line) {
        return false;
    }
    let trimmed = line.trim_start_matches(' ');
    let length = trimmed.chars().take_while(|ch| *ch == marker).count();
    length >= opening_length && trimmed[length..].trim().is_empty()
}

fn is_indented_code(line: &str) -> bool {
    let mut spaces = 0;
    for ch in line.chars() {
        match ch {
            ' ' => {
                spaces += 1;
                if spaces >= 4 {
                    return true;
                }
            }
            '\t' => return true,
            _ => return false,
        }
    }
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{SystemTime, UNIX_EPOCH};

    fn test_root(name: &str) -> PathBuf {
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("time")
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "blog-components-{}-{name}-{nonce}",
            std::process::id()
        ));
        fs::create_dir_all(root.join(COMPONENTS_DIR)).expect("components dir");
        root
    }

    #[test]
    fn expands_nested_components() {
        let root = test_root("nested");
        fs::write(
            root.join("components/card.html"),
            "<aside>{{ component content follows }}</aside>\n{{ component \"link\" }}\n",
        )
        .expect("card");
        fs::write(
            root.join("components/link.html"),
            "<a href=\"/contact\">Contact</a>",
        )
        .expect("link");

        let got = expand("Before\n{{ component \"card\" }}\nAfter\n", &root).expect("expand");

        assert_eq!(
            got,
            "Before\n<aside>{{ component content follows }}</aside>\n<a href=\"/contact\">Contact</a>\nAfter\n"
        );
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn content_root_prefers_repository_over_nested_posts_directory() {
        let root = test_root("content-root");
        fs::create_dir(root.join(".git")).expect("git dir");
        let post = root.join("posts/example");
        fs::create_dir_all(post.join("posts")).expect("nested posts");

        assert_eq!(content_root(&post), root);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn ignores_directives_in_fenced_code() {
        let root = test_root("fence");
        let source = "```md\n```rust\n{{ component \"missing\" }}\n```\n";

        assert_eq!(expand(source, &root).expect("expand"), source);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn ignores_directives_in_indented_code() {
        let root = test_root("indented-code");
        let source = "    {{ component \"missing\" }}\n";

        assert_eq!(expand(source, &root).expect("expand"), source);
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn does_not_treat_backticks_in_info_string_as_a_fence() {
        let root = test_root("backtick-info");
        fs::write(root.join("components/ok.html"), "expanded").expect("component");
        let source = "```bad`info\n{{ component \"ok\" }}\n";

        assert_eq!(
            expand(source, &root).expect("expand"),
            "```bad`info\nexpanded\n"
        );
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn limits_expanded_output() {
        let root = test_root("size-limit");
        fs::write(
            root.join("components/large.html"),
            "x".repeat(MAX_EXPANDED_BYTES),
        )
        .expect("component");

        let error = expand("{{ component \"large\" }}\n", &root)
            .expect_err("size limit")
            .to_string();

        assert!(error.contains("expanded content exceeds"));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn reports_component_cycles() {
        let root = test_root("cycle");
        fs::write(root.join("components/a.html"), "{{ component \"b\" }}\n").expect("a");
        fs::write(root.join("components/b.html"), "{{ component \"a\" }}\n").expect("b");

        let error = expand("{{ component \"a\" }}\n", &root)
            .expect_err("cycle")
            .to_string();

        assert!(error.contains("expand component `a`"));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn rejects_path_traversal() {
        let root = test_root("traversal");

        let error = expand("{{ component \"../secret\" }}\n", &root)
            .expect_err("invalid name")
            .to_string();

        assert!(error.contains("invalid component name"));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[test]
    fn reports_missing_components() {
        let root = test_root("missing");

        let error = expand("{{ component \"missing\" }}\n", &root)
            .expect_err("missing component")
            .to_string();

        assert!(error.contains("resolve component `missing`"));
        fs::remove_dir_all(root).expect("cleanup");
    }

    #[cfg(unix)]
    #[test]
    fn rejects_component_symlink_escapes() {
        use std::os::unix::fs::symlink;

        let root = test_root("symlink");
        fs::write(root.join("secret.html"), "secret").expect("secret");
        symlink(root.join("secret.html"), root.join("components/leak.html")).expect("symlink");

        let error = expand("{{ component \"leak\" }}\n", &root)
            .expect_err("symlink escape")
            .to_string();

        assert!(error.contains("escapes components directory"));
        fs::remove_dir_all(root).expect("cleanup");
    }
}
