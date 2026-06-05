# Markdown tooling (Rust, embedded in `blog`)

## Install `blog`

The **`blog`** binary is built from this **`blog-cli`** repository. Package name on crates.io: **`blog-cli`**.

```bash
cargo install --path .    # from the blog-cli repo root
```

Run **`blog validate`** from your **blog content** repository root (sibling `../blog` or wherever `posts/` lives). Configuration is read from [`mdlint.toml`](../../mdlint.toml) in this `blog-cli` tree; when you run from the blog repo and no local `mdlint.toml` exists, `blog validate` falls back to that file automatically if `../blog-cli` is present.

It depends on:

| Crate | Role |
| --- | --- |
| [markdownlint-rs](https://crates.io/crates/markdownlint-rs) (library name `mdlint`) | Lint rules (markdownlint / MDxxx), same output style as the standalone `mdlint` CLI |
| [lychee-lib](https://crates.io/crates/lychee-lib) | HTTP(S) and other link checks |

You **do not** install `mdlint` or `lychee` separately for normal use:

```bash
cd ../blog && blog validate
# or from blog root, with ../blog-cli present:
blog validate
```

- **`blog validate`** — runs **mdlint** (markdown rules on all `.md` under cwd, respects `.gitignore`) **then** **lychee** (checks extracted links).
- **`blog validate --no-lychee`** — only markdownlint rules.
- **`blog validate --no-mdlint`** — only link checks.

Config for mdlint: [`mdlint.toml`](../../mdlint.toml) (see above).

## Editor config

[`.markdownlint.json`](../../.markdownlint.json) is for editor extensions that use the classic JSON schema; keep **MD013** line length aligned with `mdlint.toml`.

## Optional standalone CLIs

If you want the upstream binaries on `PATH` (for debugging or scripts), you can still `cargo install markdownlint-rs` and `cargo install lychee` — behavior should match what `blog validate` embeds.
