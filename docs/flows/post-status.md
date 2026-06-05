# Concept: post status

Rough model for thinking about posts. Exact detection may later move into a **`blog status`** command; for now use this table mentally.

| Status | Meaning |
| --- | --- |
| **Local draft** | Post exists only under `posts/…` in git; **not** uploaded to prose. No public URL. |
| **Public draft** | File **uploaded** to prose with **`draft: true`**. **Unlisted** (not on index/RSS), but **anyone with the URL** can open it ([prose docs](https://pico.sh/prose#draft)). |
| **Public (listed)** | **`draft: false`** on prose — shows on **blog index** and **RSS**. |

“Published” in the everyday sense usually means **public (listed)**. A **public draft** is still “on the internet” if someone has the link — it is not private.
