# Flow: creating a new post

**Convention:** work from the **blog repo root**. New posts use **`draft: true`** by default until you explicitly publish as listed content.

---

## 1. Create skeleton

```bash
blog new my-post-slug
```

**Expected:** `posts/YYYY-MM-DD-my-post-slug/` with `index.md` and `img/` (when `blog new` is implemented). Until then, create the folder by hand to match [`../../plan.md`](../../plan.md).

---

## 2. Set frontmatter (default: draft)

Always include **`draft: true`** for new material unless you know you want it listed immediately.

```md
---
title: …
date: YYYY-MM-DD
draft: true
tags: […]
description: …
---
```

---

## 3. Write and optional assets

- Body: markdown under the frontmatter.
- Images: optional; put files in `img/`, link with `./img/…` (see [editing-post.md](editing-post.md)).

---

## 4. Validate

```bash
blog validate
```

Details: [validation.md](validation.md).

---

## 5. Preview on prose

With **`draft: true`**, run **`blog publish posts/…`** when available; open the URL it prints — unlisted but real prose render ([draft-and-publish.md](draft-and-publish.md)).

---

## 6. List publicly

Set **`draft: false`**, publish again — see [draft-and-publish.md](draft-and-publish.md).

---

## See also

- [README.md](README.md) — all flows
- [post-status.md](post-status.md) — local vs public draft vs listed
- [`../../README.md`](../../README.md) — CLI §
