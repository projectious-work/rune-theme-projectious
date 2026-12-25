//! Generated from the brand snapshot; do not edit. To change it, run
//! `cargo run -p xtask -- brand-tokens`.
//!
//! Brand release: v3.0.2
//! Commit: b8b6b4eb4f91df25b9c2d5231f4edce4cea1ddd6
//! SHA-256 of brand/brand.yaml: aef7a42d92cbbafa47ab0cdabbc496b3b2076a3b5e9d066a18a12a65370b2fcc
//! SHA-256 of brand/tokens.json: 6938a2f51ca86960bd3ebeb9683a651e13aa128352b462af96890602a607e910

/// The release of the projectious.work brand that the values of this theme come from.
pub const BRAND_RELEASE: &str = "v3.0.2";

/// One colour for each appearance, as `0xRRGGBB` in sRGB.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shades {
    pub(crate) light: u32,
    pub(crate) navy: u32,
    pub(crate) deep: u32,
}

/// `surfaces[token=--color-bg].light`
/// `surfaces[token=--color-bg].navy`
/// `surfaces[token=--color-bg].deep`
pub(crate) const PAGE: Shades = Shades {
    light: 0xf8f9fb,
    navy: 0x132440,
    deep: 0x0e1720,
};

/// `surfaces[token=--color-surface].light`
/// `surfaces[token=--color-surface].navy`
/// `surfaces[token=--color-surface].deep`
pub(crate) const SURFACE: Shades = Shades {
    light: 0xffffff,
    navy: 0x1a2b3e,
    deep: 0x131e2b,
};

/// `surfaces[token=--color-text-primary].light`
/// `surfaces[token=--color-text-primary].navy`
/// `surfaces[token=--color-text-primary].deep`
pub(crate) const TEXT_PRIMARY: Shades = Shades {
    light: 0x142438,
    navy: 0xc5daf0,
    deep: 0xc5daf0,
};

/// `surfaces[token=--color-text-secondary].light`
/// `surfaces[token=--color-text-secondary].navy`
/// `surfaces[token=--color-text-secondary].deep`
pub(crate) const TEXT_SECONDARY: Shades = Shades {
    light: 0x546a82,
    navy: 0x97a8b8,
    deep: 0x97a8b8,
};

/// `surfaces[token=--color-text-muted].light`
/// `surfaces[token=--color-text-muted].navy`
/// `surfaces[token=--color-text-muted].deep`
pub(crate) const TEXT_MUTED: Shades = Shades {
    light: 0x5c6f82,
    navy: 0x97a8b8,
    deep: 0x97a8b8,
};

/// `surfaces[token=--color-border].light`
/// `surfaces[token=--color-border].navy`
/// `surfaces[token=--color-border].deep`
pub(crate) const BORDER: Shades = Shades {
    light: 0xcdd0d5,
    navy: 0x2e4b68,
    deep: 0x263f5a,
};

/// `core[name=Accent Solid].hex`
pub(crate) const ACCENT_SOLID: Shades = Shades {
    light: 0xcc4528,
    navy: 0xcc4528,
    deep: 0xcc4528,
};

/// `core[name=Accent].hex`
pub(crate) const ACCENT: Shades = Shades {
    light: 0xe05232,
    navy: 0xe05232,
    deep: 0xe05232,
};

/// `scales.orange.light.11`
/// `scales.orange.dark.11`
pub(crate) const ACCENT_TEXT: Shades = Shades {
    light: 0xc04424,
    navy: 0xf09878,
    deep: 0xf09878,
};

/// `scales.midnight.light.9`
/// `scales.midnight.dark.12`
pub(crate) const FOCUS: Shades = Shades {
    light: 0x1d3352,
    navy: 0xc5daf0,
    deep: 0xc5daf0,
};

/// `surfaces[token=--color-surface].light`
/// `surfaces[token=--color-bg].navy`
/// `surfaces[token=--color-bg].deep`
pub(crate) const ON_CONTRAST: Shades = Shades {
    light: 0xffffff,
    navy: 0x132440,
    deep: 0x0e1720,
};

/// `semantic[role=Success].lightTint`
/// `semantic[role=Success].darkTint`
pub(crate) const SUCCESS_TINT: Shades = Shades {
    light: 0xd1ebe0,
    navy: 0x16302a,
    deep: 0x16302a,
};

/// `semantic[role=Success].lightOnTint`
/// `semantic[role=Success].darkSolid`
pub(crate) const SUCCESS_ON_TINT: Shades = Shades {
    light: 0x17734c,
    navy: 0x6cc090,
    deep: 0x6cc090,
};

/// `semantic[role=Warning].lightTint`
/// `semantic[role=Warning].darkTint`
pub(crate) const WARNING_TINT: Shades = Shades {
    light: 0xfff1e0,
    navy: 0x3a2611,
    deep: 0x3a2611,
};

/// `semantic[role=Warning].lightOnTint`
/// `semantic[role=Warning].darkSolid`
pub(crate) const WARNING_ON_TINT: Shades = Shades {
    light: 0xb3520c,
    navy: 0xeda44a,
    deep: 0xeda44a,
};

