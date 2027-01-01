//! Selecting and copying a page: every text of it can be selected, across all of its elements, and two more
//! shortcuts put the selection on the clipboard as HTML or as Markdown.
//!
//! Rune makes text selectable one by one and has no switch for a whole tree, so [`page`] walks through the elements
//! of a page. It uses the fields `children`, `text` and `handlers` of `El`, which Rune hides from its documentation: check it
//! when the Rune revision changes.

mod markdown;

use rune::{ClipboardContent, Cursor, El, KeyEvent, Tx};
use rune_kit::Kit;

use crate::G;

/// The page as one selection. A press on a button or row still works; only a drag selects.
pub fn page(page: El, k: &Kit) -> El {
    selectable(page, k).selection_group(true)
}

/// Every text of `el`, with nested selections dissolved into the one around them. Parts that turn or slide under a
/// dragging pointer, such as a wheel or a row with swipe actions, keep their texts as they are: Rune gives a drag
/// that starts on selectable text to the selection, and the part would not move.
pub fn selectable(el: El, k: &Kit) -> El {
    texts(el, k, false, false)
}

/// `pressed`: something around takes a press, so its texts keep the arrow instead of the text pointer.
/// `dragged`: something around takes a drag, so its texts are not made selectable.
fn texts(mut el: El, k: &Kit, pressed: bool, dragged: bool) -> El {
    let handlers = el.handlers.get();
    let pressed = pressed || handlers.is_some_and(|h| h.on_press.is_some());
    let dragged = dragged || handlers.is_some_and(|h| h.claims_drag_axis.is_some());
    let own_cursor = handlers.is_some_and(|h| h.cursor.is_some());
    let children = std::mem::take(&mut el.children);
    el.children = children.into_iter().map(|child| texts(child, k, pressed, dragged)).collect();
    if el.text.is_some() && !dragged {
        el = el.selectable(true).selection_color(k.selection());
        if pressed && !own_cursor {
            el = el.cursor(Cursor::Default);
        }
    }
    el.selection_group(false)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Form {
    Html,
    Markdown,
}

/// A copy that waits for Rune's own one to reach the clipboard.
#[derive(Clone, Copy, Debug)]
pub struct Pending {
    form: Form,
    /// Frames until the clipboard is read.
    frames: u8,
}

/// Shift+Cmd+C copies the selection as HTML source, and Option+Shift+Cmd+C as Markdown (Ctrl and Alt elsewhere).
/// Cmd+C stays Rune's own: the text, with HTML beside it for programs that paste formatted text.
pub fn key(s: &mut G, ev: &KeyEvent, tx: &mut Tx) -> bool {
    // Option changes the character of a key on a Mac, so its unmodified one counts too.
    let c = ev.is_command('c') || tx.key_base() == Some('c');
    if !(c && ev.mods.cmd && ev.mods.shift) || tx.text_selection().is_none() {
        return false;
    }
    // Rune gives the HTML of a selection to the clipboard only, so it copies first, then `tick` rewrites the copy.
    let mut plain = KeyEvent::from(rune::Key::Command('c'));
    plain.mods.cmd = true;
    tx.send_key(plain);
    s.copying = Some(Pending { form: if ev.mods.alt { Form::Markdown } else { Form::Html }, frames: 2 });
    true
}

/// Rewrites Rune's copy, a little after it was made. True while it waits, which keeps the frames coming.
pub fn tick(s: &mut G, tx: &mut Tx) -> bool {
    let Some(pending) = &mut s.copying else { return false };
    if pending.frames > 0 {
        pending.frames -= 1;
        return true;
    }
    let form = pending.form;
    s.copying = None;
    tx.read_clipboard(move |s: &mut G, copy, tx| {
        let Some(html) = copy.html() else {
            s.notes.copied("Copied as text only", "This selection has no HTML form.", tx);
            return;
        };
        match form {
            Form::Html => {
                tx.copy_rich(ClipboardContent::new(html).with_html(html));
                s.notes.copied("Copied as HTML", "", tx);
            }
            Form::Markdown => {
                tx.copy(markdown::from_html(html));
                s.notes.copied("Copied as Markdown", "", tx);
            }
        }
    });
    true
}
