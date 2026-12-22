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

/// `radius[name=sm].value`
pub(crate) const RADIUS_SM: f32 = 3.0;

/// `radius[name=md].value`
pub(crate) const RADIUS_MD: f32 = 6.0;

/// `radius[name=lg].value`
pub(crate) const RADIUS_LG: f32 = 9.0;

/// `radius[name=xl].value`
pub(crate) const RADIUS_XL: f32 = 13.0;

/// `supplement: focus-ring.width`
pub(crate) const FOCUS_RING_WIDTH: f32 = 2.0;

/// `supplement: focus-ring.offset`
pub(crate) const FOCUS_RING_OFFSET: f32 = 2.0;
