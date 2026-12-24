//! The brand values that the generator reads, in the order in which it checks them.
//!
//! Paths in `brand.yaml` use the syntax of `theme-foundation@v2` `[source_paths]`.

/// Where one value stands in the brand's source and in its export.
#[derive(Debug)]
pub(crate) struct Place {
    /// Path in `brand.yaml`.
    pub(crate) source: &'static str,
    /// Path in `tokens.json`; its member `value` holds the value.
    pub(crate) export: &'static str,
}

/// The places of a token.
#[derive(Debug)]
pub(crate) enum Places {
    /// A colour for Light, Navy Dark and Deep Dark, in this order.
    Colours([Place; 3]),
    /// A corner radius for all appearances.
    Radius(Place),
}

/// One constant of the generated file.
#[derive(Debug)]
pub(crate) struct Token {
    pub(crate) name: &'static str,
    pub(crate) places: Places,
}

/// The form of a [`Measure`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    /// A CSS drop shadow in black, `0 <y>px <blur>px rgba(0,0,0,<alpha>)`.
    Shadow,
    /// Milliseconds, written in seconds.
    Duration,
    /// A CSS `cubic-bezier`.
    Curve,
}

/// One constant that the `Kit` takes in another form than a colour or radius.
#[derive(Debug)]
pub(crate) struct Measure {
    pub(crate) name: &'static str,
    pub(crate) kind: Kind,
    pub(crate) place: Place,
}

