//! Assigns brand values to `Kit` fields, for one appearance.
//!
//! Every value is assigned by its purpose. `docs/token-coverage.toml` lists the origin of each
//! field, also of those that keep the value Rune derives.

use rune::{Anim, Color, Curve, Easing, Family, Shadow, Spring, TextStyle};
use rune_kit::{
    AccordionMetrics, BadgeMetrics, ButtonMetrics, BySize, CalloutMetrics, CheckboxColors,
    CheckboxMetrics, DialogMetrics, FieldMetrics, FocusRingMetrics, IconButtonMetrics,
    KeybindMetrics, Kit, MenuMetrics, Motion, PaletteFocus, PaletteSeed, RadioLook,
    SegmentedMetrics, StateColors, SwitchLook, TextAreaMetrics,
};

use crate::appearance::Appearance;
use crate::brand::{self, Drops, Shades};
use crate::code::{self, Panel, PanelTone};
use crate::icons;
use crate::preferences::TextSize;

/// The brand's family for headings, titles and button labels; `crate::FONTS` has its file.
const HEADING_FAMILY: &str = "Plus Jakarta Sans";

/// Heights of controls from mini to extra large. The two smallest are proposals for toolbars and dense
/// rows, because the brand's smallest control is 32 high.
const CONTROL_HEIGHTS: BySize<f32> = BySize {
    mini: 20.0,
    small: 24.0,
    regular: brand::CONTROL_HEIGHT_REGULAR,
    large: brand::CONTROL_HEIGHT_LARGE,
    extra_large: brand::CONTROL_HEIGHT_EXTRA_LARGE,
};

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
    type_scale(&mut kit);
    motion(&mut kit);
    controls(&mut kit);
    focus_ring(&mut kit, brand::FOCUS_RING_WIDTH);
    distances(&mut kit);
    elevation(&mut kit, appearance);
    glyphs(&mut kit);
    kit
}

/// Gives the `Kit` of [`panel_appearance`] the surface and text of a code or terminal panel.
pub(crate) fn panel_colours(kit: &mut Kit, panel: Panel, tone: PanelTone) {
    let [surface, text] = code::surface_and_text(panel, tone);
    let c = &mut kit.c;
    // Rune draws a code or log view on `bg_base`, and code blocks and line numbers on `layer_01`.
    c.page = surface;
    c.bg_base = surface;
    c.bg_deep = surface;
    c.layer_01 = surface;
    c.text_base = text;
    c.text_strong = text;
    // Some groups of measures hold colours of the palette.
    distances(kit);
}

/// The appearance whose values a panel takes, whatever the application shows around it.
pub(crate) fn panel_appearance(tone: PanelTone) -> Appearance {
    match tone {
        PanelTone::Dark => Appearance::DeepDark,
        PanelTone::Light => Appearance::Light,
    }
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
    c.surface_weak = surface;
    c.bg_button_neutral = surface;

    let second = colour(brand::LAYER_02);
    c.layer_02 = second;
    c.surface_base = second;
    c.surface_disabled = second;

    let third = colour(brand::LAYER_03);
    c.layer_03 = third;
    c.surface_raised_hover = third;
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
    c.bg_inverse = primary;
    c.surface_float = primary;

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
    // Also the text on `bg_accent`, which needs the darkest surface in the dark appearances.
    c.text_contrast = colour(brand::ON_ACCENT_FILL);
    c.text_inverse = on_contrast;
    c.text_invert_strong = on_contrast;
    c.icon_contrast = on_contrast;
    c.icon_inverse = on_contrast;
    c.std_icon_invert = on_contrast;

    let on_accent = colour(brand::ON_ACCENT);
    c.submit_fg = on_accent;
    c.submit_icon = on_accent;
    c.knob = on_accent;
    c.knob_on = on_accent;
}

