//! Reads the plain subset of SVG that Tabler's icons use, and refuses everything else.

use super::Style;

const OUTLINE: [(&str, &str); 9] = [
    ("xmlns", "http://www.w3.org/2000/svg"),
    ("width", "24"),
    ("height", "24"),
    ("viewBox", "0 0 24 24"),
    ("fill", "none"),
    ("stroke", "currentColor"),
    ("stroke-width", "2"),
    ("stroke-linecap", "round"),
    ("stroke-linejoin", "round"),
];
const FILLED: [(&str, &str); 5] = [
    ("xmlns", "http://www.w3.org/2000/svg"),
    ("width", "24"),
    ("height", "24"),
    ("viewBox", "0 0 24 24"),
    ("fill", "currentColor"),
];

type Attributes<'a> = Vec<(&'a str, &'a str)>;

/// The path elements of an icon file, written again from their checked attributes.
pub(super) fn paths(bytes: &[u8], style: Style) -> Result<String, String> {
    let text = str::from_utf8(bytes).map_err(|error| error.to_string())?;
    let rest = without_comment(text.trim_start())?;

    let rest = rest.strip_prefix("<svg").ok_or("has no svg element")?;
    let (attributes, rest) = attributes(rest, ">")?;
    let expected = match style {
        Style::Outline => &OUTLINE[..],
        Style::Filled => &FILLED[..],
    };
    if attributes != expected {
        return Err("its svg element has other attributes than Tabler's icons".into());
    }

    let mut rest = rest.trim_start();
    let mut paths = String::new();
    while let Some(path) = rest.strip_prefix("<path") {
        let (attributes, after) = self::attributes(path, "/>")?;
        paths.push_str(&path_element(&attributes)?);
        rest = after.trim_start();
    }
    if paths.is_empty() {
        return Err("has no path".into());
    }
    match rest.strip_prefix("</svg>").map(str::trim) {
        Some("") => Ok(paths),
        _ => Err("has other content than paths".into()),
    }
}

/// The text after Tabler's comment with search words, if it has one.
fn without_comment(text: &str) -> Result<&str, String> {
    let Some(comment) = text.strip_prefix("<!--") else {
        return Ok(text);
    };
    let (_, rest) = comment
        .split_once("-->")
        .ok_or("has a comment without an end")?;
    Ok(rest.trim_start())
}

/// Splits ` name="value" …` up to `end`; returns the attributes and what follows `end`.
fn attributes<'a>(text: &'a str, end: &str) -> Result<(Attributes<'a>, &'a str), String> {
    let mut attributes = Vec::new();
    let mut rest = text;
    loop {
        let next = rest.trim_start();
        if let Some(after) = next.strip_prefix(end) {
            return Ok((attributes, after));
        }
        let attribute = (next.len() < rest.len())
            .then(|| next.split_once("=\""))
            .flatten()
            .and_then(|(name, value)| Some((name, value.split_once('"')?)));
        let Some((name, (value, after))) = attribute else {
            return Err("has an element that is not closed or not plain".into());
        };
        attributes.push((name, value));
        rest = after;
    }
}

fn path_element(attributes: &[(&str, &str)]) -> Result<String, String> {
    let (d, fill) = match attributes {
        [("d", d)] => (d, ""),
        [("d", d), ("fill", "currentColor")] => (d, " fill=\"currentColor\""),
        _ => return Err("has a path with other attributes than d and fill".into()),
    };
    let allowed = |c: char| "MLHVCSQTAZ".contains(c.to_ascii_uppercase());
    let plain = |c: char| allowed(c) || c.is_ascii_digit() || " ,.-".contains(c);
    if d.is_empty() || !d.chars().all(plain) {
        return Err("has a path with characters that are not allowed".into());
    }
    Ok(format!("<path d=\"{d}\"{fill}/>"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEAD: &str = include_str!("../../../brand/icons/outline/minus.svg");
    const TRIANGLE: &str = include_str!("../../../brand/icons/filled/caret-down.svg");

    fn read(text: &str) -> Result<String, String> {
        paths(text.as_bytes(), Style::Outline)
    }

    #[test]
    fn an_icon_is_reduced_to_its_paths() {
        assert_eq!(read(HEAD).unwrap(), "<path d=\"M5 12l14 0\"/>");
        assert!(paths(TRIANGLE.as_bytes(), Style::Filled).is_ok());
        let dot = HEAD.replace("l14 0\"", "l14 0\" fill=\"currentColor\"");
        assert_eq!(
            read(&dot).unwrap(),
            "<path d=\"M5 12l14 0\" fill=\"currentColor\"/>"
        );
    }

    #[test]
    fn everything_else_is_refused() {
        assert!(read(TRIANGLE).unwrap_err().contains("other attributes"));
        for (valid, wrong, reason) in [
            ("</svg>", "<script>x</script></svg>", "other content"),
            ("</svg>", "<circle r=\"1\" /></svg>", "other content"),
            ("</svg>", "</svg><svg/>", "other content"),
            ("</svg>", "<!-- x --></svg>", "other content"),
            ("</svg>", "", "other content"),
            ("<path", "<path onclick=\"x\"", "other attributes than d"),
            (
                "<path d=",
                "<path style=\"fill:red\" d=",
                "other attributes than d",
            ),
            (
                "l14 0\"",
                "l14 0\" fill=\"#ff0000\"",
                "other attributes than d",
            ),
            ("<path d=", "<path", "not closed or not plain"),
            ("<path d=\"", "<path d='", "not closed or not plain"),
            ("M5", "url(x)", "not allowed"),
            ("M5 12l14 0", "", "not allowed"),
            ("stroke-width=\"2\"", "stroke-width=\"3\"", "svg element"),
            ("-->", "", "without an end"),
            ("<svg", "<g", "no svg element"),
        ] {
            assert!(HEAD.contains(valid), "{valid}");
            let error = read(&HEAD.replacen(valid, wrong, 1)).unwrap_err();
            assert!(error.contains(reason), "{wrong}: {error}");
        }
        let path = HEAD.find("<path").unwrap();
        assert_eq!(
            read(&format!("{}</svg>", &HEAD[..path])).unwrap_err(),
            "has no path"
        );
        assert!(paths(b"\xff", Style::Outline).is_err());
    }
}
