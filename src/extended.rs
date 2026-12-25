//! The brand's values for `Design`, the design layer of rune-kit-extended.
//!
//! The colours of its grids, charts, plans, documents and diagrams need no values here: they derive from
//! the theme's `Kit`.

use rune::{Color, Easing, Shadow};
use rune_kit::{Kit, KitExt as _};
use rune_kit_extended::view::tokens::{
    Breakpoint, Design, Families, FontPurpose, Level, MotionRoles, Space, TextRoles, TypeStyle,
};

use crate::appearance::Appearance;
use crate::brand::{self, Shades};

/// The finished `kit` of `appearance` with the brand's design layer attached, and otherwise unchanged.
///
/// `Design::apply` is not used: it would assign edges, corners and the focus ring to the `Kit`, where
/// `mapping` has already put the brand's.
pub(crate) fn attach(kit: Kit, appearance: Appearance) -> Kit {
    let neutral = Design::derive(&kit);
    let [small, medium, large, wide] = brand::BREAKPOINTS;
    let design = Design {
        space: space(neutral.space),
        text: text(neutral.text.families),
        level: levels(&kit, appearance),
        breakpoint: Breakpoint {
            small,
            medium,
            large,
            wide,
        },
        motion: MotionRoles {
            micro: brand::MICRO,
            standard: brand::STANDARD,
            expand: brand::EXPAND,
            page: brand::PAGE_CHANGE,
            enter: easing(brand::EASE_OUT),
            leave: easing(brand::EASE_IN),
        },
        ..neutral
    };
    kit.with_ext(design)
}

/// The brand's nine steps. It has no names for purposes, so those stay as they are.
fn space(purposes: Space) -> Space {
    let [s1, s2, s3, s4, s5, s6, s7, s8, s9] = brand::SPACING;
    Space {
        s1,
        s2,
        s3,
        s4,
        s5,
        s6,
        s7,
        s8,
        s9,
        ..purposes
    }
}

/// The brand's text styles. The families for running text and code are those of the `Kit`, which the
/// application fills with [`crate::FAMILIES`].
fn text(families: Families) -> TextRoles {
    let style = |[size, weight, ratio]: [f32; 3], family| TypeStyle {
        size,
        weight,
        line_height: size * ratio,
        letter_spacing: 0.0,
        family,
    };
    let heading = |values| style(values, FontPurpose::Heading);
    let body = |values| style(values, FontPurpose::Body);
    TextRoles {
        display: heading(brand::TYPE_DISPLAY),
        h1: heading(brand::TYPE_H1),
        h2: heading(brand::TYPE_H2),
        h3: heading(brand::TYPE_H3),
        h4: heading(brand::TYPE_H4),
        h5: heading(brand::TYPE_H5),
        body_large: body(brand::TYPE_BODY_LARGE),
        body: body(brand::TYPE_BODY),
        caption: body(brand::TYPE_CAPTION),
        overline: body(brand::TYPE_OVERLINE),
        code: style(brand::TYPE_CODE, FontPurpose::Code),
        families,
    }
}

/// Page, card, floating and dialog: the brand's surfaces and light edges, with the shadows of `kit`.
fn levels(kit: &Kit, appearance: Appearance) -> [Level; 4] {
    let index = match appearance {
        Appearance::Light => 0,
        Appearance::NavyDark => 1,
        Appearance::DeepDark => 2,
    };
    let level = |surface: Shades, rims: [f32; 3], shadow: &[Shadow]| Level {
        surface: Color::srgb([surface.light, surface.navy, surface.deep][index]),
        rim: rim(kit.c.white, rims[index]),
        shadow: shadow.to_vec(),
    };
    let e = &kit.elevation;
    [
        level(brand::PAGE, [0.0; 3], &[]),
        level(brand::SURFACE, brand::RIM_CARD, &e.raised),
        level(brand::LEVEL_FLOATING, brand::RIM_FLOATING, &e.floating),
        level(brand::LEVEL_DIALOG, brand::RIM_DIALOG, &e.overlay),
    ]
}

/// A light edge of one unit along the top, or none where the brand has none.
fn rim(white: Color, opacity: f32) -> Vec<Shadow> {
    let edge = Shadow {
        y: 1.0,
        color: white.alpha(opacity),
        inset: true,
        ..Shadow::default()
    };
    (opacity > 0.0).then_some(edge).into_iter().collect()
}

fn easing([x1, y1, x2, y2]: [f32; 4]) -> Easing {
    Easing::cubic(x1, y1, x2, y2)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_kit_without_its_layer_is_the_kit_before() {
        for appearance in Appearance::all() {
            let kit = crate::mapping::kit(*appearance);
            let mut attached = attach(kit.clone(), *appearance);
            assert_ne!(format!("{attached:?}"), format!("{kit:?}"));
            assert!(attached.remove_ext::<Design>());
            // Debug shows every field.
            assert_eq!(format!("{attached:?}"), format!("{kit:?}"));
        }
    }
}
