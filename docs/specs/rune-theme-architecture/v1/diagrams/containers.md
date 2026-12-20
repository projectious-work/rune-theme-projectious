# Containers of the theme repository

Question: how does a brand value reach an application? Level: C4 container view of this repository.
Boxes are programs or libraries; cylinders are files. Dashed arrows happen when a maintainer works,
solid arrows when an application is built or runs.

```mermaid
flowchart LR
  SNAP[("brand/tokens.json and brand/source.toml<br/>snapshot (RTA-028)")]
  GEN["crates/brand-tokens<br/>generator (RTA-029)"]
  GEND[("src/brand.rs<br/>generated values (RTA-009)")]
  TH["crates/rune-theme-projectious<br/>theme crate (RTA-010)"]
  GAL["crates/gallery<br/>theme gallery, planned (RTA-010)"]
  APP["Application (external)"]
  GEN -.->|"reads and checks"| SNAP
  GEN -.->|"writes"| GEND
  TH -->|"compiles in"| GEND
  APP -->|"depends on (RTA-006)"| TH
  GAL -->|"depends on"| TH
```

Text alternative: the generator reads and checks the snapshot and writes the generated values. The
theme crate compiles those values in. Applications, and later the gallery, depend only on the theme
crate. They never run the generator.

## Modules of the theme crate

An arrow means "uses". Source: `interfaces.toml`, `[[module]]` (RTA-011). Dashed boxes are planned.

```mermaid
flowchart TD
  theme --> appearance
  theme --> mapping
  mapping --> appearance
  mapping --> brand
  theme --> preferences
  mapping --> preferences
  mapping --> icons
  theme --> extended
  extended --> appearance
  extended --> brand
  fonts
  classDef planned stroke-dasharray: 5 5
  class preferences,icons,extended,fonts planned
```

Text alternative: `theme` uses `appearance` and `mapping`; `mapping` uses `appearance` and `brand`.
Planned: `preferences`, used by `theme` and `mapping`; `icons`, used by `mapping`; `extended`, used by
`theme` and using `appearance` and `brand`; and `fonts`, used only by applications.
