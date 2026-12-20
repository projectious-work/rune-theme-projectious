# rune-theme-projectious: acceptance journeys (concept, v1)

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

## J6 An application uses no extended components

1. The developer leaves the extended option off (`RTP-008`).
2. The dependency tree does not contain `rune-kit-extended` (`RTP-008`).
3. With the option on, both crates resolve to one Rune revision (`RTP-023`, `RTP-024`).
4. A grid filter and a chart's zoom survive a change of appearance (`RTP-016`).

## J7 The brand owner reviews the theme

1. The owner opens the gallery and compares component states in all appearances (`RTP-021`).
2. The owner compares Rune's neutral theme with the three appearances, then with each preference
   (`RTP-021`).
3. The owner finds a missing style option: it is requested in Rune or Extended (`RTP-009`).
4. The owner finds a chart colour without approval: the release is stopped (`RTP-007`, `RTP-031`).
5. In Light, code and terminal panels are still dark (`RTP-029`).

## J8 The owner checks coverage

1. The owner opens the component ledger: every Rune Kit family has a state and evidence (`RTP-035`).
2. A family marked "thin adapter" configures a Rune component and adds no behaviour (`RTP-009`).
3. A family marked "requested" links to the request in Rune or Extended (`RTP-035`).
4. The compatibility record names the Rune, Extended, brand and Rust versions in use (`RTP-024`).
5. The release notes state how long an appearance change takes on the reference machine (`RTP-037`).
6. A proposed chart palette states its source, contrast and colour-vision effect, and uses no status
   colour for ordinary series (`RTP-036`).
