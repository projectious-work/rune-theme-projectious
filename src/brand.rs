//! Generated from the brand snapshot; do not edit. To change it, run
//! `cargo run -p xtask -- brand-tokens`.
//!
//! Brand release: v4.3.0
//! Commit: 31e63c7acd4a9b66c8ae8b24de3642efcd7bae46
//! SHA-256 of brand/brand.yaml: 3a84a691a04e99bf39f4645efc92d66efc6f624184addb7d3222f466a77571c4
//! SHA-256 of brand/tokens.json: 7152a81da75acb021e3a33db9f312ff45c056af797a8f145c8203efc6c7b0124

/// The release of the projectious.work brand that the values of this theme come from.
pub const BRAND_RELEASE: &str = "v4.3.0";

/// One colour for each appearance, as `0xRRGGBB` in sRGB.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Shades {
    pub(crate) light: u32,
    pub(crate) navy: u32,
    pub(crate) deep: u32,
}

/// One black shadow for each appearance: vertical offset, blur and opacity.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Drops {
    pub(crate) light: [f32; 3],
    pub(crate) navy: [f32; 3],
    pub(crate) deep: [f32; 3],
}

/// One colour of a code or terminal panel, dark and light, as `0xRRGGBB` in sRGB.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Tones {
    pub(crate) dark: u32,
    pub(crate) light: u32,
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
    navy: 0xacbac6,
    deep: 0xacbac6,
};

