//! Large surfaces, pictures, diagrams and source text.

use rune::el;
use rune_kit::code_editor::{CodeEditor, CodeView};
use rune_kit::diff::{DiffState, DiffView, FileDiff};
use rune_kit::image_zoom::{ImageZoom, Preview, Stage, StageZoom};
use rune_kit::media_viewer::{
    AnnotationId, AnnotationKind, AnnotationStroke, AspectRatio, MediaViewer, MediaViewerState, NormPoint, ViewerMode,
};
use rune_kit::node_graph::{GraphEdge, GraphNode, NodeGraph, NodeGraphState, PortEndpoint, PortSpec, PortTone};
use rune_kit::timeline::{ClipTone, Timeline, TimelineClip, TimelineMarker, TimelineState, TimelineTrack};
use rune_kit::zoom_pan::{Canvas, ZoomPan};
use rune_kit::{AnsiLog, AnsiLogView, BarChart, LineChart, LogView, Markdown};

use super::*;

/// What these parts remember.
pub struct Media {
    graph: NodeGraphState,
    timeline: TimelineState,
    one: MediaViewerState,
    two: MediaViewerState,
    wipe: MediaViewerState,
    stage: StageZoom,
    zoom: ImageZoom,
    pan: ZoomPan,
    code: TextEdit,
    no_code: TextEdit,
    log: AnsiLog,
    no_log: AnsiLog,
    diff: DiffState,
    no_diff: DiffState,
    /// Formulas are drawn beside the window's own work; this says when one is ready.
    pub math: rune_kit::math::Client,
}

const SOURCE: &str = "/// Greets someone.\nfn greet(name: &str) -> String {\n    let times = 2;\n    format!(\"hello, {name}\").repeat(times)\n}";

impl Default for Media {
    fn default() -> Self {
        let mut graph = NodeGraphState::new();
        graph.add_node(
            GraphNode::new("read", "Read", [-215.0, -60.0])
                .subtitle("From a file")
                .port(PortSpec::output("out", "Text")),
        );
        graph.add_node(
            GraphNode::new("check", "Check", [30.0, -75.0])
                .tone(PortTone::Accent)
                .port(PortSpec::input("in", "Text"))
                .port(PortSpec::output("good", "Good").tone(PortTone::Success))
                .port(PortSpec::output("bad", "Bad").tone(PortTone::Danger)),
        );
        graph.add_edge(
            GraphEdge::new("first", PortEndpoint::new("read", "out"), PortEndpoint::new("check", "in")).label("Lines"),
        );
        graph.select_node(&"check".into(), false);
        let mut timeline = TimelineState::new();
        timeline.add_track(TimelineTrack::new("picture", "Picture"));
        timeline.add_track(TimelineTrack::new("sound", "Sound").muted(true));
        timeline.add_track(TimelineTrack::new("music", "Music").locked(true));
        timeline.add_clip(TimelineClip::new("intro", "picture", 0, 40).label("Intro").tone(ClipTone::Accent));
        timeline.add_clip(TimelineClip::new("talk", "picture", 44, 60).label("Talk"));
        timeline.add_clip(TimelineClip::new("voice", "sound", 10, 80).label("Voice").tone(ClipTone::Info));
        timeline.add_clip(TimelineClip::new("song", "music", 0, 110).label("Song").tone(ClipTone::Success));
        timeline.add_marker(TimelineMarker::new("cut", 42).label("Cut").tone(ClipTone::Warning));
        timeline.select_clip(&"talk".into(), false);
        timeline.set_playhead(30);
        let viewer = |mode| {
            let mut state = MediaViewerState::new().with_aspect(AspectRatio::new(16.0, 9.0)).with_mode(mode);
            state.add_annotation(AnnotationStroke::new(
                AnnotationId(1),
                0,
                AnnotationKind::Ellipse { center: NormPoint::new(0.65, 0.5), radius: [0.12, 0.2] },
                rune::Color::WHITE,
                0.01,
            ));
            state
        };
        let mut log = AnsiLog::new();
        log.push("\x1b[1m$ cargo test\x1b[0m\n\x1b[32mPASS\x1b[0m contrast\n\x1b[33mWARN\x1b[0m one value is missing\n\x1b[31mFAIL\x1b[0m layout\n\x1b[36minfo\x1b[0m 41 tests in \x1b[35m3 files\x1b[0m\n");
        log.finish();
        let old = "[package]\nname = \"theme\"\nversion = \"0.1.0\"\nlicense = \"MIT\"\n";
        let new = "[package]\nname = \"theme\"\nversion = \"0.2.0\"\nlicense = \"MIT\"\npublish = false\n";
        Media {
            graph,
            timeline,
            one: viewer(ViewerMode::Single),
            two: viewer(ViewerMode::TwoUp),
            wipe: viewer(ViewerMode::SplitWipe),
            stage: StageZoom::new(),
            zoom: ImageZoom::new(),
            pan: ZoomPan::default(),
            code: TextEdit::new(SOURCE),
            no_code: TextEdit::new(""),
            log,
            no_log: AnsiLog::new(),
            diff: DiffState::new(vec![FileDiff::from_texts("Cargo.toml", old, new)]),
            no_diff: DiffState::new(Vec::new()),
            math: Default::default(),
        }
    }
}

