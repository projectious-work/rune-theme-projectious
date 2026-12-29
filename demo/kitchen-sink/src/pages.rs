//! The kitchen sink as a small website: groups of pages, and an example of a page as its subpage.

use rune::Icon;

use rune_theme_projectious::icons as t;

use crate::stories;

/// One page: a component family with its examples, or one screen made of many components.
pub struct Page {
    /// The value of `G::story` while the page is open.
    pub id: &'static str,
    pub title: &'static str,
    pub lead: &'static str,
    pub icon: &'static Icon,
    /// Starts of the story names (without their prefix) that belong here. The longest start wins.
    stories: &'static [&'static str],
}

impl Page {
    /// The examples of this page, in the order of `stories::STORIES`.
    pub fn stories(&'static self) -> impl Iterator<Item = &'static str> {
        stories::STORIES
            .iter()
            .map(|(id, _)| *id)
            .filter(move |id| page_of(id).is_some_and(|page| std::ptr::eq(page, self)))
    }

    /// A page of one screen shows it without a frame and has no subpages.
    pub fn is_screen(&'static self) -> bool {
        self.stories().take(2).count() == 1
    }
}

pub struct Group {
    pub title: &'static str,
    pub pages: &'static [Page],
}

const fn page(
    id: &'static str,
    title: &'static str,
    lead: &'static str,
    icon: &'static Icon,
    stories: &'static [&'static str],
) -> Page {
    Page { id, title, lead, icon, stories }
}

