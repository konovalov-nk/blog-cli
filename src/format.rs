//! Opinionated Markdown formatting via embedded [`mdlint::formatter`](https://crates.io/crates/markdownlint-rs) (same as `mdlint format`).
//! If a file has YAML (`---`) or TOML (`+++`) front matter, only the **body** after the closing
//! delimiter is passed through the formatter; the inner front matter text is preserved.

use anyhow::{anyhow, Context, Result};
use mdlint::formatter;
use mdlint::markdown::detect_front_matter;
use std::fs;
use std::path::PathBuf;
use textwrap::{fill, Options};

fn body_start_offset(original: &str, front_matter_end_line: usize) -> usize {
    original
        .split_inclusive('\n')
        .take(front_matter_end_line)
        .map(str::len)
        .sum()
}

fn starts_with_ordered_marker(s: &str) -> bool {
    let bytes = s.as_bytes();
    let mut i = 0usize;
    while i < bytes.len() && bytes[i].is_ascii_digit() {
        i += 1;
    }
    if i == 0 || i + 1 >= bytes.len() {
        return false;
    }
    (bytes[i] == b'.' || bytes[i] == b')') && bytes[i + 1] == b' '
}

fn is_reference_definition_line(s: &str) -> bool {
    s.starts_with('[') && s.contains("]:")
}

fn is_reflow_candidate_line(line: &str) -> bool {
    let trimmed = line.trim();
    if trimmed.is_empty() {
        return false;
    }
    if line.starts_with("    ") {
        return false;
    }
    if trimmed.starts_with("```")
        || trimmed.starts_with("~~~")
        || trimmed.starts_with('#')
        || trimmed.starts_with('>')
        || trimmed.starts_with('|')
        || trimmed.starts_with("- ")
        || trimmed.starts_with("* ")
        || trimmed.starts_with("+ ")
        || trimmed.starts_with("-\t")
        || trimmed.starts_with("*\t")
        || trimmed.starts_with("+\t")
        || starts_with_ordered_marker(trimmed)
        || is_reference_definition_line(trimmed)
    {
        return false;
    }
    true
}

fn reflow_paragraph(lines: &[String], width: usize) -> Vec<String> {
    if lines.is_empty() {
        return Vec::new();
    }
    let indent_len = lines[0].chars().take_while(|c| c.is_whitespace()).count();
    let indent = " ".repeat(indent_len);
    let text = lines
        .iter()
        .map(|l| l.trim())
        .collect::<Vec<_>>()
        .join(" ")
        .trim()
        .to_string();
    if text.is_empty() {
        return lines.to_vec();
    }
    let options = Options::new(width)
        .initial_indent(&indent)
        .subsequent_indent(&indent)
        .break_words(false)
        .word_splitter(textwrap::WordSplitter::NoHyphenation);
    fill(&text, options).lines().map(str::to_string).collect()
}

fn reflow_markdown(original: &str, line_length: usize) -> String {
    let mut out: Vec<String> = Vec::new();
    let mut paragraph: Vec<String> = Vec::new();
    let mut in_fence = false;
    let mut fence_marker = "";
    let had_trailing_newline = original.ends_with('\n');

    let flush_paragraph = |out: &mut Vec<String>, paragraph: &mut Vec<String>| {
        if paragraph.is_empty() {
            return;
        }
        out.extend(reflow_paragraph(paragraph, line_length));
        paragraph.clear();
    };

    for line in original.lines() {
        let trimmed = line.trim_start();
        if in_fence {
            out.push(line.to_string());
            if trimmed.starts_with(fence_marker) {
                in_fence = false;
                fence_marker = "";
            }
            continue;
        }

        if trimmed.starts_with("```") || trimmed.starts_with("~~~") {
            flush_paragraph(&mut out, &mut paragraph);
            in_fence = true;
            fence_marker = if trimmed.starts_with("```") {
                "```"
            } else {
                "~~~"
            };
            out.push(line.to_string());
            continue;
        }

        if is_reflow_candidate_line(line) {
            paragraph.push(line.to_string());
        } else {
            flush_paragraph(&mut out, &mut paragraph);
            out.push(line.to_string());
        }
    }

    flush_paragraph(&mut out, &mut paragraph);

    let mut result = out.join("\n");
    if had_trailing_newline {
        result.push('\n');
    }
    result
}

