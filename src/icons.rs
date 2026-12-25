//! Icons of the brand's icon library, [Tabler](https://tabler.io/icons), for Rune's `icon` element.
//!
//! Outline icons have a stroke of 1.5 units on a grid of 24. They take the colour of their element.
//! Tabler's licence (MIT) is `brand/icons/LICENSE` in the repository.
//!
//! ```
//! use rune::{El, icon};
//! use rune_theme_projectious::icons;
//!
//! fn chart_icon() -> El {
//!     icon(&icons::CHART_CANDLE, 16.0)
//! }
//! ```
//
// Generated from brand/icons; do not edit. To change it, run
// `cargo run -p xtask -- brand-icons`.
//
// Tabler release: v3.62.0
// Commit: 169bd1f5f60ebfd2db9c9f74b8eb0f10fd860621

use rune::Icon;

pub(crate) const RELEASE: &str = "v3.62.0";

macro_rules! outline {
    ($name:literal, $paths:literal) => {
        Icon {
            name: $name,
            view: 24.0,
            body: concat!(
                r#"<g fill="none" stroke="currentColor" stroke-width="1.5" "#,
                r#"stroke-linecap="round" stroke-linejoin="round">"#,
                $paths,
                "</g>"
            ),
        }
    };
}

macro_rules! filled {
    ($name:literal, $paths:literal) => {
        Icon {
            name: $name,
            view: 24.0,
            body: concat!(r#"<g fill="currentColor">"#, $paths, "</g>"),
        }
    };
}

/// Every icon once: the outline icons by name, then the filled ones by name.
pub fn all() -> &'static [&'static Icon] {
    ALL
}

/// The icon with this name, such as `chart-candle` or `caret-down-filled`.
pub fn by_name(name: &str) -> Option<&'static Icon> {
    ALL.iter().copied().find(|icon| icon.name == name)
}

static ALL: &[&Icon] = &[
    &ACCESSIBLE,
    &ADJUSTMENTS,
    &ALERT_CIRCLE,
    &ALERT_TRIANGLE,
    &APP_WINDOW,
    &ARROW_DOWN_RIGHT,
    &ARROW_LEFT,
    &ARROW_RIGHT,
    &ARROW_UP_RIGHT,
    &ARTICLE,
    &BELL,
    &BOOKMARK,
    &BRIEFCASE,
    &BRUSH,
    &BUILDING,
    &BULB,
    &CALENDAR,
    &CAMERA,
    &CHART_BAR,
    &CHART_CANDLE,
    &CHART_LINE,
    &CHART_PIE,
    &CHECK,
    &CHECKS,
    &CHEVRON_DOWN,
    &CHEVRON_LEFT,
    &CHEVRON_RIGHT,
    &CHEVRON_UP,
    &CIRCLE_CHECK,
    &CIRCLE_X,
    &CLICK,
    &CLIPBOARD,
    &CLOCK,
    &CLOUD,
    &CLOUD_UPLOAD,
    &CODE,
    &COIN,
    &COPY,
    &CPU,
    &CREDIT_CARD,
    &CURSOR_TEXT,
    &DATABASE,
    &DEVICE_LAPTOP,
    &DEVICE_MOBILE,
    &DOTS,
    &DOWNLOAD,
    &EDIT,
    &EXTERNAL_LINK,
    &EYE,
    &EYE_OFF,
    &FILE,
    &FILE_TEXT,
    &FILES,
    &FILTER,
    &FINGERPRINT,
    &FLAG,
    &FOLDER,
    &FORMS,
    &GIT_BRANCH,
    &GIT_MERGE,
    &GRIP_VERTICAL,
    &HAND_CLICK,
    &HEART,
    &HELP_CIRCLE,
    &HISTORY,
    &HOME,
    &INFO_CIRCLE,
    &KEY,
    &KEYBOARD,
    &LAYOUT_DASHBOARD,
    &LAYOUT_SIDEBAR,
    &LINK,
    &LIST,
    &LIST_CHECK,
    &LOCK,
    &LOCK_OPEN,
    &MAIL,
    &MAP_PIN,
    &MENU_2,
    &MESSAGE,
    &MESSAGES,
    &MICROPHONE,
    &MINUS,
    &MOON,
    &MUSIC,
    &NOTEBOOK,
    &PACKAGE,
    &PALETTE,
    &PAPERCLIP,
    &PENCIL,
    &PHONE,
    &PHOTO,
    &PLAYER_PAUSE,
    &PLAYER_PLAY,
    &PLUS,
    &RECEIPT,
    &REFRESH,
    &ROBOT,
    &ROCKET,
    &ROTATE,
    &RULER_2,
    &SCALE,
    &SEARCH,
    &SEND,
    &SERVER,
    &SETTINGS,
    &SHIELD,
    &SHIELD_CHECK,
    &SHOPPING_CART,
    &SPARKLES,
    &STACK_2,
    &STAR,
    &SUN,
    &SVG,
    &TABLE,
    &TAG,
    &TARGET,
    &TERMINAL_2,
    &TEST_PIPE,
    &TOGGLE_LEFT,
    &TRASH,
    &TRENDING_DOWN,
    &TRENDING_UP,
    &TRUCK,
    &TYPOGRAPHY,
    &UPLOAD,
    &USER,
    &USERS,
    &VIDEO,
    &VOLUME,
    &VOLUME_OFF,
    &WALLET,
    &WORLD,
    &X,
    &ZOOM_IN,
    &ZOOM_OUT,
    &CARET_DOWN_FILLED,
    &CARET_RIGHT_FILLED,
];

/// `accessible`
pub static ACCESSIBLE: Icon = outline!(
    "accessible",
    r#"<path d="M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0"/><path d="M10 16.5l2 -3l2 3m-2 -3v-2l3 -1m-6 0l3 1"/><path d="M11.5 7.5a.5 .5 0 1 0 1 0a.5 .5 0 1 0 -1 0" fill="currentColor"/>"#
);

/// `adjustments`
pub static ADJUSTMENTS: Icon = outline!(
    "adjustments",
    r#"<path d="M4 10a2 2 0 1 0 4 0a2 2 0 0 0 -4 0"/><path d="M6 4v4"/><path d="M6 12v8"/><path d="M10 16a2 2 0 1 0 4 0a2 2 0 0 0 -4 0"/><path d="M12 4v10"/><path d="M12 18v2"/><path d="M16 7a2 2 0 1 0 4 0a2 2 0 0 0 -4 0"/><path d="M18 4v1"/><path d="M18 9v11"/>"#
);

/// `alert-circle`
pub static ALERT_CIRCLE: Icon = outline!(
    "alert-circle",
    r#"<path d="M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0"/><path d="M12 8v4"/><path d="M12 16h.01"/>"#
);

/// `alert-triangle`
pub static ALERT_TRIANGLE: Icon = outline!(
    "alert-triangle",
    r#"<path d="M12 9v4"/><path d="M10.363 3.591l-8.106 13.534a1.914 1.914 0 0 0 1.636 2.871h16.214a1.914 1.914 0 0 0 1.636 -2.87l-8.106 -13.536a1.914 1.914 0 0 0 -3.274 0"/><path d="M12 16h.01"/>"#
);

