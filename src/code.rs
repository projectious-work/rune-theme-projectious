//! Colours of code and terminal panels. They stay dark in every appearance, as the brand asks, unless
//! the application chooses the light variant.

use rune::Color;
#[cfg(feature = "terminal")]
use rune_kit::AnsiPalette;
use rune_kit::syntax::{Syntax, SyntaxTheme};

use crate::brand::{self, Shades, Tones};

/// The opacity of terminal text that a program marks as dim.
#[cfg(feature = "terminal")]
const DIM: f32 = 0.7;

/// What a panel shows. Code and terminal output have surfaces of their own.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum Panel {
    /// Source text, differences between files, and code blocks.
    Code,
    /// The output of programs.
    Terminal,
}

/// Whether a code or terminal panel is dark or light. It does not follow the appearance.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum PanelTone {
    /// Dark in every appearance: the brand's default.
    #[default]
    Dark,
    /// The brand's light companion, for a panel that has to be light, for example in print.
    Light,
}

impl PanelTone {
    fn pick(self, tones: Tones) -> u32 {
        match self {
            Self::Dark => tones.dark,
            Self::Light => tones.light,
        }
    }

    fn colour(self, tones: Tones) -> Color {
        Color::srgb(self.pick(tones))
    }

    /// The colour of a status, which the brand gives for light and dark surfaces.
    fn status(self, shades: Shades) -> Color {
        Color::srgb(match self {
            Self::Dark => shades.deep,
            Self::Light => shades.light,
        })
    }
}

/// The surface of a panel and the colour of its plain text.
pub(crate) fn surface_and_text(panel: Panel, tone: PanelTone) -> [Color; 2] {
    match panel {
        Panel::Code => [brand::CODE_SURFACE, brand::CODE_PLAIN],
        Panel::Terminal => [brand::TERMINAL_SURFACE, brand::TERMINAL_TEXT],
    }
    .map(|tones| tone.colour(tones))
}

/// The brand's colours of source text, for `syntax_theme` of Rune's code view, code editor,
/// difference view and Markdown style.
///
/// They are made for the surface of [`Panel::Code`] in the same tone; see
/// [`ThemeOptions::panel_theme`](crate::ThemeOptions::panel_theme).
///
/// Code blocks in Markdown have no `Kit` of their own, so their style takes the surface too:
///
/// ```
/// use rune_kit::{Kit, KitEnv, markdown::MarkdownStyle};
/// use rune_theme_projectious::{Panel, PanelTone, ThemeOptions, syntax_theme};
///
/// fn style(kit: &Kit, env: &KitEnv) -> MarkdownStyle {
///     let code = ThemeOptions::new().panel_kit(Panel::Code, PanelTone::Dark, env).c;
///     MarkdownStyle::from_kit(kit)
///         .code_block(code.layer_01, code.border_muted)
///         .code_block_text(code.text_base)
///         .syntax_theme(syntax_theme(PanelTone::Dark))
/// }
/// ```
pub fn syntax_theme(tone: PanelTone) -> SyntaxTheme {
    let colour = |tones| tone.colour(tones);
    let plain = colour(brand::CODE_PLAIN);
    let keyword = colour(brand::CODE_KEYWORD);
    let string = colour(brand::CODE_STRING);
    let function = colour(brand::CODE_FUNCTION);
    let operator = colour(brand::CODE_OPERATOR);
    [
        (Syntax::Keyword, keyword),
        (Syntax::Attribute, keyword),
        (Syntax::Heading, keyword),
        (Syntax::String, string),
        (Syntax::Regex, string),
        (Syntax::Number, colour(brand::CODE_NUMBER)),
        (Syntax::Comment, colour(brand::CODE_COMMENT)),
        (Syntax::Type, colour(brand::CODE_TYPE)),
        (Syntax::Function, function),
        (Syntax::Link, function),
        (Syntax::Punctuation, operator),
        (Syntax::Operator, operator),
        (Syntax::Property, plain),
        (Syntax::Parameter, plain),
        (Syntax::Variable, plain),
        (Syntax::Inserted, tone.status(brand::SUCCESS_ON_TINT)),
        (Syntax::Deleted, tone.status(brand::DANGER_ON_TINT)),
    ]
    .into_iter()
    .fold(
        SyntaxTheme::neutral(tone == PanelTone::Dark),
        |theme, (kind, colour)| theme.with(kind, colour),
    )
}

/// The brand's 16 terminal colours with its text and surface, for `palette` of Rune's log views.
///
/// Needs the Cargo feature `terminal`. Apply
/// [`ThemeOptions::panel_theme`](crate::ThemeOptions::panel_theme) for [`Panel::Terminal`] around
/// the view, so that its scroll bar and selection fit too.
#[cfg(feature = "terminal")]
pub fn ansi_palette(tone: PanelTone) -> AnsiPalette {
    let [surface, text] = surface_and_text(Panel::Terminal, tone);
    AnsiPalette::neutral(tone == PanelTone::Dark)
        .with_colors(brand::TERMINAL_COLOURS.map(|tones| tone.colour(tones)))
        .with_default_fg(text)
        .with_default_bg(surface)
        // Rune's own opacity leaves dim text on the light panel below 4.5:1.
        .with_dim_alpha(DIM)
}
