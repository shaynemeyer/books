//! Chapter 19: text extraction. A device that collects every glyph the
//! interpreter shows, with its text and position, then joins them into
//! lines. PDF has no words or lines, only glyphs at positions, so the
//! joining is guesswork. The rules here (and their thresholds) are this
//! library's own, kept simple and in content-stream order, the way
//! `pdftotext -raw` works.

use crate::fonts::TextSource;
use crate::interp::{Device, GraphicsState, ShownGlyph};

#[derive(Debug, Clone, PartialEq)]
pub struct Char {
    pub text: String,
    /// Origin and end of the glyph's advance, in default user space.
    pub x: f64,
    pub y: f64,
    pub end_x: f64,
    pub end_y: f64,
    /// Glyph height in user space (font size times vertical scale).
    pub size: f64,
    /// Where the text came from. Text from /ActualText is reported as
    /// ToUnicode, since both are the file's own statement of the text.
    pub source: TextSource,
    /// Render mode 3 (invisible): the text layer of a scanned page.
    pub invisible: bool,
}

#[derive(Debug, Default)]
pub struct TextDevice {
    pub chars: Vec<Char>,
    /// One entry per open marked-content sequence: its /ActualText, if any.
    actual: Vec<Option<String>>,
    /// Glyphs shown inside the outermost /ActualText sequence.
    replaced: Vec<Char>,
}

impl TextDevice {
    fn replacing(&self) -> bool {
        self.actual.iter().any(Option::is_some)
    }
}

impl Device for TextDevice {
    /// Text extraction needs the glyphs, not their outlines.
    fn paints(&self) -> bool {
        false
    }

    /// /ActualText on a marked-content sequence replaces the text of the
    /// glyphs inside it (ISO 32000-1, 14.9.4).
    fn begin_marked_content(&mut self, _tag: &str, props: Option<&crate::object::Dictionary>) {
        let text = props.and_then(|p| p.get("ActualText")).and_then(|o| match o {
            crate::object::Object::String(s) => Some(crate::text::decode_text(&s.bytes)),
            _ => None,
        });
        // Only the outermost replacement counts.
        let text = if self.replacing() { None } else { text };
        self.actual.push(text);
    }

    fn end_marked_content(&mut self) {
        if let Some(Some(text)) = self.actual.pop() {
            let glyphs = std::mem::take(&mut self.replaced);
            if let (Some(first), Some(last)) = (glyphs.first(), glyphs.last()) {
                self.chars.push(Char { text, end_x: last.end_x, end_y: last.end_y, source: TextSource::ToUnicode, ..first.clone() });
            }
        }
    }

    fn show_glyph(&mut self, g: &ShownGlyph, _gs: &GraphicsState) {
        let (x, y) = g.trm.apply(0.0, 0.0);
        let (end_x, end_y) = if g.font.is_vertical() { g.trm.apply(0.0, g.glyph.height) } else { g.trm.apply(g.glyph.width, 0.0) };
        let [_, _, c, d, _, _] = g.trm.0;
        let list = if self.replacing() { &mut self.replaced } else { &mut self.chars };
        list.push(Char {
            text: g.glyph.text.clone(),
            x,
            y,
            end_x,
            end_y,
            size: c.hypot(d),
            source: g.glyph.source,
            invisible: g.render_mode == 3 || g.render_mode == 7,
        });
    }
}

/// Join characters into lines of text. A new line starts when the
/// baseline moves by more than half the glyph size; a space is added when
/// the gap to the previous glyph is more than 0.15 of its size.
pub fn lines(chars: &[Char]) -> Vec<String> {
    let mut out: Vec<String> = Vec::new();
    let mut line = String::new();
    let mut prev: Option<&Char> = None;
    for ch in chars {
        if let Some(p) = prev {
            let size = p.size.max(ch.size).max(1.0);
            let same_line = (ch.y - p.end_y).abs() <= size * 0.5;
            if !same_line {
                out.push(std::mem::take(&mut line).trim_end().to_string());
            } else {
                let gap = ch.x - p.end_x;
                if gap > size * 0.15 && !line.ends_with(' ') && !ch.text.starts_with(' ') {
                    line.push(' ');
                }
            }
        }
        line.push_str(&ch.text);
        prev = Some(ch);
    }
    if !line.is_empty() {
        out.push(line.trim_end().to_string());
    }
    out
}

/// How many characters came from each source: a measure of how well the
/// file supports extraction.
pub fn coverage(chars: &[Char]) -> (usize, usize, usize) {
    let count = |s: TextSource| chars.iter().filter(|c| c.source == s).count();
    (count(TextSource::ToUnicode), count(TextSource::GlyphName), count(TextSource::None))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn c(t: &str, x: f64, y: f64) -> Char {
        Char { text: t.into(), x, y, end_x: x + 5.0, end_y: y, size: 10.0, source: TextSource::GlyphName, invisible: false }
    }

    #[test]
    fn joins() {
        let chars = [c("H", 0.0, 100.0), c("i", 5.0, 100.0), c("y", 20.0, 100.0), c("o", 0.0, 88.0)];
        assert_eq!(lines(&chars), vec!["Hi y", "o"]);
    }
}
