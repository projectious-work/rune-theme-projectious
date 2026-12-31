# Documentation site

Built with Hugo and the
[projectious.work Hugo theme](https://github.com/projectious-work/brand-theme-hugo-vanilla),
pinned in `go.mod`. Node packages supply Tailwind, the icons and Mermaid, and
are pinned in `package-lock.json`.

Run from the repository root:

```sh
./scripts/serve-docs.sh    # http://localhost:1317/rune-theme-projectious/
./scripts/build-docs.sh    # production build into docs-site/public/
```

The page `content/kitchen-sink.md` links to the kitchen sink for the browser, `kitchen-sink/live/`. Only
`./scripts/deploy-docs.sh` adds that folder, so the link leads nowhere in the preview. The pictures in
`static/kitchen-sink-images/` come from `kitchen-sink --snap` (see `demo/kitchen-sink/README.md`),
reduced to 2040 x 1350 and saved as WebP; the README shows them too. Take new ones when the look changes.

Pages are Markdown files in `content/`. To update the theme, read its release
notes, then run `hugo mod get github.com/projectious-work/brand-theme-hugo-vanilla@<version>`
and `hugo mod tidy` in this directory. Keep the Mermaid and Tabler versions in
`package.json` equal to the ones the theme names.

## Logo

`static/logo/` has the project's logo, each file for light and for dark pages. The logo shows the theme's three
appearances and uses the brand's colours. It is not the projectious.work mark.

- `rune-theme-logo-*`: symbol and name.
- `rune-theme-symbol-*`: the symbol alone, from 48 px on.
- `rune-theme-symbol-small-*`: a simpler drawing for less than 48 px. The website's header uses it.
- `rune-theme-favicon.svg` and `rune-theme-apple-touch-icon-180.png`: icons for browsers and phones.
