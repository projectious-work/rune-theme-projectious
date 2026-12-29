//! Markdown from the HTML that Rune writes for a selection. It knows the elements that Rune uses there; the text of
//! any other element stays, without its form.

use std::fmt::Write;

#[derive(Default)]
struct Writer {
    out: String,
    /// The open lists, outermost first: the number of the next item, or none for bullets.
    lists: Vec<Option<usize>>,
    /// The cells of the open table row.
    row: Option<Vec<String>>,
    /// Rows of the open table so far.
    rows: usize,
    /// Text of the block that is being read, before it goes to `out`.
    line: String,
    pre: bool,
    quote: bool,
    links: Vec<String>,
}

/// `html` as Markdown.
pub fn from_html(html: &str) -> String {
    let mut w = Writer::default();
    let mut rest = html;
    while let Some(at) = rest.find('<') {
        w.text(&rest[..at]);
        let Some(len) = rest[at..].find('>') else { break };
        w.tag(&rest[at + 1..at + len]);
        rest = &rest[at + len + 1..];
    }
    w.text(rest);
    w.block("", "\n\n");
    let mut out = w.out.trim_end().to_owned();
    out.push('\n');
    out
}

fn unescape(text: &str) -> String {
    let mut text = text.to_owned();
    for (from, to) in [("&lt;", "<"), ("&gt;", ">"), ("&quot;", "\""), ("&#39;", "'"), ("&nbsp;", " "), ("&amp;", "&")]
    {
        text = text.replace(from, to);
    }
    text
}

fn attribute<'a>(tag: &'a str, name: &str) -> Option<&'a str> {
    let (_, value) = tag.split_once(&format!("{name}=\""))?;
    value.split('"').next()
}

impl Writer {
    fn text(&mut self, html: &str) {
        let text = unescape(html);
        if self.pre {
            self.line.push_str(&text);
            return;
        }
        for c in text.chars() {
            // Only characters that begin markup inside a line.
            if matches!(c, '*' | '_' | '`' | '[' | ']' | '<' | '\\') || c == '|' && self.row.is_some() {
                self.line.push('\\');
            }
            self.line.push(if c == '\n' { ' ' } else { c });
        }
    }

    /// Ends the block that is being read.
    fn block(&mut self, before: &str, after: &str) {
        let line = std::mem::take(&mut self.line);
        let line = line.trim();
        if !line.is_empty() {
            let quote = if self.quote { "> " } else { "" };
            write!(self.out, "{quote}{before}{line}{after}").ok();
        }
    }

    fn item(&mut self) {
        let depth = self.lists.len().saturating_sub(1);
        let Some(next) = self.lists.last_mut() else { return };
        let marker = match next {
            Some(number) => {
                *number += 1;
                format!("{}. ", *number - 1)
            }
            None => "- ".to_owned(),
        };
        self.out.push_str(&"   ".repeat(depth));
        self.out.push_str(&marker);
    }

    fn row(&mut self) {
        let Some(cells) = self.row.take() else { return };
        writeln!(self.out, "| {} |", cells.join(" | ")).ok();
        if self.rows == 0 {
            // Markdown has no table without a head, so the first row is it.
            writeln!(self.out, "|{}", " --- |".repeat(cells.len())).ok();
        }
        self.rows += 1;
    }

    fn tag(&mut self, tag: &str) {
        let name = tag.split([' ', '/']).find(|part| !part.is_empty()).unwrap_or_default();
        match (tag.starts_with('/'), name) {
            (true, "h1" | "h2" | "h3" | "h4" | "h5" | "h6") => {
                let level = usize::from(name.as_bytes()[1] - b'0');
                self.block(&format!("{} ", "#".repeat(level)), "\n\n");
            }
            (true, "p") => self.block("", "\n\n"),
            (false, "blockquote") => self.quote = true,
            (true, "blockquote") => {
                self.block("", "\n\n");
                self.quote = false;
            }
            (false, "hr") => self.out.push_str("---\n\n"),
            (false, "br") if self.pre => self.line.push('\n'),
            (false, "br") if self.row.is_some() => self.line.push_str("<br>"),
            (false, "br") => {
                // The next line stays inside its item or quote.
                self.line.push_str("\\\n");
                self.line.push_str(&"   ".repeat(self.lists.len()));
                self.line.push_str(if self.quote { "> " } else { "" });
            }
            (false, "ul" | "ol") => {
                self.block("", "\n");
                self.lists.push((name == "ol").then_some(1));
            }
            (true, "ul" | "ol") => {
                self.lists.pop();
                if self.lists.is_empty() {
                    self.out.push('\n');
                }
            }
            (false, "li") => self.item(),
            (true, "li") => self.block("", "\n"),
            (false, "input") => self.line.push_str(if tag.contains(" checked") { "[x]" } else { "[ ]" }),
            (false, "table") => self.rows = 0,
            (true, "table") => self.out.push('\n'),
            (false, "tr") => self.row = Some(Vec::new()),
            (true, "tr") => self.row(),
            (true, "td" | "th") => {
                let cell = std::mem::take(&mut self.line);
                if let Some(row) = &mut self.row {
                    row.push(cell.trim().to_owned());
                }
            }
            (false, "pre") => self.pre = true,
            (true, "pre") => {
                self.pre = false;
                let code = std::mem::take(&mut self.line);
                write!(self.out, "```\n{}\n```\n\n", code.trim_end_matches('\n')).ok();
            }
            (_, "code") if !self.pre => self.line.push('`'),
            (_, "strong" | "b") if !self.pre => self.line.push_str("**"),
            (_, "em" | "i") if !self.pre => self.line.push('*'),
            (_, "s" | "del") if !self.pre => self.line.push_str("~~"),
            (false, "a") => {
                self.links.push(unescape(attribute(tag, "href").unwrap_or_default()));
                self.line.push('[');
            }
            (true, "a") => {
                let link = self.links.pop().unwrap_or_default();
                write!(self.line, "]({link})").ok();
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::from_html;

    #[test]
    fn blocks_and_marks_keep_their_form() {
        for (html, markdown) in [
            (
                "<h2>Use &amp; share</h2><p>A <strong>bold</strong> <a href=\"https://a.b\">link</a></p>",
                "## Use & share\n\nA **bold** [link](https://a.b)\n",
            ),
            (
                "<ul><li>One<ol><li>In</li><li>Two</li></ol></li><li>Last</li></ul><p>End</p>",
                "- One\n   1. In\n   2. Two\n- Last\n\nEnd\n",
            ),
            (
                "<table><thead><tr><th>A</th><th>B</th></tr></thead><tbody><tr><td>1</td><td>x|y</td></tr></tbody></table>",
                "| A | B |\n| --- | --- |\n| 1 | x\\|y |\n",
            ),
            ("<pre><code>let a = 1;\n*b</code></pre>", "```\nlet a = 1;\n*b\n```\n"),
            ("<ul><li><input type=\"checkbox\" checked disabled> Done</li></ul>", "- [x] Done\n"),
            ("<ul><li>One<br>more</li></ul><p>a<br>b</p>", "- One\\\n   more\n\na\\\nb\n"),
            ("<blockquote>Said</blockquote>", "> Said\n"),
        ] {
            assert_eq!(from_html(html), markdown, "{html}");
        }
    }
}