/// `surfaces[token=--color-text-muted].light`
/// `surfaces[token=--color-text-muted].navy`
/// `surfaces[token=--color-text-muted].deep`
pub(crate) const TEXT_MUTED: Shades = Shades {
    light: 0x5c6f82,
    navy: 0xacbac6,
    deep: 0xacbac6,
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

/// `surfaces[token=--color-text-accent].light`
/// `surfaces[token=--color-text-accent].navy`
/// `surfaces[token=--color-text-accent].deep`
pub(crate) const ACCENT_TEXT: Shades = Shades {
    light: 0xc04424,
    navy: 0xfba37c,
    deep: 0xfba37c,
};

/// `surfaces[token=--color-text-link].light`
/// `surfaces[token=--color-text-link].navy`
/// `surfaces[token=--color-text-link].deep`
pub(crate) const LINK: Shades = Shades {
    light: 0x3a5a82,
    navy: 0x93bfe4,
    deep: 0x93bfe4,
};

/// `focusRing.light.color`
/// `focusRing.navy.color`
/// `focusRing.deep.color`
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
/// `semantic[role=Success].darkOnTint`
pub(crate) const SUCCESS_ON_TINT: Shades = Shades {
    light: 0x17734c,
    navy: 0x7ec89d,
    deep: 0x7ec89d,
};

/// `semantic[role=Warning].lightTint`
/// `semantic[role=Warning].darkTint`
pub(crate) const WARNING_TINT: Shades = Shades {
    light: 0xfff1e0,
    navy: 0x3a2611,
    deep: 0x3a2611,
};

/// `semantic[role=Warning].lightOnTint`
/// `semantic[role=Warning].darkOnTint`
pub(crate) const WARNING_ON_TINT: Shades = Shades {
    light: 0xb3520c,
    navy: 0xeeab57,
    deep: 0xeeab57,
};

/// `semantic[role=Danger].lightTint`
/// `semantic[role=Danger].darkTint`
pub(crate) const DANGER_TINT: Shades = Shades {
    light: 0xfce8e8,
    navy: 0x3a1c19,
    deep: 0x3a1c19,
};

/// `semantic[role=Danger].lightOnTint`
/// `semantic[role=Danger].darkOnTint`
pub(crate) const DANGER_ON_TINT: Shades = Shades {
    light: 0xb3261e,
    navy: 0xfba0a0,
    deep: 0xfba0a0,
};

/// `semantic[role=Info].lightTint`
/// `semantic[role=Info].darkTint`
pub(crate) const INFO_TINT: Shades = Shades {
    light: 0xdae2ec,
    navy: 0x1a2b3e,
    deep: 0x1a2b3e,
};

/// `semantic[role=Info].lightOnTint`
/// `semantic[role=Info].darkOnTint`
pub(crate) const INFO_ON_TINT: Shades = Shades {
    light: 0x2f5fa8,
    navy: 0x93bfe4,
    deep: 0x93bfe4,
};

/// `surfaces[token=--border-strong].light`
/// `surfaces[token=--border-strong].navy`
/// `surfaces[token=--border-strong].deep`
pub(crate) const CONTROL_EDGE: Shades = Shades {
    light: 0x7490b2,
    navy: 0x627a92,
    deep: 0x627a92,
};

/// `scales.slate.light.9`
/// `scales.slate.dark.10`
pub(crate) const SWITCH_OFF: Shades = Shades {
    light: 0x546a82,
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

/// `elevation[name=shadow-1].value`
/// `elevation[name=shadow-1].dark`
pub(crate) const SHADOW_1: Drops = Drops {
    light: [1.0, 3.0, 0.06],
    navy: [1.0, 3.0, 0.4],
    deep: [1.0, 3.0, 0.4],
};

/// `elevation[name=shadow-2].value`
/// `elevation[name=shadow-2].dark`
pub(crate) const SHADOW_2: Drops = Drops {
    light: [4.0, 12.0, 0.08],
    navy: [4.0, 12.0, 0.5],
    deep: [4.0, 12.0, 0.5],
};

/// `elevation[name=shadow-3].value`
/// `elevation[name=shadow-3].dark`
pub(crate) const SHADOW_3: Drops = Drops {
    light: [8.0, 24.0, 0.12],
    navy: [8.0, 24.0, 0.6],
    deep: [8.0, 24.0, 0.6],
};

/// `motion.durations[name=micro].value`
pub(crate) const MICRO: f32 = 0.1;

/// `motion.durations[name=standard].value`
pub(crate) const STANDARD: f32 = 0.2;

/// `motion.durations[name=expand].value`
pub(crate) const EXPAND: f32 = 0.3;

/// The curve `cubic-bezier(x1, y1, x2, y2)`: `motion.easing[name=ease-out].value`
pub(crate) const EASE_OUT: [f32; 4] = [0.33, 1.0, 0.68, 1.0];

/// `focusRing.width`
pub(crate) const FOCUS_RING_WIDTH: f32 = 2.0;

/// `focusRing.offset`
pub(crate) const FOCUS_RING_OFFSET: f32 = 2.0;

/// `supplement: control-height.regular`
pub(crate) const CONTROL_HEIGHT_REGULAR: f32 = 32.0;

/// `supplement: control-height.large`
pub(crate) const CONTROL_HEIGHT_LARGE: f32 = 40.0;

/// `supplement: control-height.extra-large`
pub(crate) const CONTROL_HEIGHT_EXTRA_LARGE: f32 = 48.0;

/// `supplement: contrast.text`
pub(crate) const CONTRAST_TEXT: Shades = Shades {
    light: 0x000000,
    navy: 0xffffff,
    deep: 0xffffff,
};

/// `supplement: contrast.text-secondary`
pub(crate) const CONTRAST_TEXT_SECONDARY: Shades = Shades {
    light: 0x1e2b38,
    navy: 0xe2e9f2,
    deep: 0xe2e9f2,
};

/// `supplement: contrast.edge`
pub(crate) const CONTRAST_EDGE: Shades = Shades {
    light: 0x000000,
    navy: 0xffffff,
    deep: 0xffffff,
};

/// `supplement: contrast.link`
pub(crate) const CONTRAST_LINK: Shades = Shades {
    light: 0x10203a,
    navy: 0xc5daf0,
    deep: 0xc5daf0,
};

/// `supplement: contrast.accent-text`
pub(crate) const CONTRAST_ACCENT_TEXT: Shades = Shades {
    light: 0xa02f16,
    navy: 0xffb49c,
    deep: 0xffb49c,
};

/// `supplement: contrast.accent`
pub(crate) const CONTRAST_ACCENT: Shades = Shades {
    light: 0xa02f16,
    navy: 0xff8161,
    deep: 0xff8161,
};

/// `supplement: contrast.success`
pub(crate) const CONTRAST_SUCCESS: Shades = Shades {
    light: 0x0f4d3a,
    navy: 0xa8e6c4,
    deep: 0xa8e6c4,
};

/// `supplement: contrast.warning`
pub(crate) const CONTRAST_WARNING: Shades = Shades {
    light: 0x4a3400,
    navy: 0xffdf94,
    deep: 0xffdf94,
};

/// `supplement: contrast.danger`
pub(crate) const CONTRAST_DANGER: Shades = Shades {
    light: 0x7a1610,
    navy: 0xffc0b8,
    deep: 0xffc0b8,
};

/// `supplement: contrast.info`
pub(crate) const CONTRAST_INFO: Shades = Shades {
    light: 0x10203a,
    navy: 0xc5daf0,
    deep: 0xc5daf0,
};

/// `supplement: contrast.focus`
pub(crate) const CONTRAST_FOCUS: Shades = Shades {
    light: 0x1d3352,
    navy: 0xffffff,
    deep: 0xffffff,
};

/// `supplement: transparency.scrim`
pub(crate) const OPAQUE_SCRIM: u32 = 0x142438;

/// `supplement: transparency.scrim-opacity`
pub(crate) const OPAQUE_SCRIM_OPACITY: f32 = 0.94;

/// `supplement: contrast.focus-width`
pub(crate) const CONTRAST_FOCUS_WIDTH: f32 = 3.0;

/// `supplement: text-size.large`
pub(crate) const TEXT_SIZE_LARGE: f32 = 1.125;

/// `supplement: text-size.larger`
pub(crate) const TEXT_SIZE_LARGER: f32 = 1.25;

/// `supplement: text-size.huge`
pub(crate) const TEXT_SIZE_HUGE: f32 = 1.5;

/// `supplement: text-size.double`
pub(crate) const TEXT_SIZE_DOUBLE: f32 = 2.0;

/// `supplement: text-spacing.line-height`
pub(crate) const LOOSE_LINE_HEIGHT: f32 = 1.5;

/// `supplement: text-spacing.letters`
pub(crate) const LOOSE_LETTERS: f32 = 0.12;

/// `elevationAppearances.light.surfaces.3`
/// `elevationAppearances.navy.surfaces.3`
/// `elevationAppearances.deep.surfaces.3`
pub(crate) const LEVEL_FLOATING: Shades = Shades {
    light: 0xffffff,
    navy: 0x263f5a,
    deep: 0x20354d,
};

/// `elevationAppearances.light.surfaces.4`
/// `elevationAppearances.navy.surfaces.4`
/// `elevationAppearances.deep.surfaces.4`
pub(crate) const LEVEL_DIALOG: Shades = Shades {
    light: 0xffffff,
    navy: 0x2e4b68,
    deep: 0x2e4b68,
};

/// `core[name=Accent Solid].hex`
/// `core[name=Accent].hex`
pub(crate) const ACCENT_FILL: Shades = Shades {
    light: 0xcc4528,
    navy: 0xe05232,
    deep: 0xe05232,
};

/// `surfaces[token=--color-surface].light`
/// `surfaces[token=--color-bg].deep`
pub(crate) const ON_ACCENT_FILL: Shades = Shades {
    light: 0xffffff,
    navy: 0x0e1720,
    deep: 0x0e1720,
};

/// Opacity of the light edge:
/// `elevationAppearances.light.rims.2`
/// `elevationAppearances.navy.rims.2`
/// `elevationAppearances.deep.rims.2`
pub(crate) const RIM_CARD: [f32; 3] = [0.0, 0.05, 0.05];

/// Opacity of the light edge:
/// `elevationAppearances.light.rims.3`
/// `elevationAppearances.navy.rims.3`
/// `elevationAppearances.deep.rims.3`
pub(crate) const RIM_FLOATING: [f32; 3] = [0.0, 0.09, 0.09];

/// Opacity of the light edge:
/// `elevationAppearances.light.rims.4`
/// `elevationAppearances.navy.rims.4`
/// `elevationAppearances.deep.rims.4`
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
pub(crate) const SPACING: [f32; 9] = [4.0, 8.0, 12.0, 16.0, 24.0, 32.0, 48.0, 64.0, 96.0];

/// `breakpoints[name=sm].value`
/// `breakpoints[name=md].value`
/// `breakpoints[name=lg].value`
/// `breakpoints[name=xl].value`
pub(crate) const BREAKPOINTS: [f32; 4] = [640.0, 768.0, 1024.0, 1280.0];

/// `type[style=Display].size`
/// `type[style=Display].weight`
/// `type[style=Display].lh`
pub(crate) const TYPE_DISPLAY: [f32; 3] = [48.0, 800.0, 1.1];

/// `type[style=H1].size`
/// `type[style=H1].weight`
/// `type[style=H1].lh`
pub(crate) const TYPE_H1: [f32; 3] = [36.0, 700.0, 1.15];

/// `type[style=H2].size`
/// `type[style=H2].weight`
/// `type[style=H2].lh`
pub(crate) const TYPE_H2: [f32; 3] = [28.0, 700.0, 1.2];

/// `type[style=H3].size`
/// `type[style=H3].weight`
/// `type[style=H3].lh`
pub(crate) const TYPE_H3: [f32; 3] = [24.0, 600.0, 1.25];

/// `type[style=H4].size`
/// `type[style=H4].weight`
/// `type[style=H4].lh`
pub(crate) const TYPE_H4: [f32; 3] = [20.0, 600.0, 1.3];

/// `type[style=H5].size`
/// `type[style=H5].weight`
/// `type[style=H5].lh`
pub(crate) const TYPE_H5: [f32; 3] = [17.0, 600.0, 1.35];

/// `type[style=Body L].size`
/// `type[style=Body L].weight`
/// `type[style=Body L].lh`
pub(crate) const TYPE_BODY_LARGE: [f32; 3] = [18.0, 400.0, 1.65];

/// `type[style=Body].size`
/// `type[style=Body].weight`
/// `type[style=Body].lh`
pub(crate) const TYPE_BODY: [f32; 3] = [16.0, 400.0, 1.6];

/// `type[style=Caption].size`
/// `type[style=Caption].weight`
/// `type[style=Caption].lh`
pub(crate) const TYPE_CAPTION: [f32; 3] = [13.0, 400.0, 1.5];

/// `type[style=Overline].size`
/// `type[style=Overline].weight`
/// `type[style=Overline].lh`
pub(crate) const TYPE_OVERLINE: [f32; 3] = [12.0, 600.0, 1.3];

/// `type[style=Code].size`
/// `type[style=Code].weight`
/// `type[style=Code].lh`
pub(crate) const TYPE_CODE: [f32; 3] = [14.0, 400.0, 1.6];

/// `motion.durations[name=page].value`
pub(crate) const PAGE_CHANGE: f32 = 0.4;

/// The curve `cubic-bezier(x1, y1, x2, y2)`: `motion.easing[name=ease-in].value`
pub(crate) const EASE_IN: [f32; 4] = [0.32, 0.0, 0.67, 0.0];

/// `scales.midnight.light`
/// `scales.midnight.navy`
/// `scales.midnight.dark`
pub(crate) const MIDNIGHT: [Shades; 12] = [
    Shades {
        light: 0xf8f9fb,
        navy: 0x132440,
        deep: 0x0e1720,
    },
    Shades {
        light: 0xf0f3f8,
        navy: 0x1a2b3e,
        deep: 0x131e2b,
    },
    Shades {
        light: 0xe2e9f2,
        navy: 0x20354d,
        deep: 0x1a2b3e,
    },
    Shades {
        light: 0xd3deec,
        navy: 0x263f5a,
        deep: 0x20354d,
    },
    Shades {
        light: 0xc3d1e3,
        navy: 0x2e4b68,
        deep: 0x263f5a,
    },
    Shades {
        light: 0xb0c1d6,
        navy: 0x2e4b68,
        deep: 0x2e4b68,
    },
    Shades {
        light: 0x96abc6,
        navy: 0x3a5c7e,
        deep: 0x3a5c7e,
    },
    Shades {
        light: 0x7490b2,
        navy: 0x4d7098,
        deep: 0x4d7098,
    },
    Shades {
        light: 0x1d3352,
        navy: 0x1d3352,
        deep: 0x1d3352,
    },
    Shades {
        light: 0x162944,
        navy: 0x2b4d78,
        deep: 0x2b4d78,
    },
    Shades {
        light: 0x3a5a82,
        navy: 0x8aacc8,
        deep: 0x8aacc8,
    },
    Shades {
        light: 0x142438,
        navy: 0xc5daf0,
        deep: 0xc5daf0,
    },
];

/// `scales.orange.light`
/// `scales.orange.dark`
pub(crate) const ORANGE: [Shades; 12] = [
    Shades {
        light: 0xfef9f7,
        navy: 0x1c110d,
        deep: 0x1c110d,
    },
    Shades {
        light: 0xfef0ea,
        navy: 0x271610,
        deep: 0x271610,
    },
    Shades {
        light: 0xfde0d5,
        navy: 0x3d1e13,
        deep: 0x3d1e13,
    },
    Shades {
        light: 0xfccebd,
        navy: 0x522616,
        deep: 0x522616,
    },
    Shades {
        light: 0xf8baa5,
        navy: 0x643019,
        deep: 0x643019,
    },
    Shades {
        light: 0xf0a48c,
        navy: 0x7a3c20,
        deep: 0x7a3c20,
    },
    Shades {
        light: 0xe58a6e,
        navy: 0x974b28,
        deep: 0x974b28,
    },
    Shades {
        light: 0xd86e4e,
        navy: 0xb85c32,
        deep: 0xb85c32,
    },
    Shades {
        light: 0xe05232,
        navy: 0xe05232,
        deep: 0xe05232,
    },
    Shades {
        light: 0xcc4528,
        navy: 0xea7558,
        deep: 0xea7558,
    },
    Shades {
        light: 0xc04424,
        navy: 0xf09878,
        deep: 0xf09878,
    },
    Shades {
        light: 0x6e2714,
        navy: 0xfcddd2,
        deep: 0xfcddd2,
    },
];

/// `scales.slate.light`
/// `scales.slate.dark`
pub(crate) const SLATE: [Shades; 12] = [
    Shades {
        light: 0xf9f9fa,
        navy: 0x111416,
        deep: 0x111416,
    },
    Shades {
        light: 0xf1f2f4,
        navy: 0x171b1f,
        deep: 0x171b1f,
    },
    Shades {
        light: 0xe6e8eb,
        navy: 0x20262c,
        deep: 0x20262c,
    },
    Shades {
        light: 0xdadce0,
        navy: 0x283038,
        deep: 0x283038,
    },
    Shades {
        light: 0xcdd0d5,
        navy: 0x303a43,
        deep: 0x303a43,
    },
    Shades {
        light: 0xbec2c8,
        navy: 0x3a454f,
        deep: 0x3a454f,
    },
    Shades {
        light: 0xadb2ba,
        navy: 0x47545f,
        deep: 0x47545f,
    },
    Shades {
        light: 0x9299a4,
        navy: 0x5a6a78,
        deep: 0x5a6a78,
    },
    Shades {
        light: 0x546a82,
        navy: 0x546a82,
        deep: 0x546a82,
    },
    Shades {
        light: 0x4a5e74,
        navy: 0x627a92,
        deep: 0x627a92,
    },
    Shades {
        light: 0x5c6f82,
        navy: 0x97a8b8,
        deep: 0x97a8b8,
    },
    Shades {
        light: 0x1e2b38,
        navy: 0xd5dee8,
        deep: 0xd5dee8,
    },
];

/// `charts: series`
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
pub(crate) const CHART_GAIN: Shades = Shades {
    light: 0x17734c,
    navy: 0x6cc090,
    deep: 0x6cc090,
};

/// `charts: loss`
pub(crate) const CHART_LOSS: Shades = Shades {
    light: 0xd91e6f,
    navy: 0xee3774,
    deep: 0xee3774,
};

/// `syntaxScopes.surface`
/// `syntaxLight.surface`
pub(crate) const CODE_SURFACE: Tones = Tones {
    dark: 0x131e2b,
    light: 0xf4f5f7,
};

/// `syntax[token=Plain].hex`
/// `syntaxLight.roles[role=Plain].hex`
pub(crate) const CODE_PLAIN: Tones = Tones {
    dark: 0xc5daf0,
    light: 0x0f1c2e,
};

/// `syntax[token=Keywords].hex`
/// `syntaxLight.roles[role=Keywords].hex`
pub(crate) const CODE_KEYWORD: Tones = Tones {
    dark: 0xd491b4,
    light: 0xc2117f,
};

/// `syntax[token=Types and classes].hex`
/// `syntaxLight.roles[role=Types and classes].hex`
pub(crate) const CODE_TYPE: Tones = Tones {
    dark: 0x6cc090,
    light: 0x08804e,
};

/// `syntax[token=Functions].hex`
/// `syntaxLight.roles[role=Functions].hex`
pub(crate) const CODE_FUNCTION: Tones = Tones {
    dark: 0x8aacc8,
    light: 0x1668d8,
};

/// `syntax[token=Strings].hex`
/// `syntaxLight.roles[role=Strings].hex`
pub(crate) const CODE_STRING: Tones = Tones {
    dark: 0xea7558,
    light: 0xc94208,
};

/// `syntax[token=Numbers].hex`
/// `syntaxLight.roles[role=Numbers].hex`
pub(crate) const CODE_NUMBER: Tones = Tones {
    dark: 0xe0a92a,
    light: 0x94620a,
};

/// `syntax[token=Operators].hex`
/// `syntaxLight.roles[role=Operators].hex`
pub(crate) const CODE_OPERATOR: Tones = Tones {
    dark: 0x97a8b8,
    light: 0x54697f,
};

/// `syntax[token=Comments].hex`
/// `syntaxLight.roles[role=Comments].hex`
pub(crate) const CODE_COMMENT: Tones = Tones {
    dark: 0x7d90a3,
    light: 0x5e7082,
};

/// `terminal.surface`
/// `terminalLight.surface`
pub(crate) const TERMINAL_SURFACE: Tones = Tones {
    dark: 0x0e1720,
    light: 0xf4f5f7,
};

/// `terminal.chrome[role=Foreground].hex`
/// `terminalLight.chrome.foreground`
pub(crate) const TERMINAL_TEXT: Tones = Tones {
    dark: 0xc5daf0,
    light: 0x142438,
};

/// `terminal.ansi.1.normal`
/// `terminal.ansi.2.normal`
/// `terminal.ansi.3.normal`
/// `terminal.ansi.4.normal`
/// `terminal.ansi.5.normal`
/// `terminal.ansi.6.normal`
/// `terminal.ansi.7.normal`
/// `terminal.ansi.8.normal`
/// `terminal.ansi.1.bright`
/// `terminal.ansi.2.bright`
/// `terminal.ansi.3.bright`
/// `terminal.ansi.4.bright`
/// `terminal.ansi.5.bright`
/// `terminal.ansi.6.bright`
/// `terminal.ansi.7.bright`
/// `terminal.ansi.8.bright`
/// `terminalLight.ansi.1.hex`
/// `terminalLight.ansi.2.hex`
/// `terminalLight.ansi.3.hex`
/// `terminalLight.ansi.4.hex`
/// `terminalLight.ansi.5.hex`
/// `terminalLight.ansi.6.hex`
/// `terminalLight.ansi.7.hex`
/// `terminalLight.ansi.8.hex`
/// `terminalLight.ansi.9.hex`
/// `terminalLight.ansi.10.hex`
/// `terminalLight.ansi.11.hex`
/// `terminalLight.ansi.12.hex`
/// `terminalLight.ansi.13.hex`
/// `terminalLight.ansi.14.hex`
/// `terminalLight.ansi.15.hex`
/// `terminalLight.ansi.16.hex`
#[cfg(feature = "terminal")]
pub(crate) const TERMINAL_COLOURS: [Tones; 16] = [
    Tones {
        dark: 0x0e1720,
        light: 0x1e2b38,
    },
    Tones {
        dark: 0xe55b5b,
        light: 0xb8352f,
    },
    Tones {
        dark: 0x3f9d74,
        light: 0x276754,
    },
    Tones {
        dark: 0xc08a1e,
        light: 0x8b6508,
    },
    Tones {
        dark: 0x6289b3,
        light: 0x3a5a82,
    },
    Tones {
        dark: 0xbd6d96,
        light: 0x8a3f6e,
    },
    Tones {
        dark: 0x3f97a3,
        light: 0x1c6b6b,
    },
    Tones {
        dark: 0x97a8b8,
        light: 0x546a82,
    },
    Tones {
        dark: 0x2e4b68,
        light: 0x4a5e74,
    },
    Tones {
        dark: 0xf08b80,
        light: 0xa8261c,
    },
    Tones {
        dark: 0x6cc090,
        light: 0x1f7a52,
    },
    Tones {
        dark: 0xe0a92a,
        light: 0x6f5106,
    },
    Tones {
        dark: 0x8aacc8,
        light: 0x1d3352,
    },
    Tones {
        dark: 0xd491b4,
        light: 0x752f5c,
    },
    Tones {
        dark: 0x74c0c9,
        light: 0x125555,
    },
    Tones {
        dark: 0xc5daf0,
        light: 0x142438,
    },
];
