//! The brand values that the generator reads, in the order in which it checks them.
//!
//! Paths in `brand.yaml` use the syntax of `theme-foundation@v9` `[source_paths]`.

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
    /// Pixels, which are Rune units.
    Length,
}

/// One constant that the `Kit` takes in another form than a colour or radius.
#[derive(Debug)]
pub(crate) struct Measure {
    pub(crate) name: &'static str,
    pub(crate) kind: Kind,
    /// One place, or for a shadow one each for Light, Navy Dark and Deep Dark.
    pub(crate) places: &'static [Place],
}

/// A measure with its checked numbers, for each of its places.
pub(crate) type Measured = (&'static Measure, Vec<Vec<f64>>);

/// The form of each number of a [`List`].
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Unit {
    /// A decimal number: a length in Rune units, a weight or a ratio.
    Number,
    /// The opacity of a light edge, `inset 0 1px 0 rgba(255,255,255,<alpha>)`; 0 for `none`.
    Rim,
}

/// One constant with several numbers, which no `Kit` field holds.
#[derive(Debug)]
pub(crate) struct List {
    pub(crate) name: &'static str,
    pub(crate) unit: Unit,
    pub(crate) places: &'static [Place],
}

/// One of the brand's colour scales: twelve steps, which the brand counts from 1.
#[derive(Debug)]
pub(crate) struct Scale {
    pub(crate) name: &'static str,
    /// The steps for Light, Navy Dark and Deep Dark, in this order.
    pub(crate) places: [[Place; 12]; 3],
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
                source: "surfaces[token=--color-text-accent].light",
                export: "surface.textAccent.light",
            },
            Place {
                source: "surfaces[token=--color-text-accent].navy",
                export: "surface.textAccent.navy",
            },
            Place {
                source: "surfaces[token=--color-text-accent].deep",
                export: "surface.textAccent.deep",
            },
        ]),
    },
    Token {
        name: "LINK",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--color-text-link].light",
                export: "surface.textLink.light",
            },
            Place {
                source: "surfaces[token=--color-text-link].navy",
                export: "surface.textLink.navy",
            },
            Place {
                source: "surfaces[token=--color-text-link].deep",
                export: "surface.textLink.deep",
            },
        ]),
    },
    Token {
        name: "FOCUS",
        places: Places::Colours([
            Place {
                source: "focusRing.light.color",
                export: "focusRing.strong.light",
            },
            Place {
                source: "focusRing.navy.color",
                export: "focusRing.strong.navy",
            },
            Place {
                source: "focusRing.deep.color",
                export: "focusRing.strong.deep",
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
                source: "semantic[role=Success].darkOnTint",
                export: "semantic.success.navy.onTint",
            },
            Place {
                source: "semantic[role=Success].darkOnTint",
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
                source: "semantic[role=Warning].darkOnTint",
                export: "semantic.warning.navy.onTint",
            },
            Place {
                source: "semantic[role=Warning].darkOnTint",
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
                source: "semantic[role=Danger].darkOnTint",
                export: "semantic.danger.navy.onTint",
            },
            Place {
                source: "semantic[role=Danger].darkOnTint",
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
                source: "semantic[role=Info].darkOnTint",
                export: "semantic.info.navy.onTint",
            },
            Place {
                source: "semantic[role=Info].darkOnTint",
                export: "semantic.info.deep.onTint",
            },
        ]),
    },
    Token {
        name: "CONTROL_EDGE",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--border-strong].light",
                export: "surface.borderStrong.light",
            },
            Place {
                source: "surfaces[token=--border-strong].navy",
                export: "surface.borderStrong.navy",
            },
            Place {
                source: "surfaces[token=--border-strong].deep",
                export: "surface.borderStrong.deep",
            },
        ]),
    },
    Token {
        name: "SWITCH_OFF",
        places: Places::Colours([
            Place {
                source: "scales.slate.light.9",
                export: "scale.slate.light.9",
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
    Token {
        name: "ACCENT_DARK",
        places: Places::Colours([
            Place {
                source: "core[name=Accent Dark].hex",
                export: "color.accentDark",
            },
            Place {
                source: "core[name=Accent Dark].hex",
                export: "color.accentDark",
            },
            Place {
                source: "core[name=Accent Dark].hex",
                export: "color.accentDark",
            },
        ]),
    },
];

/// Every value of the snapshot that is not a colour or radius, after [`TOKENS`].
pub(crate) const MEASURES: &[Measure] = &[
    Measure {
        name: "SHADOW_1",
        kind: Kind::Shadow,
        places: &[
            Place {
                source: "elevation[name=shadow-1].value",
                export: "elevation.appearance.light.shadow.1",
            },
            Place {
                source: "elevation[name=shadow-1].dark",
                export: "elevation.appearance.navy.shadow.1",
            },
            Place {
                source: "elevation[name=shadow-1].dark",
                export: "elevation.appearance.deep.shadow.1",
            },
        ],
    },
    Measure {
        name: "SHADOW_2",
        kind: Kind::Shadow,
        places: &[
            Place {
                source: "elevation[name=shadow-2].value",
                export: "elevation.appearance.light.shadow.2",
            },
            Place {
                source: "elevation[name=shadow-2].dark",
                export: "elevation.appearance.navy.shadow.2",
            },
            Place {
                source: "elevation[name=shadow-2].dark",
                export: "elevation.appearance.deep.shadow.2",
            },
        ],
    },
    Measure {
        name: "SHADOW_3",
        kind: Kind::Shadow,
        places: &[
            Place {
                source: "elevation[name=shadow-3].value",
                export: "elevation.appearance.light.shadow.3",
            },
            Place {
                source: "elevation[name=shadow-3].dark",
                export: "elevation.appearance.navy.shadow.3",
            },
            Place {
                source: "elevation[name=shadow-3].dark",
                export: "elevation.appearance.deep.shadow.3",
            },
        ],
    },
    Measure {
        name: "MICRO",
        kind: Kind::Duration,
        places: &[Place {
            source: "motion.durations[name=micro].value",
            export: "motion.duration.micro",
        }],
    },
    Measure {
        name: "STANDARD",
        kind: Kind::Duration,
        places: &[Place {
            source: "motion.durations[name=standard].value",
            export: "motion.duration.standard",
        }],
    },
    Measure {
        name: "EXPAND",
        kind: Kind::Duration,
        places: &[Place {
            source: "motion.durations[name=expand].value",
            export: "motion.duration.expand",
        }],
    },
    Measure {
        name: "EASE_OUT",
        kind: Kind::Curve,
        places: &[Place {
            source: "motion.easing[name=ease-out].value",
            export: "motion.easing.easeOut",
        }],
    },
    Measure {
        name: "FOCUS_RING_WIDTH",
        kind: Kind::Length,
        places: &[Place {
            source: "focusRing.width",
            export: "focusRing.strong.width",
        }],
    },
    Measure {
        name: "FOCUS_RING_OFFSET",
        kind: Kind::Length,
        places: &[Place {
            source: "focusRing.offset",
            export: "focusRing.strong.offset",
        }],
    },
];

/// The colours that no `Kit` field holds.
pub(crate) const PUBLIC_TOKENS: &[Token] = &[
    Token {
        name: "LEVEL_FLOATING",
        places: Places::Colours([
            Place {
                source: "elevationAppearances.light.surfaces.3",
                export: "elevation.appearance.light.surface.2",
            },
            Place {
                source: "elevationAppearances.navy.surfaces.3",
                export: "elevation.appearance.navy.surface.2",
            },
            Place {
                source: "elevationAppearances.deep.surfaces.3",
                export: "elevation.appearance.deep.surface.2",
            },
        ]),
    },
    Token {
        name: "LEVEL_DIALOG",
        places: Places::Colours([
            Place {
                source: "elevationAppearances.light.surfaces.4",
                export: "elevation.appearance.light.surface.3",
            },
            Place {
                source: "elevationAppearances.navy.surfaces.4",
                export: "elevation.appearance.navy.surface.3",
            },
            Place {
                source: "elevationAppearances.deep.surfaces.4",
                export: "elevation.appearance.deep.surface.3",
            },
        ]),
    },
];

/// Colours that `base-components@v1` adds or puts in the place of one of [`TOKENS`].
pub(crate) const FILL_TOKENS: &[Token] = &[
    Token {
        name: "ACCENT_FILL",
        places: Places::Colours([
            Place {
                source: "core[name=Accent Solid].hex",
                export: "color.accentSolid",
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
        name: "ON_ACCENT_FILL",
        places: Places::Colours([
            Place {
                source: "surfaces[token=--color-surface].light",
                export: "surface.surface.light",
            },
            Place {
                source: "surfaces[token=--color-bg].deep",
                export: "surface.bg.deep",
            },
            Place {
                source: "surfaces[token=--color-bg].deep",
                export: "surface.bg.deep",
            },
        ]),
    },
];

/// The numbers that no `Kit` field holds.
pub(crate) const PUBLIC_LISTS: &[List] = &[
    List {
        name: "RIM_CARD",
        unit: Unit::Rim,
        places: &[
            Place {
                source: "elevationAppearances.light.rims.2",
                export: "elevation.appearance.light.rim.1",
            },
            Place {
                source: "elevationAppearances.navy.rims.2",
                export: "elevation.appearance.navy.rim.1",
            },
            Place {
                source: "elevationAppearances.deep.rims.2",
                export: "elevation.appearance.deep.rim.1",
            },
        ],
    },
    List {
        name: "RIM_FLOATING",
        unit: Unit::Rim,
        places: &[
            Place {
                source: "elevationAppearances.light.rims.3",
                export: "elevation.appearance.light.rim.2",
            },
            Place {
                source: "elevationAppearances.navy.rims.3",
                export: "elevation.appearance.navy.rim.2",
            },
            Place {
                source: "elevationAppearances.deep.rims.3",
                export: "elevation.appearance.deep.rim.2",
            },
        ],
    },
    List {
        name: "RIM_DIALOG",
        unit: Unit::Rim,
        places: &[
            Place {
                source: "elevationAppearances.light.rims.4",
                export: "elevation.appearance.light.rim.3",
            },
            Place {
                source: "elevationAppearances.navy.rims.4",
                export: "elevation.appearance.navy.rim.3",
            },
            Place {
                source: "elevationAppearances.deep.rims.4",
                export: "elevation.appearance.deep.rim.3",
            },
        ],
    },
    List {
        name: "SPACING",
        unit: Unit::Number,
        places: &[
            Place {
                source: "spacing.steps.1",
                export: "spacing.1",
            },
            Place {
                source: "spacing.steps.2",
                export: "spacing.2",
            },
            Place {
                source: "spacing.steps.3",
                export: "spacing.3",
            },
            Place {
                source: "spacing.steps.4",
                export: "spacing.4",
            },
            Place {
                source: "spacing.steps.5",
                export: "spacing.5",
            },
            Place {
                source: "spacing.steps.6",
                export: "spacing.6",
            },
            Place {
                source: "spacing.steps.7",
                export: "spacing.7",
            },
            Place {
                source: "spacing.steps.8",
                export: "spacing.8",
            },
            Place {
                source: "spacing.steps.9",
                export: "spacing.9",
            },
        ],
    },
    List {
        name: "BREAKPOINTS",
        unit: Unit::Number,
        places: &[
            Place {
                source: "breakpoints[name=sm].value",
                export: "breakpoint.sm",
            },
            Place {
                source: "breakpoints[name=md].value",
                export: "breakpoint.md",
            },
            Place {
                source: "breakpoints[name=lg].value",
                export: "breakpoint.lg",
            },
            Place {
                source: "breakpoints[name=xl].value",
                export: "breakpoint.xl",
            },
        ],
    },
    List {
        name: "TYPE_DISPLAY",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=Display].size",
                export: "type.display.size",
            },
            Place {
                source: "type[style=Display].weight",
                export: "type.display.weight",
            },
            Place {
                source: "type[style=Display].lh",
                export: "type.display.lineHeight",
            },
        ],
    },
    List {
        name: "TYPE_H1",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=H1].size",
                export: "type.h1.size",
            },
            Place {
                source: "type[style=H1].weight",
                export: "type.h1.weight",
            },
            Place {
                source: "type[style=H1].lh",
                export: "type.h1.lineHeight",
            },
        ],
    },
    List {
        name: "TYPE_H2",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=H2].size",
                export: "type.h2.size",
            },
            Place {
                source: "type[style=H2].weight",
                export: "type.h2.weight",
            },
            Place {
                source: "type[style=H2].lh",
                export: "type.h2.lineHeight",
            },
        ],
    },
    List {
        name: "TYPE_H3",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=H3].size",
                export: "type.h3.size",
            },
            Place {
                source: "type[style=H3].weight",
                export: "type.h3.weight",
            },
            Place {
                source: "type[style=H3].lh",
                export: "type.h3.lineHeight",
            },
        ],
    },
    List {
        name: "TYPE_H4",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=H4].size",
                export: "type.h4.size",
            },
            Place {
                source: "type[style=H4].weight",
                export: "type.h4.weight",
            },
            Place {
                source: "type[style=H4].lh",
                export: "type.h4.lineHeight",
            },
        ],
    },
    List {
        name: "TYPE_H5",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=H5].size",
                export: "type.h5.size",
            },
            Place {
                source: "type[style=H5].weight",
                export: "type.h5.weight",
            },
            Place {
                source: "type[style=H5].lh",
                export: "type.h5.lineHeight",
            },
        ],
    },
    List {
        name: "TYPE_BODY_LARGE",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=Body L].size",
                export: "type.bodyL.size",
            },
            Place {
                source: "type[style=Body L].weight",
                export: "type.bodyL.weight",
            },
            Place {
                source: "type[style=Body L].lh",
                export: "type.bodyL.lineHeight",
            },
        ],
    },
    List {
        name: "TYPE_BODY",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=Body].size",
                export: "type.body.size",
            },
            Place {
                source: "type[style=Body].weight",
                export: "type.body.weight",
            },
            Place {
                source: "type[style=Body].lh",
                export: "type.body.lineHeight",
            },
        ],
    },
    List {
        name: "TYPE_CAPTION",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=Caption].size",
                export: "type.caption.size",
            },
            Place {
                source: "type[style=Caption].weight",
                export: "type.caption.weight",
            },
            Place {
                source: "type[style=Caption].lh",
                export: "type.caption.lineHeight",
            },
        ],
    },
    List {
        name: "TYPE_OVERLINE",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=Overline].size",
                export: "type.overline.size",
            },
            Place {
                source: "type[style=Overline].weight",
                export: "type.overline.weight",
            },
            Place {
                source: "type[style=Overline].lh",
                export: "type.overline.lineHeight",
            },
        ],
    },
    List {
        name: "TYPE_CODE",
        unit: Unit::Number,
        places: &[
            Place {
                source: "type[style=Code].size",
                export: "type.code.size",
            },
            Place {
                source: "type[style=Code].weight",
                export: "type.code.weight",
            },
            Place {
                source: "type[style=Code].lh",
                export: "type.code.lineHeight",
            },
        ],
    },
];

