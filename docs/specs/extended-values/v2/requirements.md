# extended-values: requirements (feature, v2)

Normative, *EARS* style. IDs `EXV-NNN` are unique in this slug and never reused. Basis:
`rune-theme-architecture@v3` (`RTA-NNN`). This is the last version of this specification: every requirement of v1 is
retired, and one requirement states the end.

## End

- **EXV-013** The feature that v1 describes SHALL NOT exist: the theme crate SHALL NOT have the Cargo features `extended`
  and `charts`, and the kitchen sink SHALL NOT have pages for `rune-kit-extended`.

## Quality

None of its own: no function remains whose quality could be measured. `brand-values@v1` states the contrast of text
on the brand's surfaces.

## Security and data

**Surfaces and trust boundaries (*STRIDE*):** the removal closes one: the source of `rune-kit-extended` no longer reaches
an application through the theme (*Tampering*). **Data and class:** none. **Retention and deletion:** nothing is stored.
**Secrets, authentication, authorization, cryptography:** none.

**Rules that do not apply (`PRF-036`):** `SDC-017`, `SDC-018`, `SDC-020`, `SDC-021` and `SDC-022`, because nothing remains.