pub static GROUPS: [Group; 8] = [
    Group {
        title: "Examples",
        pages: &[
            page("page-form", "Form", "Every standard form control together, with validation.", &t::FORMS, &["form--"]),
            page(
                "page-settings",
                "Settings",
                "Switches, selects and sliders on a settings page.",
                &t::SETTINGS,
                &["settings--"],
            ),
            page(
                "page-dashboard",
                "Dashboard",
                "Figures, charts, a table and a list of activity.",
                &t::LAYOUT_DASHBOARD,
                &["dashboard--"],
            ),
            page(
                "page-article",
                "Article",
                "Headings, running text, lists, quotes, code and tables.",
                &t::ARTICLE,
                &["article--"],
            ),
        ],
    },
    Group {
        title: "Foundations",
        pages: &[
            page(
                "page-brand",
                "Brand",
                "Colours, type, radii and shadows of projectious.work.",
                &t::PALETTE,
                &["brand--"],
            ),
            page(
                "page-icons",
                "Icons",
                "Tabler icons, and the sample icons of Rune's own gallery.",
                &t::STAR,
                &["icons--", "icon--", "file-icon--", "tree-icon--"],
            ),
            page("page-svg", "SVG", "Drawings that stay sharp at every size.", &t::SVG, &["svg--"]),
            page("page-images", "Images", "How Rune decodes and scales pictures.", &t::PHOTO, &["image--"]),
            page(
                "page-motion",
                "Motion",
                "Movement that explains a change.",
                &t::ROCKET,
                &["motion-", "rolling-text--"],
            ),
            page(
                "page-metrics",
                "Control sizes",
                "The measures that a theme gives to controls.",
                &t::RULER_2,
                &["metrics--"],
            ),
        ],
    },
    Group {
        title: "Actions",
        pages: &[
            page("page-buttons", "Buttons", "Start an action.", &t::HAND_CLICK, &["button--"]),
            page("page-links", "Links", "Lead to another place.", &t::LINK, &["link--"]),
            page(
                "page-icon-buttons",
                "Icon buttons",
                "Compact actions with an icon and a spoken name.",
                &t::PLUS,
                &["icon-button--", "copy-button--"],
            ),
        ],
    },
    Group {
        title: "Inputs",
        pages: &[
            page(
                "page-text-fields",
                "Text fields",
                "One line of text, with label, help and error.",
                &t::CURSOR_TEXT,
                &["text-input--", "text-field--", "field--"],
            ),
            page(
                "page-text-areas",
                "Text areas",
                "Several lines of text.",
                &t::FILE_TEXT,
                &["textarea--", "text-area--"],
            ),
            page(
                "page-choices",
                "Checkboxes and radios",
                "Pick one or several of a few options.",
                &t::CHECKS,
                &["checkbox--", "radio--"],
            ),
            page("page-switches", "Switches", "Turn a setting on or off at once.", &t::TOGGLE_LEFT, &["switch--"]),
            page(
                "page-selects",
                "Selects",
                "Pick from a longer list, also by typing.",
                &t::LIST_CHECK,
                &["select--", "combobox--", "popup-list--"],
            ),
            page(
                "page-numbers",
                "Sliders and numbers",
                "Set a value or a range.",
                &t::ADJUSTMENTS,
                &["slider--", "range-slider--", "number-field--", "number-pad--"],
            ),
            page(
                "page-dates",
                "Dates",
                "Fields and a calendar for days and times.",
                &t::CALENDAR,
                &["date-picker--", "time-field--", "wheel-picker--"],
            ),
            page(
                "page-colours",
                "Colours",
                "Choose a colour from a palette or by its exact values.",
                &t::PALETTE,
                &["colour-choice--", "color-picker--"],
            ),
        ],
    },
    Group {
        title: "Navigation",
        pages: &[
            page(
                "page-tabs",
                "Tabs and segments",
                "Switch between views of the same place.",
                &t::APP_WINDOW,
                &["tab-strip--", "segmented-control--"],
            ),
            page(
                "page-menus",
                "Menus",
                "Commands in a list that opens on demand.",
                &t::MENU_2,
                &["menu--", "menubar--"],
            ),
            page(
                "page-trees",
                "Sidebars and trees",
                "Move through nested or sortable entries.",
                &t::LAYOUT_SIDEBAR,
                &["sidebar--", "tree--"],
            ),
            page(
                "page-scrolling",
                "Panes and scrolling",
                "Split a window and scroll its parts.",
                &t::GRIP_VERTICAL,
                &[
                    "split-view--",
                    "split-pane--",
                    "dock--",
                    "master-detail--",
                    "scroll-bar--",
                    "scroll-overflow--",
                    "scroll-view--",
                ],
            ),
            page(
                "page-windows",
                "Window parts",
                "Bars at the top of a window, and pages on top of each other.",
                &t::APP_WINDOW,
                &["window-titlebar--", "toolbar--", "navigation-stack--"],
            ),
        ],
    },
    Group {
        title: "Feedback",
        pages: &[
            page(
                "page-messages",
                "Messages",
                "Tell people what happened and what to do next.",
                &t::MESSAGE,
                &["callout--", "toast--"],
            ),
            page(
                "page-progress",
                "Progress",
                "Show that work goes on, and how far it is.",
                &t::REFRESH,
                &["progress--", "spinner--", "progress-circle--", "loader--", "skeleton--"],
            ),
            page(
                "page-badges",
                "Badges and keys",
                "Short labels, states and keyboard shortcuts.",
                &t::TAG,
                &["badge--", "keybind--"],
            ),
            page(
                "page-dialogs",
                "Dialogs",
                "Ask for a decision before work continues.",
                &t::ALERT_CIRCLE,
                &["dialog--", "drawer--", "sheet--"],
            ),
            page(
                "page-popovers",
                "Popovers and tooltips",
                "Help and options next to the element they belong to.",
                &t::HELP_CIRCLE,
                &["popover--", "hover-card--", "tooltip--", "overlays--"],
            ),
        ],
    },
    Group {
        title: "Data and content",
        pages: &[
            page(
                "page-tables",
                "Tables",
                "Compare many entries: sort, select, resize.",
                &t::TABLE,
                &["table--", "editable-grid--"],
            ),
            page("page-charts", "Charts", "Bars and lines.", &t::CHART_BAR, &["chart--"]),
            page(
                "page-lists",
                "Lists",
                "Entries below each other, with search and actions.",
                &t::LIST,
                &["list--", "list-row--", "description-list--", "sortable-list--", "swipe-row--"],
            ),
            page(
                "page-cards",
                "Cards and sections",
                "Group content, or fold it away.",
                &t::STACK_2,
                &["card--", "accordion--", "collapsible--", "divider--"],
            ),
            page(
                "page-markdown",
                "Markdown",
                "Formatted text from Markdown, also while it arrives.",
                &t::TYPOGRAPHY,
                &["markdown--", "note--", "math--"],
            ),
            page(
                "page-diagrams",
                "Diagrams",
                "Mermaid diagrams, drawn by Rune.",
                &t::GIT_BRANCH,
                &["markdown--mermaid", "markdown--diagrams", "mermaid--"],
            ),
            page(
                "page-code",
                "Code and differences",
                "Source text, terminal output and comparisons.",
                &t::CODE,
                &["code-view--", "code-editor--", "log-view--", "diff-view--", "diff--", "find-bar--"],
            ),
            page(
                "page-media",
                "Pictures and video",
                "Zoom into a picture, compare two and mark them.",
                &t::VIDEO,
                &["image-zoom--", "media-viewer--"],
            ),
            page(
                "page-canvas",
                "Canvases",
                "Large surfaces to move over: drawings, graphs and timelines.",
                &t::BRUSH,
                &["canvas--", "node-graph--", "timeline--"],
            ),
        ],
    },
    Group {
        title: "Text and keyboard",
        pages: &[
            page("page-text", "Text", "Select, shorten and move through text.", &t::TYPOGRAPHY, &["text--"]),
            page(
                "page-keyboard",
                "Keyboard and screen readers",
                "Focus, key previews and spoken names.",
                &t::KEYBOARD,
                &["focus--", "a11y--", "shortcut-recorder--"],
            ),
        ],
    },
];

