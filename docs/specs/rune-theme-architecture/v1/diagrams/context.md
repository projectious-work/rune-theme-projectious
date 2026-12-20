# System context of the theme

Question: what does the theme depend on, and who depends on it? Level: C4 system context. Arrows
point from the element that acts to the one it uses. Dashed: not at run time.

```mermaid
flowchart LR
  USER([Person using the application]) -->|"chooses an appearance (RTP-015)"| APP[Application]
  APP -->|"takes the KitTheme from (RTA-006, RTA-016)"| TH[rune-theme-projectious]
  APP -->|"draws its interface with"| RUNE[Rune and Rune Kit]
  TH -->|"builds Kit values with (RTA-001)"| RUNE
  TH -->|"supplies token values for, if feature extended is on (RTA-015)"| EXT[rune-kit-extended]
  EXT -->|"builds on"| RUNE
  DEV([Maintainer]) -.->|"copies brand.yaml and the token export from (RTA-007)"| BRAND[(projectious.work brand)]
  DEV -.->|"commits the snapshot to"| TH
```

Text alternative: a person chooses an appearance in an application. The application takes its theme
from rune-theme-projectious and draws with Rune and Rune Kit. The theme builds its values with Rune
Kit and, only when the feature `extended` is on, supplies values for rune-kit-extended, which also
builds on Rune. Outside run time, a maintainer copies the brand's token export into this repository.