/// `semantic[role=Danger].lightTint`
/// `semantic[role=Danger].darkTint`
pub(crate) const DANGER_TINT: Shades = Shades {
    light: 0xfce8e8,
    navy: 0x3a1c19,
    deep: 0x3a1c19,
};

/// `semantic[role=Danger].lightOnTint`
/// `semantic[role=Danger].darkSolid`
pub(crate) const DANGER_ON_TINT: Shades = Shades {
    light: 0xb3261e,
    navy: 0xf08b80,
    deep: 0xf08b80,
};

/// `semantic[role=Info].lightTint`
/// `semantic[role=Info].darkTint`
pub(crate) const INFO_TINT: Shades = Shades {
    light: 0xdae2ec,
    navy: 0x1a2b3e,
    deep: 0x1a2b3e,
};

/// `semantic[role=Info].lightOnTint`
/// `semantic[role=Info].darkSolid`
pub(crate) const INFO_ON_TINT: Shades = Shades {
    light: 0x2f5fa8,
    navy: 0x8aacc8,
    deep: 0x8aacc8,
};

/// `scales.midnight.light.8`
/// `scales.slate.dark.10`
pub(crate) const CONTROL_EDGE: Shades = Shades {
    light: 0x7490b2,
    navy: 0x627a92,
    deep: 0x627a92,
};

/// `surfaces[token=--color-surface].light`
pub(crate) const ON_ACCENT: Shades = Shades {
    light: 0xffffff,
    navy: 0xffffff,
    deep: 0xffffff,
};

/// `scales.midnight.light.2`
/// `scales.midnight.dark.4`
/// `scales.midnight.dark.3`
pub(crate) const LAYER_02: Shades = Shades {
    light: 0xf0f3f8,
    navy: 0x20354d,
    deep: 0x1a2b3e,
};

/// `scales.midnight.light.3`
/// `scales.midnight.dark.4`
pub(crate) const LAYER_03: Shades = Shades {
    light: 0xe2e9f2,
    navy: 0x20354d,
    deep: 0x20354d,
};

/// `radius[name=sm].value`
pub(crate) const RADIUS_SM: f32 = 3.0;

/// `radius[name=md].value`
pub(crate) const RADIUS_MD: f32 = 6.0;

/// `radius[name=lg].value`
pub(crate) const RADIUS_LG: f32 = 9.0;

/// `radius[name=xl].value`
pub(crate) const RADIUS_XL: f32 = 13.0;

/// Vertical offset, blur and opacity in black: `elevation[name=shadow-1].value`
pub(crate) const SHADOW_1: [f32; 3] = [1.0, 3.0, 0.06];

/// Vertical offset, blur and opacity in black: `elevation[name=shadow-2].value`
pub(crate) const SHADOW_2: [f32; 3] = [4.0, 12.0, 0.08];

/// Vertical offset, blur and opacity in black: `elevation[name=shadow-3].value`
pub(crate) const SHADOW_3: [f32; 3] = [8.0, 24.0, 0.12];

/// `motion.durations[name=micro].value`
pub(crate) const MICRO: f32 = 0.1;

/// `motion.durations[name=standard].value`
pub(crate) const STANDARD: f32 = 0.2;

/// `motion.durations[name=expand].value`
pub(crate) const EXPAND: f32 = 0.3;

/// The curve `cubic-bezier(x1, y1, x2, y2)`: `motion.easing[name=ease-out].value`
pub(crate) const EASE_OUT: [f32; 4] = [0.33, 1.0, 0.68, 1.0];

/// `supplement: focus-ring.width`
pub(crate) const FOCUS_RING_WIDTH: f32 = 2.0;

/// `supplement: focus-ring.offset`
pub(crate) const FOCUS_RING_OFFSET: f32 = 2.0;

/// `supplement: control-height.regular`
pub(crate) const CONTROL_HEIGHT_REGULAR: f32 = 32.0;

/// `supplement: control-height.large`
pub(crate) const CONTROL_HEIGHT_LARGE: f32 = 40.0;

/// `supplement: control-height.extra-large`
pub(crate) const CONTROL_HEIGHT_EXTRA_LARGE: f32 = 48.0;

/// `elevationAppearances.light.surfaces.3`
/// `elevationAppearances.navy.surfaces.3`
/// `elevationAppearances.deep.surfaces.3`
#[cfg(feature = "extended")]
pub(crate) const LEVEL_FLOATING: Shades = Shades {
    light: 0xffffff,
    navy: 0x263f5a,
    deep: 0x20354d,
};

/// `elevationAppearances.light.surfaces.4`
/// `elevationAppearances.navy.surfaces.4`
/// `elevationAppearances.deep.surfaces.4`
#[cfg(feature = "extended")]
pub(crate) const LEVEL_DIALOG: Shades = Shades {
    light: 0xffffff,
    navy: 0x2e4b68,
    deep: 0x2e4b68,
};

