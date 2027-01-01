//! One example for each component family that shows all of its states at once: `states--FAMILY`.
//!
//! A state stands still, also hover, pressed and focus: the component shows it through its own option where it has
//! one, and through [`posed`] where it has none. Values are invented, and most parts do nothing when pressed.

mod actions;
mod choices;
mod content;
mod feedback;
mod fields;
mod layout;
mod media;
mod overlays;
mod wheels;

pub(super) use actions::*;
pub(super) use choices::*;
pub(super) use content::*;
pub(super) use feedback::*;
pub(super) use fields::*;
pub(super) use layout::*;
pub(super) use media::*;
pub(crate) use overlays::panels;
pub(super) use overlays::*;
pub(super) use wheels::*;

use rune::{El, TextEdit, TextStyle, col, row, text};
use rune_kit::{ComboboxEvent, ComboboxState, DatePickerState, Kit, ShortcutRecorderState};

use crate::G;
use crate::pose::inside;

/// What the examples need to keep. Nobody reads it: they show their states whatever is in it.
pub struct States {
    closed: ComboboxState,
    open: ComboboxState,
    day: DatePickerState,
    hex: TextEdit,
    shortcut: ShortcutRecorderState,
    panels: overlays::Panels,
    layout: layout::Layout,
    gestures: feedback::Gestures,
    pub wheels: wheels::Wheels,
    pub media: media::Media,
}

impl Default for States {
    fn default() -> Self {
        let mut open = ComboboxState::default();
        let _ = open.step(ComboboxEvent::Toggle { current: Some("Berlin") });
        States {
            closed: ComboboxState::default(),
            open,
            day: DatePickerState::new(None),
            hex: TextEdit::new(""),
            shortcut: ShortcutRecorderState::new(None),
            panels: Default::default(),
            layout: Default::default(),
            gestures: Default::default(),
            wheels: Default::default(),
            media: Default::default(),
        }
    }
}

/// A trigger with what it opens below it.
fn opened(trigger: El, above: Vec<El>, height: f32) -> El {
    col().w_full().gap(6.0).child(row().child(trigger)).child(inside(above, height))
}

/// A press that changes nothing, for parts that react only while they can be pressed.
fn nothing(_: &mut G) {}

/// The states of one family below each other or side by side, each with its name.
struct Sheet<'a> {
    k: &'a Kit,
    body: El,
    line: El,
}

impl<'a> Sheet<'a> {
    fn new(k: &'a Kit) -> Self {
        Sheet { k, body: col().w_full().gap(24.0), line: line() }
    }

    /// Starts a new line with a heading, for a variant or a size.
    fn part(mut self, name: &str) -> Self {
        self.end_line();
        self.body = self.body.child(
            text(name.to_owned()).font(TextStyle { weight: 600.0, ..self.k.ty.text_small }).color(self.k.c.text_strong),
        );
        self
    }

    fn state(mut self, name: &str, component: El) -> Self {
        let name = text(name.to_owned()).font(self.k.ty.small).color(self.k.c.text_muted);
        let key = name_key(&self.line);
        self.line = self.line.child(col().key(key).gap(8.0).child(name).child(row().child(component)));
        self
    }

    /// The same for a component that takes the width it gets.
    fn wide(mut self, name: &str, width: f32, component: El) -> Self {
        let name = text(name.to_owned()).font(self.k.ty.small).color(self.k.c.text_muted);
        let key = name_key(&self.line);
        self.line = self.line.child(col().key(key).w(width).max_w_full().gap(8.0).child(name).child(component));
        self
    }

    fn states<const N: usize>(self, all: [(&str, El); N]) -> Self {
        all.into_iter().fold(self, |sheet, (name, component)| sheet.state(name, component))
    }

    fn end_line(&mut self) {
        let line = std::mem::replace(&mut self.line, line());
        if !line.children.is_empty() {
            let body = std::mem::replace(&mut self.body, rune::el());
            self.body = body.child(line);
        }
    }

    fn done(mut self) -> El {
        self.end_line();
        self.body
    }
}

fn line() -> El {
    row().w_full().gap(20.0).flex_wrap().items_start()
}

/// Rune keeps what a component remembers by its key, so two states must not share one.
fn name_key(line: &El) -> String {
    format!("state-{}", line.children.len())
}
