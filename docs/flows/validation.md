# Flow: validation

From the **blog repo root**:

```bash
blog validate
```

This runs **embedded** checks (no separate `mdlint` / `lychee` install):

1. **Markdownlint rules** on all `.md` files (respects `.gitignore`) — uses [`mdlint.toml`](../../mdlint.toml).
2. **Link checks** (HTTP(S), etc.) via lychee.

Flags:

- `blog validate --no-lychee` — rules only.
- `blog validate --no-mdlint` — links only.

Same via Make: `make md-validate`, `make md-lint`, `make md-links`.

**Auto-formatting** (rewrite files to canonical style) is **not** part of `blog validate`. For that, use the standalone `mdlint format` binary from [markdownlint-rs](https://crates.io/crates/markdownlint-rs) if you install it, or format in your editor.

**Post-folder rules** (must have `index.md` under `posts/…`, frontmatter shape, etc.) will be added to `blog validate` later; see [`../../plan.md`](../../plan.md).
