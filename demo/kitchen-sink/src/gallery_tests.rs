//! What the gallery promises (`theme-gallery`): every family has its example, and each example shows its states in
//! every look.

use super::*;
use crate::families::FAMILIES;
use crate::looks::LOOKS;
use rune_theme_projectious::TextSize;

/// One preference set, the others as they are at the start.
fn with(set: impl FnOnce(&mut Preferences)) -> Preferences {
    let mut preferences = Preferences::new();
    set(&mut preferences);
    preferences
}

/// The names above the states of an example, in the order in which they stand.
fn names(part: &El, found: &mut Vec<String>) {
    if part.key.as_deref().is_some_and(|key| key.starts_with("state-")) {
        found.extend(part.children.first().and_then(|name| name.text.as_ref()).map(|text| text.content.to_string()));
        return;
    }
    part.children.iter().for_each(|child| names(child, found));
}

/// The example of a family in one look.
fn example(family: &str, look: usize, preferences: Preferences) -> (El, Vec<El>) {
    let id = format!("states--{family}");
    let (id, setup) = stories::SCENES.iter().find(|(other, _)| *other == id).expect("an example");
    let mut s = init();
    setup(&mut s);
    let mut above = Vec::new();
    let el = stories::render_one(&s, LOOKS[look].kit(preferences), id, &mut above);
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
        for preferences in [Preferences::new(), with(|p| p.high_contrast = Some(true))] {
            for (n, look) in LOOKS.iter().enumerate() {
                let mut all = Vec::new();
                names(&example(family, n, preferences).0, &mut all);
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
        let looks =
            looks::side_by_side(Preferences::new(), &mut above, |k, layer| stories::render_one(&s, k, &id, layer));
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

/// The preferences that change a `Kit`. In the neutral looks only those count that Rune itself has.
#[test]
fn each_preference_reaches_every_look_that_has_it() {
    let changes = [
        ("contrast", true, with(|p| p.high_contrast = Some(true))),
        ("text size", true, with(|p| p.text_size = Some(TextSize::Double))),
        ("text spacing", false, with(|p| p.loose_text_spacing = true)),
        ("transparency", false, with(|p| p.reduced_transparency = Some(true))),
    ];
    for look in &LOOKS {
        let usual = format!("{:?}", look.kit(Preferences::new()));
        for (name, in_neutral, preferences) in changes {
            let changed = usual != format!("{:?}", look.kit(preferences));
            assert_eq!(changed, in_neutral || !look.id.starts_with("rune"), "{name} in {}", look.name);
        }
    }
}

/// A line that appears under the pointer only is an element of its own.
fn lines_under_the_pointer(part: &El) -> usize {
    usize::from(part.key.as_deref() == Some("underline"))
        + part.children.iter().map(lines_under_the_pointer).sum::<usize>()
}

#[test]
fn links_are_underlined_in_every_look() {
    let id = "states--link";
    for (preferences, always) in [
        (Preferences::new(), false),
        (with(|p| p.underlined_links = true), true),
        (with(|p| p.high_contrast = Some(true)), true),
    ] {
        let mut s = init();
        s.preferences = preferences;
        for look in &LOOKS {
            let example = stories::render_one(&s, look.kit(preferences), id, &mut Vec::new());
            assert_eq!(lines_under_the_pointer(&example) == 0, always, "{} with {preferences:?}", look.name);
        }
    }
}

/// The panels for code have a `Kit` of their own.
#[test]
fn code_panels_have_the_preferences_of_the_view() {
    let mut s = init();
    s.preferences = with(|p| (p.loose_text_spacing, p.reduced_transparency) = (true, Some(true)));
    let shown = with(|p| (p.high_contrast, p.text_size) = (Some(true), Some(TextSize::Huge)));
    let preferences = looks::of_view(&s, LOOKS[3].kit(shown));
    assert_eq!((preferences.high_contrast, preferences.text_size), (Some(true), Some(TextSize::Huge)));
    assert_eq!((preferences.loose_text_spacing, preferences.reduced_transparency), (true, Some(true)));
}

/// Starts the gallery with its frame and these preferences.
fn gallery(window: (f32, f32), preferences: Preferences) -> rune::Runtime<G> {
    let mut rt = build_app().headless_runtime(window, rune::Env::new(false, 1.0));
    rt.update(|s, _| {
        s.explorer = true;
        s.preferences = preferences;
        s.preferences_open = true;
    });
    draw(&mut rt);
    rt
}

fn draw(rt: &mut rune::Runtime<G>) {
    for _ in 0..4 {
        rt.frame(0.1);
    }
}

/// The place of a control. Rune gives the visible part of a choice from a list its own name.
fn place(rt: &rune::Runtime<G>, key: &str) -> [f32; 4] {
    let all = rt.elements();
    let trigger = format!("{key}-trigger");
    let found = all.iter().find(|e| e.key.as_deref().is_some_and(|other| other == key || other == trigger));
    let found = found.unwrap_or_else(|| panic!("no {key}"));
    assert!(!key.starts_with("explorer-") || !found.label.as_deref().unwrap_or(key).is_empty(), "{key} has no name");
    found.rect
}

fn click(rt: &mut rune::Runtime<G>, [x, y, w, h]: [f32; 4]) {
    let (x, y) = (x + w / 2.0, y + h / 2.0);
    rt.pointer_down(x, y);
    rt.pointer_up(x, y);
    draw(rt);
}

/// A person sets each preference with the pointer, and chooses "Off" where the system could ask for it.
#[test]
fn the_sidebar_sets_each_preference() {
    let mut rt = gallery((1280.0, 1400.0), Preferences::new());
    for (n, option) in [(0, "Off"), (1, "150 %"), (4, "Off"), (5, "On")] {
        let trigger = place(&rt, explorer::PREFERENCES[n]);
        click(&mut rt, trigger);
        let all = rt.elements();
        let option = all.iter().find(|e| e.role == "option" && e.label.as_deref() == Some(option));
        let option = option.unwrap_or_else(|| panic!("no option of {}", explorer::PREFERENCES[n])).rect;
        click(&mut rt, option);
    }
    for n in [2, 3] {
        let switch = place(&rt, explorer::PREFERENCES[n]);
        click(&mut rt, switch);
    }
    let set = with(|p| {
        (p.high_contrast, p.text_size) = (Some(false), Some(TextSize::Huge));
        (p.loose_text_spacing, p.underlined_links) = (true, true);
        (p.reduced_motion, p.reduced_transparency) = (Some(false), Some(true));
    });
    rt.update(move |s, _| assert_eq!(s.preferences, set));
}

/// The gallery with the page of the wheels.
fn wheels(preferences: Preferences) -> rune::Runtime<G> {
    let mut rt = gallery((1280.0, 1400.0), preferences);
    rt.update(|s, _| explorer::select_story(s, "states--wheel-picker"));
    draw(&mut rt);
    rt
}

fn middle(rt: &rune::Runtime<G>, key: &str) -> (f32, f32) {
    let [x, y, w, h] = place(rt, key);
    (x + w / 2.0, y + h / 2.0)
}

/// The value of a wheel, which is the text in its middle. None while it stands between two rows.
fn value(rt: &rune::Runtime<G>, key: &str) -> Option<String> {
    let (x, y) = middle(rt, key);
    let here = |r: [f32; 4]| (r[0]..=r[0] + r[2]).contains(&x) && (r[1] + r[3] / 2.0 - y).abs() < 0.2;
    rt.elements().iter().find(|e| here(e.rect) && e.text.is_some())?.text.clone()
}

/// Draws until nothing asks for a frame any more, as a window does. Returns the seconds that it took.
fn rest(rt: &mut rune::Runtime<G>) -> f64 {
    // What a person did arrives with the next frame.
    rt.frame(1.0 / 60.0);
    let mut time = 1.0 / 60.0;
    for _ in 0..400 {
        let Some(wait) = rt.next_wake() else { return time };
        let wait = wait.as_secs_f64().max(1.0 / 60.0);
        rt.frame(wait);
        time += wait;
    }
    panic!("the wheel does not come to rest");
}

/// Drags a wheel by `travel` points in `frames` frames and lets it go.
fn flick(rt: &mut rune::Runtime<G>, key: &str, travel: f32, frames: usize) {
    let (x, y) = middle(rt, key);
    rt.pointer_move(x, y);
    rt.pointer_down(x, y);
    for n in 1..=frames {
        rt.frame(1.0 / 60.0);
        rt.pointer_move(x, y + travel * n as f32 / frames as f32);
    }
    rt.pointer_up(x, y + travel);
    rt.frame(1.0 / 60.0);
}

const WHEELS: [&str; 7] = ["wheel", "focus", "date-year", "date-month", "date-day", "time-hour", "time-minute"];

/// Every wheel turns with the mouse wheel, by dragging and with the keyboard; the disabled one stands still.
#[test]
fn the_wheels_turn() {
    let mut rt = wheels(Preferences::new());
    for key in WHEELS.into_iter().chain(["disabled"]) {
        let (x, y) = middle(&rt, key);
        let mut seen = vec![value(&rt, key)];
        rt.wheel_event(rune::WheelEvent::new(0.0, -40.0).at(x, y));
        rest(&mut rt);
        seen.push(value(&rt, key));
        flick(&mut rt, key, 60.0, 30);
        rest(&mut rt);
        seen.push(value(&rt, key));
        rt.key(rune::KeyEvent::from(rune::Key::Down));
        rest(&mut rt);
        seen.push(value(&rt, key));
        assert!(seen.iter().all(Option::is_some), "{key}: {seen:?}");
        let turned = seen.windows(2).all(|two| two[0] != two[1]);
        let stood = seen.windows(2).all(|two| two[0] == two[1]);
        assert!(if key == "disabled" { stood } else { turned }, "{key}: {seen:?}");
    }
}

/// A trackpad in a browser does not say when a movement ends. A wheel still comes to rest on a row, keeps the new
/// value, and passes over the row that cannot be chosen.
#[test]
fn a_wheel_left_between_two_rows_settles() {
    let mut rt = wheels(Preferences::new());
    for (key, travel, expected) in [
        ("wheel", 70.0, "4 people"),
        ("focus", 100.0, "6 people"),
        ("date-year", 70.0, "2028"),
        ("date-month", 70.0, "June"),
        // Exactly two rows: it stands on a row, but nothing has chosen it.
        ("date-day", 88.0, "17"),
        ("time-hour", 70.0, "11"),
        ("time-minute", 70.0, "32"),
    ] {
        let (x, y) = middle(&rt, key);
        for _ in 0..2 {
            rt.wheel_event(rune::WheelEvent::new(0.0, -travel / 2.0).at(x, y).precise(true));
            rt.frame(1.0 / 60.0);
        }
        rest(&mut rt);
        assert_eq!(value(&rt, key).as_deref(), Some(expected), "{key}");
    }
}

/// After a flick a wheel rolls on, further after a faster one, and comes to rest on a row that it keeps.
#[test]
fn a_flicked_wheel_rolls_on() {
    let year = |rt: &rune::Runtime<G>| value(rt, "date-year").expect("a row").parse::<i32>().expect("a year");
    let mut rolled = Vec::new();
    for travel in [-40.0, -80.0, -120.0] {
        let mut rt = wheels(Preferences::new());
        flick(&mut rt, "date-year", travel, 5);
        let time = rest(&mut rt);
        rolled.push((time, year(&rt) - 2026));
        // The value is the one that the wheel shows: the next step starts from it.
        rt.key(rune::KeyEvent::from(rune::Key::Down));
        rest(&mut rt);
        assert_eq!(year(&rt) - 2026, rolled.last().expect("a result").1 + 1);
    }
    assert!(rolled.windows(2).all(|two| two[0].0 < two[1].0 && two[0].1 < two[1].1), "{rolled:?}");
    assert!(rolled[2].0 > 1.0 && rolled[2].1 > 10, "{rolled:?}");

    // All the others roll too, and the short ones stop at their end.
    let mut rt = wheels(Preferences::new());
    for (key, end) in [("wheel", Some("6 people")), ("focus", Some("6 people"))]
        .into_iter()
        .chain(WHEELS[3..].iter().map(|key| (*key, None)))
    {
        let before = value(&rt, key);
        flick(&mut rt, key, -120.0, 5);
        rest(&mut rt);
        let after = value(&rt, key);
        assert!(after.is_some() && after != before, "{key}: {after:?}");
        assert!(end.is_none() || after.as_deref() == end, "{key}: {after:?}");
    }
}

/// Two wheels roll at the same time, and both keep what they show.
#[test]
fn two_wheels_roll_at_once() {
    let mut rt = wheels(Preferences::new());
    flick(&mut rt, "date-year", -120.0, 5);
    flick(&mut rt, "date-month", -60.0, 5);
    rest(&mut rt);
    let date = [value(&rt, "date-year"), value(&rt, "date-month")];
    assert!(date[0].as_deref().is_some_and(|year| year > "2036") && date[1].is_some(), "{date:?}");
    flick(&mut rt, "date-day", -60.0, 5);
    rest(&mut rt);
    assert_eq!([value(&rt, "date-year"), value(&rt, "date-month")], date);
}

/// A press stops a wheel that rolls.
#[test]
fn a_press_stops_a_rolling_wheel() {
    let rolled = |press: bool| {
        let mut rt = wheels(Preferences::new());
        flick(&mut rt, "date-year", -120.0, 5);
        for _ in 0..6 {
            rt.frame(1.0 / 60.0);
        }
        let (x, y) = middle(&rt, "date-year");
        if press {
            rt.pointer_down(x, y);
            rt.frame(1.0 / 60.0);
            rt.pointer_up(x, y);
        }
        rest(&mut rt);
        value(&rt, "date-year").expect("a row").parse::<i32>().expect("a year")
    };
    let (free, stopped) = (rolled(false), rolled(true));
    assert!(stopped > 2026 && stopped + 5 < free, "{stopped}, {free}");
}

/// With less motion the wheel is at its new row at once.
#[test]
fn a_wheel_does_not_roll_with_less_motion() {
    let mut rt = wheels(with(|p| p.reduced_motion = Some(true)));
    flick(&mut rt, "date-year", -120.0, 5);
    let time = rest(&mut rt);
    assert!(time < 0.4 && value(&rt, "date-year").is_some_and(|year| year != "2026"), "{time}");
}

/// The preferences need a press to be seen, and leave the room to the pages before.
#[test]
fn the_preferences_open_and_close() {
    let mut rt = gallery((1280.0, 860.0), with(|p| (p.loose_text_spacing, p.high_contrast) = (true, Some(false))));
    let shown = |rt: &rune::Runtime<G>| rt.elements().iter().any(|e| e.key.as_deref() == Some("explorer-links"));
    let pages = |rt: &rune::Runtime<G>| place(rt, "explorer-list-scroll")[3];
    let few = pages(&rt);
    assert!(shown(&rt));
    rt.update(|s, _| s.preferences_open = false);
    (0..10).for_each(|_| draw(&mut rt));
    assert!(!shown(&rt) && pages(&rt) > few * 1.3, "{few} and then {}", pages(&rt));
    let all = rt.elements();
    let header = all.iter().find(|e| e.label.as_deref() == Some("Accessibility, 2 set")).expect("the header");
    click(&mut rt, header.rect);
    assert!(rt.state.preferences_open);
}

/// Four figures stand in one line or in two pairs.
#[test]
fn the_figures_of_the_dashboard_stand_in_pairs() {
    for (width, lines) in [(1700.0, 1), (1280.0, 1), (1000.0, 2), (700.0, 2)] {
        let mut rt = gallery((width, 1200.0), Preferences::new());
        rt.update(|s, _| explorer::select_story(s, "page-dashboard"));
        draw(&mut rt);
        let all = rt.elements();
        let top = |name: &str| all.iter().find(|e| e.text.as_deref() == Some(name)).expect("a figure").rect[1];
        let mut tops = ["Open projects", "Finished tasks", "Hours booked", "Late"].map(top).map(f32::round).to_vec();
        assert!(tops[0] == tops[1] && tops[2] == tops[3], "{width}: {tops:?}");
        tops.dedup();
        assert_eq!(tops.len(), lines, "{width}");
    }
}

/// Nothing of the frame is cut off at the side, also at the largest text and in a narrow window.
#[test]
fn the_frame_has_room_for_every_text_size() {
    for size in TextSize::all() {
        for window in [(900.0, 700.0), (1280.0, 800.0)] {
            let rt = gallery(window, with(|p| p.text_size = Some(*size)));
            let start = |key| place(&rt, key)[0];
            let end = |key| place(&rt, key)[0] + place(&rt, key)[2];
            for key in explorer::PREFERENCES.into_iter().chain(["explorer-search"]) {
                assert!(end(key) <= end("explorer-sidebar") + 0.5, "{key} is cut off at {size:?} in {window:?}");
            }
            assert!(end("explorer-left") <= start("explorer-controls") + 0.5, "{size:?} in {window:?}");
            assert!(end("explorer-controls") <= window.0 + 0.5, "{size:?} in {window:?}");
        }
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
