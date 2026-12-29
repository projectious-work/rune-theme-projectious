# Third-party notices

rune-theme-projectious contains three font files and the paths of 138 icons from other projects. They
keep their own licenses. An application that you build with the theme contains them too, together with
parts of Rune.

**Ship the copyright notices and license texts with your application**, for example on an "About" page or
in a file next to the program. This also holds for an application whose own source is closed.

## Parts in this repository

| Part | License | Copyright | Text |
|---|---|---|---|
| Plus Jakarta Sans | OFL-1.1 | 2020 The Plus Jakarta Sans Project Authors | [`plus-jakarta-sans-OFL.txt`](brand/fonts/licenses/plus-jakarta-sans-OFL.txt) |
| Source Sans 3 | OFL-1.1 | 2010-2024 Adobe, with Reserved Font Name 'Source' | [`source-sans-3-OFL.txt`](brand/fonts/licenses/source-sans-3-OFL.txt), see below |
| IBM Plex Mono | OFL-1.1 | 2017 IBM Corp. with Reserved Font Name "Plex" | [`ibm-plex-mono-OFL.txt`](brand/fonts/licenses/ibm-plex-mono-OFL.txt), see below |
| Tabler Icons v3.62.0 | MIT | 2020-2026 Paweł Kuna | [`brand/icons/LICENSE`](brand/icons/LICENSE) |

The fonts are Latin subsets from Fontsource 5.3.0. They and their license files are unchanged copies of the
brand release that [`brand/source.toml`](brand/source.toml) names. Two of these license files start with an incomplete
line: the one of Source Sans 3 names Google instead of Adobe, and the one of IBM Plex Mono leaves out the
reserved name. Until a corrected brand release is adopted, replace their first line with this:

```text
Copyright 2010-2024 Adobe (http://www.adobe.com/), with Reserved Font Name 'Source'. All Rights Reserved. Source is a trademark of Adobe in the United States and/or other countries.
```

```text
Copyright © 2017 IBM Corp. with Reserved Font Name "Plex"
```

[`demo/kitchen-sink/`](demo/kitchen-sink/) also contains Rune's component gallery (MIT, Copyright 2026 Anomaly, text
in [`LICENSE-RUNE`](demo/kitchen-sink/LICENSE-RUNE)). It is not part of the theme crate.

## Parts that Rune brings along

As of Rune `6e57ad774e94`. The texts are in Rune's
[`THIRD_PARTY_NOTICES.md`](https://github.com/anomalyco/rune/blob/6e57ad774e94b3409cd24ba138678b43e7e9ff5a/THIRD_PARTY_NOTICES.md)
and in the crates named here. Some of these crates declare only MIT, so a tool that reads
`Cargo.toml` files does not find the part.

| Part | License | Contained when | Where |
|---|---|---|---|
| Rune and Rune Kit | MIT | always | `LICENSE` |
| Unicode data tables | Unicode-3.0 | always | `rune-unicode` |
| Code derived from AccessKit, kurbo and Chromium | MIT or Apache-2.0; BSD-3-Clause for Chromium | Rune feature `a11y-tree`, on by default in Rune | `rune-a11y` |
| Path code derived from Skia and `tiny-skia-path` | BSD-3-Clause | always | `rune-svg` |
| Brotli decompressor with code from Dropbox and the Brotli Authors | BSD-3-Clause and MIT | Rune feature `woff2`, which the brand fonts need | `rune-brotli` |
| Cursor pictures from Chromium | BSD-3-Clause | Windows and Linux | `rune-el` |
| Code derived from `windows-sys` and `windows-link` | MIT | Windows | `rune-win32` |
| Fonts Inter and IBM Plex Mono | OFL-1.1 | Rune feature `embedded-fonts`, on by default in Rune | `rune-text-fonts` |
| Syntax highlighter `@pierre/highlights` | Apache-2.0 | Rune Kit feature `syntax`, on by default in Rune Kit | `rune-highlights` |
| KaTeX fonts, RaTeX, wasmi | OFL-1.1, MIT, MIT or Apache-2.0 | Rune Kit feature `math` | `rune-kit-core` |

The theme turns none of `embedded-fonts`, `woff2`, `syntax` and `math` on; the application decides.
With [rune-kit-extended](https://github.com/projectious-work/rune-kit-extended), see its
`THIRD_PARTY_NOTICES.md` too.

Besides these, name the crates from your `Cargo.lock`.
[`cargo-about`](https://github.com/EmbarkStudios/cargo-about) collects their license texts. It reads what
the crates declare, so add the parts from both tables by hand.

## Documentation site

The published site contains the three font families (OFL-1.1, texts under `fonts/licenses/` on the site),
icons from Tabler Icons (MIT), FlexSearch (Apache-2.0, text under
`licenses/flexsearch/`) and Mermaid (MIT, with its dependencies; notices in
`vendor/mermaid/mermaid.min.js`).