/// Every colour and radius that the generator reads from the snapshot.
pub(crate) const TOKENS: &[Token] = &[
    Token {
        name: "PAGE",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--color-bg].light",
                export: "surface.bg.light",
            },
            Place {
                source: "surfaces[token=--color-bg].navy",
                export: "surface.bg.navy",
            },
            Place {
                source: "surfaces[token=--color-bg].deep",
                export: "surface.bg.deep",
            },
        ]),
    },
    Token {
        name: "SURFACE",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--color-surface].light",
                export: "surface.surface.light",
            },
            Place {
                source: "surfaces[token=--color-surface].navy",
                export: "surface.surface.navy",
            },
            Place {
                source: "surfaces[token=--color-surface].deep",
                export: "surface.surface.deep",
            },
        ]),
    },
    Token {
        name: "TEXT_PRIMARY",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--color-text-primary].light",
                export: "surface.textPrimary.light",
            },
            Place {
                source: "surfaces[token=--color-text-primary].navy",
                export: "surface.textPrimary.navy",
            },
            Place {
                source: "surfaces[token=--color-text-primary].deep",
                export: "surface.textPrimary.deep",
            },
        ]),
    },
    Token {
        name: "TEXT_SECONDARY",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--color-text-secondary].light",
                export: "surface.textSecondary.light",
            },
            Place {
                source: "surfaces[token=--color-text-secondary].navy",
                export: "surface.textSecondary.navy",
            },
            Place {
                source: "surfaces[token=--color-text-secondary].deep",
                export: "surface.textSecondary.deep",
            },
        ]),
    },
    Token {
        name: "TEXT_MUTED",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--color-text-muted].light",
                export: "surface.textMuted.light",
            },
            Place {
                source: "surfaces[token=--color-text-muted].navy",
                export: "surface.textMuted.navy",
            },
            Place {
                source: "surfaces[token=--color-text-muted].deep",
                export: "surface.textMuted.deep",
            },
        ]),
    },
    Token {
        name: "BORDER",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--color-border].light",
                export: "surface.border.light",
            },
            Place {
                source: "surfaces[token=--color-border].navy",
                export: "surface.border.navy",
            },
            Place {
                source: "surfaces[token=--color-border].deep",
                export: "surface.border.deep",
            },
        ]),
    },
    Token {
        name: "ACCENT_SOLID",
        places: Places::Colours([
            Place {
                source: "core[name=Accent Solid].hex",
                export: "color.accentSolid",
            },
            Place {
                source: "core[name=Accent Solid].hex",
                export: "color.accentSolid",
            },
            Place {
                source: "core[name=Accent Solid].hex",
                export: "color.accentSolid",
            },
        ]),
    },
    Token {
        name: "ACCENT",
        places: Places::Colours([
            Place {
                source: "core[name=Accent].hex",
                export: "color.accent",
            },
            Place {
                source: "core[name=Accent].hex",
                export: "color.accent",
            },
            Place {
                source: "core[name=Accent].hex",
                export: "color.accent",
            },
        ]),
    },
    Token {
        name: "ACCENT_TEXT",
        places: Places::Colours([
            Place {
                source: "scales.orange.light.11",
                export: "scale.orange.light.11",
            },
            Place {
                source: "scales.orange.dark.11",
                export: "scale.orange.navy.11",
            },
            Place {
                source: "scales.orange.dark.11",
                export: "scale.orange.deep.11",
            },
        ]),
    },
    Token {
        name: "FOCUS",
        places: Places::Colours([
            Place {
                source: "scales.midnight.light.9",
                export: "scale.midnight.light.9",
            },
            Place {
                source: "scales.midnight.dark.12",
                export: "scale.midnight.navy.12",
            },
            Place {
                source: "scales.midnight.dark.12",
                export: "scale.midnight.deep.12",
            },
        ]),
    },
    Token {
        name: "ON_CONTRAST",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--color-surface].light",
                export: "surface.surface.light",
            },
            Place {
                source: "surfaces[token=--color-bg].navy",
                export: "surface.bg.navy",
            },
            Place {
                source: "surfaces[token=--color-bg].deep",
                export: "surface.bg.deep",
            },
        ]),
    },
    Token {
        name: "SUCCESS_TINT",
        places: Places::Colours([
            Place {
                source: "semantic[role=Success].lightTint",
                export: "semantic.success.light.tint",
            },
            Place {
                source: "semantic[role=Success].darkTint",
                export: "semantic.success.navy.tint",
            },
            Place {
                source: "semantic[role=Success].darkTint",
                export: "semantic.success.deep.tint",
            },
        ]),
    },
    Token {
        name: "SUCCESS_ON_TINT",
        places: Places::Colours([
            Place {
                source: "semantic[role=Success].lightOnTint",
                export: "semantic.success.light.onTint",
            },
            Place {
                source: "semantic[role=Success].darkSolid",
                export: "semantic.success.navy.onTint",
            },
            Place {
                source: "semantic[role=Success].darkSolid",
                export: "semantic.success.deep.onTint",
            },
        ]),
    },
    Token {
        name: "WARNING_TINT",
        places: Places::Colours([
            Place {
                source: "semantic[role=Warning].lightTint",
                export: "semantic.warning.light.tint",
            },
            Place {
                source: "semantic[role=Warning].darkTint",
                export: "semantic.warning.navy.tint",
            },
            Place {
                source: "semantic[role=Warning].darkTint",
                export: "semantic.warning.deep.tint",
            },
        ]),
    },
    Token {
        name: "WARNING_ON_TINT",
        places: Places::Colours([
            Place {
                source: "semantic[role=Warning].lightOnTint",
                export: "semantic.warning.light.onTint",
            },
            Place {
                source: "semantic[role=Warning].darkSolid",
                export: "semantic.warning.navy.onTint",
            },
            Place {
                source: "semantic[role=Warning].darkSolid",
                export: "semantic.warning.deep.onTint",
            },
        ]),
    },
    Token {
        name: "DANGER_TINT",
        places: Places::Colours([
            Place {
                source: "semantic[role=Danger].lightTint",
                export: "semantic.danger.light.tint",
            },
            Place {
                source: "semantic[role=Danger].darkTint",
                export: "semantic.danger.navy.tint",
            },
            Place {
                source: "semantic[role=Danger].darkTint",
                export: "semantic.danger.deep.tint",
            },
        ]),
    },
    Token {
        name: "DANGER_ON_TINT",
        places: Places::Colours([
            Place {
                source: "semantic[role=Danger].lightOnTint",
                export: "semantic.danger.light.onTint",
            },
            Place {
                source: "semantic[role=Danger].darkSolid",
                export: "semantic.danger.navy.onTint",
            },
            Place {
                source: "semantic[role=Danger].darkSolid",
                export: "semantic.danger.deep.onTint",
            },
        ]),
    },
    Token {
        name: "INFO_TINT",
        places: Places::Colours([
            Place {
                source: "semantic[role=Info].lightTint",
                export: "semantic.info.light.tint",
            },
            Place {
                source: "semantic[role=Info].darkTint",
                export: "semantic.info.navy.tint",
            },
            Place {
                source: "semantic[role=Info].darkTint",
                export: "semantic.info.deep.tint",
            },
        ]),
    },
    Token {
        name: "INFO_ON_TINT",
        places: Places::Colours([
            Place {
                source: "semantic[role=Info].lightOnTint",
                export: "semantic.info.light.onTint",
            },
            Place {
                source: "semantic[role=Info].darkSolid",
                export: "semantic.info.navy.onTint",
            },
            Place {
                source: "semantic[role=Info].darkSolid",
                export: "semantic.info.deep.onTint",
            },
        ]),
    },
    Token {
        name: "CONTROL_EDGE",
        places: Places::Colours([
            Place {
                source: "scales.midnight.light.8",
                export: "scale.midnight.light.8",
            },
            Place {
                source: "scales.slate.dark.10",
                export: "scale.slate.navy.10",
            },
            Place {
                source: "scales.slate.dark.10",
                export: "scale.slate.deep.10",
            },
        ]),
    },
    Token {
        name: "ON_ACCENT",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--color-surface].light",
                export: "surface.surface.light",
            },
            Place {
                source: "surfaces[token=--color-surface].light",
                export: "surface.surface.light",
            },
            Place {
                source: "surfaces[token=--color-surface].light",
                export: "surface.surface.light",
            },
        ]),
    },
    Token {
        name: "LAYER_02",
        places: Places::Colours([
            Place {
                source: "scales.midnight.light.2",
                export: "scale.midnight.light.2",
            },
            Place {
                source: "scales.midnight.dark.4",
                export: "scale.midnight.navy.3",
            },
            Place {
                source: "scales.midnight.dark.3",
                export: "scale.midnight.deep.3",
            },
        ]),
    },
    Token {
        name: "LAYER_03",
        places: Places::Colours([
            Place {
                source: "scales.midnight.light.3",
                export: "scale.midnight.light.3",
            },
            Place {
                source: "scales.midnight.dark.4",
                export: "scale.midnight.navy.3",
            },
            Place {
                source: "scales.midnight.dark.4",
                export: "scale.midnight.deep.4",
            },
        ]),
    },
    Token {
        name: "RADIUS_SM",
        places: Places::Radius(Place {
            source: "radius[name=sm].value",
            export: "radius.sm",
        }),
    },
    Token {
        name: "RADIUS_MD",
        places: Places::Radius(Place {
            source: "radius[name=md].value",
            export: "radius.md",
        }),
    },
    Token {
        name: "RADIUS_LG",
        places: Places::Radius(Place {
            source: "radius[name=lg].value",
            export: "radius.lg",
        }),
    },
    Token {
        name: "RADIUS_XL",
        places: Places::Radius(Place {
            source: "radius[name=xl].value",
            export: "radius.xl",
        }),
    },
];