/// `app-window`
pub static APP_WINDOW: Icon = outline!(
    "app-window",
    r#"<path d="M3 7a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-10"/><path d="M6 8h.01"/><path d="M9 8h.01"/>"#
);

/// `arrow-down-right`
pub static ARROW_DOWN_RIGHT: Icon = outline!(
    "arrow-down-right",
    r#"<path d="M7 7l10 10"/><path d="M17 8l0 9l-9 0"/>"#
);

/// `arrow-left`
pub static ARROW_LEFT: Icon = outline!(
    "arrow-left",
    r#"<path d="M5 12l14 0"/><path d="M5 12l6 6"/><path d="M5 12l6 -6"/>"#
);

/// `arrow-right`
pub static ARROW_RIGHT: Icon = outline!(
    "arrow-right",
    r#"<path d="M5 12l14 0"/><path d="M13 18l6 -6"/><path d="M13 6l6 6"/>"#
);

/// `arrow-up-right`
pub static ARROW_UP_RIGHT: Icon = outline!(
    "arrow-up-right",
    r#"<path d="M17 7l-10 10"/><path d="M8 7l9 0l0 9"/>"#
);

/// `article`
pub static ARTICLE: Icon = outline!(
    "article",
    r#"<path d="M3 6a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2l0 -12"/><path d="M7 8h10"/><path d="M7 12h10"/><path d="M7 16h10"/>"#
);

/// `bell`
pub static BELL: Icon = outline!(
    "bell",
    r#"<path d="M10 5a2 2 0 1 1 4 0a7 7 0 0 1 4 6v3a4 4 0 0 0 2 3h-16a4 4 0 0 0 2 -3v-3a7 7 0 0 1 4 -6"/><path d="M9 17v1a3 3 0 0 0 6 0v-1"/>"#
);

/// `bookmark`
pub static BOOKMARK: Icon = outline!(
    "bookmark",
    r#"<path d="M18 7v14l-6 -4l-6 4v-14a4 4 0 0 1 4 -4h4a4 4 0 0 1 4 4"/>"#
);

/// `briefcase`
pub static BRIEFCASE: Icon = outline!(
    "briefcase",
    r#"<path d="M3 9a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v9a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2l0 -9"/><path d="M8 7v-2a2 2 0 0 1 2 -2h4a2 2 0 0 1 2 2v2"/><path d="M12 12l0 .01"/><path d="M3 13a20 20 0 0 0 18 0"/>"#
);

/// `brush`
pub static BRUSH: Icon = outline!(
    "brush",
    r#"<path d="M3 21v-4a4 4 0 1 1 4 4h-4"/><path d="M21 3a16 16 0 0 0 -12.8 10.2"/><path d="M21 3a16 16 0 0 1 -10.2 12.8"/><path d="M10.6 9a9 9 0 0 1 4.4 4.4"/>"#
);

/// `building`
pub static BUILDING: Icon = outline!(
    "building",
    r#"<path d="M3 21l18 0"/><path d="M9 8l1 0"/><path d="M9 12l1 0"/><path d="M9 16l1 0"/><path d="M14 8l1 0"/><path d="M14 12l1 0"/><path d="M14 16l1 0"/><path d="M5 21v-16a2 2 0 0 1 2 -2h10a2 2 0 0 1 2 2v16"/>"#
);

/// `bulb`
pub static BULB: Icon = outline!(
    "bulb",
    r#"<path d="M3 12h1m8 -9v1m8 8h1m-15.4 -6.4l.7 .7m12.1 -.7l-.7 .7"/><path d="M9 16a5 5 0 1 1 6 0a3.5 3.5 0 0 0 -1 3a2 2 0 0 1 -4 0a3.5 3.5 0 0 0 -1 -3"/><path d="M9.7 17l4.6 0"/>"#
);

/// `calendar`
pub static CALENDAR: Icon = outline!(
    "calendar",
    r#"<path d="M4 7a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2v-12"/><path d="M16 3v4"/><path d="M8 3v4"/><path d="M4 11h16"/>"#
);

/// `camera`
pub static CAMERA: Icon = outline!(
    "camera",
    r#"<path d="M5 7h1a2 2 0 0 0 2 -2a1 1 0 0 1 1 -1h6a1 1 0 0 1 1 1a2 2 0 0 0 2 2h1a2 2 0 0 1 2 2v9a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-9a2 2 0 0 1 2 -2"/><path d="M9 13a3 3 0 1 0 6 0a3 3 0 0 0 -6 0"/>"#
);

/// `chart-bar`
pub static CHART_BAR: Icon = outline!(
    "chart-bar",
    r#"<path d="M3 13a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1l0 -6"/><path d="M15 9a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v10a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1l0 -10"/><path d="M9 5a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v14a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1l0 -14"/><path d="M4 20h14"/>"#
);

/// `chart-candle`
pub static CHART_CANDLE: Icon = outline!(
    "chart-candle",
    r#"<path d="M4 7a1 1 0 0 1 1 -1h2a1 1 0 0 1 1 1v3a1 1 0 0 1 -1 1h-2a1 1 0 0 1 -1 -1l0 -3"/><path d="M6 4l0 2"/><path d="M6 11l0 9"/><path d="M10 15a1 1 0 0 1 1 -1h2a1 1 0 0 1 1 1v3a1 1 0 0 1 -1 1h-2a1 1 0 0 1 -1 -1l0 -3"/><path d="M12 4l0 10"/><path d="M12 19l0 1"/><path d="M16 6a1 1 0 0 1 1 -1h2a1 1 0 0 1 1 1v4a1 1 0 0 1 -1 1h-2a1 1 0 0 1 -1 -1l0 -4"/><path d="M18 4l0 1"/><path d="M18 11l0 9"/>"#
);

/// `chart-line`
pub static CHART_LINE: Icon = outline!(
    "chart-line",
    r#"<path d="M4 19l16 0"/><path d="M4 15l4 -6l4 2l4 -5l4 4"/>"#
);

/// `chart-pie`
pub static CHART_PIE: Icon = outline!(
    "chart-pie",
    r#"<path d="M10 3.2a9 9 0 1 0 10.8 10.8a1 1 0 0 0 -1 -1h-6.8a2 2 0 0 1 -2 -2v-7a.9 .9 0 0 0 -1 -.8"/><path d="M15 3.5a9 9 0 0 1 5.5 5.5h-4.5a1 1 0 0 1 -1 -1v-4.5"/>"#
);

