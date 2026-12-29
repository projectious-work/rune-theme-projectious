# theme-gallery: requirements (feature, v1)

Normative, *EARS* style. IDs `GAL-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v4` (`RTA-NNN`) and through it `rune-theme-projectious@v3` (`RTP-NNN`); this feature fulfils
`RTP-021`. Names are in `interfaces.toml`, which prevails for them. The **gallery** is the application in
`demo/kitchen-sink/`. A **look** is Rune's neutral theme, light or dark, or an appearance of this theme. A **family** is an
entry of `[families]`. An **example** is one named picture of the gallery, live and drawn by Rune.

## Examples

- **GAL-001** The gallery SHALL have exactly one example `states--<family>` for each family, on the page of that family and
  before the page's other examples.
- **GAL-002** An example of `GAL-001` SHALL show together, each with its name, every state of `[[state]]` that the
  components of the family have, without a pointer or a key being used, except where `[exceptions]` says otherwise.
- **GAL-003** The gallery SHALL draw each state with the component's own code and the values of the look: through the
  component's option for that state, or, where it has none, with the values that the component itself has stored for it.
- **GAL-004** Examples SHALL use invented content without real people, customers or addresses.

## Looks and preferences

- **GAL-005** When the person turns on the comparison, the gallery SHALL draw each example of the page once in each look of
  `[[look]]`, in that order, each on the page colour of its look and with its name.
- **GAL-006** While the comparison is on, a menu, popover or tooltip SHALL open next to the element of its own look, and a
  dialog SHALL stand inside the panel of its look and not block the rest of the page.
- **GAL-007** The sidebar SHALL have a control for each preference that the theme offers and for increased contrast. A
  preference SHALL apply to every look shown; in the neutral looks as far as Rune itself offers it.
- **GAL-008** The words and values of `[[argument]]` SHALL start the gallery in that state, so that a script can make
  pictures.

## Record

- **GAL-009** A test SHALL fail if a public component type of Rune Kit belongs to no family, if a family has no example,
  or if the component ledger (`RTA-043`) and the gallery do not have the same families.
- **GAL-010** A test SHALL build every example in every look, with and without increased contrast, and check that each has
  the names of the states that the gallery's list of families records for it.
- **GAL-011** The gallery SHALL open no connection and write no file, except for a picture or measurement that the person
  asks for.

## Quality

- **Functional suitability** (completeness): 78 of 78 families have an example with their states (`GAL-001`, `GAL-002`).
- **Performance efficiency** (time behaviour): on the reference machine a page with the comparison opens in at most 500 ms,
  and draws 0 frames per second at rest unless it shows progress (`GAL-005`).
- **Usability** (accessibility): the controls of the sidebar can be reached and used with the keyboard and have a name
  for screen readers (`GAL-007`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** arguments of the command line, given by the person who starts the gallery.
An unknown one is ignored. No other input; nothing is received or run.

**Data and class:** invented content, public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
authorization, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
