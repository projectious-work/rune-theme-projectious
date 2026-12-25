//! The components of rune-kit-extended, as its own catalogue of stories draws them with our `Kit`.
//! They are pictures: the catalogue gives them no state, so nothing in them reacts.

use rune::{El, col, text};
use rune_kit::Kit;
use rune_kit_extended::view::stories::{Story, stories};

use super::screens::heading;
use crate::G;

/// The stories whose identity begins with one of `areas`, below each other with their names.
fn catalogue(k: &Kit, areas: &[&str]) -> El {
    let shown = stories().into_iter().filter(|story| areas.iter().any(|area| story.id.starts_with(area)));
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

pub(super) fn documents(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    catalogue(k, &["document."])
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