/// The measures that no `Kit` field holds.
pub(crate) const PUBLIC_MEASURES: &[Measure] = &[
    Measure {
        name: "PAGE_CHANGE",
        kind: Kind::Duration,
        places: &[Place {
            source: "motion.durations[name=page].value",
            export: "motion.duration.page",
        }],
    },
    Measure {
        name: "EASE_IN",
        kind: Kind::Curve,
        places: &[Place {
            source: "motion.easing[name=ease-in].value",
            export: "motion.easing.easeIn",
        }],
    },
];

/// The places of the steps 1 to 12 below a path in the source and one in the export.
macro_rules! steps {
    ($source:literal, $export:literal) => {
        steps!($source, $export, 1 2 3 4 5 6 7 8 9 10 11 12)
    };
    ($source:literal, $export:literal, $($step:literal)+) => {
        [$(Place {
            source: concat!($source, ".", $step),
            export: concat!($export, ".", $step),
        }),+]
    };
}

/// The colour scales. The brand has a ramp for Navy Dark only in Midnight; the other two use their
/// dark ramp in both dark appearances.
pub(crate) const SCALES: &[Scale] = &[
    Scale {
        name: "MIDNIGHT",
        places: [
            steps!("scales.midnight.light", "scale.midnight.light"),
            steps!("scales.midnight.navy", "scale.midnight.navy"),
            steps!("scales.midnight.dark", "scale.midnight.deep"),
        ],
    },
    Scale {
        name: "ORANGE",
        places: [
            steps!("scales.orange.light", "scale.orange.light"),
            steps!("scales.orange.dark", "scale.orange.navy"),
            steps!("scales.orange.dark", "scale.orange.deep"),
        ],
    },
    Scale {
        name: "SLATE",
        places: [
            steps!("scales.slate.light", "scale.slate.light"),
            steps!("scales.slate.dark", "scale.slate.navy"),
            steps!("scales.slate.dark", "scale.slate.deep"),
        ],
    },
];

