//! Assigns brand values to `Kit` fields, for one appearance.
//!
//! Every value is assigned by its purpose. `docs/token-coverage.toml` lists the origin of each
//! field, also of those that keep the value Rune derives.

use rune::Color;
use rune_kit::{FieldMetrics, FocusRingMetrics, Kit, PaletteFocus, PaletteSeed, StateColors};

use crate::appearance::Appearance;
use crate::brand::{self, Shades};

/// The complete `Kit` of an appearance.
///
/// Rune derives translucent colours for the current blend mode, so call this inside
/// `rune::theme::with_blend`.
pub(crate) fn kit(appearance: Appearance) -> Kit {
    let colour = |shades| shade(appearance, shades);
    let seed = PaletteSeed {
        bg: colour(brand::PAGE),
        fg: colour(brand::TEXT_PRIMARY),
        accent: colour(brand::ACCENT),
    };
    let focus = PaletteFocus::Custom(colour(brand::FOCUS));

    let mut kit = Kit::from_palette_focus(seed, focus);
    kit.dark = appearance.is_dark();
    surfaces(&mut kit, colour);
    text_and_icons(&mut kit, colour);
    borders_and_accent(&mut kit, colour);
    states(&mut kit, colour);
    radii(&mut kit);
    focus_ring(&mut kit);
    kit
}

fn shade(appearance: Appearance, shades: Shades) -> Color {
    Color::srgb(match appearance {
        Appearance::Light => shades.light,
        Appearance::NavyDark => shades.navy,
        Appearance::DeepDark => shades.deep,
    })
}

fn surfaces(kit: &mut Kit, colour: impl Fn(Shades) -> Color) {
    let c = &mut kit.c;

    let page = colour(brand::PAGE);
    c.page = page;
    c.bg_base = page;
    c.bg_deep = page;

    let surface = colour(brand::SURFACE);
    c.layer_01 = surface;
    c.surface_raised = surface;
    c.surface_raised_base = surface;
}

fn text_and_icons(kit: &mut Kit, colour: impl Fn(Shades) -> Color) {
    let c = &mut kit.c;

    let primary = colour(brand::TEXT_PRIMARY);
    c.text_base = primary;
    c.text_strong = primary;
    c.icon_base = primary;
    c.std_text = primary;
    c.std_icon_strong = primary;
    // Contrast fills carry the page or surface colour as their text.
    c.bg_contrast = primary;
    c.bg_icon_button_contrast = primary;

    let secondary = colour(brand::TEXT_SECONDARY);
    c.text_muted = secondary;
    c.text_weak = secondary;
    c.icon_muted = secondary;
    c.std_icon = secondary;

    let muted = colour(brand::TEXT_MUTED);
    c.text_faint = muted;
    c.icon_faint = muted;
    c.icon_weaker = muted;

    let on_contrast = colour(brand::ON_CONTRAST);
    c.text_contrast = on_contrast;
    c.submit_fg = on_contrast;
    c.submit_icon = on_contrast;
}

fn borders_and_accent(kit: &mut Kit, colour: impl Fn(Shades) -> Color) {
    let c = &mut kit.c;

    let border = colour(brand::BORDER);
    c.border_base = border;
    c.border_weak = border;
    c.std_border = border;
    c.border_focus = colour(brand::FOCUS);

    c.bg_accent = colour(brand::ACCENT_SOLID);
    c.icon_accent = colour(brand::ACCENT);
    c.text_accent = colour(brand::ACCENT_TEXT);
}

fn states(kit: &mut Kit, colour: impl Fn(Shades) -> Color) {
    let assign = |state: &mut StateColors, tint, on_tint| {
        state.bg = colour(tint);
        state.fg = colour(on_tint);
        state.icon = colour(on_tint);
    };
    let c = &mut kit.c;
    assign(&mut c.success, brand::SUCCESS_TINT, brand::SUCCESS_ON_TINT);
    assign(&mut c.warning, brand::WARNING_TINT, brand::WARNING_ON_TINT);
    assign(&mut c.danger, brand::DANGER_TINT, brand::DANGER_ON_TINT);
    assign(&mut c.info, brand::INFO_TINT, brand::INFO_ON_TINT);
}

fn radii(kit: &mut Kit) {
    // The brand has four steps for Rune's five; its smallest serves both xs and sm.
    kit.radius.xs = brand::RADIUS_SM;
    kit.radius.sm = brand::RADIUS_SM;
    kit.radius.md = brand::RADIUS_MD;
    kit.radius.lg = brand::RADIUS_LG;
    kit.radius.xl = brand::RADIUS_XL;
}

/// The brand's strong focus ring. The field takes the radii of `kit`, so assign those first.
fn focus_ring(kit: &mut Kit) {
    kit.metrics.focus_ring = Some(FocusRingMetrics {
        width: brand::FOCUS_RING_WIDTH,
        offset: brand::FOCUS_RING_OFFSET,
    });
    kit.metrics.field = Some(FieldMetrics {
        focus_width: brand::FOCUS_RING_WIDTH,
        focus_offset: brand::FOCUS_RING_OFFSET,
        ..FieldMetrics::kit(kit)
    });
}
