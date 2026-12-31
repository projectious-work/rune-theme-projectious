# Stability

> What stays the same from version 1.0.0 on, what can change, and how you learn about it.


{{< callout type="info" title="From version 1.0.0 on" >}}
The versions before 1.0.0 did not promise this. If you use one of them, the changelog
says what to do.
{{< /callout >}}

The version has three numbers, as
[Semantic Versioning](https://semver.org/spec/v2.0.0.html) defines them:

| Example | Meaning for your application |
|---|---|
| `1.4.1` to `1.4.2` | A defect is corrected. Change the tag. |
| `1.4.2` to `1.5.0` | Something is new or looks different. Change the tag and look at the result. |
| `1.5.0` to `2.0.0` | Your code or your `Cargo.toml` may have to change. Read "Migration" in the changelog. |

## What stays the same

Code that uses the theme as documented compiles with every later version of the
same major version. That covers:

- the names and signatures of all public items at the root of the crate and in the
  modules `icons` and `values`, and the traits they implement;
- the names of the Cargo features, and which of them are on by default;
- the choices and their order in lists such as `AppearanceChoice::all()`.

Enums and structs can grow. The compiler therefore asks for a `_` arm when you
match on an enum of the theme.

## What can change

These changes can come in any minor version:

- **The look.** Colours, sizes, durations, fonts and icon drawings follow the
  brand. The changelog shows each visible change with before and after. Do not
  copy a value or compare with it; read it from the `Kit` or from `values`.
- **Files for reading**, such as `docs/token-coverage.toml` and
  `compatibility.toml`, and the text of `Debug` output.
- **Everything that is not the library:** the gallery, the examples and the
  development tool `xtask`.

A patch version changes a value only if it was wrong: different from the brand
release, or too low in contrast.

## Rune revisions

The theme is built for one exact revision of Rune, and your application has to
name the same one. Rune's types are part of the theme's functions, and Cargo
treats two revisions as two different crates. If the theme moves to another
revision, your application does not compile until you change its `Cargo.toml` too.

So each new Rune revision makes a new major version, also when nothing else
changes. The changelog then says that only the revision is different. A higher
minimum Rust version, or the end of support for an operating system, is a new
major version as well.

## Deprecation

Before something is removed, a version marks it as deprecated. The compiler warns
you and names the replacement, or says that there is none. The item keeps working
until the next major version.

## Support

Only the newest release gets corrections. If you find a defect in an older one,
move to the newest first. The
[security policy](https://github.com/projectious-work/rune-theme-projectious/blob/main/SECURITY.md)
says how to report a vulnerability.


---
Source: https://projectious-work.github.io/rune-theme-projectious/docs/stability/index.md
