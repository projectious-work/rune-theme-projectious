# Documentation site

Built with Hugo Extended and the
[projectious.work Hugo theme](https://github.com/projectious-work/brand-theme-hugo-vanilla),
pinned in `go.mod`. Node packages supply Tailwind, the icons and Mermaid, and
are pinned in `package-lock.json`.

Run from the repository root:

```sh
./scripts/serve-docs.sh    # http://localhost:1317/rune-theme-projectious/
./scripts/build-docs.sh    # production build into docs-site/public/
```

Pages are Markdown files in `content/`. To update the theme, read its release
notes, then run `hugo mod get github.com/projectious-work/brand-theme-hugo-vanilla@<version>`
and `hugo mod tidy` in this directory. Keep the Mermaid and Tabler versions in
`package.json` equal to the ones the theme names.
