# blog-cli

Rust crate **`blog-cli`**, binary **`blog`**: `init`, `config`, `new`, `validate`, `publish` for a folder-per-post markdown workflow. **`prose.sh`** is the main publishing target today; other backends may come later.

This repository holds the **CLI source**, **[`docs/`](docs/)**, **[`templates/post.md`](templates/post.md)** (skeleton for `blog new`), **[`mdlint.toml`](mdlint.toml)**, **[`plan.md`](plan.md)**, and the **[`Makefile`](Makefile)** to build the tool. **Post content** (`posts/`, `drafts/`) lives in a separate repo — e.g. sibling **[`blog`](../blog)**.

**Each post** is one folder with `index.md` and assets next to it — see the principles below and [`docs/flows/README.md`](docs/flows/README.md).

---

## Layout (this repo)

```text
blog-cli/
├── src/
├── docs/
│   ├── flows/
│   └── tooling/
├── templates/
│   └── post.md
├── mdlint.toml
├── .markdownlint.json
├── Cargo.toml
├── README.md
└── plan.md
```

Install:

```bash
cargo install --path .    # from this directory
```

---

## CLI (`blog`)

Run **`blog`** from the **blog content repository root** (where `posts/` and `drafts/` live). `blog validate` loads [`mdlint.toml`](mdlint.toml) from the current directory; if none is found along the path, it falls back to **`../blog-cli/mdlint.toml`** when this repo sits next to your blog checkout.

Command reference:

```bash
blog --help
blog validate --help
```

**Subcommands:** `init`, `config`, `new`, `validate`, `publish` — behavior and flags are in `--help` output.

**Workflows** (narrative, not duplicated here): [`docs/flows/README.md`](docs/flows/README.md).

### Common commands

```bash
blog init --user YOUR_PICO_USER
blog config show
blog new my-post-slug
blog validate
blog publish posts/2026-03-22-my-post-slug
```

Reusable HTML fragments can be stored under `components/` and included from a
post with `{{ component "name" }}`. See
[`docs/flows/components.md`](docs/flows/components.md).

Published crate: **`blog-cli`**; executable: **`blog`**.

### Make (optional)

`make help` lists targets. Shortcuts for markdown: `make md-validate`, `make md-lint`, `make md-links` (call `blog validate`). See the [`Makefile`](Makefile).

### Markdown checks (built into `blog`)

`blog validate` embeds [markdownlint-rs](https://crates.io/crates/markdownlint-rs) (`mdlint` rules) and [lychee-lib](https://crates.io/crates/lychee-lib) — **no separate `cargo install mdlint` / `lychee`** for normal use.

```bash
blog validate
blog validate --no-lychee    # rules only
blog validate --no-mdlint    # links only
```

Config: [`mdlint.toml`](mdlint.toml). Details: [`docs/tooling/markdown.md`](docs/tooling/markdown.md).

**Repo layout** (`posts/…`, frontmatter, relative images) can be added on top of the same `validate` command later.

---

## Principles

### 1. One post = one folder

Each post lives under:

```text
posts/YYYY-MM-DD-slug/
```

Examples:

```text
posts/2026-03-22-my-first-post/
posts/2026-03-25-spec-driven-dev/
posts/2026-04-01-code-review-bottleneck/
```

That gives sensible sorting, clear names, and easy scripting.

---

### 2. Main file is always `index.md`

Inside every post folder, the main markdown file always has the same name:

```text
index.md
```

No `post.md`, `article.md`, `main.md`, or other chaos.

---

### 3. Assets live next to the post

If an image belongs to a post, it stays in that post’s folder.

Example:

```text
posts/2026-03-22-my-first-post/
├── index.md
├── cover.webp
└── img/
    ├── 01-diagram.png
    └── 02-chart.webp
```

For extra files you can add, for example:

```text
assets/
files/
data/
```

Example:

```text
posts/2026-03-22-my-first-post/
├── index.md
├── cover.webp
├── img/
│   └── 01-diagram.png
└── data/
    └── benchmark.csv
```

---

### 4. Drafts live in `drafts/`

Rough ideas and unfinished drafts go in `drafts/`.

When something becomes a real post, move it into `posts/`.

Rule of thumb:

- `drafts/` — raw notes and sketches
- `posts/` — structured posts, even if they still have `draft: true`

---

## Post format

Every `index.md` must start with frontmatter.

Example:

```md
---
title: My Post Title
date: 2026-03-22
draft: true
tags: [ai, engineering]
description: One-sentence description here.
---

# My Post Title

## Context

## Problem

## Solution

## Trade-offs

## Conclusion
```

---

## Post template

File: `templates/post.md`

```md
---
title:
date:
draft: true
tags: []
description:
---

#

## Context

## Problem

## Solution

## Trade-offs

## Conclusion
```

---

## Naming

### Post folders

Format:

```text
YYYY-MM-DD-slug
```

### Files inside a post

Suggested:

- `index.md` — main text
- `cover.webp` — cover image
- `img/01-diagram.png`
- `img/02-example.webp`

Names should be predictable and sort cleanly.

---

## Image links

In markdown, use **relative paths**.

Examples:

```md
![cover](./cover.webp)
```

```md
![diagram](./img/01-diagram.png)
```

Do not pile all project images into one global folder when they belong to a single post.

---

## Local workflow

### Creating a new post

```bash
blog new my-post-slug
```

Expected result:

```text
posts/2026-03-22-my-post/
├── index.md
└── img/
```

Then:

1. open `index.md`
2. fill in frontmatter
3. write the body
4. put images in `img/`
5. preview locally in your editor

---

### Preview

**On prose:** use `draft: true`, upload, then open the direct post URL in the browser — that is the real prose render (unlisted until you set `draft: false`). Prefer a publish command that prints the URL.

**Locally (optional, e.g. on Linux):** editor markdown preview, or terminal tools like [`glow`](https://github.com/charmbracelet/glow) for a quick read; images may render best in an editor or browser, not in all terminal viewers.

---

### Publishing

```bash
blog publish posts/2026-03-22-my-post
```

Before publishing, check:

- `index.md` exists
- `title`, `date`, and `description` are filled in
- if you use images, relative links resolve to real files
- `draft: false` when the post should appear on the index / RSS

---

### Validation

```bash
blog validate
```

It should verify:

- each post folder has `index.md`
- folder name matches `YYYY-MM-DD-slug`
- frontmatter is present
- `date` is set
- relative links are not broken
- referenced files exist

---

## Git workflow

This is a normal git repository.

Benefits:

- one post = one self-contained folder
- clean diffs
- easy reviews
- easy to move or archive posts
- structure stays sane after many articles

---

## Anti-patterns

Avoid:

- putting all `.md` files in one shared folder
- storing all images in a global `assets/images/`
- using different names for the main post file
- writing posts without frontmatter
- mixing drafts with finished posts
- publishing everything by hand with no automation

---

## In short

This repository is built around:

- **each post in its own folder**
- **main file always `index.md`**
- **assets next to the post**
- **drafts separated**
- **preview on prose via `draft` + URL** (optional local editor/terminal preview)
- **publishing via the `blog` CLI** (this repository)

That is enough to keep the blog from turning into a mess after 20–50 posts.
