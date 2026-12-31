//! In a browser, Rune loads the drawing of Mermaid diagrams and the colours of source code as files of their own,
//! after the first frame, and lays out each diagram in the background. The view has to be built again after every
//! such step; until then a diagram stays on the page as its source text. A native build contains both parts, so
//! nothing here ever changes there.

use std::sync::Arc;

use rune_kit::{mermaid, syntax};

/// The results that the view already shows.
#[derive(Default)]
pub struct LateParts {
    shown: (u64, u64),
}

impl LateParts {
    /// Lets Rune wake the window when a part has loaded or a diagram is ready.
    pub fn connect(waker: &Arc<dyn Fn() + Send + Sync>) {
        let wake = Arc::clone(waker);
        mermaid::set_web_waker(move || wake());
        let wake = Arc::clone(waker);
        syntax::set_web_waker(move || wake());
        #[cfg(target_arch = "wasm32")]
        drawings::install();
    }

    /// Whether something arrived since the last call, so that the view must be built again.
    pub fn changed(&mut self) -> bool {
        let ready = (mermaid::web_ready_generation(), syntax::web_ready_generation());
        std::mem::replace(&mut self.shown, ready) != ready
    }
}

/// Finished diagrams, kept here because Rune `6e57ad7` keeps only 24. The page "Diagrams" has more: they would push
/// each other out, and each one that is laid out again wakes the window, without end.
#[cfg(target_arch = "wasm32")]
mod drawings {
    use std::cell::RefCell;

    use rune::{Color, El, el};
    use rune_kit::MarkdownStyle;
    use rune_kit::markdown::install_diagram_renderer;
    use rune_kit::mermaid::{self, DiagramStyle, FenceState, Hover, MermaidError};

    /// Enough for the page "Diagrams" with all looks side by side.
    const KEPT: usize = 256;

    struct Drawing {
        source: String,
        look: Look,
        /// `None` if Rune cannot draw it, so that its source text stays.
        el: Option<El>,
    }

    /// Everything besides the source that changes a drawing.
    #[derive(PartialEq)]
    struct Look {
        style: DiagramStyle,
        hover: (Hover, Color),
        fonts: u64,
    }

    thread_local! {
        /// The one used last is at the end.
        static DRAWINGS: RefCell<Vec<Drawing>> = const { RefCell::new(Vec::new()) };
    }

    pub fn install() {
        install_diagram_renderer(|source, fence| {
            if fence.streaming {
                growing(source, fence.style, FenceState::new(true, fence.open))
            } else {
                finished(source, fence.style)
            }
        });
    }

    /// A diagram that still arrives. Like Rune, an empty place until its first lines draw something.
    fn growing(source: &str, style: &MarkdownStyle, state: FenceState) -> Option<El> {
        mermaid::diagram(source, style, state, None).or_else(|| (state.open && mermaid::may_draw(source)).then(el))
    }

    fn finished(source: &str, style: &MarkdownStyle) -> Option<El> {
        let look = Look {
            style: mermaid::diagram_style(style),
            hover: mermaid::diagram_hover(style),
            fonts: rune::text::font_epoch(),
        };
        let kept = DRAWINGS.with_borrow_mut(|all| {
            let at = all.iter().position(|kept| kept.source == source && kept.look == look)?;
            let kept = all.remove(at);
            let el = kept.el.clone();
            all.push(kept);
            Some(el)
        });
        if let Some(el) = kept {
            return el;
        }
        let el = match mermaid::try_render(source, style) {
            Ok(el) => Some(el),
            // Not ready, or stopped by a time limit or a full queue: Rune may still draw it later.
            Err(
                MermaidError::ModuleUnavailable
                | MermaidError::InternalError
                | MermaidError::LayoutLimitExceeded { .. },
            ) => return None,
            Err(_) => None,
        };
        DRAWINGS.with_borrow_mut(|all| {
            if all.len() == KEPT {
                all.remove(0);
            }
            all.push(Drawing { source: source.to_owned(), look, el: el.clone() });
        });
        el
    }
}
