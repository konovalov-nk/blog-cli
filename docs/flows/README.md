# Flows (blog CLI)

Work **from your blog content repository root** (where `posts/` lives). Install **`blog`** once: from the **`blog-cli`** checkout run `cargo install --path .`, or from the **blog** repo root (with `blog-cli` as a sibling folder) run `cargo install --path ../blog-cli`, then use `blog …`.

| Flow | File |
| --- | --- |
| Create a post (**default `draft: true`**) | [creating-new-post.md](creating-new-post.md) |
| Validate (lint + links) | [validation.md](validation.md) |
| Edit body, images, tags | [editing-post.md](editing-post.md) |
| Reuse HTML components | [components.md](components.md) |
| Switch draft ↔ publish on prose | [draft-and-publish.md](draft-and-publish.md) |
| What “local” / “public draft” / “public” means | [post-status.md](post-status.md) |

Commands: `blog --help`. Overview: [`../../README.md`](../../README.md) § CLI (`blog`).
