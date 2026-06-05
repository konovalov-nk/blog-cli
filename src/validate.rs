//! Markdown validation: embedded [mdlint](https://crates.io/crates/markdownlint-rs) + [lychee-lib](https://crates.io/crates/lychee-lib).

use anyhow::{anyhow, Context, Result};
use futures::StreamExt;
use lychee_lib::collector::Collector;
use lychee_lib::{ClientBuilder, Input, Response};
use mdlint::format::{DefaultFormatter, Formatter};
use mdlint::lint::{LintEngine, LintResult};
use mdlint::markdown::detect_front_matter;
use mdlint::types::Violation;
use std::collections::HashSet;
use std::io::IsTerminal;

fn body_start_offset(original: &str, front_matter_end_line: usize) -> usize {
    original
        .split_inclusive('\n')
        .take(front_matter_end_line)
        .map(str::len)
        .sum()
}

/// Lint markdown body only when YAML/TOML front matter is present (same as stripping `---` … `---`
/// for rules); line/column in output refer to the **original** file.
fn lint_content_respecting_front_matter(content: &str, engine: &LintEngine) -> Result<Vec<Violation>> {
    if let Some(fm) = detect_front_matter(content) {
        let body_offset = body_start_offset(content, fm.end_line);
        if body_offset > content.len() {
            return Ok(Vec::new());
        }
        let (_, body) = content.split_at(body_offset);
        let mut violations = engine
            .lint_content(body)
            .map_err(|e| anyhow!("{e}"))?;
        let offset = fm.end_line;
        for v in &mut violations {
            v.line += offset;
            if let Some(fix) = v.fix.as_mut() {
                fix.line_start += offset;
                fix.line_end += offset;
            }
        }
        Ok(violations)
    } else {
        engine
            .lint_content(content)
            .map_err(|e| anyhow!("{e}"))
    }
}

/// Run markdownlint rules on all `.md` files under the current directory (respects `.gitignore`).
pub fn run_mdlint() -> Result<()> {
    let cwd = std::env::current_dir().context("cwd")?;
    let config = crate::mdlint_common::merged_config_for_cwd(&cwd)?;
    let files = crate::mdlint_common::markdown_files_under(&cwd, &config)?;

    if files.is_empty() {
        println!("mdlint: no markdown files found");
        return Ok(());
    }

    let engine = LintEngine::new(config);
    let mut lint_result = LintResult::new();
    for file_path in &files {
        let content = std::fs::read_to_string(file_path)?;
        let violations = lint_content_respecting_front_matter(&content, &engine)?;
        if violations.is_empty() {
            lint_result.record_clean_file();
        } else {
            let source_lines: Vec<String> = content.lines().map(str::to_string).collect();
            lint_result.add_file_result(file_path.clone(), violations, source_lines);
        }
    }

    let use_color = std::io::stdout().is_terminal();
    let output = DefaultFormatter::new(use_color).format(&lint_result);
    print!("{output}");

    if lint_result.has_errors() {
        return Err(anyhow!("mdlint: violations found"));
    }
    Ok(())
}

/// Check external links in markdown (and other supported inputs) via lychee.
pub async fn run_lychee() -> Result<()> {
    let root = std::env::current_dir().context("cwd")?;
    let root = root.canonicalize().context("canonicalize cwd")?;

    let inputs: HashSet<Input> = [Input::from_value(".").map_err(|e| anyhow!("{e:?}"))?]
        .into_iter()
        .collect();

    let collector = Collector::new(Some(root), None).map_err(|e| anyhow!("{e:?}"))?;
    let client = ClientBuilder::default()
        .client()
        .map_err(|e| anyhow!("{e:?}"))?;

    let mut stream = Box::pin(collector.collect_links(inputs));
    let mut failed = 0usize;

    while let Some(item) = stream.next().await {
        let req = item.map_err(|e| anyhow!("{e:?}"))?;
        let resp: Response = client.check(req).await.map_err(|e| anyhow!("{e:?}"))?;
        if resp.status().is_error() {
            failed += 1;
            eprintln!("lychee: {resp}");
        }
    }

    if failed > 0 {
        return Err(anyhow!("lychee: {failed} link(s) failed"));
    }
    Ok(())
}

pub async fn run(opts: &ValidateOpts) -> Result<()> {
    if !opts.no_mdlint {
        run_mdlint().context("mdlint")?;
    }
    if !opts.no_lychee {
        run_lychee().await.context("lychee")?;
    }
    Ok(())
}

pub struct ValidateOpts {
    pub no_mdlint: bool,
    pub no_lychee: bool,
}
