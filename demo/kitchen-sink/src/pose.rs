//! Shows a component as if the pointer or the keyboard were on it, for components that have no such option.
//!
//! The colours come from the component itself: it stores what it draws while hovered, pressed or focused, and this
//! module draws exactly that at rest. It reads fields that Rune hides from its documentation (`vis`, `cold`,
//! `children`): check it when the Rune revision changes.

use rune::{Color, El, el};
use rune_kit::Kit;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Pose {
    Hover,
    Pressed,
    Focus,
}

/// The component with its first part that reacts to `pose` drawn in that state.
///
/// # Panics
/// If no part of it reacts: the example would show a state that does not exist.
pub fn posed(mut component: El, k: &Kit, pose: Pose) -> El {
    assert!(first(&mut component, &mut |part| pose_part(part, k, pose)), "no part of the component reacts to {pose:?}");
    component
}

/// The same for the `n`th part that reacts, counted from 0: a row of a list, or a tab.
pub fn posed_nth(mut component: El, k: &Kit, pose: Pose, n: usize) -> El {
    let mut left = n;
    let found = first(&mut component, &mut |part| {
        if !reacts(part, pose) {
            return false;
        }
        if left > 0 {
            left -= 1;
            return false;
        }
        pose_part(part, k, pose)
    });
    assert!(found, "the component has no part {n} that reacts to {pose:?}");
    component
}

/// Visits the elements from the outside in until `change` accepts one.
fn first(part: &mut El, change: &mut impl FnMut(&mut El) -> bool) -> bool {
    change(part) || part.children.iter_mut().any(|child| first(child, change))
}

fn reacts(part: &El, pose: Pose) -> bool {
    match pose {
        Pose::Hover => part.vis.tracks_hover_paint() || part.vis_flags.hover_group(),
        Pose::Pressed => {
            part.vis.press().a > 0.0 || part.vis.cold.press_fill.is_some() || part.vis.cold.press_color.is_some()
        }
        Pose::Focus => part.cold.focus.enabled || part.cold.focus.ring.is_some(),
    }
}

fn pose_part(part: &mut El, k: &Kit, pose: Pose) -> bool {
    if !reacts(part, pose) {
        return false;
    }
    let mut taken = std::mem::replace(part, el());
    if pose == Pose::Focus {
        let own = taken.cold.focus.ring;
        let (width, offset, colour) =
            own.map_or((2.0, 2.0, k.c.border_focus), |ring| (ring.width, ring.offset, ring.color));
        *part = taken.outline(width, offset, colour);
        return true;
    }
    let hovered = (taken.vis.cold.hover_fill, taken.vis.cold.hover_border, taken.vis.hover());
    let pressed = (taken.vis.cold.press_fill, taken.vis.cold.press_border, taken.vis.press());
    let (fill, border, overlay) = match pose {
        Pose::Pressed => {
            (pressed.0.or(hovered.0), pressed.1.or(hovered.1), if pressed.2.a > 0.0 { pressed.2 } else { hovered.2 })
        }
        _ => hovered,
    };
    if let Some(ink) = taken.vis.cold.press_color.filter(|_| pose == Pose::Pressed) {
        ink_all(&mut taken, ink);
    }
    for child in &mut taken.children {
        group(child);
    }
    if let Some(fill) = fill {
        taken = taken.fill(fill);
    }
    if let Some(border) = border {
        let width = taken.vis.border_width();
        taken = taken.border(width, border);
    }
    if overlay.a > 0.0 {
        taken = laid_over(taken, overlay);
    }
    *part = taken;
    true
}

/// Rune lays the colour over the fill and below the content.
fn laid_over(part: El, colour: Color) -> El {
    if part.vis.fill.a == 0.0 {
        return part.fill(colour);
    }
    let [radius, ..] = part.vis.radii();
    let mut part = part;
    part.children.insert(0, el().absolute(0.0, 0.0).w_full().h_full().radius(radius).fill(colour));
    part
}

/// What the parts of a hovered group show.
fn group(part: &mut El) {
    let cold = &part.vis.cold;
    let (fill, border, colour, opacity) = (cold.group_fill, cold.group_border, cold.group_color, cold.group_opacity);
    let mut taken = std::mem::replace(part, el());
    if let Some(fill) = fill {
        taken = taken.fill(fill);
    }
    if let Some(border) = border {
        let width = taken.vis.border_width();
        taken = taken.border(width, border);
    }
    if let Some(colour) = colour {
        taken = taken.color(colour);
    }
    if let Some([_, hovered]) = opacity {
        taken = taken.group_opacity(hovered, hovered);
    }
    for child in &mut taken.children {
        group(child);
    }
    *part = taken;
}

fn ink_all(part: &mut El, ink: Color) {
    if part.text.is_some() || part.vis.cold.icon.is_some() {
        *part = std::mem::replace(part, el()).color(ink);
    }
    for child in &mut part.children {
        ink_all(child, ink);
    }
}

/// Menus, popovers, dialogs and similar parts that Rune puts above the window, shown inside an example instead:
/// they stay where they are and do not block the rest of the page. `height` is the room for them.
pub fn inside(above: Vec<El>, height: f32) -> El {
    let parts = above.into_iter().filter(|part| !is_backdrop(part)).map(|mut part| {
        settle(&mut part);
        let anchored = part.cold.rare_get_mut_if_some().and_then(|rare| rare.above.take()).is_some();
        if anchored { part.absolute(0.0, 0.0) } else { part }
    });
    el().w_full().h(height).clip_rounded(6.0).children(parts.collect::<Vec<_>>())
}

/// An invisible layer that closes a menu when the person presses beside it.
pub fn is_backdrop(part: &El) -> bool {
    part.cold.rare_get().and_then(|rare| rare.above.as_ref()).is_some_and(|above| above.backdrop)
}

/// Takes away what blocks everything else and what takes the focus.
fn settle(part: &mut El) {
    if part.handlers.get().is_some_and(|handlers| handlers.modal.is_some()) {
        part.handlers.modal = None;
    }
    if part.cold.focus.autofocus {
        part.cold.focus.autofocus = false;
    }
    for child in &mut part.children {
        settle(child);
    }
}
