# Flow: reusable components

Reusable HTML fragments live in the content repository's `components/`
directory. A component name may contain letters, numbers, `-`, and `_`.

For example, create `components/toptal-badge.html`, then include it on its own
line in a post:

```md
{{ component "toptal-badge" }}
```

`blog publish` expands the directive only in its temporary staging copy. The
checked-in `index.md` remains unchanged. Components may include other
components, but cycles, nesting deeper than 16 levels, and expanded output
larger than 16 MiB are rejected.

Directives inside fenced code blocks are left unchanged. `blog validate`
checks component names, missing files, and cycles without treating HTML
partials as Markdown. If a file under `components/` changes, `blog republish`
conservatively republishes all posts.

Prose.sh sanitizes rendered HTML. Keep styling in `_styles.css`, use supported
HTML elements, and reference SVGs as images instead of embedding inline SVG.
Global CSS and image assets must be uploaded separately with `blog
publish-file`; publishing a post only uploads files from that post's folder.
