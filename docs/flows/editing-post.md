# Flow: editing a post

Assume the post folder already exists, e.g. `posts/2026-03-22-my-slug/`.

## What to edit

| Piece | Where |
| --- | --- |
| Title, date, description, tags, **`draft`** | Frontmatter at the top of `index.md` |
| Body | Markdown below the frontmatter |
| Images | Files under `img/` (or `cover.webp` next to `index.md`) |
| Image in text | Relative links, e.g. `![alt](./img/01.png)` |

## After edits

```bash
blog validate
```

Fix what it reports, then publish when ready (see [draft-and-publish.md](draft-and-publish.md)).
