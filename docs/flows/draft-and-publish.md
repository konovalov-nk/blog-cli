# Flow: draft ↔ publish (prose.sh)

Prose reads [`draft`](https://pico.sh/prose#draft) from frontmatter.

| `draft` | On prose.sh |
| --- | --- |
| `true` | Post is **uploaded** and **reachable by direct URL**, but **not** on your blog index or RSS. |
| `false` | Post is **listed** on index and RSS (normal “published”). |

## Typical loop

1. Create post with **`draft: true`** (default for `blog new` once implemented).
2. **`blog publish posts/…`** — uploads; keep `draft: true` to preview without listing.
3. When satisfied, set **`draft: false`** in `index.md`.
4. **`blog publish posts/…` again** — updates the live file so the post appears on index/RSS.

To **hide** a post from the index again: set `draft: true` and re-publish (it stays on prose but unlisted; URL may still work — that is prose behavior).

## Reverse: “publish” → “draft”

Same as step 3–4 with `draft: true`.