/// `check`
pub static CHECK: Icon = outline!("check", r#"<path d="M5 12l5 5l10 -10"/>"#);

/// `checks`
pub static CHECKS: Icon = outline!(
    "checks",
    r#"<path d="M7 12l5 5l10 -10"/><path d="M2 12l5 5m5 -5l5 -5"/>"#
);

/// `chevron-down`
pub static CHEVRON_DOWN: Icon = outline!("chevron-down", r#"<path d="M6 9l6 6l6 -6"/>"#);

/// `chevron-left`
pub static CHEVRON_LEFT: Icon = outline!("chevron-left", r#"<path d="M15 6l-6 6l6 6"/>"#);

/// `chevron-right`
pub static CHEVRON_RIGHT: Icon = outline!("chevron-right", r#"<path d="M9 6l6 6l-6 6"/>"#);

/// `chevron-up`
pub static CHEVRON_UP: Icon = outline!("chevron-up", r#"<path d="M6 15l6 -6l6 6"/>"#);

/// `circle-check`
pub static CIRCLE_CHECK: Icon = outline!(
    "circle-check",
    r#"<path d="M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0"/><path d="M9 12l2 2l4 -4"/>"#
);

/// `circle-x`
pub static CIRCLE_X: Icon = outline!(
    "circle-x",
    r#"<path d="M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0"/><path d="M10 10l4 4m0 -4l-4 4"/>"#
);

/// `click`
pub static CLICK: Icon = outline!(
    "click",
    r#"<path d="M3 12l3 0"/><path d="M12 3l0 3"/><path d="M7.8 7.8l-2.2 -2.2"/><path d="M16.2 7.8l2.2 -2.2"/><path d="M7.8 16.2l-2.2 2.2"/><path d="M12 12l9 3l-4 2l-2 4l-3 -9"/>"#
);

/// `clipboard`
pub static CLIPBOARD: Icon = outline!(
    "clipboard",
    r#"<path d="M9 5h-2a2 2 0 0 0 -2 2v12a2 2 0 0 0 2 2h10a2 2 0 0 0 2 -2v-12a2 2 0 0 0 -2 -2h-2"/><path d="M9 5a2 2 0 0 1 2 -2h2a2 2 0 0 1 2 2a2 2 0 0 1 -2 2h-2a2 2 0 0 1 -2 -2"/>"#
);

/// `clock`
pub static CLOCK: Icon = outline!(
    "clock",
    r#"<path d="M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0"/><path d="M12 7v5l3 3"/>"#
);

/// `cloud`
pub static CLOUD: Icon = outline!(
    "cloud",
    r#"<path d="M6.657 18c-2.572 0 -4.657 -2.007 -4.657 -4.483c0 -2.475 2.085 -4.482 4.657 -4.482c.393 -1.762 1.794 -3.2 3.675 -3.773c1.88 -.572 3.956 -.193 5.444 1c1.488 1.19 2.162 3.007 1.77 4.769h.99c1.913 0 3.464 1.56 3.464 3.486c0 1.927 -1.551 3.487 -3.465 3.487h-11.878"/>"#
);

/// `cloud-upload`
pub static CLOUD_UPLOAD: Icon = outline!(
    "cloud-upload",
    r#"<path d="M7 18a4.6 4.4 0 0 1 0 -9a5 4.5 0 0 1 11 2h1a3.5 3.5 0 0 1 0 7h-1"/><path d="M9 15l3 -3l3 3"/><path d="M12 12l0 9"/>"#
);

/// `code`
pub static CODE: Icon = outline!(
    "code",
    r#"<path d="M7 8l-4 4l4 4"/><path d="M17 8l4 4l-4 4"/><path d="M14 4l-4 16"/>"#
);

/// `coin`
pub static COIN: Icon = outline!(
    "coin",
    r#"<path d="M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0"/><path d="M14.8 9a2 2 0 0 0 -1.8 -1h-2a2 2 0 1 0 0 4h2a2 2 0 1 1 0 4h-2a2 2 0 0 1 -1.8 -1"/><path d="M12 7v10"/>"#
);

/// `copy`
pub static COPY: Icon = outline!(
    "copy",
    r#"<path d="M7 9.667a2.667 2.667 0 0 1 2.667 -2.667h8.666a2.667 2.667 0 0 1 2.667 2.667v8.666a2.667 2.667 0 0 1 -2.667 2.667h-8.666a2.667 2.667 0 0 1 -2.667 -2.667l0 -8.666"/><path d="M4.012 16.737a2.005 2.005 0 0 1 -1.012 -1.737v-10c0 -1.1 .9 -2 2 -2h10c.75 0 1.158 .385 1.5 1"/>"#
);

/// `cpu`
pub static CPU: Icon = outline!(
    "cpu",
    r#"<path d="M5 6a1 1 0 0 1 1 -1h12a1 1 0 0 1 1 1v12a1 1 0 0 1 -1 1h-12a1 1 0 0 1 -1 -1l0 -12"/><path d="M9 9h6v6h-6l0 -6"/><path d="M3 10h2"/><path d="M3 14h2"/><path d="M10 3v2"/><path d="M14 3v2"/><path d="M21 10h-2"/><path d="M21 14h-2"/><path d="M14 21v-2"/><path d="M10 21v-2"/>"#
);

/// `credit-card`
pub static CREDIT_CARD: Icon = outline!(
    "credit-card",
    r#"<path d="M3 8a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v8a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3l0 -8"/><path d="M3 10l18 0"/><path d="M7 15l.01 0"/><path d="M11 15l2 0"/>"#
);

/// `cursor-text`
pub static CURSOR_TEXT: Icon = outline!(
    "cursor-text",
    r#"<path d="M10 12h4"/><path d="M9 4a3 3 0 0 1 3 3v10a3 3 0 0 1 -3 3"/><path d="M15 4a3 3 0 0 0 -3 3v10a3 3 0 0 0 3 3"/>"#
);

/// `database`
pub static DATABASE: Icon = outline!(
    "database",
    r#"<path d="M4 6a8 3 0 1 0 16 0a8 3 0 1 0 -16 0"/><path d="M4 6v6a8 3 0 0 0 16 0v-6"/><path d="M4 12v6a8 3 0 0 0 16 0v-6"/>"#
);

/// `device-laptop`
pub static DEVICE_LAPTOP: Icon = outline!(
    "device-laptop",
    r#"<path d="M3 19l18 0"/><path d="M5 7a1 1 0 0 1 1 -1h12a1 1 0 0 1 1 1v8a1 1 0 0 1 -1 1h-12a1 1 0 0 1 -1 -1l0 -8"/>"#
);

/// `device-mobile`
pub static DEVICE_MOBILE: Icon = outline!(
    "device-mobile",
    r#"<path d="M6 5a2 2 0 0 1 2 -2h8a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2v-14"/><path d="M11 4h2"/><path d="M12 17v.01"/>"#
);

/// `dots`
pub static DOTS: Icon = outline!(
    "dots",
    r#"<path d="M4 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M11 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M18 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/>"#
);

/// `download`
pub static DOWNLOAD: Icon = outline!(
    "download",
    r#"<path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2 -2v-2"/><path d="M7 11l5 5l5 -5"/><path d="M12 4l0 12"/>"#
);

/// `edit`
pub static EDIT: Icon = outline!(
    "edit",
    r#"<path d="M7 7h-1a2 2 0 0 0 -2 2v9a2 2 0 0 0 2 2h9a2 2 0 0 0 2 -2v-1"/><path d="M20.385 6.585a2.1 2.1 0 0 0 -2.97 -2.97l-8.415 8.385v3h3l8.385 -8.415"/><path d="M16 5l3 3"/>"#
);

/// `external-link`
pub static EXTERNAL_LINK: Icon = outline!(
    "external-link",
    r#"<path d="M12 6h-6a2 2 0 0 0 -2 2v10a2 2 0 0 0 2 2h10a2 2 0 0 0 2 -2v-6"/><path d="M11 13l9 -9"/><path d="M15 4h5v5"/>"#
);

/// `eye`
pub static EYE: Icon = outline!(
    "eye",
    r#"<path d="M10 12a2 2 0 1 0 4 0a2 2 0 0 0 -4 0"/><path d="M21 12c-2.4 4 -5.4 6 -9 6c-3.6 0 -6.6 -2 -9 -6c2.4 -4 5.4 -6 9 -6c3.6 0 6.6 2 9 6"/>"#
);

/// `eye-off`
pub static EYE_OFF: Icon = outline!(
    "eye-off",
    r#"<path d="M10.585 10.587a2 2 0 0 0 2.829 2.828"/><path d="M16.681 16.673a8.717 8.717 0 0 1 -4.681 1.327c-3.6 0 -6.6 -2 -9 -6c1.272 -2.12 2.712 -3.678 4.32 -4.674m2.86 -1.146a9.055 9.055 0 0 1 1.82 -.18c3.6 0 6.6 2 9 6c-.666 1.11 -1.379 2.067 -2.138 2.87"/><path d="M3 3l18 18"/>"#
);

/// `file`
pub static FILE: Icon = outline!(
    "file",
    r#"<path d="M14 3v4a1 1 0 0 0 1 1h4"/><path d="M17 21h-10a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2h7l5 5v11a2 2 0 0 1 -2 2"/>"#
);

/// `file-text`
pub static FILE_TEXT: Icon = outline!(
    "file-text",
    r#"<path d="M14 3v4a1 1 0 0 0 1 1h4"/><path d="M17 21h-10a2 2 0 0 1 -2 -2v-14a2 2 0 0 1 2 -2h7l5 5v11a2 2 0 0 1 -2 2"/><path d="M9 9l1 0"/><path d="M9 13l6 0"/><path d="M9 17l6 0"/>"#
);

/// `files`
pub static FILES: Icon = outline!(
    "files",
    r#"<path d="M15 3v4a1 1 0 0 0 1 1h4"/><path d="M18 17h-7a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2h4l5 5v7a2 2 0 0 1 -2 2"/><path d="M16 17v2a2 2 0 0 1 -2 2h-7a2 2 0 0 1 -2 -2v-10a2 2 0 0 1 2 -2h2"/>"#
);

/// `filter`
pub static FILTER: Icon = outline!(
    "filter",
    r#"<path d="M4 4h16v2.172a2 2 0 0 1 -.586 1.414l-4.414 4.414v7l-6 2v-8.5l-4.48 -4.928a2 2 0 0 1 -.52 -1.345v-2.227"/>"#
);

/// `fingerprint`
pub static FINGERPRINT: Icon = outline!(
    "fingerprint",
    r#"<path d="M18.9 7a8 8 0 0 1 1.1 5v1a6 6 0 0 0 .8 3"/><path d="M8 11a4 4 0 0 1 8 0v1a10 10 0 0 0 2 6"/><path d="M12 11v2a14 14 0 0 0 2.5 8"/><path d="M8 15a18 18 0 0 0 1.8 6"/><path d="M4.9 19a22 22 0 0 1 -.9 -7v-1a8 8 0 0 1 12 -6.95"/>"#
);

/// `flag`
pub static FLAG: Icon = outline!(
    "flag",
    r#"<path d="M5 5a5 5 0 0 1 7 0a5 5 0 0 0 7 0v9a5 5 0 0 1 -7 0a5 5 0 0 0 -7 0v-9"/><path d="M5 21v-7"/>"#
);

/// `folder`
pub static FOLDER: Icon = outline!(
    "folder",
    r#"<path d="M5 4h4l3 3h7a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-11a2 2 0 0 1 2 -2"/>"#
);

/// `forms`
pub static FORMS: Icon = outline!(
    "forms",
    r#"<path d="M12 3a3 3 0 0 0 -3 3v12a3 3 0 0 0 3 3"/><path d="M6 3a3 3 0 0 1 3 3v12a3 3 0 0 1 -3 3"/><path d="M13 7h7a1 1 0 0 1 1 1v8a1 1 0 0 1 -1 1h-7"/><path d="M5 7h-1a1 1 0 0 0 -1 1v8a1 1 0 0 0 1 1h1"/><path d="M17 12h.01"/><path d="M13 12h.01"/>"#
);

/// `git-branch`
pub static GIT_BRANCH: Icon = outline!(
    "git-branch",
    r#"<path d="M5 18a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M5 6a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M15 6a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M7 8l0 8"/><path d="M9 18h6a2 2 0 0 0 2 -2v-5"/><path d="M14 14l3 -3l3 3"/>"#
);

/// `git-merge`
pub static GIT_MERGE: Icon = outline!(
    "git-merge",
    r#"<path d="M5 18a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M5 6a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M15 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M7 8l0 8"/><path d="M7 8a4 4 0 0 0 4 4h4"/>"#
);

/// `grip-vertical`
pub static GRIP_VERTICAL: Icon = outline!(
    "grip-vertical",
    r#"<path d="M8 5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M8 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M8 19a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M14 5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M14 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M14 19a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/>"#
);

/// `hand-click`
pub static HAND_CLICK: Icon = outline!(
    "hand-click",
    r#"<path d="M8 13v-8.5a1.5 1.5 0 0 1 3 0v7.5"/><path d="M11 11.5v-2a1.5 1.5 0 0 1 3 0v2.5"/><path d="M14 10.5a1.5 1.5 0 0 1 3 0v1.5"/><path d="M17 11.5a1.5 1.5 0 0 1 3 0v4.5a6 6 0 0 1 -6 6h-2h.208a6 6 0 0 1 -5.012 -2.7l-.196 -.3c-.312 -.479 -1.407 -2.388 -3.286 -5.728a1.5 1.5 0 0 1 .536 -2.022a1.867 1.867 0 0 1 2.28 .28l1.47 1.47"/><path d="M5 3l-1 -1"/><path d="M4 7h-1"/><path d="M14 3l1 -1"/><path d="M15 6h1"/>"#
);

/// `heart`
pub static HEART: Icon = outline!(
    "heart",
    r#"<path d="M19.5 12.572l-7.5 7.428l-7.5 -7.428a5 5 0 1 1 7.5 -6.566a5 5 0 1 1 7.5 6.572"/>"#
);

/// `help-circle`
pub static HELP_CIRCLE: Icon = outline!(
    "help-circle",
    r#"<path d="M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0"/><path d="M12 16v.01"/><path d="M12 13a2 2 0 0 0 .914 -3.782a1.98 1.98 0 0 0 -2.414 .483"/>"#
);

/// `history`
pub static HISTORY: Icon = outline!(
    "history",
    r#"<path d="M12 7v5l3 3"/><path d="M13 20.94a9 9 0 1 0 -4.087 -.49"/><path d="M4 21h5v-5"/>"#
);

/// `home`
pub static HOME: Icon = outline!(
    "home",
    r#"<path d="M5 12l-2 0l9 -9l9 9l-2 0"/><path d="M5 12v7a2 2 0 0 0 2 2h10a2 2 0 0 0 2 -2v-7"/><path d="M9 21v-6a2 2 0 0 1 2 -2h2a2 2 0 0 1 2 2v6"/>"#
);

/// `info-circle`
pub static INFO_CIRCLE: Icon = outline!(
    "info-circle",
    r#"<path d="M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0"/><path d="M12 9h.01"/><path d="M11 12h1v4h1"/>"#
);

/// `key`
pub static KEY: Icon = outline!(
    "key",
    r#"<path d="M16.555 3.843l3.602 3.602a2.877 2.877 0 0 1 0 4.069l-2.643 2.643a2.877 2.877 0 0 1 -4.069 0l-.301 -.301l-6.558 6.558a2 2 0 0 1 -1.239 .578l-.175 .008h-1.172a1 1 0 0 1 -.993 -.883l-.007 -.117v-1.172a2 2 0 0 1 .467 -1.284l.119 -.13l.414 -.414h2v-2h2v-2l2.144 -2.144l-.301 -.301a2.877 2.877 0 0 1 0 -4.069l2.643 -2.643a2.877 2.877 0 0 1 4.069 0"/><path d="M15 9h.01"/>"#
);

/// `keyboard`
pub static KEYBOARD: Icon = outline!(
    "keyboard",
    r#"<path d="M2 8a2 2 0 0 1 2 -2h16a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-16a2 2 0 0 1 -2 -2l0 -8"/><path d="M6 10l0 .01"/><path d="M10 10l0 .01"/><path d="M14 10l0 .01"/><path d="M18 10l0 .01"/><path d="M6 14l0 .01"/><path d="M18 14l0 .01"/><path d="M10 14l4 .01"/>"#
);

/// `layout-dashboard`
pub static LAYOUT_DASHBOARD: Icon = outline!(
    "layout-dashboard",
    r#"<path d="M5 4h4a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1v-6a1 1 0 0 1 1 -1"/><path d="M5 16h4a1 1 0 0 1 1 1v2a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1v-2a1 1 0 0 1 1 -1"/><path d="M15 12h4a1 1 0 0 1 1 1v6a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1v-6a1 1 0 0 1 1 -1"/><path d="M15 4h4a1 1 0 0 1 1 1v2a1 1 0 0 1 -1 1h-4a1 1 0 0 1 -1 -1v-2a1 1 0 0 1 1 -1"/>"#
);

/// `layout-sidebar`
pub static LAYOUT_SIDEBAR: Icon = outline!(
    "layout-sidebar",
    r#"<path d="M4 6a2 2 0 0 1 2 -2h12a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-12a2 2 0 0 1 -2 -2l0 -12"/><path d="M9 4l0 16"/>"#
);

/// `link`
pub static LINK: Icon = outline!(
    "link",
    r#"<path d="M9 15l6 -6"/><path d="M11 6l.463 -.536a5 5 0 0 1 7.071 7.072l-.534 .464"/><path d="M13 18l-.397 .534a5.068 5.068 0 0 1 -7.127 0a4.972 4.972 0 0 1 0 -7.071l.524 -.463"/>"#
);

/// `list`
pub static LIST: Icon = outline!(
    "list",
    r#"<path d="M9 6l11 0"/><path d="M9 12l11 0"/><path d="M9 18l11 0"/><path d="M5 6l0 .01"/><path d="M5 12l0 .01"/><path d="M5 18l0 .01"/>"#
);

/// `list-check`
pub static LIST_CHECK: Icon = outline!(
    "list-check",
    r#"<path d="M3.5 5.5l1.5 1.5l2.5 -2.5"/><path d="M3.5 11.5l1.5 1.5l2.5 -2.5"/><path d="M3.5 17.5l1.5 1.5l2.5 -2.5"/><path d="M11 6l9 0"/><path d="M11 12l9 0"/><path d="M11 18l9 0"/>"#
);

/// `lock`
pub static LOCK: Icon = outline!(
    "lock",
    r#"<path d="M5 13a2 2 0 0 1 2 -2h10a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2v-6"/><path d="M11 16a1 1 0 1 0 2 0a1 1 0 0 0 -2 0"/><path d="M8 11v-4a4 4 0 1 1 8 0v4"/>"#
);

/// `lock-open`
pub static LOCK_OPEN: Icon = outline!(
    "lock-open",
    r#"<path d="M5 13a2 2 0 0 1 2 -2h10a2 2 0 0 1 2 2v6a2 2 0 0 1 -2 2h-10a2 2 0 0 1 -2 -2l0 -6"/><path d="M11 16a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M8 11v-5a4 4 0 0 1 8 0"/>"#
);

/// `mail`
pub static MAIL: Icon = outline!(
    "mail",
    r#"<path d="M3 7a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v10a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-10"/><path d="M3 7l9 6l9 -6"/>"#
);

/// `map-pin`
pub static MAP_PIN: Icon = outline!(
    "map-pin",
    r#"<path d="M9 11a3 3 0 1 0 6 0a3 3 0 0 0 -6 0"/><path d="M17.657 16.657l-4.243 4.243a2 2 0 0 1 -2.827 0l-4.244 -4.243a8 8 0 1 1 11.314 0"/>"#
);

/// `menu-2`
pub static MENU_2: Icon = outline!(
    "menu-2",
    r#"<path d="M4 6l16 0"/><path d="M4 12l16 0"/><path d="M4 18l16 0"/>"#
);

/// `message`
pub static MESSAGE: Icon = outline!(
    "message",
    r#"<path d="M8 9h8"/><path d="M8 13h6"/><path d="M18 4a3 3 0 0 1 3 3v8a3 3 0 0 1 -3 3h-5l-5 3v-3h-2a3 3 0 0 1 -3 -3v-8a3 3 0 0 1 3 -3h12"/>"#
);

/// `messages`
pub static MESSAGES: Icon = outline!(
    "messages",
    r#"<path d="M21 14l-3 -3h-7a1 1 0 0 1 -1 -1v-6a1 1 0 0 1 1 -1h9a1 1 0 0 1 1 1v10"/><path d="M14 15v2a1 1 0 0 1 -1 1h-7l-3 3v-10a1 1 0 0 1 1 -1h2"/>"#
);

/// `microphone`
pub static MICROPHONE: Icon = outline!(
    "microphone",
    r#"<path d="M9 5a3 3 0 0 1 3 -3a3 3 0 0 1 3 3v5a3 3 0 0 1 -3 3a3 3 0 0 1 -3 -3l0 -5"/><path d="M5 10a7 7 0 0 0 14 0"/><path d="M8 21l8 0"/><path d="M12 17l0 4"/>"#
);

/// `minus`
pub static MINUS: Icon = outline!("minus", r#"<path d="M5 12l14 0"/>"#);

/// `moon`
pub static MOON: Icon = outline!(
    "moon",
    r#"<path d="M12 3c.132 0 .263 0 .393 0a7.5 7.5 0 0 0 7.92 12.446a9 9 0 1 1 -8.313 -12.454l0 .008"/>"#
);

/// `music`
pub static MUSIC: Icon = outline!(
    "music",
    r#"<path d="M3 17a3 3 0 1 0 6 0a3 3 0 0 0 -6 0"/><path d="M13 17a3 3 0 1 0 6 0a3 3 0 0 0 -6 0"/><path d="M9 17v-13h10v13"/><path d="M9 8h10"/>"#
);

/// `notebook`
pub static NOTEBOOK: Icon = outline!(
    "notebook",
    r#"<path d="M6 4h11a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-11a1 1 0 0 1 -1 -1v-14a1 1 0 0 1 1 -1m3 0v18"/><path d="M13 8l2 0"/><path d="M13 12l2 0"/>"#
);

/// `package`
pub static PACKAGE: Icon = outline!(
    "package",
    r#"<path d="M12 3l8 4.5l0 9l-8 4.5l-8 -4.5l0 -9l8 -4.5"/><path d="M12 12l8 -4.5"/><path d="M12 12l0 9"/><path d="M12 12l-8 -4.5"/><path d="M16 5.25l-8 4.5"/>"#
);

/// `palette`
pub static PALETTE: Icon = outline!(
    "palette",
    r#"<path d="M12 21a9 9 0 0 1 0 -18c4.97 0 9 3.582 9 8c0 1.06 -.474 2.078 -1.318 2.828c-.844 .75 -1.989 1.172 -3.182 1.172h-2.5a2 2 0 0 0 -1 3.75a1.3 1.3 0 0 1 -1 2.25"/><path d="M7.5 10.5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M11.5 7.5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M15.5 10.5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/>"#
);

/// `paperclip`
pub static PAPERCLIP: Icon = outline!(
    "paperclip",
    r#"<path d="M15 7l-6.5 6.5a1.5 1.5 0 0 0 3 3l6.5 -6.5a3 3 0 0 0 -6 -6l-6.5 6.5a4.5 4.5 0 0 0 9 9l6.5 -6.5"/>"#
);

/// `pencil`
pub static PENCIL: Icon = outline!(
    "pencil",
    r#"<path d="M4 20h4l10.5 -10.5a2.828 2.828 0 1 0 -4 -4l-10.5 10.5v4"/><path d="M13.5 6.5l4 4"/>"#
);

/// `phone`
pub static PHONE: Icon = outline!(
    "phone",
    r#"<path d="M5 4h4l2 5l-2.5 1.5a11 11 0 0 0 5 5l1.5 -2.5l5 2v4a2 2 0 0 1 -2 2a16 16 0 0 1 -15 -15a2 2 0 0 1 2 -2"/>"#
);

/// `photo`
pub static PHOTO: Icon = outline!(
    "photo",
    r#"<path d="M15 8h.01"/><path d="M3 6a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v12a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3v-12"/><path d="M3 16l5 -5c.928 -.893 2.072 -.893 3 0l5 5"/><path d="M14 14l1 -1c.928 -.893 2.072 -.893 3 0l3 3"/>"#
);

/// `player-pause`
pub static PLAYER_PAUSE: Icon = outline!(
    "player-pause",
    r#"<path d="M6 6a1 1 0 0 1 1 -1h2a1 1 0 0 1 1 1v12a1 1 0 0 1 -1 1h-2a1 1 0 0 1 -1 -1l0 -12"/><path d="M14 6a1 1 0 0 1 1 -1h2a1 1 0 0 1 1 1v12a1 1 0 0 1 -1 1h-2a1 1 0 0 1 -1 -1l0 -12"/>"#
);

/// `player-play`
pub static PLAYER_PLAY: Icon = outline!("player-play", r#"<path d="M7 4v16l13 -8l-13 -8"/>"#);

/// `plus`
pub static PLUS: Icon = outline!("plus", r#"<path d="M12 5l0 14"/><path d="M5 12l14 0"/>"#);

/// `receipt`
pub static RECEIPT: Icon = outline!(
    "receipt",
    r#"<path d="M5 21v-16a2 2 0 0 1 2 -2h10a2 2 0 0 1 2 2v16l-3 -2l-2 2l-2 -2l-2 2l-2 -2l-3 2m4 -14h6m-6 4h6m-2 4h2"/>"#
);

/// `refresh`
pub static REFRESH: Icon = outline!(
    "refresh",
    r#"<path d="M20 11a8.1 8.1 0 0 0 -15.5 -2m-.5 -4v4h4"/><path d="M4 13a8.1 8.1 0 0 0 15.5 2m.5 4v-4h-4"/>"#
);

/// `robot`
pub static ROBOT: Icon = outline!(
    "robot",
    r#"<path d="M6 6a2 2 0 0 1 2 -2h8a2 2 0 0 1 2 2v4a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2l0 -4"/><path d="M12 2v2"/><path d="M9 12v9"/><path d="M15 12v9"/><path d="M5 16l4 -2"/><path d="M15 14l4 2"/><path d="M9 18h6"/><path d="M10 8v.01"/><path d="M14 8v.01"/>"#
);

/// `rocket`
pub static ROCKET: Icon = outline!(
    "rocket",
    r#"<path d="M4 13a8 8 0 0 1 7 7a6 6 0 0 0 3 -5a9 9 0 0 0 6 -8a3 3 0 0 0 -3 -3a9 9 0 0 0 -8 6a6 6 0 0 0 -5 3"/><path d="M7 14a6 6 0 0 0 -3 6a6 6 0 0 0 6 -3"/><path d="M14 9a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/>"#
);

/// `rotate`
pub static ROTATE: Icon = outline!(
    "rotate",
    r#"<path d="M19.95 11a8 8 0 1 0 -.5 4m.5 5v-5h-5"/>"#
);

/// `ruler-2`
pub static RULER_2: Icon = outline!(
    "ruler-2",
    r#"<path d="M17 3l4 4l-14 14l-4 -4l14 -14"/><path d="M16 7l-1.5 -1.5"/><path d="M13 10l-1.5 -1.5"/><path d="M10 13l-1.5 -1.5"/><path d="M7 16l-1.5 -1.5"/>"#
);

/// `scale`
pub static SCALE: Icon = outline!(
    "scale",
    r#"<path d="M7 20l10 0"/><path d="M6 6l6 -1l6 1"/><path d="M12 3l0 17"/><path d="M9 12l-3 -6l-3 6a3 3 0 0 0 6 0"/><path d="M21 12l-3 -6l-3 6a3 3 0 0 0 6 0"/>"#
);

/// `search`
pub static SEARCH: Icon = outline!(
    "search",
    r#"<path d="M3 10a7 7 0 1 0 14 0a7 7 0 1 0 -14 0"/><path d="M21 21l-6 -6"/>"#
);

/// `send`
pub static SEND: Icon = outline!(
    "send",
    r#"<path d="M10 14l11 -11"/><path d="M21 3l-6.5 18a.55 .55 0 0 1 -1 0l-3.5 -7l-7 -3.5a.55 .55 0 0 1 0 -1l18 -6.5"/>"#
);

/// `server`
pub static SERVER: Icon = outline!(
    "server",
    r#"<path d="M3 7a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v2a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3v-2"/><path d="M3 15a3 3 0 0 1 3 -3h12a3 3 0 0 1 3 3v2a3 3 0 0 1 -3 3h-12a3 3 0 0 1 -3 -3l0 -2"/><path d="M7 8l0 .01"/><path d="M7 16l0 .01"/>"#
);

/// `settings`
pub static SETTINGS: Icon = outline!(
    "settings",
    r#"<path d="M10.325 4.317c.426 -1.756 2.924 -1.756 3.35 0a1.724 1.724 0 0 0 2.573 1.066c1.543 -.94 3.31 .826 2.37 2.37a1.724 1.724 0 0 0 1.065 2.572c1.756 .426 1.756 2.924 0 3.35a1.724 1.724 0 0 0 -1.066 2.573c.94 1.543 -.826 3.31 -2.37 2.37a1.724 1.724 0 0 0 -2.572 1.065c-.426 1.756 -2.924 1.756 -3.35 0a1.724 1.724 0 0 0 -2.573 -1.066c-1.543 .94 -3.31 -.826 -2.37 -2.37a1.724 1.724 0 0 0 -1.065 -2.572c-1.756 -.426 -1.756 -2.924 0 -3.35a1.724 1.724 0 0 0 1.066 -2.573c-.94 -1.543 .826 -3.31 2.37 -2.37c1 .608 2.296 .07 2.572 -1.065"/><path d="M9 12a3 3 0 1 0 6 0a3 3 0 0 0 -6 0"/>"#
);

/// `shield`
pub static SHIELD: Icon = outline!(
    "shield",
    r#"<path d="M12 3a12 12 0 0 0 8.5 3a12 12 0 0 1 -8.5 15a12 12 0 0 1 -8.5 -15a12 12 0 0 0 8.5 -3"/>"#
);

/// `shield-check`
pub static SHIELD_CHECK: Icon = outline!(
    "shield-check",
    r#"<path d="M11.46 20.846a12 12 0 0 1 -7.96 -14.846a12 12 0 0 0 8.5 -3a12 12 0 0 0 8.5 3a12 12 0 0 1 -.09 7.06"/><path d="M15 19l2 2l4 -4"/>"#
);

/// `shopping-cart`
pub static SHOPPING_CART: Icon = outline!(
    "shopping-cart",
    r#"<path d="M4 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M15 19a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M17 17h-11v-14h-2"/><path d="M6 5l14 1l-1 7h-13"/>"#
);

/// `sparkles`
pub static SPARKLES: Icon = outline!(
    "sparkles",
    r#"<path d="M16 18a2 2 0 0 1 2 2a2 2 0 0 1 2 -2a2 2 0 0 1 -2 -2a2 2 0 0 1 -2 2m0 -12a2 2 0 0 1 2 2a2 2 0 0 1 2 -2a2 2 0 0 1 -2 -2a2 2 0 0 1 -2 2m-7 12a6 6 0 0 1 6 -6a6 6 0 0 1 -6 -6a6 6 0 0 1 -6 6a6 6 0 0 1 6 6"/>"#
);

/// `stack-2`
pub static STACK_2: Icon = outline!(
    "stack-2",
    r#"<path d="M12 4l-8 4l8 4l8 -4l-8 -4"/><path d="M4 12l8 4l8 -4"/><path d="M4 16l8 4l8 -4"/>"#
);

/// `star`
pub static STAR: Icon = outline!(
    "star",
    r#"<path d="M12 17.75l-6.172 3.245l1.179 -6.873l-5 -4.867l6.9 -1l3.086 -6.253l3.086 6.253l6.9 1l-5 4.867l1.179 6.873l-6.158 -3.245"/>"#
);

/// `sun`
pub static SUN: Icon = outline!(
    "sun",
    r#"<path d="M8 12a4 4 0 1 0 8 0a4 4 0 1 0 -8 0"/><path d="M3 12h1m8 -9v1m8 8h1m-9 8v1m-6.4 -15.4l.7 .7m12.1 -.7l-.7 .7m0 11.4l.7 .7m-12.1 -.7l-.7 .7"/>"#
);

/// `svg`
pub static SVG: Icon = outline!(
    "svg",
    r#"<path d="M21 8h-2a2 2 0 0 0 -2 2v4a2 2 0 0 0 2 2h2v-4h-1"/><path d="M7 8h-3a1 1 0 0 0 -1 1v2a1 1 0 0 0 1 1h2a1 1 0 0 1 1 1v2a1 1 0 0 1 -1 1h-3"/><path d="M10 8l1.5 8h1l1.5 -8"/>"#
);

/// `table`
pub static TABLE: Icon = outline!(
    "table",
    r#"<path d="M3 5a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v14a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2v-14"/><path d="M3 10h18"/><path d="M10 3v18"/>"#
);

/// `tag`
pub static TAG: Icon = outline!(
    "tag",
    r#"<path d="M6.5 7.5a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M3 6v5.172a2 2 0 0 0 .586 1.414l7.71 7.71a2.41 2.41 0 0 0 3.408 0l5.592 -5.592a2.41 2.41 0 0 0 0 -3.408l-7.71 -7.71a2 2 0 0 0 -1.414 -.586h-5.172a3 3 0 0 0 -3 3"/>"#
);

/// `target`
pub static TARGET: Icon = outline!(
    "target",
    r#"<path d="M11 12a1 1 0 1 0 2 0a1 1 0 1 0 -2 0"/><path d="M7 12a5 5 0 1 0 10 0a5 5 0 1 0 -10 0"/><path d="M3 12a9 9 0 1 0 18 0a9 9 0 1 0 -18 0"/>"#
);

/// `terminal-2`
pub static TERMINAL_2: Icon = outline!(
    "terminal-2",
    r#"<path d="M8 9l3 3l-3 3"/><path d="M13 15l3 0"/><path d="M3 6a2 2 0 0 1 2 -2h14a2 2 0 0 1 2 2v12a2 2 0 0 1 -2 2h-14a2 2 0 0 1 -2 -2l0 -12"/>"#
);

/// `test-pipe`
pub static TEST_PIPE: Icon = outline!(
    "test-pipe",
    r#"<path d="M20 8.04l-12.122 12.124a2.857 2.857 0 1 1 -4.041 -4.04l12.122 -12.124"/><path d="M7 13h8"/><path d="M19 15l1.5 1.6a2 2 0 1 1 -3 0l1.5 -1.6"/><path d="M15 3l6 6"/>"#
);

/// `toggle-left`
pub static TOGGLE_LEFT: Icon = outline!(
    "toggle-left",
    r#"<path d="M6 12a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M2 12a6 6 0 0 1 6 -6h8a6 6 0 0 1 6 6a6 6 0 0 1 -6 6h-8a6 6 0 0 1 -6 -6"/>"#
);

/// `trash`
pub static TRASH: Icon = outline!(
    "trash",
    r#"<path d="M4 7l16 0"/><path d="M10 11l0 6"/><path d="M14 11l0 6"/><path d="M5 7l1 12a2 2 0 0 0 2 2h8a2 2 0 0 0 2 -2l1 -12"/><path d="M9 7v-3a1 1 0 0 1 1 -1h4a1 1 0 0 1 1 1v3"/>"#
);

/// `trending-down`
pub static TRENDING_DOWN: Icon = outline!(
    "trending-down",
    r#"<path d="M3 7l6 6l4 -4l8 8"/><path d="M21 10l0 7l-7 0"/>"#
);

/// `trending-up`
pub static TRENDING_UP: Icon = outline!(
    "trending-up",
    r#"<path d="M3 17l6 -6l4 4l8 -8"/><path d="M14 7l7 0l0 7"/>"#
);

/// `truck`
pub static TRUCK: Icon = outline!(
    "truck",
    r#"<path d="M5 17a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M15 17a2 2 0 1 0 4 0a2 2 0 1 0 -4 0"/><path d="M5 17h-2v-11a1 1 0 0 1 1 -1h9v12m-4 0h6m4 0h2v-6h-8m0 -5h5l3 5"/>"#
);

/// `typography`
pub static TYPOGRAPHY: Icon = outline!(
    "typography",
    r#"<path d="M4 20l3 0"/><path d="M14 20l7 0"/><path d="M6.9 15l6.9 0"/><path d="M10.2 6.3l5.8 13.7"/><path d="M5 20l6 -16l2 0l7 16"/>"#
);

/// `upload`
pub static UPLOAD: Icon = outline!(
    "upload",
    r#"<path d="M4 17v2a2 2 0 0 0 2 2h12a2 2 0 0 0 2 -2v-2"/><path d="M7 9l5 -5l5 5"/><path d="M12 4l0 12"/>"#
);

/// `user`
pub static USER: Icon = outline!(
    "user",
    r#"<path d="M8 7a4 4 0 1 0 8 0a4 4 0 0 0 -8 0"/><path d="M6 21v-2a4 4 0 0 1 4 -4h4a4 4 0 0 1 4 4v2"/>"#
);

/// `users`
pub static USERS: Icon = outline!(
    "users",
    r#"<path d="M5 7a4 4 0 1 0 8 0a4 4 0 1 0 -8 0"/><path d="M3 21v-2a4 4 0 0 1 4 -4h4a4 4 0 0 1 4 4v2"/><path d="M16 3.13a4 4 0 0 1 0 7.75"/><path d="M21 21v-2a4 4 0 0 0 -3 -3.85"/>"#
);

/// `video`
pub static VIDEO: Icon = outline!(
    "video",
    r#"<path d="M15 10l4.553 -2.276a1 1 0 0 1 1.447 .894v6.764a1 1 0 0 1 -1.447 .894l-4.553 -2.276v-4"/><path d="M3 8a2 2 0 0 1 2 -2h8a2 2 0 0 1 2 2v8a2 2 0 0 1 -2 2h-8a2 2 0 0 1 -2 -2l0 -8"/>"#
);

/// `volume`
pub static VOLUME: Icon = outline!(
    "volume",
    r#"<path d="M15 8a5 5 0 0 1 0 8"/><path d="M17.7 5a9 9 0 0 1 0 14"/><path d="M6 15h-2a1 1 0 0 1 -1 -1v-4a1 1 0 0 1 1 -1h2l3.5 -4.5a.8 .8 0 0 1 1.5 .5v14a.8 .8 0 0 1 -1.5 .5l-3.5 -4.5"/>"#
);

/// `volume-off`
pub static VOLUME_OFF: Icon = outline!(
    "volume-off",
    r#"<path d="M15 8a5 5 0 0 1 1.912 4.934m-1.377 2.602a5 5 0 0 1 -.535 .464"/><path d="M17.7 5a9 9 0 0 1 2.362 11.086m-1.676 2.299a9 9 0 0 1 -.686 .615"/><path d="M9.069 5.054l.431 -.554a.8 .8 0 0 1 1.5 .5v2m0 4v8a.8 .8 0 0 1 -1.5 .5l-3.5 -4.5h-2a1 1 0 0 1 -1 -1v-4a1 1 0 0 1 1 -1h2l1.294 -1.664"/><path d="M3 3l18 18"/>"#
);

/// `wallet`
pub static WALLET: Icon = outline!(
    "wallet",
    r#"<path d="M17 8v-3a1 1 0 0 0 -1 -1h-10a2 2 0 0 0 0 4h12a1 1 0 0 1 1 1v3m0 4v3a1 1 0 0 1 -1 1h-12a2 2 0 0 1 -2 -2v-12"/><path d="M20 12v4h-4a2 2 0 0 1 0 -4h4"/>"#
);

/// `world`
pub static WORLD: Icon = outline!(
    "world",
    r#"<path d="M3 12a9 9 0 1 0 18 0a9 9 0 0 0 -18 0"/><path d="M3.6 9h16.8"/><path d="M3.6 15h16.8"/><path d="M11.5 3a17 17 0 0 0 0 18"/><path d="M12.5 3a17 17 0 0 1 0 18"/>"#
);

/// `x`
pub static X: Icon = outline!("x", r#"<path d="M18 6l-12 12"/><path d="M6 6l12 12"/>"#);

/// `zoom-in`
pub static ZOOM_IN: Icon = outline!(
    "zoom-in",
    r#"<path d="M3 10a7 7 0 1 0 14 0a7 7 0 1 0 -14 0"/><path d="M7 10l6 0"/><path d="M10 7l0 6"/><path d="M21 21l-6 -6"/>"#
);

/// `zoom-out`
pub static ZOOM_OUT: Icon = outline!(
    "zoom-out",
    r#"<path d="M3 10a7 7 0 1 0 14 0a7 7 0 1 0 -14 0"/><path d="M7 10l6 0"/><path d="M21 21l-6 -6"/>"#
);

/// `caret-down-filled`
pub static CARET_DOWN_FILLED: Icon = filled!(
    "caret-down-filled",
    r#"<path d="M18 9c.852 0 1.297 .986 .783 1.623l-.076 .084l-6 6a1 1 0 0 1 -1.32 .083l-.094 -.083l-6 -6l-.083 -.094l-.054 -.077l-.054 -.096l-.017 -.036l-.027 -.067l-.032 -.108l-.01 -.053l-.01 -.06l-.004 -.057v-.118l.005 -.058l.009 -.06l.01 -.052l.032 -.108l.027 -.067l.07 -.132l.065 -.09l.073 -.081l.094 -.083l.077 -.054l.096 -.054l.036 -.017l.067 -.027l.108 -.032l.053 -.01l.06 -.01l.057 -.004l12.059 -.002z"/>"#
);

/// `caret-right-filled`
pub static CARET_RIGHT_FILLED: Icon = filled!(
    "caret-right-filled",
    r#"<path d="M9 6c0 -.852 .986 -1.297 1.623 -.783l.084 .076l6 6a1 1 0 0 1 .083 1.32l-.083 .094l-6 6l-.094 .083l-.077 .054l-.096 .054l-.036 .017l-.067 .027l-.108 .032l-.053 .01l-.06 .01l-.057 .004l-.059 .002l-.059 -.002l-.058 -.005l-.06 -.009l-.052 -.01l-.108 -.032l-.067 -.027l-.132 -.07l-.09 -.065l-.081 -.073l-.083 -.094l-.054 -.077l-.054 -.096l-.017 -.036l-.027 -.067l-.032 -.108l-.01 -.053l-.01 -.06l-.004 -.057l-.002 -12.059z"/>"#
);