/// A picture that needs no file: stripes in the colours of the look.
fn picture(k: &Kit, warm: bool) -> El {
    let colours = if warm {
        [k.c.bg_accent, k.c.warning.icon, k.c.layer_03]
    } else {
        [k.c.info.icon, k.c.success.icon, k.c.layer_03]
    };
    row().w_full().h_full().children(colours.map(|colour| el().grow(1.0).h_full().fill(colour)))
}

pub(in crate::stories) fn node_graph(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let graph = |key: &str, read_only| {
        let graph = NodeGraph::new(|s: &mut G| &mut s.states.media.graph)
            .key(key)
            .label("Steps")
            .read_only(read_only)
            .show_edge_labels(true)
            .build(&s.states.media.graph, [480.0, 220.0], k);
        frame(k, 480.0, 220.0, graph)
    };
    Sheet::new(k)
        .state("Second node selected", graph("graph", false))
        .state("Read-only", graph("graph-fixed", true))
        .done()
}

pub(in crate::stories) fn timeline(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let part = |key: &str, read_only| {
        Timeline::new(|s: &mut G| &mut s.states.media.timeline).key(key).label("Film").read_only(read_only).build(
            &s.states.media.timeline,
            [620.0, 220.0],
            k,
        )
    };
    Sheet::new(k)
        .state("One clip selected, one track muted, one locked", part("film", false))
        .state("Read-only", part("film-fixed", true))
        .done()
}

pub(in crate::stories) fn media_viewer(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let media = &s.states.media;
    let size = [360.0, 220.0];
    let one = MediaViewer::new(|s: &mut G| &mut s.states.media.one, picture(k, true)).key("one").label("Picture");
    let two = MediaViewer::new(|s: &mut G| &mut s.states.media.two, picture(k, true))
        .secondary(picture(k, false))
        .key("two")
        .label("Two pictures");
    let wipe = MediaViewer::new(|s: &mut G| &mut s.states.media.wipe, picture(k, true))
        .secondary(picture(k, false))
        .key("wipe")
        .label("One picture over the other");
    Sheet::new(k)
        .states([
            ("One, with a mark", one.build(&media.one, size, k)),
            ("Two beside each other", two.build(&media.two, size, k)),
            ("Two with a divider", wipe.build(&media.wipe, size, k)),
        ])
        .done()
}

pub(in crate::stories) fn image_zoom(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let media = &s.states.media;
    let stage = Stage::new(|s: &mut G| &mut s.states.media.stage, [640.0, 400.0], picture(k, true));
    let preview = Preview::new(|s: &mut G| &mut s.states.media.zoom, [640.0, 400.0], picture(k, false))
        .label("Picture")
        .on_close(|_: &mut G, _| {});
    Sheet::new(k)
        .state("In the page", frame(k, 320.0, 220.0, stage.build(&media.stage, k, [320.0, 220.0])))
        .state("As a preview", inside(vec![preview.build(&media.zoom, k, [420.0, 300.0], true)], 300.0).w(420.0))
        .done()
}

pub(in crate::stories) fn canvas(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let canvas = Canvas::new(|s: &mut G| &mut s.states.media.pan, [600.0, 400.0], picture(k, true))
        .key("states-canvas")
        .label("Drawing")
        .build(&s.states.media.pan, [360.0, 220.0]);
    Sheet::new(k).state("Fitted", frame(k, 360.0, 220.0, canvas)).done()
}

pub(in crate::stories) fn chart(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let bars = |key: &str| {
        BarChart::new(key)
            .label("Files")
            .bar("Rust", 412.0)
            .bar("TypeScript", 180.0)
            .bar("Markdown", 64.0)
            .height(160.0)
    };
    let lines = |key: &str| {
        LineChart::new(key)
            .label("Load")
            .labels(["Mon", "Tue", "Wed", "Thu", "Fri"])
            .series("CPU", [12.0, 30.0, 22.0, 41.0, 35.0])
            .series("Memory", [40.0, 42.0, 45.0, 44.0, 50.0])
            .height(160.0)
    };
    let charts = crate::looks::chart(k);
    Sheet::new(k)
        .part("Bars")
        .wide("Upright", 300.0, bars("bars").build(&charts))
        .wide("Sideways", 300.0, bars("bars-across").horizontal().build(&charts))
        .wide("Hover", 300.0, bars("bars-hover").hovered(Some(1)).build(&charts))
        .part("Lines")
        .wide("Default", 300.0, lines("lines").build(&charts))
        .wide("Hover", 300.0, lines("lines-hover").hovered(Some(2)).build(&charts))
        .done()
}

fn document(k: &Kit, source: &str) -> El {
    Markdown::new(source).build(k)
}

