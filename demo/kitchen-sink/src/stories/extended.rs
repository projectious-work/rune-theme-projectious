//! The components of rune-kit-extended, as its own catalogue of stories draws them with our `Kit`.
//! They are pictures: the catalogue gives them no state, so nothing in them reacts. Only the document has
//! a state here, so that people can search it, follow its outline, and select and copy its text.

use rune::{El, Tx, col, text};
use rune_kit::Kit;
use rune_kit_extended::view::document::{
    DocumentEvent, DocumentLimits, DocumentOutline, DocumentSearch, DocumentState, DocumentView,
};
use rune_kit_extended::view::stories::{Story, stories};

use super::screens::heading;
use crate::G;

/// The picture in the catalogue that the working document replaces.
const DOCUMENT_PICTURE: &str = "document.viewer.search";

const DOCUMENT: &str = "# Release notes

The **viewer** draws Markdown and lets you select and copy it. A [link](https://example.org) is only reported.

## Changes

- Search marks every match.
- The outline moves to a heading.
- An image without a resolver is its text: ![A diagram](diagram.png)

## Use

1. Drag across the text, or press Cmd+A (Ctrl+A) after a click into it.
2. Copy with Cmd+C (Ctrl+C).

| Part | What it does |
|---|---|
| Search | Finds words in the document |
| Outline | Lists the headings |
| View | Draws the text |

```rust
let view = DocumentView::new().build(&state, &kit);
```

## Next

> Nothing loads by itself.
";

/// The document of the page "Documents", with its search and scroll position.
pub fn document() -> DocumentState {
    let mut state = DocumentState::new("document");
    state.set_source(DOCUMENT, &DocumentLimits::default()).expect("the document is within the limits");
    state.set_query("viewer");
    state
}

/// The stories whose identity begins with one of `areas`, below each other with their names.
fn catalogue(k: &Kit, areas: &[&str]) -> El {
    let shown = stories().into_iter().filter(|story| story.id != DOCUMENT_PICTURE && areas.iter().any(|area| story.id.starts_with(area)));
    col().w_full().gap(32.0).children(shown.map(|story| example(k, &story)).collect::<Vec<_>>())
}

fn example(k: &Kit, story: &Story) -> El {
    let name = format!("{}: {}", story.component, story.variant.replace('-', " "));
    col()
        .key(format!("extended/{}", story.id))
        .w_full()
        .gap(12.0)
        .child(text(name).font(heading(k, 17.0, 600.0)).color(k.c.text_strong))
        .child((story.build)(k))
}

pub(super) fn grids(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    catalogue(k, &["grid.", "workbench."])
}

pub(super) fn charts(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    catalogue(k, &["charts."])
}

pub(super) fn planning(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    catalogue(k, &["planning."])
}

pub(super) fn documents(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let state = &s.document;
    let view = DocumentView::new().on_event(|s: &mut G, event, tx: &mut Tx| {
        if let DocumentEvent::Link(_) = event {
            super::notes::pressed("The link")(s, tx);
        }
    });
    let live = col()
        .key("live-document")
        .w_full()
        .h(720.0)
        .gap(16.0)
        .child(DocumentSearch::new(|s: &mut G| &mut s.document).build(state, k))
        .child(DocumentOutline::new(|s: &mut G| &mut s.document).build(state, k))
        .child(view.build(state, k));
    col().w_full().gap(32.0).child(live).child(catalogue(k, &["document."]))
}

pub(super) fn patterns(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    catalogue(k, &["patterns."])
}

pub(super) fn values(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    catalogue(k, &["design.", "tokens."])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_story_of_the_catalogue_is_on_a_page() {
        let areas = ["grid.", "workbench.", "charts.", "planning.", "document.", "patterns.", "design.", "tokens."];
        for story in stories() {
            assert!(areas.iter().any(|area| story.id.starts_with(area)), "{} is on no page", story.id);
        }
    }
}
