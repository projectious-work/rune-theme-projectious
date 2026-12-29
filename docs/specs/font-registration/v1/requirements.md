# font-registration: requirements (feature, v1)

Normative, *EARS* style. IDs `FRG-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v3` (`RTA-NNN`) and through it `rune-theme-projectious@v3` (`RTP-NNN`). This feature adds to
`theme-foundation@v7` as its `TFN-034` allows; `FONTS` and `FAMILIES` keep the contract of its `TFN-033`. Names and texts are
in `interfaces.toml`, which prevails for them.

## Registration

- **FRG-001** The theme crate SHALL offer exactly the public items of `interfaces.toml` `[[item]]` in addition to those of
  other specifications.
- **FRG-002** `register_fonts` SHALL give the three files of `FONTS` to Rune for all windows of the process, and SHALL
  return `Ok` if Rune registered each of them under its family name in `[[font]]` (`RTP-020`).
- **FRG-003** If Rune does not register a file, or not under its family name, then `register_fonts` SHALL register the
  other files and return `UnregisteredFonts` with the names of all missing fonts (`RTP-020`). It SHALL NOT panic.
- **FRG-004** When `register_fonts` is called again, it SHALL return the same result as before, and Rune's
  `rune::text::font_epoch` SHALL stay the same (`RTP-020`).
- **FRG-005** When an application has called `register_fonts` with the result `Ok`, uses `FAMILIES` and leaves
  `AppSpec::fonts` empty, running text, monospaced text and the family Plus Jakarta Sans SHALL resolve to the fonts of the
  brand.
- **FRG-006** The crate SHALL NOT turn on Rune's feature `woff2` (`RTA-005`). Without it, `register_fonts` SHALL report all
  three fonts, and the theme SHALL work in other fonts (`TFN-033`).

## Report

- **FRG-007** `UnregisteredFonts::fonts` SHALL return the values `[[font]].name` of the missing fonts, at least one, in the order
  of `FONTS`.
- **FRG-008** The `Display` text of `UnregisteredFonts` SHALL be that of `[message]`.
- **FRG-009** The theme itself SHALL NOT print the report. What the application does with it is the application's
  decision.

## Documentation

- **FRG-010** The documentation SHALL show the call with its feature `woff2` and the treatment of the error, and SHALL say that
  icons need no registration.

## Quality

- **Reliability** (fault tolerance): with 1, 2 or 3 unreadable files, 0 panics, and every readable font is registered
  (`FRG-003`).
- **Usability** (operability): the message names every missing font and the usual cause (`FRG-008`).

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** no input of an application. The function gives three files to Rune that are
built into the crate and whose hashes are checked (`TFN-021`). *Tampering:* the hashes; *denial of service:* Rune limits the
size of a decoded font. The other threats do not apply: nothing is stored, sent or run.

**Data and class:** font files, public. **Retention and deletion:** nothing is stored. **Secrets, authentication,
authorization, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, no connections; `SDC-018`, no cryptography; `SDC-020` and
`SDC-021`, no confidential data and no keys; `SDC-022`, no random values.
