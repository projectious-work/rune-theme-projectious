# Containers of the theme repository

Question: how does a brand value reach an application? Level: C4 container view of this repository.
Boxes are programs or libraries; cylinders are files. Dashed arrows happen when a maintainer works,
solid arrows when an application is built or runs.

```mermaid
flowchart LR
  SNAP[("brand/<br/>brand.yaml, token export, source record, supplement (RTA-028, RTA-032)")]
  GEN["xtask<br/>generator (RTA-029, RTA-040)"]
  GEND[("src/brand.rs<br/>generated values (RTA-009)")]
  TH["repository root<br/>theme crate (RTA-010)"]
  GAL["examples/<br/>minimal consumer and galleries (RTA-010)"]
  APP["Application (external)"]
  RUNE["Rune and Rune Kit (external, RTA-004)"]
  EXT["rune-kit-extended (external, RTA-015)"]
  TH -->|"depends on"| RUNE
  TH -->|"depends on, if feature extended is on"| EXT
  GEN -.->|"reads and checks"| SNAP
  GEN -.->|"writes"| GEND
  TH -->|"compiles in"| GEND
  APP -->|"depends on (RTA-006)"| TH
  GAL -->|"are examples of"| TH
```

Text alternative: the generator reads and checks the snapshot and writes the generated values. The
theme crate compiles those values in and depends on Rune and, only with the feature `extended`, on
rune-kit-extended. Applications depend only on the theme crate; the examples belong to it. They never run the generator.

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
  code --> brand
  mapping --> code
  theme --> code
  theme --> extended
  extended --> appearance
  extended --> brand
  fonts
  adapters
  classDef planned stroke-dasharray: 5 5
  class preferences,icons,extended,fonts,code,adapters planned
```

Text alternative: `theme` uses `appearance` and `mapping`; `mapping` uses `appearance` and `brand`.
Planned: `preferences`, used by `theme` and `mapping`; `icons`, used by `mapping`; `extended`, used by
`theme` and using `appearance` and `brand`; `code`, using `brand` and used by
`theme` and `mapping`; and `fonts`. Applications use `code`,
`fonts` and `adapters` directly.
