//! The projectious.work brand as a theme for the Rust UI toolkit [Rune](rune).
//!
//! Rune Kit components read their colours, radii and sizes from a [`Kit`](rune_kit::Kit).
//! [`ThemeOptions`] supplies one with the values of one pinned brand release, [`BRAND_RELEASE`], for
//! the appearances Light, Navy Dark and Deep Dark:
//!
//! ```
//! use rune::{Cx, El, col, text};
//! use rune_kit::{KitCx, KitTheme};
//! use rune_theme_projectious::{AppearanceChoice, ThemeOptions};
//!
//! struct State {
//!     theme: KitTheme,
//! }
//!
//! fn new_state(choice: AppearanceChoice) -> State {
//!     State { theme: ThemeOptions::new().with_appearance(choice).kit_theme() }
//! }
//!
//! fn view(state: &State, cx: &mut Cx<State>) -> El {
//!     cx.with_kit(&state.theme, |cx| {
//!         let kit = cx.kit();
//!         col().fill(kit.c.page).child(text("Hello").color(kit.c.text_base))
//!     })
//! }
//! ```
//!
//! Keep the [`KitTheme`](rune_kit::KitTheme) in the application's state. When the user chooses
//! another appearance, replace it and pass [`AppearanceChoice::color_scheme`] to the window. The next
//! frame is built with the new values, and Rune keeps the scroll position and focus of elements with
//! a key. Rune fades from the old colours to the new ones, unless the change calls
//! [`Tx::instant`](rune::Tx::instant).
//!
//! For the brand's fonts, call [`register_fonts`] at the start, which reports the fonts that are missing,
//! and give [`FAMILIES`] to the application's `AppSpec`.
//!
//! [`icons`] has a selection of the brand's icons, which the controls of Rune Kit show too.
//!
//! [`values`] has the brand's values that no `Kit` field holds, for libraries with components of their own.
//!
//! Code and terminal panels are dark in every appearance: apply [`ThemeOptions::panel_theme`] around
//! them and give them the colours of [`syntax_theme`] or, with the Cargo feature `terminal`,
//! `ansi_palette`.
//!
//! `docs/token-coverage.toml` in the repository lists for each `Kit` field whether its value comes from
//! the brand, and every known deviation. `docs/component-ledger.toml` lists the components.
//!
//! What stays the same from version 1.0.0 on is on the page "Stability" of the documentation,
//! `docs-site/content/docs/stability.md` in the repository.

mod appearance;
mod brand;
mod code;
mod fonts;
pub mod icons;
mod mapping;
mod preferences;
mod theme;
pub mod values;

pub use appearance::{Appearance, AppearanceChoice};
pub use brand::BRAND_RELEASE;
#[cfg(feature = "terminal")]
pub use code::ansi_palette;
pub use code::{Panel, PanelTone, syntax_theme};
pub use fonts::{FAMILIES, FONTS, UnregisteredFonts, register_fonts};
pub use preferences::{Preferences, TextSize};
pub use theme::{ThemeOptions, WindowTheme};

/// The release of Tabler Icons that [`icons`] comes from.
pub const TABLER_RELEASE: &str = icons::RELEASE;
