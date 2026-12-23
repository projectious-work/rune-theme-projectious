# Kitchen sink

Rune's standard components in the projectious.work theme. `../../scripts/demo-macos.sh` builds and opens it.

`src/` is Rune's own component gallery, `examples/kit-gallery` of `anomalyco/rune` at
`24916ef18c1ff7f7a22ba55e9cbd963193b0bb57`, under the MIT License in `LICENSE-RUNE`. Changes here:

- `lib.rs`: the theme, its fonts and the start; the tests for Rune's own look are left out
- `explorer.rs`, `explorer/shell.rs`: the choices System, Light, Navy Dark, Deep Dark, and Rune's neutral look to compare
- `stories.rs`: also lists the stories of `stories/more.rs`
- `stories/markdown/mermaid.rs`: the path of its fixture
- `stories/hard_breaks.rs`: its test expects a smaller difference, because the brand's font wraps elsewhere
- `stories/icons.rs`: the colour of the file tree icons
- `stories/more.rs`: new; the brand overview and components that Rune's gallery does not show

To update Rune, copy the folder again and repeat these changes.
