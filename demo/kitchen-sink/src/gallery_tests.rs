//! What the gallery promises (`theme-gallery`): every family has its example, and each example shows its states in
//! every look.

use super::*;
use crate::families::FAMILIES;
use crate::looks::{LOOKS, Settings};

const CONTRASTS: [Settings; 2] = [Settings { contrast: false }, Settings { contrast: true }];

/// The names above the states of an example, in the order in which they stand.
fn names(part: &El, found: &mut Vec<String>) {
    if part.key.as_deref().is_some_and(|key| key.starts_with("state-")) {
        found.extend(part.children.first().and_then(|name| name.text.as_ref()).map(|text| text.content.to_string()));
        return;
    }
    part.children.iter().for_each(|child| names(child, found));
}

/// The example of a family in one look.
fn example(family: &str, look: usize, settings: Settings) -> (El, Vec<El>) {
    let id = format!("states--{family}");
    let (id, setup) = stories::SCENES.iter().find(|(other, _)| *other == id).expect("an example");
    let mut s = init();
    setup(&mut s);
    let mut above = Vec::new();
    let el = stories::render_one(&s, LOOKS[look].kit(settings), id, &mut above);
    (el, above)
}

#[test]
fn every_family_has_one_example_and_leads_its_page() {
    for (family, _) in FAMILIES {
        let id = format!("states--{family}");
        assert_eq!(stories::STORIES.iter().filter(|(other, _)| *other == id).count(), 1, "{id}");
        let page = pages::page_of(&id).expect("a page");
        let first_other = page.stories().position(|other| pages::states_of(other).is_none());
        let own = page.stories().position(|other| other == id).expect("the example is on its page");
        assert!(first_other.is_none_or(|other| own < other), "{id} stands below other examples of {}", page.id);
    }
    for (id, _) in stories::STORIES {
        if let Some(family) = pages::states_of(id) {
            assert!(FAMILIES.iter().any(|(known, _)| *known == family), "{family} is missing in families.rs");
        }
    }
}

/// `docs/component-ledger.toml` lists the component types of each family, and another test compares it with Rune.
#[test]
fn the_ledger_has_the_same_families() {
    let ledger = concat!(env!("CARGO_MANIFEST_DIR"), "/../../docs/component-ledger.toml");
    // The ledger comes with its own change; from then on this comparison counts.
    let Ok(ledger) = std::fs::read_to_string(ledger) else { return };
    let mut listed: Vec<&str> = ledger
        .lines()
        .filter_map(|line| {
            line.strip_prefix("family")?.trim_start().strip_prefix('=')?.trim().strip_prefix('"')?.split('"').next()
        })
        .collect();
    let mut shown: Vec<&str> = FAMILIES.iter().map(|(family, _)| *family).collect();
    listed.sort_unstable();
    shown.sort_unstable();
    assert_eq!(listed, shown);
}

#[test]
fn every_example_names_its_states_in_every_look() {
    for (family, states) in FAMILIES {
        for settings in CONTRASTS {
            for (n, look) in LOOKS.iter().enumerate() {
                let mut all = Vec::new();
                names(&example(family, n, settings).0, &mut all);
                let mut found: Vec<&str> = Vec::new();
                for name in &all {
                    if !found.contains(&name.as_str()) {
                        found.push(name);
                    }
                }
                assert_eq!(found, *states, "{family} in {}", look.name);
            }
        }
    }
}

fn blocks(part: &El) -> bool {
    part.handlers.get().is_some_and(|handlers| handlers.modal.is_some()) || part.children.iter().any(blocks)
}

/// A page with an open dialog in every look would be blocked five times.
#[test]
fn nothing_in_the_comparison_blocks_the_page() {
    for (family, _) in FAMILIES {
        let id = format!("states--{family}");
        let s = init();
        let mut above = Vec::new();
        let looks = looks::side_by_side(CONTRASTS[0], &mut above, |k, layer| stories::render_one(&s, k, &id, layer));
        assert!(!blocks(&looks) && !above.iter().any(blocks), "{family}");
        assert_eq!(looks.children.len(), LOOKS.len() + 1, "{family}: one panel for each look and the filler");
    }
}

/// Runs the application with the comparison on.
fn compared(story: &'static str, open: Option<&'static str>) -> rune::Runtime<G> {
    let mut rt = build_app().headless_runtime((1280.0, 9000.0), rune::Env::new(false, 1.0));
    rt.update(|s, _| {
        s.explorer = true;
        s.compare = true;
        explorer::select_story(s, story);
        s.open = open.map(Into::into);
    });
    for _ in 0..4 {
        rt.frame(0.1);
    }
    rt
}

#[test]
fn a_dialog_stands_in_the_panel_of_each_look() {
    let rt = compared("page-dialogs", Some("dialog-fit"));
    let all = rt.elements();
    for look in &LOOKS {
        let inside = format!("look-{}/", look.id);
        assert!(
            all.iter().any(|e| e.path.contains(&inside) && e.role == "dialog"),
            "{} has no dialog in its panel",
            look.name
        );
    }
}

#[test]
fn more_contrast_reaches_every_look() {
    for look in &LOOKS {
        let palette = |n: usize| format!("{:?}", look.kit(CONTRASTS[n]).c);
        assert_ne!(palette(0), palette(1), "{}", look.name);
    }
}

/// Rune sets formulas in the background and shows their source when that takes too long.
#[test]
fn formulas_are_set() {
    let mut rt = compared("states--math", None);
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
    let shows = |rt: &rune::Runtime<G>, source: &str| {
        rt.elements().iter().any(|e| e.text.as_deref().is_some_and(|text| text.contains(source)))
    };
    assert!(shows(&rt, "\\frac{1"), "a formula that cannot be read stays source text");
    while shows(&rt, "\\sum") && std::time::Instant::now() < deadline {
        std::thread::sleep(std::time::Duration::from_millis(50));
        rt.update(|_, _| {});
        rt.frame(0.1);
    }
    assert!(!shows(&rt, "\\sum"), "the formula is still source text");
}