pub(in crate::stories) fn markdown(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    const HEADINGS: &str = "# Heading 1\n\n## Heading 2\n\n### Heading 3\n\n#### Heading 4";
    const RUNNING: &str = "Text with **bold**, *italic*, ~~struck~~, `code` and a [link](https://projectious.work).\n\n> A quote.\n\n---\n\nAfter the line.";
    const LISTS: &str = "- One\n- Two\n  - Below two\n\n1. First\n2. Second\n\n- [x] Done\n- [ ] Open";
    const TABLE: &str = "| Name | Size |\n|---|---:|\n| fonts | 12 |\n| icons | 4 |";
    const CODE: &str = "```rust\nlet answer = 42;\n```";
    const DIFF: &str = "```diff\n-version = 1\n+version = 2\n```";
    let all = [
        ("Headings", HEADINGS),
        ("Running text", RUNNING),
        ("Lists", LISTS),
        ("Table", TABLE),
        ("Code", CODE),
        ("Difference", DIFF),
    ];
    all.into_iter().fold(Sheet::new(k), |sheet, (name, source)| sheet.wide(name, 320.0, document(k, source))).done()
}

pub(in crate::stories) fn mermaid(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    const FLOW: &str = "```mermaid\nflowchart LR\n  A[Draft] --> B{Good?}\n  B -->|yes| C[Publish]\n  B -->|no| A\n```";
    const SEQUENCE: &str = "```mermaid\nsequenceDiagram\n  App->>Theme: Which colours?\n  Theme-->>App: These\n```";
    const STATES: &str = "```mermaid\nstateDiagram-v2\n  [*] --> Open\n  Open --> Closed\n  Closed --> [*]\n```";
    const PIE: &str = "```mermaid\npie title Files\n  \"Rust\" : 60\n  \"Docs\" : 25\n  \"Data\" : 15\n```";
    const BROKEN: &str = "```mermaid\nflowchart LR\n  A --> \n```";
    let all = [("Flow", FLOW), ("Sequence", SEQUENCE), ("States", STATES), ("Shares", PIE), ("Not readable", BROKEN)];
    all.into_iter().fold(Sheet::new(k), |sheet, (name, source)| sheet.wide(name, 420.0, document(k, source))).done()
}

pub(in crate::stories) fn math(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    Sheet::new(k)
        .wide("In a line", 420.0, document(k, "The area is $A = \\pi r^2$ for every circle."))
        .wide("On its own", 420.0, document(k, "$$\\sum_{i=1}^{n} i = \\frac{n(n+1)}{2}$$"))
        .wide("Not readable", 420.0, document(k, "$$\\frac{1$$"))
        .done()
}

pub(in crate::stories) fn code_view(_: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let code = || CodeView::new(SOURCE).language("rust").first_line(1);
    Sheet::new(k)
        .wide("Default", 440.0, code().build(k))
        .wide("Line highlighted", 440.0, code().active_line(Some(3)).build(k))
        .wide("Plain text", 440.0, CodeView::new("No language, no colours.").build(k))
        .done()
}

pub(in crate::stories) fn code_editor(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let media = &s.states.media;
    let editor = |edit, key: &'static str| {
        CodeEditor::new(edit)
            .language("rust")
            .label("Source")
            .on_edit(|s: &mut G| &mut s.states.media.code)
            .height(130.0)
            .read_only(key == "read-only")
            .invalid(key == "invalid")
            .disabled(key == "disabled")
            .build(k)
            .key(key)
    };
    let empty = CodeEditor::new(&media.no_code)
        .label("Source")
        .placeholder("Type some code")
        .on_edit(|s: &mut G| &mut s.states.media.no_code)
        .height(130.0)
        .build(k);
    Sheet::new(k)
        .wide("Default", 420.0, editor(&media.code, "default"))
        .wide("Read-only", 420.0, editor(&media.code, "read-only"))
        .wide("Invalid", 420.0, editor(&media.code, "invalid"))
        .wide("Disabled", 420.0, editor(&media.code, "disabled"))
        .wide("Empty", 420.0, empty)
        .done()
}

pub(in crate::stories) fn log_view(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let media = &s.states.media;
    Sheet::new(k)
        .wide("Default", 420.0, AnsiLogView::new(&media.log).build(k))
        .wide("With line numbers", 420.0, AnsiLogView::new(&media.log).line_numbers(true).build(k))
        .wide("With a search", 420.0, AnsiLogView::new(&media.log).search_query("3").build(k))
        .wide("Long, scrolls", 420.0, LogView::new(|s: &G| &s.states.media.log).height(100.0).build(s, k))
        .wide("Empty", 420.0, AnsiLogView::new(&media.no_log).height(60.0).build(k))
        .done()
}

pub(in crate::stories) fn diff_view(s: &G, k: &Kit, _: &mut Vec<El>) -> El {
    let full = DiffView::new(|s: &G| &s.states.media.diff, |s: &mut G| &mut s.states.media.diff).key("states-diff");
    let empty =
        DiffView::new(|s: &G| &s.states.media.no_diff, |s: &mut G| &mut s.states.media.no_diff).key("states-no-diff");
    Sheet::new(k)
        .wide("Added, removed and unchanged lines", 460.0, col().w_full().h(220.0).child(full.build(s, k)))
        .wide("Empty", 460.0, col().w_full().h(60.0).child(empty.build(s, k)))
        .done()
}