/// Opacity of the light edge:
/// `elevationAppearances.light.rims.2`
/// `elevationAppearances.navy.rims.2`
/// `elevationAppearances.deep.rims.2`
#[cfg(feature = "extended")]
pub(crate) const RIM_CARD: [f32; 3] = [0.0, 0.05, 0.05];

/// Opacity of the light edge:
/// `elevationAppearances.light.rims.3`
/// `elevationAppearances.navy.rims.3`
/// `elevationAppearances.deep.rims.3`
#[cfg(feature = "extended")]
pub(crate) const RIM_FLOATING: [f32; 3] = [0.0, 0.09, 0.09];

/// Opacity of the light edge:
/// `elevationAppearances.light.rims.4`
/// `elevationAppearances.navy.rims.4`
/// `elevationAppearances.deep.rims.4`
#[cfg(feature = "extended")]
pub(crate) const RIM_DIALOG: [f32; 3] = [0.0, 0.14, 0.14];

/// `spacing.steps.1`
/// `spacing.steps.2`
/// `spacing.steps.3`
/// `spacing.steps.4`
/// `spacing.steps.5`
/// `spacing.steps.6`
/// `spacing.steps.7`
/// `spacing.steps.8`
/// `spacing.steps.9`
#[cfg(feature = "extended")]
pub(crate) const SPACING: [f32; 9] = [4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0, 96.0];

/// `breakpoints[name=sm].value`
/// `breakpoints[name=md].value`
/// `breakpoints[name=lg].value`
/// `breakpoints[name=xl].value`
#[cfg(feature = "extended")]
pub(crate) const BREAKPOINTS: [f32; 4] = [640.0, 768.0, 1024.0, 1280.0];

/// `type[style=Display].size`
/// `type[style=Display].weight`
/// `type[style=Display].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_DISPLAY: [f32; 3] = [48.0, 800.0, 1.1];

/// `type[style=H1].size`
/// `type[style=H1].weight`
/// `type[style=H1].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_H1: [f32; 3] = [36.0, 700.0, 1.15];

/// `type[style=H2].size`
/// `type[style=H2].weight`
/// `type[style=H2].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_H2: [f32; 3] = [28.0, 700.0, 1.2];

/// `type[style=H3].size`
/// `type[style=H3].weight`
/// `type[style=H3].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_H3: [f32; 3] = [24.0, 600.0, 1.25];

/// `type[style=H4].size`
/// `type[style=H4].weight`
/// `type[style=H4].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_H4: [f32; 3] = [20.0, 600.0, 1.3];

/// `type[style=H5].size`
/// `type[style=H5].weight`
/// `type[style=H5].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_H5: [f32; 3] = [17.0, 600.0, 1.35];

/// `type[style=Body L].size`
/// `type[style=Body L].weight`
/// `type[style=Body L].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_BODY_LARGE: [f32; 3] = [18.0, 400.0, 1.65];

/// `type[style=Body].size`
/// `type[style=Body].weight`
/// `type[style=Body].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_BODY: [f32; 3] = [16.0, 400.0, 1.6];

/// `type[style=Caption].size`
/// `type[style=Caption].weight`
/// `type[style=Caption].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_CAPTION: [f32; 3] = [13.0, 400.0, 1.5];

/// `type[style=Overline].size`
/// `type[style=Overline].weight`
/// `type[style=Overline].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_OVERLINE: [f32; 3] = [12.0, 600.0, 1.3];

/// `type[style=Code].size`
/// `type[style=Code].weight`
/// `type[style=Code].lh`
#[cfg(feature = "extended")]
pub(crate) const TYPE_CODE: [f32; 3] = [14.0, 400.0, 1.6];

/// `motion.durations[name=page].value`
#[cfg(feature = "extended")]
pub(crate) const PAGE_CHANGE: f32 = 0.4;

/// The curve `cubic-bezier(x1, y1, x2, y2)`: `motion.easing[name=ease-in].value`
#[cfg(feature = "extended")]
pub(crate) const EASE_IN: [f32; 4] = [0.32, 0.0, 0.67, 0.0];

/// `charts: series`
#[cfg(feature = "charts")]
pub(crate) const CHART_SERIES: [Shades; 5] = [
    Shades {
        light: 0x2664c2,
        navy: 0x3073f4,
        deep: 0x3073f4,
    },
    Shades {
        light: 0x928721,
        navy: 0x93770a,
        deep: 0x93770a,
    },
    Shades {
        light: 0xa776e7,
        navy: 0x9c8fe6,
        deep: 0x9c8fe6,
    },
    Shades {
        light: 0x10999e,
        navy: 0x119d94,
        deep: 0x119d94,
    },
    Shades {
        light: 0x8d1a74,
        navy: 0xb745c0,
        deep: 0xb745c0,
    },
];

/// `charts: gain`
#[cfg(feature = "charts")]
pub(crate) const CHART_GAIN: Shades = Shades {
    light: 0x17734c,
    navy: 0x6cc090,
    deep: 0x6cc090,
};

/// `charts: loss`
#[cfg(feature = "charts")]
pub(crate) const CHART_LOSS: Shades = Shades {
    light: 0xd91e6f,
    navy: 0xee3774,
    deep: 0xee3774,
};
