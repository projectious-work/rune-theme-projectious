# What happens when the appearance changes

Question: why does the application keep its state? Level: sequence across the application, the theme
crate and Rune. All calls are synchronous.

```mermaid
sequenceDiagram
  actor P as Person
  participant A as Application
  participant T as Theme crate
  participant R as Rune
  P->>A: chooses Deep Dark (RTP-015)
  A->>T: asks for a KitTheme for its options (RTA-016, RTA-017)
  T-->>A: KitTheme
  A->>A: replaces its KitTheme (RTA-018)
  A->>R: sets the window's colour scheme (RTA-018)
  R->>A: builds the view again
  A->>R: applies the KitTheme
  R->>T: asks for the Kit of this window's KitEnv (RTA-016)
  T-->>R: Kit with Deep Dark values
  Note over A,R: Elements keep their keys, so Rune keeps scroll, text and selection
```

Text alternative: after the person chooses Deep Dark, the application asks the theme crate for a new
`KitTheme`, replaces the old one, and sets the window's colour scheme. Rune builds the view again and asks that `KitTheme` for the
values of the window. Elements keep their keys, so Rune keeps their state.
