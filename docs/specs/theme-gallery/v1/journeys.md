# theme-gallery: acceptance journeys (feature, v1)

## S1 The brand owner reviews the theme

1. The owner opens the page Switches: the first example shows the switch off and on, each at rest, hovered, pressed,
   focused and disabled, with the names of the states (`GAL-001`, `GAL-002`, `GAL-003`).
2. The owner turns on the comparison: the page shows five panels, the neutral light look beside Light, the neutral dark look
   beside Navy Dark, then Deep Dark (`GAL-005`).
3. The owner opens the page Dialogs and presses the button of an example: each panel shows the dialog in its own look, and
   the sidebar still works (`GAL-006`).
4. The owner turns on more contrast: borders and text change in all five panels (`GAL-007`).
5. The examples name no real person or customer (`GAL-004`).

## S2 A developer changes a value

1. The developer starts the gallery with the arguments for one page and the comparison, and saves a picture before and after
   the change (`GAL-008`).
2. The gallery runs without a network, and no other file is written (`GAL-011`).

## S3 Rune gets a new component

1. The developer raises the Rune revision. A test names the component that belongs to no family (`GAL-009`).
2. The developer adds a family to the ledger. A test names the family without an example (`GAL-009`).
3. The developer adds an example that lacks a state of its family. A test names the state (`GAL-010`).

## Verification

| Requirements | Method | Proof |
|---|---|---|
| `GAL-001`, `GAL-009` | test | Comparison of the examples with the ledger, and of the ledger with the public types of Rune Kit; S1, S3 |
| `GAL-002`, `GAL-010` | test | Every example is built in every look and searched for the names of its states; S1, S3 |
| `GAL-003`, `GAL-004` | inspection | Review of the pictures of all families; S1 |
| `GAL-005`, `GAL-006`, `GAL-008` | test | Panels and their overlays are counted for an example with a menu and one with a dialog; S1, S2 |
| `GAL-007` | test | The `Kit` of each look with and without each preference; S1 |
| `GAL-011` | inspection | The sources open no connection and write only the requested files; S2 |