fn borders_and_accent(kit: &mut Kit, colour: impl Fn(Shades) -> Color) {
    let c = &mut kit.c;

    // Rune draws dividers and outline buttons in `border_muted`, so both have the quiet border.
    let border = colour(brand::BORDER);
    c.border_base = border;
    c.std_border = border;
    c.border_muted = border;
    c.border_disabled = border;

    // The brand's quiet border is too weak for the edge of a control, which needs 3 to 1.
    let edge = colour(brand::CONTROL_EDGE);
    c.border_weak = edge;
    c.border_strong = edge;
    c.border_hover = edge;
    // Rune draws a switch that is off in `layer_04`.
    c.layer_04 = colour(brand::SWITCH_OFF);

    c.border_focus = colour(brand::FOCUS);

    c.border_active = colour(brand::ACCENT);

    // Rune fills submit buttons with `bg_icon_button_contrast`.
    // Brighter in the dark appearances, so that the dark text of an accent badge can be read on it.
    c.bg_accent = colour(brand::ACCENT_FILL);
    c.bg_icon_button_contrast = colour(brand::ACCENT_SOLID);
    c.icon_accent = colour(brand::ACCENT);
    // Rune tints selected rows and text with `text_accent`. In the brand's accent they looked like an
    // error, so it has the colour of links, which Rune also takes from it by default.
    c.text_accent = colour(brand::LINK);
    // The brand's controls are flat; Rune would brighten the top of a submit button.
    c.submit_highlight = c.submit_highlight.alpha(0.0);
    // Under the pointer they are darker. Rune would lay white over them, on which their text is hard to read.
    c.submit_hover = colour(brand::ACCENT_DARK);
    kit.roles.link = Some(colour(brand::LINK));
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

/// The brand's families. Text without a family of its own is in the application's sans or mono
/// slot, which [`crate::FAMILIES`] fills; a missing heading family falls back to the sans slot.
fn type_scale(kit: &mut Kit) {
    let title = |style: TextStyle| TextStyle {
        family: Family::Named(HEADING_FAMILY),
        ..style
    };
    let ty = &mut kit.ty;
    // Source Sans 3 is small for its size, so controls get 14 instead of Rune's 13.
    ty.ui = TextStyle::new(14.0, 400.0).lh(20.0);
    ty.ui_compact = ty.ui.lh(16.0);
    ty.ui_medium = title(TextStyle::new(13.0, 500.0).lh(20.0));
    ty.small = TextStyle::new(12.0, 400.0).lh(14.0);
    ty.small_medium = TextStyle::new(12.0, 600.0).lh(14.0);
    ty.body = TextStyle::new(15.0, 400.0).lh(22.0);
    ty.body_medium = title(TextStyle::new(14.0, 600.0).lh(21.0));
    ty.text_small = TextStyle::new(14.0, 400.0).lh(20.0);
    ty.text_small_medium = TextStyle::new(14.0, 600.0).lh(20.0);
    ty.text_xsmall = TextStyle::new(13.0, 400.0).lh(18.0);
    ty.text_xsmall_medium = TextStyle::new(13.0, 600.0).lh(18.0);
    ty.mono = TextStyle::new(13.0, 400.0).mono().lh(20.0);
}

fn motion(kit: &mut Kit) {
    let [x1, y1, x2, y2] = brand::EASE_OUT;
    let ease = |duration| Anim::new(Curve::tween(duration, Easing::cubic(x1, y1, x2, y2)));
    let (hover, press) = (ease(brand::STANDARD), ease(brand::MICRO));
    let settle = |duration| Spring {
        duration,
        bounce: 0.0,
    };
    let base = Motion {
        control: settle(brand::STANDARD),
        overlay: settle(brand::STANDARD),
        disclosure: settle(brand::EXPAND),
        ..Motion::default()
    };
    kit.motion = base.hover_motion(hover, hover).press_motion(press, press);
}

fn controls(kit: &mut Kit) {
    let h = CONTROL_HEIGHTS;
    let (small, medium) = (kit.radius.sm, kit.radius.md);
    let button = |height, padding_x, radius, icon| ButtonMetrics {
        height,
        padding_x,
        radius,
        icon,
    };
    kit.metrics.button = Some(BySize {
        mini: button(h.mini, 8.0, small, 12.0),
        small: button(h.small, 8.0, small, 14.0),
        regular: button(h.regular, 12.0, medium, 16.0),
        large: button(h.large, 16.0, medium, 16.0),
        extra_large: button(h.extra_large, 24.0, medium, 20.0),
    });
    let icon_button = |size, radius, icon| IconButtonMetrics { size, radius, icon };
    kit.metrics.icon_button = Some(BySize {
        mini: icon_button(h.mini, small, 12.0),
        small: icon_button(h.small, small, 16.0),
        regular: icon_button(h.regular, medium, 16.0),
        large: icon_button(h.large, medium, 20.0),
        extra_large: icon_button(h.extra_large, medium, 24.0),
    });
    // Checked like a radio button or switch; Rune's own checked box is paler than an empty one.
    kit.metrics.checkbox = Some(CheckboxColors {
        fill: kit.c.bg_accent,
        border: kit.c.bg_accent,
        mark: kit.c.submit_icon,
        ..CheckboxColors::kit(kit)
    });
}

/// Switches and radio buttons without light from above, like the brand's controls. The looks hold
/// colours of the palette, so call this after the last change of a colour.
pub(crate) fn flat_looks(kit: &mut Kit) {
    kit.metrics.switch_look = Some(SwitchLook::flat(kit));
    kit.metrics.radio_look = Some(RadioLook::flat(kit));
}

/// Gives a finished `Kit` the colours of data for Rune's charts, and quiet grid lines.
///
/// Rune draws series in `icon_accent` and the four status colours, and grid lines in the colour of
/// control edges.
pub(crate) fn chart_colours(kit: &mut Kit, appearance: Appearance) {
    let series = brand::CHART_SERIES.map(|shades| shade(appearance, shades));
    let c = &mut kit.c;
    [
        c.icon_accent,
        c.success.icon,
        c.warning.icon,
        c.danger.icon,
        c.info.icon,
    ] = series;
    c.border_weak = c.border_base;
}

/// The brand's colours for high contrast. Call it on the result of [`Kit::increased_contrast`], which
/// tells Rune's components to use their own stronger variants.
pub(crate) fn high_contrast(kit: &mut Kit, appearance: Appearance) {
    let colour = |shades| shade(appearance, shades);
    let c = &mut kit.c;

    let text = colour(brand::CONTRAST_TEXT);
    c.text_base = text;
    c.text_strong = text;
    c.icon_base = text;
    c.std_text = text;
    c.std_icon_strong = text;
    c.bg_contrast = text;
    c.bg_inverse = text;
    c.surface_float = text;

    let secondary = colour(brand::CONTRAST_TEXT_SECONDARY);
    c.text_muted = secondary;
    c.text_weak = secondary;
    c.text_faint = secondary;
    c.icon_muted = secondary;
    c.icon_faint = secondary;
    c.icon_weaker = secondary;
    c.std_icon = secondary;

    // `border_disabled` stays quiet, so that a disabled control still differs from others.
    let edge = colour(brand::CONTRAST_EDGE);
    c.border_base = edge;
    c.std_border = edge;
    c.border_muted = edge;
    c.border_weak = edge;
    c.border_strong = edge;
    c.border_hover = edge;

    c.border_focus = colour(brand::CONTRAST_FOCUS);
    c.border_active = colour(brand::CONTRAST_ACCENT);
    c.icon_accent = colour(brand::CONTRAST_ACCENT);
    c.text_accent = colour(brand::CONTRAST_LINK);
    kit.roles.link = Some(colour(brand::CONTRAST_LINK));

    for (state, on_tint) in [
        (&mut c.success, brand::CONTRAST_SUCCESS),
        (&mut c.warning, brand::CONTRAST_WARNING),
        (&mut c.danger, brand::CONTRAST_DANGER),
        (&mut c.info, brand::CONTRAST_INFO),
    ] {
        state.fg = colour(on_tint);
        state.icon = colour(on_tint);
        // A message on a pale tint is recognised by its edge.
        state.border = colour(on_tint);
    }

    controls(kit);
    focus_ring(kit, brand::CONTRAST_FOCUS_WIDTH);
    distances(kit);
    elevation(kit, appearance);
}

/// The brand's loose text spacing, which are the minimums of *WCAG 2.2*, 1.4.12, for lines and letters.
///
/// Call it after [`high_contrast`], which sets the groups of measures again.
pub(crate) fn loose_text(kit: &mut Kit) {
    let loosen = |style: &mut TextStyle| {
        let line_height = style.size * brand::LOOSE_LINE_HEIGHT;
        style.line_height = style.line_height.max(line_height);
        style.tracking = style.size * brand::LOOSE_LETTERS;
    };
    let ty = &mut kit.ty;
    for style in [
        &mut ty.ui,
        &mut ty.ui_medium,
        &mut ty.ui_compact,
        &mut ty.small,
        &mut ty.small_medium,
        &mut ty.body,
        &mut ty.body_medium,
        &mut ty.text_small,
        &mut ty.text_small_medium,
        &mut ty.text_xsmall,
        &mut ty.text_xsmall_medium,
        &mut ty.mono,
    ] {
        loosen(style);
    }
    // Some groups of measures hold a text style; Rune gives text areas a line height of their own.
    distances(kit);
    if let Some(text_area) = &mut kit.metrics.text_area {
        loosen(&mut text_area.style);
    }
}

/// The brand's backdrop behind dialogs and drawers for reduced transparency.
pub(crate) fn opaque_scrim(kit: &mut Kit) {
    kit.c.scrim = Color::srgb(brand::OPAQUE_SCRIM).alpha(brand::OPAQUE_SCRIM_OPACITY);
}

/// The brand's shadows. Rune draws the edge of cards, popups, buttons and fields as part of their
/// shadow, so each list has an edge from the palette of `kit`: call this again when it changes.
fn elevation(kit: &mut Kit, appearance: Appearance) {
    let black = kit.c.black;
    let drop = |drops: Drops| {
        let [y, blur, alpha] = match appearance {
            Appearance::Light => drops.light,
            Appearance::NavyDark => drops.navy,
            Appearance::DeepDark => drops.deep,
        };
        Shadow {
            y,
            blur,
            color: black.alpha(alpha),
            ..Shadow::default()
        }
    };
    let edge = |color| Shadow {
        spread: 1.0,
        color,
        ..Shadow::default()
    };
    let quiet = edge(kit.c.border_base);
    let control = edge(kit.c.border_weak);

    // Rune paints the first shadow on top, so the edge comes before the drop, which would darken it.
    // Rune would paint every edge in one colour; here controls have a stronger one.
    kit.ring = None;
    let e = &mut kit.elevation;
    e.raised = vec![quiet, drop(brand::SHADOW_1)];
    e.floating = vec![quiet, drop(brand::SHADOW_2)];
    e.overlay = vec![quiet, drop(brand::SHADOW_3)];
    e.md = vec![quiet, drop(brand::SHADOW_2)];
    e.button_neutral = vec![control];
    e.button_contrast = Vec::new();
    e.elements = vec![drop(brand::SHADOW_1)];
    e.switch_off = Vec::new();
    e.switch_on = Vec::new();
    e.knob = vec![drop(brand::SHADOW_1)];
    kit.elevation = std::mem::take(&mut kit.elevation).with_input(vec![control]);
}

/// The brand's strong focus ring. The field takes the radii of `kit`, so assign those first.
fn focus_ring(kit: &mut Kit, width: f32) {
    kit.metrics.focus_ring = Some(FocusRingMetrics {
        width,
        offset: brand::FOCUS_RING_OFFSET,
    });
    kit.metrics.field = Some(FieldMetrics {
        height: CONTROL_HEIGHTS.regular,
        large_height: CONTROL_HEIGHTS.large,
        focus_width: width,
        focus_offset: brand::FOCUS_RING_OFFSET,
        ..FieldMetrics::kit(kit)
    });
}

/// The brand's spacing steps for each padding and gap that Rune lets a theme set. The rest of each
/// group follows the palette, type and radii of `kit`: call this again when they change.
fn distances(kit: &mut Kit) {
    let [tight, small, control, regular, ..] = brand::SPACING;
    let field = kit.metrics.field.unwrap_or_else(|| FieldMetrics::kit(kit));
    kit.metrics.field = Some(FieldMetrics {
        padding_x: control,
        ..field
    });
    kit.metrics.text_area = Some(TextAreaMetrics {
        padding: control,
        ..TextAreaMetrics::kit(kit)
    });
    kit.metrics.badge = Some(BadgeMetrics {
        padding_x: small,
        ..BadgeMetrics::kit(kit)
    });
    kit.metrics.checkbox_metrics = Some(CheckboxMetrics {
        gap: small,
        ..CheckboxMetrics::kit(kit)
    });
    kit.metrics.callout = Some(CalloutMetrics {
        padding_x: control,
        padding_y: small,
        gap: small,
        ..CalloutMetrics::kit(kit)
    });
    kit.metrics.menu = Some(MenuMetrics {
        padding: tight,
        separator_above: tight,
        separator_below: tight,
        standard_padding: tight,
        standard_separator_above: tight,
        standard_separator_below: tight,
        ..MenuMetrics::kit(kit)
    });
    kit.metrics.dialog = Some(DialogMetrics {
        padding: regular,
        ..DialogMetrics::kit(kit)
    });
    kit.metrics.accordion = Some(AccordionMetrics {
        header_padding_x: control,
        header_padding_y: small,
        ..AccordionMetrics::kit(kit)
    });
    kit.metrics.segmented = Some(SegmentedMetrics {
        padding_x: control,
        ..SegmentedMetrics::kit(kit)
    });
    kit.metrics.keybind = Some(KeybindMetrics {
        padding_x: tight,
        ..KeybindMetrics::kit(kit)
    });
}

/// The signs that Rune draws in its controls, as icons of the brand's library.
fn glyphs(kit: &mut Kit) {
    let glyph = &mut kit.glyph;
    glyph.check = &icons::CHECK;
    glyph.check_small = &icons::CHECK;
    glyph.chevron_down = &icons::CHEVRON_DOWN;
    glyph.chevron_up = &icons::CHEVRON_UP;
    glyph.caret_right = &icons::CHEVRON_RIGHT;
    glyph.triangle_down = &icons::CARET_DOWN_FILLED;
    glyph.triangle_right = &icons::CARET_RIGHT_FILLED;
    glyph.close = &icons::X;
    glyph.clear = &icons::X;
    glyph.copy = &icons::COPY;
    glyph.search = &icons::SEARCH;
    glyph.lock = &icons::LOCK;
    glyph.eye = &icons::EYE;
    glyph.eye_off = &icons::EYE_OFF;
    glyph.circle_x = &icons::CIRCLE_X;
    glyph.dash = &icons::MINUS;
}

/// The factors stand here, because `preferences` has no access to brand values.
impl TextSize {
    /// The factor for the size of text: 1 for [`Self::Normal`], 2 for [`Self::Double`].
    pub const fn scale(self) -> f32 {
        match self {
            Self::Normal => 1.0,
            Self::Large => brand::TEXT_SIZE_LARGE,
            Self::Larger => brand::TEXT_SIZE_LARGER,
            Self::Huge => brand::TEXT_SIZE_HUGE,
            Self::Double => brand::TEXT_SIZE_DOUBLE,
        }
    }
}
