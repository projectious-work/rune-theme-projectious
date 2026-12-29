# rune-theme-projectious: acceptance journeys (concept, v3)

## J1 A developer brands an application

1. The developer adds the crate from a release tag (`RTP-003`, `RTP-025`).
2. The developer applies the theme to the application's window, and a second time to one panel only
   (`RTP-004`, `RTP-034`).
3. Buttons, fields, dialogs and menus show brand values. The application's code contains no brand
   colour (`RTP-001`, `RTP-017`).
4. The developer opens the list of supplied values and finds the brand release and every known
   deviation (`RTP-006`, `RTP-007`, `RTP-017`).

## J2 A person changes the appearance

1. The system is light: the application is Light (`RTP-014`).
2. The person sets the system to dark: the application becomes Navy Dark (`RTP-014`).
3. The person chooses Deep Dark in the application (`RTP-015`).
4. The half-written text, the selection and the scroll position are unchanged after each step
   (`RTP-016`).

## J3 A person needs stronger presentation

1. The system asks for more contrast: the application follows (`RTP-032`).
2. The person turns on 150 % text, underlined links and reduced motion (`RTP-019`).
3. Text stays readable, the focus ring is clear, and entered text is kept, in every appearance
   (`RTP-016`, `RTP-018`, `RTP-030`).

## J4 The brand changes

1. The brand owner publishes a new brand release (`RTP-011`).
2. A maintainer adopts it in one reviewed change that names the new release (`RTP-006`).
3. The changelog states what changed (`RTP-026`).

## J5 A developer works offline

1. With the Cargo dependencies already downloaded, the developer disconnects from the network.
2. The application builds, starts, and shows the brand fonts and icons (`RTP-020`, `RTP-022`,
   `RTP-027`).

## J6 An application has components of its own

1. The developer adds the theme. The dependency tree contains Rune and the theme, but no component library (`RTP-038`).
2. The developer draws a chart and reads its colours, the distance between its parts and the text style of its title
   for the current appearance (`RTP-039`).
3. The developer adds a component library that fills its own token types from the same values. The theme needs no
   option and no change for it (`RTP-038`, `RTP-039`).
4. An application names another Rune revision than the theme: it does not compile, and the documentation names the right
   one (`RTP-023`, `RTP-026`).

## J7 The brand owner reviews the theme

1. The owner opens the gallery and compares component states in all appearances (`RTP-021`).
2. The owner compares Rune's neutral theme with the three appearances, then with each preference
   (`RTP-021`).
3. The owner finds a missing style option: it is requested in Rune (`RTP-009`).
4. The owner finds a chart colour without approval: the release is stopped (`RTP-007`, `RTP-031`).
5. In Light, code and terminal panels are still dark (`RTP-029`).

## J8 The owner checks coverage

1. The owner opens the component ledger: every Rune Kit family has a state and evidence (`RTP-035`).
2. A family marked "thin adapter" configures a Rune component and adds no behaviour (`RTP-009`).
3. A family marked "requested" links to the request in Rune (`RTP-035`).
4. The compatibility record names the Rune, brand and Rust versions in use (`RTP-024`).
5. The release notes state how long an appearance change takes on the reference machine (`RTP-037`).
6. A proposed chart palette states its source, contrast and colour-vision effect, and uses no status
   colour for ordinary series (`RTP-036`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `RTP-001`, `RTP-003`, `RTP-004`, `RTP-017`, `RTP-034` | test | Consumer application and comparison of the values with the brand; J1 |
| `RTP-002`, `RTP-012`, `RTP-013` | inspection | Review of the public interface, the crate's content and the documentation |
| `RTP-005`, `RTP-014` to `RTP-016` | test | Tests of the choice and of a running application; J2 |
| `RTP-006`, `RTP-007`, `RTP-011`, `RTP-031` | inspection | The owner reviews the coverage list before a release; J1, J4, J7 |
| `RTP-009`, `RTP-010`, `RTP-035` | inspection | Review of adapters and of the component ledger; J7, J8 |
| `RTP-018`, `RTP-030`, `RTP-036` | test | Contrast and colour-vision tests; J3, J8 |
| `RTP-019`, `RTP-032` | test | Tests of the preferences with their feature (RM-5); J3 |
| `RTP-020`, `RTP-022`, `RTP-027` | test | Build and start without a network, scan of the source; J5 |
| `RTP-021` | demonstration | The owner opens the gallery; J7 |
| `RTP-023`, `RTP-024` | test | Comparison of the record with the lock file; J6, J8 |
| `RTP-025`, `RTP-026`, `RTP-033` | inspection | Review of the release and its changelog; J4 |
| `RTP-028` | test | The local checks on macOS and Linux before a release |
| `RTP-029` | test | Tests of code panels with their feature (RM-3); J7 |
| `RTP-037` | analysis | Measurement before a release; J8 |
| `RTP-038` | test | Dependency tree; J6 |
| `RTP-039` | test | Values of each appearance against the brand release; J6 |