#[cfg(test)]
mod tests {
    use super::*;

    const FIXTURE: &str =
        include_str!("../../../docs/specs/theme-foundation/v9/fixtures/brand-values.toml");
    /// What another specification changes in it (TFN-034).
    const CHANGES: &str =
        include_str!("../../../docs/specs/calm-look/v2/fixtures/brand-values.toml");

    #[test]
    fn the_list_names_exactly_the_places_of_the_fixtures_in_their_order() {
        let fixture: toml::Table = FIXTURE.parse().unwrap();
        let changes: toml::Table = CHANGES.parse().unwrap();
        let mut expected: Vec<Vec<(&str, &str)>> = Vec::new();
        let entries = [&fixture, &changes].map(|table| table["brand"].as_array().unwrap());
        for entry in entries.into_iter().flatten() {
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
                let text = |table: &toml::Value, key: &str| table[key].as_str().unwrap().to_owned();
                let place = |table| [text(table, "source"), text(table, "export")].join(" ");
                let places = match entry.get("light") {
                    Some(light) => [light, &entry["navy"], &entry["deep"]].map(place).join(" "),
                    None => place(entry),
                };
                [text(entry, "name"), text(entry, "kind"), places].join(" ")
            })
            .collect();
        let actual: Vec<String> = MEASURES
            .iter()
            .map(|m| {
                let kind = format!("{:?}", m.kind).to_lowercase();
                let places = m.places.iter().flat_map(|p| [p.source, p.export]);
                let places: Vec<&str> = places.collect();
                [m.name, &kind, &places.join(" ")].join(" ")
            })
            .collect();
        assert_eq!(actual, expected);
    }

    #[test]
    fn the_public_values_are_those_of_its_fixture_in_its_order() {
        const PUBLIC: &str =
            include_str!("../../../docs/specs/brand-values/v4/fixtures/brand-values.toml");
        let fixture: toml::Table = PUBLIC.parse().unwrap();
        let place = |place: &toml::Value| {
            let text = |key: &str| place[key].as_str().unwrap().to_owned();
            (text("source"), text("export"))
        };
        let entries = |list: &str| fixture[list].as_array().unwrap().clone();
        let name = |entry: &toml::Value| entry["name"].as_str().unwrap().to_owned();
        let own = |p: &Place| (p.source.to_owned(), p.export.to_owned());

        let expected: Vec<_> = entries("colour")
            .iter()
            .map(|e| (name(e), ["light", "navy", "deep"].map(|key| place(&e[key]))))
            .collect();
        let actual: Vec<_> = PUBLIC_TOKENS
            .iter()
            .map(|token| match &token.places {
                Places::Colours(places) => (token.name.to_owned(), places.each_ref().map(own)),
                Places::Radius(_) => panic!("{} is no colour", token.name),
            })
            .collect();
        assert_eq!(actual, expected);

        let expected: Vec<_> = entries("list")
            .iter()
            .map(|e| {
                let places = e["places"].as_array().unwrap().iter().map(place);
                let unit = e["unit"].as_str().unwrap().to_owned();
                (name(e), unit, places.collect::<Vec<_>>())
            })
            .collect();
        let actual: Vec<_> = PUBLIC_LISTS
            .iter()
            .map(|list| {
                let unit = format!("{:?}", list.unit).to_lowercase();
                let places = list.places.iter().map(own).collect::<Vec<_>>();
                (list.name.to_owned(), unit, places)
            })
            .collect();
        assert_eq!(actual, expected);

        let expected: Vec<_> = entries("measure")
            .iter()
            .map(|e| (name(e), e["kind"].as_str().unwrap().to_owned(), place(e)))
            .collect();
        let actual: Vec<_> = PUBLIC_MEASURES
            .iter()
            .map(|m| {
                let kind = format!("{:?}", m.kind).to_lowercase();
                (m.name.to_owned(), kind, own(&m.places[0]))
            })
            .collect();
        assert_eq!(actual, expected);

        let ramp = |ramp: &toml::Value| {
            let (source, export) = place(ramp);
            let steps =
                (1..=12).map(|step| (format!("{source}.{step}"), format!("{export}.{step}")));
            steps.collect::<Vec<_>>()
        };
        let expected: Vec<_> = entries("scale")
            .iter()
            .map(|e| (name(e), ["light", "navy", "deep"].map(|key| ramp(&e[key]))))
            .collect();
        let actual: Vec<_> = SCALES
            .iter()
            .map(|scale| {
                let ramps = scale
                    .places
                    .each_ref()
                    .map(|r| r.iter().map(own).collect::<Vec<_>>());
                (scale.name.to_owned(), ramps)
            })
            .collect();
        assert_eq!(actual, expected);
    }
}
