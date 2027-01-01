# Kitchen sink

Rune's standard components in the projectious.work theme, as a small website: pages in groups, and every example
of a page as its subpage. The pages under "Examples" combine components: a form, settings, a dashboard and an
article. `../../docs-site/content/docs/run-the-kitchen-sink.md` says how to run it on macOS, Linux and in the browser.

Each page begins with the examples "every state": one for each of the 78 component families, with all of its states
beside each other and their names. Hover, pressed and focus stand still there, so you need no pointer to see them.
The controls at the bottom left change how every example looks:

- "All looks side by side" draws each example five times: in Rune's neutral look, light and dark, and in Light, Navy
  Dark and Deep Dark. Dialogs stand inside the panel of their look then.
- "Rune without the theme" shows the neutral look alone.
- "Accessibility" opens the six preferences of the theme: more contrast, text size, looser text, underlined links, less
  motion and less transparency. "System" follows the system's setting. They change every look that is shown, and the
  gallery's own frame; Rune's neutral look has no looser text and no darker backdrop.

- A picture of one page, without a window: `kitchen-sink --snap out.png page=page-form light` (or `navy`, `deep`).  
  `open=motion-dialog` opens a dialog or menu in it, `on=colour-standard` sets a switch. `compare`, `contrast` and
  `neutral` turn the switches on. Formulas are set in the background: add `--at 30 --settle` for them.
- A picture of one example, without header and navigation: `kitchen-sink --scene ui-button--all-states --snap out.png`.
- "Measure" at the bottom left of the Mac app starts the app again and opens ten pages by itself, in the look that you
  have set. Until you close it, the app records what it draws, why, and the GPU, CPU and memory that takes. "Mark" notes
  a moment, and "Logs" shows the folder. Without "Measure" the app writes nothing. The folder is
  `demo/target/macos/logs/`, with one folder for each measurement and at most five of them. A ZIP file in it holds the other files, for sending.
  `src/measure.rs` describes the files. Nothing leaves the computer.
- `../../scripts/demo-web.sh` builds it for the browser, without the measurement. The documentation site shows this
  version; `../../scripts/deploy-docs.sh` builds and publishes it. The address can name a look and a page:
  `?theme=light`, `navy` or `deep`, and `#page-form`.
- Cmd (Ctrl) with plus, minus and zero changes the size, as in a browser.
- The texts of a page are one selection: drag across them, or click into one and press Cmd+A. Cmd+C copies the text,
  with HTML beside it for programs that paste formatted text; Shift+Cmd+C copies the HTML source, and
  Option+Shift+Cmd+C Markdown. HTML and Markdown keep headings, lists, tables, code and links, but no colours or
  positions. Drawn diagrams, trees, menus and dialogs have no text to select, and a selection
  that reaches rows of a long list outside the view copies as text only.

`src/` is Rune's own component gallery, `examples/kit-gallery` of `anomalyco/rune` at
`24916ef18c1ff7f7a22ba55e9cbd963193b0bb57`, under the MIT License in `LICENSE-RUNE`. Changes here:

- `lib.rs`: the theme, its fonts and the start; the tests for Rune's own look are left out
- `explorer.rs`, `explorer/shell.rs`: rewritten; the website around the stories, the choices System, Light, Navy
  Dark and Deep Dark, and Rune's neutral look to compare
- `stories/states.rs`, `stories/states/`: new; every state of each component family, and `families.rs`, the list that
  a test compares with them
- `looks.rs`: new; the looks and settings of the comparison
- `pose.rs`: new; shows a component as if the pointer or the keyboard were on it, with the values that Rune stored in
  it. Like `looks.rs` and `copying.rs` it reads fields that Rune hides from its documentation: check them at an update
- `copying.rs`, `copying/markdown.rs`: new; selecting a whole page, and copying it as HTML or Markdown
- `late_parts.rs`: new; in a browser, builds the view again when Rune has loaded its Mermaid or source code module or
  finished a diagram, and keeps the finished diagrams. Without it they stay source text; check at an update whether Rune
  still keeps only 24
- `pages.rs`: new; which page an example belongs to
- `stories.rs`: also lists the stories of `stories/more.rs` and `stories/screens.rs`
- `stories/screens.rs`: new; whole screens made of many components, the SVG page and the icon page
- `measure.rs`: new; the measurement, on request and in the Mac app only
- `stories/colours.rs`: new; the colour choice with a palette and a dialog
- `stories/cards.rs`: new; cards built from Rune's parts, in place of its plain `Card`
- `stories/notes.rs`: new; the toasts, which also show that a button was pressed
- `stories/overlays.rs`: tooltips and the hover card open under the pointer and on keyboard focus
- `stories/controls.rs`, `stories/display.rs`, `stories/dialogs.rs`, `stories/metrics.rs`: playgrounds with options, buttons
  that show their press, and room around the text of accordions and dialogs
- `stories/images.rs`: also loads the drawings of the SVG page
- `stories/markdown.rs`, `stories/markdown/mermaid.rs`, `stories/table.rs`: their text can be selected and copied
- `stories/markdown/mermaid.rs`: the path of its fixture; the zoomed plan has a frame that scrolls
- `stories/hard_breaks.rs`: its test expects a smaller difference, because the brand's font wraps elsewhere
- `stories/table.rs`: two tables take the height of their frame; without it Rune `6e57ad7` shows no rows
- `stories/link_hover.rs`, `stories/link_popover.rs`: their tests run without header and navigation
- `stories/icons.rs`: the colour of the file tree icons
- `stories/more.rs`: new; the brand overview and components that Rune's gallery does not show

To update Rune, copy the folder again and repeat these changes.