/// Every value of the snapshot that is not a colour or radius, after [`TOKENS`].
pub(crate) const MEASURES: &[Measure] = &[
    Measure {
        name: "SHADOW_1",
        kind: Kind::Shadow,
        place: Place {
            source: "elevation[name=shadow-1].value",
            export: "elevation.1",
        },
    },
    Measure {
        name: "SHADOW_2",
        kind: Kind::Shadow,
        place: Place {
            source: "elevation[name=shadow-2].value",
            export: "elevation.2",
        },
    },
    Measure {
        name: "SHADOW_3",
        kind: Kind::Shadow,
        place: Place {
            source: "elevation[name=shadow-3].value",
            export: "elevation.3",
        },
    },
    Measure {
        name: "MICRO",
        kind: Kind::Duration,
        place: Place {
            source: "motion.durations[name=micro].value",
            export: "motion.duration.micro",
        },
    },
    Measure {
        name: "STANDARD",
        kind: Kind::Duration,
        place: Place {
            source: "motion.durations[name=standard].value",
            export: "motion.duration.standard",
        },
    },
    Measure {
        name: "EXPAND",
        kind: Kind::Duration,
        place: Place {
            source: "motion.durations[name=expand].value",
            export: "motion.duration.expand",
        },
    },
    Measure {
        name: "EASE_OUT",
        kind: Kind::Curve,
        place: Place {
            source: "motion.easing[name=ease-out].value",
            export: "motion.easing.easeOut",
        },
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str =
        include_str!("../../../docs/specs/theme-foundation/v2/fixtures/brand-values.toml");

    #[test]
    fn the_list_names_exactly_the_places_of_the_fixture_in_its_order() {
        let fixture: toml::Table = FIXTURE.parse().unwrap();
        let mut expected: Vec<Vec<(&str, &str)>> = Vec::new();
        for entry in fixture["brand"].as_array().unwrap() {
            let keys: &[&str] = if entry.get("all").is_some() {
                &["all"]
            } else {
                &["light", "navy", "deep"]
            };
            let text = |key: &str, member: &str| entry[key][member].as_str().unwrap();
            let places = keys
                .iter()
                .map(|key| (text(key, "source"), text(key, "export")))
                .collect();
            // Two radii of the Kit share one brand radius.
            if !expected.contains(&places) {
                expected.push(places);
            }
        }

        let actual: Vec<Vec<(&str, &str)>> = TOKENS
            .iter()
            .map(|token| match &token.places {
                Places::Colours(places) => places.iter().map(|p| (p.source, p.export)).collect(),
                Places::Radius(place) => vec![(place.source, place.export)],
            })
            .collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn the_measures_are_those_of_the_fixture_in_its_order() {
        let fixture: toml::Table = FIXTURE.parse().unwrap();
        let expected: Vec<String> = fixture["measure"]
            .as_array()
            .unwrap()
            .iter()
            .map(|entry| {
                ["name", "kind", "source", "export"]
                    .map(|key| entry[key].as_str().unwrap())
                    .join(" ")
            })
            .collect();
        let actual: Vec<String> = MEASURES
            .iter()
            .map(|m| {
                let kind = format!("{:?}", m.kind).to_lowercase();
                [m.name, &kind, m.place.source, m.place.export].join(" ")
            })
            .collect();
        assert_eq!(actual, expected);
    }
}
