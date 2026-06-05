# PLAN

## Goal

Organize a local repository using a **“one folder per post”** layout so that:

- each post lives in its own directory;
- text, images, and other assets stay together;
- it is easy to write, edit, preview locally, and publish;
- the layout stays simple and does not require a heavy static site generator.

**Publishing:** [`prose.sh`](https://pico.sh/prose) is the **first** supported target, but the CLI should not assume prose forever. Longer term, **publishing to prose can be optional** (feature flag or subcommand), with room for **other backends** (e.g. Medium, dev.to) and **cross-posting** the same `index.md` to several platforms—each with its own upload rules and credentials.

---

## Alignment with prose.sh

Official docs: [prose · pico.sh](https://pico.sh/prose). Summary: **your local layout does not conflict with prose**—prose explicitly allows any folder structure on disk; constraints apply **only at upload time**.

### What matches

| Our idea | On prose.sh |
| --- | --- |
| Markdown posts, optional frontmatter | Supported (GFM); see post customization in the docs. |
| `rsync` / `scp` / `sftp` to publish | Same workflow prose documents. |
| `draft`, `date`, `title`, `tags`, `image` / `card` | Supported; `date` in `YYYY-MM-DD` is recommended so the real publish date is preserved. |
| Images next to content locally | Upload image files too; in **rendered** posts prose examples use **root-relative** paths like `![alt](/photo.jpg)`. |
| Blog-level files (`_readme.md`, `_styles.css`, …) | Optional; not required by our repo layout. |

### What prose does *not* preserve (publish contract)

From [Blog structure](https://pico.sh/prose#blog-structure):

- **No directories on the server**—only the **filename** is kept; path segments are lost after upload.
- **Every uploaded filename must be unique** across the whole blog. Two different local folders with the same basename (e.g. two `index.md`) would **overwrite** each other.

So the repo convention `posts/YYYY-MM-DD-slug/index.md` is fine **locally**, but **`blog publish` must not upload `index.md` under that name for every post**. Typical approach: upload the main file as something unique and stable, e.g. `YYYY-MM-DD-slug.md` (matching the folder name), or another globally unique pattern.

### Images and relative links

Docs show references from the site root (`/profile.jpg`). Locally you may use `./img/01.png`; for prose you need a **consistent rule**: e.g. flatten uploads with **unique** names (`YYYY-MM-DD-slug-01.png`) and rewrite links in the published copy, **or** bake root-relative paths and unique basenames into the file before upload. The validator should treat “publishable” paths as part of the contract you choose.

### Frontmatter naming

Prose documents **`description`** for post metadata, not `summary`. Prefer `description` in templates (or map `summary` → `description` in the publish step) so metadata matches [post customization](https://pico.sh/prose#post-customization).

### `draft` semantics

`draft: true` means the post is **unlisted** (not on index / RSS) but is still **reachable by URL**. Plan workflows accordingly (sharing “secret” preview links is expected).

### Future `date`

If `date` is in the future, the post stays **unlisted** until that day—aligns with scheduling expectations.

---

## Core idea

Each post is a separate folder:

```text
posts/YYYY-MM-DD-slug/
```

Inside it: the main markdown file and all related assets:

```text
index.md
cover.webp
img/
assets/
```

That makes each post a self-contained unit: easy to move, archive, delete, back up, and publish.

---

## Target repository layout

**Content repository (`blog`):**

```text
blog/
├── posts/
│   └── …
├── drafts/
│   └── …
└── README.md
```

**Tooling repository (`blog-cli`):** `Cargo.toml`, `src/`, [`templates/post.md`](templates/post.md), [`mdlint.toml`](mdlint.toml), [`docs/`](docs/), this [`plan.md`](plan.md).

---

## Rules and conventions

### 1. Post folder names

Format:

```text
YYYY-MM-DD-slug
```

Examples:

```text
2026-03-22-my-first-post
2026-03-25-spec-driven-dev
2026-04-01-code-review-bottleneck
```

Why:

- sorts well by date;
- human-readable;
- easy to script;
- the slug can be reused in URLs or deployment.

---

### 2. Main post file

In every post folder, the main file must be named:

```text
index.md
```

That simplifies:

- opening the post in an editor;
- scripts and automation;
- a single convention for all posts.

---

### 3. Post assets

All images and files that belong to a post must live next to it:

```text
posts/2026-03-22-my-first-post/
├── index.md
├── cover.webp
└── img/
    ├── 01-diagram.png
    └── 02-chart.webp
```

Optional extras:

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

### 4. Drafts separate from posts

Unfinished work lives in `drafts/`, not in `posts/`.

That gives:

- a clean folder for published / ready posts;
- less accidental clutter in the “production” flow;
- a clear split between drafts and publish-ready material.

---

## `index.md` format

Every post must include frontmatter.

Basic template:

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

## Rust CLI (`blog-cli`)

This **`blog-cli`** repository ships the **`blog`** binary (package **`blog-cli`** on crates.io). Install with `cargo install --path .` from this repo, then use `blog …` from your **content** checkout. No shell scripts for core workflows.

### 1. `blog new <slug>`

Purpose:

- create a new post folder;
- drop in `index.md` from the template;
- create `img/`.

Expected behavior:

- takes a slug;
- fills in the current date automatically;
- creates `posts/YYYY-MM-DD-slug/`;
- copies `templates/post.md` to `index.md`.

Example result:

```text
posts/2026-03-22-my-post/
├── index.md
└── img/
```

**Invocation:** `blog new my-post-slug` (after `cargo install --path .` from `blog-cli`, or `cargo install blog-cli` from crates.io).

---

### 2. `blog publish <path-to-post-folder>`

Purpose:

- publish a specific post to `prose.sh`;
- avoid syncing the whole repo when you do not want to;
- standardize publishing;
- print the canonical prose preview URL after upload.

Expected behavior:

- takes the path to the post folder;
- validates that `index.md` exists;
- publishes the content to `prose.sh` with unique flat filenames.

**Invocation:** `blog publish posts/2026-03-22-my-post`

---

### 3. `blog validate`

Purpose:

- verify that post structure stays consistent.

Checks:

- every folder has `index.md`;
- frontmatter is present;
- `date` is set;
- folder name matches `YYYY-MM-DD-slug`;
- no broken relative links;
- linked images actually exist.

**Invocation:** `blog validate`

---

## Local workflow

### Creating a new post

1. Run `blog new my-post-slug`
2. Open the generated `index.md`
3. Write the body
4. Save images under `img/`
5. Use your editor’s markdown preview

---

### Working with drafts

If a post is not ready yet:

- keep it under `drafts/`, or
- leave it under `posts/` with `draft: true`

Preferred split:

- rough ideas — `drafts/`
- almost-ready posts — `posts/` with `draft: true`

---

### Publishing

When the post is ready:

1. check structure;
2. ensure `title`, `date`, `description`, and `tags` are filled in;
3. set `draft: false` if that matches your workflow;
4. publish to `prose.sh`.

---

## Preview

**Authoritative render:** upload with `draft: true` and open the post’s **direct URL** on prose (unlisted, but same HTML/CSS as production). `blog publish` should print that URL after upload.

**Local (optional, e.g. Linux):** editor markdown preview or terminal tools — quick feedback, not a substitute for prose:

- VS Code / Cursor, Neovim + preview plugin, Emacs;
- [`glow`](https://github.com/charmbracelet/glow) for terminal skim;
- relative `./img/…` links where the preview supports them.

---

## Links and media

### Relative links

Inside posts, use relative paths:

```md
![diagram](./img/01-diagram.png)
```

or

```md
![cover](./cover.webp)
```

Do not stash assets in a global shared dump when they belong to one post.

---

### File formats

Prefer:

- images: `webp`, `png`, `jpg`
- data: `csv`, `json`
- documents: `pdf` only when truly needed

---

## Git workflow

The repo should be a normal git repository.

Principles:

- one post = one folder;
- commit in stages;
- diffs stay scoped to a single post;
- easy to review text and asset changes.

---

## README

`README.md` should explain:

- how the layout works;
- how to create a new post;
- how to preview;
- how to publish;
- naming and frontmatter conventions.

---

## Tooling

**Rust / Cargo** deliver one `blog` binary (`new`, `validate`, `publish`) in this **`blog-cli`** repo — easy to test and ship. The sibling **`blog`** content repo keeps `posts/` and `drafts/` only; layout (`posts/…`, `index.md`) stays stable.

---

## Implementation phases

### Phase 1. Base layout

In the **content** repo, create:

- `posts/`
- `drafts/`
- minimal `README.md`

(Separately, in **`blog-cli`:** crate with `Cargo.toml` + `src/`, plus `templates/post.md`.)

---

### Phase 2. Post template

Add `templates/post.md` and lock down required frontmatter fields.

---

### Phase 3. `blog new`

Implement `blog new <slug>`: dated folder, copy template, `img/`.

---

### Phase 4. `blog validate`

Structure and link checks across `posts/`.

---

### Phase 5. `blog publish`

Deploy one post folder to `prose.sh` (flatten names, print preview URL).

---

### Phase 6. Documentation

Keep `README.md` and `docs/` aligned with the CLI.

---

## Acceptance criteria

The setup is “done” when:

1. a new post is created with one command;
2. every post is fully self-contained in its folder;
3. you can see the real prose render via **`draft: true`** + direct URL (optional local Linux preview is a bonus);
4. drafts are separated from finished posts;
5. structure stays uniform;
6. publishing does not require manual file shuffling;
7. the repo stays understandable after dozens of posts.

---

## Anti-patterns to avoid

Do not:

- dump all `.md` files into one shared folder;
- put all images in a global `assets/images/` with no link to posts;
- use different names for the main markdown file (`post.md`, `article.md`, `main.md`);
- skip frontmatter;
- keep unstructured random draft folders;
- publish everything by hand with zero automation.

---

## Summary

The chosen approach:

- **markdown files in a repo**
- **each post in its own folder**
- **`index.md` as the entry point**
- **assets next to the post**
- **drafts separated**
- **Rust CLI via Cargo** instead of shell scripts or heavy infrastructure

It stays simple enough not to annoy you, and structured enough not to fall apart after 30–100 posts.