fn reformatted_markdown(original: &str, line_length: Option<usize>) -> Option<String> {
    if let Some(fm) = detect_front_matter(original) {
        let body_offset = body_start_offset(original, fm.end_line);
        if body_offset > original.len() {
            return None;
        }
        let (prefix, body) = original.split_at(body_offset);
        let mut formatted_body = formatter::format(body);
        if let Some(width) = line_length {
            formatted_body = reflow_markdown(&formatted_body, width);
        }
        let out = format!("{prefix}{formatted_body}");
        if out == original {
            None
        } else {
            Some(out)
        }
    } else {
        let mut out = formatter::format(original);
        if let Some(width) = line_length {
            out = reflow_markdown(&out, width);
        }
        if out == original {
            None
        } else {
            Some(out)
        }
    }
}

/// Rewrite `.md` files under cwd to canonical style, or `--check` only.
pub fn run(check: bool, line_length: Option<usize>) -> Result<()> {
    let cwd = std::env::current_dir().context("cwd")?;
    let config = crate::mdlint_common::merged_config_for_cwd(&cwd)?;
    let files: Vec<PathBuf> = crate::mdlint_common::markdown_files_under(&cwd, &config)?;

    if files.is_empty() {
        eprintln!("No markdown files found");
        return Ok(());
    }

    let mut any_changed = false;

    for path in &files {
        let original = fs::read_to_string(path).with_context(|| format!("read {}", path.display()))?;
        let Some(formatted) = reformatted_markdown(&original, line_length) else {
            continue;
        };

        any_changed = true;

        if check {
            if let Some(width) = line_length {
                eprintln!("Would reformat+reflow({width}): {}", path.display());
            } else {
                eprintln!("Would reformat: {}", path.display());
            }
        } else {
            fs::write(path, formatted).with_context(|| format!("write {}", path.display()))?;
            if let Some(width) = line_length {
                eprintln!("Reformatted+reflowed({width}): {}", path.display());
            } else {
                eprintln!("Reformatted: {}", path.display());
            }
        }
    }

    if check && any_changed {
        return Err(anyhow!("blog format: files need reformatting (run without --check)"));
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn preserves_frontmatter_prefix_bytes_yaml_crlf() {
        let src = "---\r\ntitle: T\r\ndate: 2026-01-01\r\n---\r\n* Item\n";
        let prefix = "---\r\ntitle: T\r\ndate: 2026-01-01\r\n---\r\n";
        let out = reformatted_markdown(src, None).expect("reformatted");
        assert!(
            out.as_bytes().starts_with(prefix.as_bytes()),
            "front matter prefix changed: {out:?}"
        );
    }

    #[test]
    fn preserves_frontmatter_prefix_bytes_toml() {
        let src = "+++\ntitle = \"T\"\ndate = 2026-01-01\n+++\n* Item\n";
        let prefix = "+++\ntitle = \"T\"\ndate = 2026-01-01\n+++\n";
        let out = reformatted_markdown(src, None).expect("reformatted");
        assert!(
            out.as_bytes().starts_with(prefix.as_bytes()),
            "front matter prefix changed: {out:?}"
        );
    }

    #[test]
    fn no_changes_for_frontmatter_only_file() {
        let src = "---\ntitle: T\ndate: 2026-01-01\n---";
        assert!(reformatted_markdown(src, None).is_none());
    }

    #[test]
    fn reflow_wraps_simple_paragraph() {
        let src = "This is a very long paragraph line that should be wrapped safely into multiple lines for markdown readability.\n";
        let out = reformatted_markdown(src, Some(40)).expect("reformatted");
        assert!(out.lines().count() > 1, "expected wrapped output: {out:?}");
    }

    #[test]
    fn reflow_does_not_wrap_list_items() {
        let src = "- This is a very long list item line that should not be wrapped by conservative paragraph reflow.\n";
        assert!(reformatted_markdown(src, Some(40)).is_none());
    }
}