pub fn all() -> impl Iterator<Item = &'static Page> {
    GROUPS.iter().flat_map(|group| group.pages)
}

/// The story id without the prefix of its origin.
fn stripped(id: &str) -> &str {
    ["ui-", "projectious-", "rune-", "components-"].iter().find_map(|prefix| id.strip_prefix(prefix)).unwrap_or(id)
}

/// The family whose states an example shows: `button` for `states--button`.
pub fn states_of(id: &str) -> Option<&str> {
    id.strip_prefix("states--")
}

/// The page with this id, or the one that a story belongs to.
pub fn page_of(id: &str) -> Option<&'static Page> {
    let states = states_of(id).map(|family| format!("{family}--"));
    let name = states.as_deref().unwrap_or_else(|| stripped(id));
    all()
        .flat_map(|page| page.stories.iter().map(move |start| (page, *start)))
        .filter(|(page, start)| page.id == id || name.starts_with(start))
        .max_by_key(|(page, start)| (page.id == id, start.len()))
        .map(|(page, _)| page)
}

/// The group that a page belongs to.
pub fn group_of(page: &Page) -> Option<&'static Group> {
    GROUPS.iter().find(|group| group.pages.iter().any(|other| std::ptr::eq(other, page)))
}

/// A readable name for an example: "Button: all states" for `ui-button--all-states`. The family is left out where
/// the page has only one.
pub fn label(id: &str) -> String {
    let name = states_of(id).map_or_else(|| stripped(id).to_owned(), |family| format!("{family}--every state"));
    let words = |part: &str| part.replace('-', " ");
    let upper_first = |text: String| {
        let mut chars = text.chars();
        chars.next().map_or_else(String::new, |first| first.to_uppercase().chain(chars).collect())
    };
    let Some((family, example)) = name.split_once("--") else {
        return upper_first(words(&name));
    };
    let families = page_of(id).map_or(1, |page| {
        let mut families: Vec<_> =
            page.stories().map(|id| states_of(id).or_else(|| stripped(id).split("--").next())).collect();
        families.dedup();
        families.len()
    });
    if families == 1 {
        upper_first(words(example))
    } else {
        format!("{}: {}", upper_first(words(family)), words(example))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_story_has_a_page_and_every_page_a_story() {
        for (id, _) in stories::STORIES {
            assert!(page_of(id).is_some(), "{id} is on no page");
        }
        for page in all() {
            assert!(page.stories().count() > 0, "{} is empty", page.id);
            assert!(page_of(page.id).is_some_and(|found| std::ptr::eq(found, page)), "{}", page.id);
        }
    }

    #[test]
    fn labels_name_the_family_only_where_a_page_has_several() {
        assert_eq!(label("ui-button--all-states"), "All states");
        assert_eq!(label("ui-checkbox--custom-icon"), "Checkbox: custom icon");
        assert_eq!(label("motion-focus-modal"), "Motion focus modal");
    }
}
