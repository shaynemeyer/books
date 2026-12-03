//! Chapter 3: turn bytes into tokens.
//!
//! The lexer knows nothing about objects. It splits bytes into numbers,
//! strings, names, brackets and bare keywords, skipping white space and
//! comments. It works on a byte slice and reports positions as offsets
//! into that slice.

use std::fmt;

/// One token.
#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Integer(i64),
    Real(f64),
    /// Decoded bytes of a literal string `( … )`.
    LiteralString(Vec<u8>),
    /// Decoded bytes of a hexadecimal string `< … >`.
    HexString(Vec<u8>),
    /// Decoded bytes of a name, without the leading slash.
    Name(Vec<u8>),
    ArrayStart,
    ArrayEnd,
    DictStart,
    DictEnd,
    /// A run of regular characters that is not a number:
    /// `true`, `obj`, `R`, `stream`, or a content-stream operator.
    Keyword(Vec<u8>),
}

#[derive(Debug, Clone, PartialEq)]
pub enum LexErrorKind {
    /// Ran out of input in the middle of a token. The caller may retry
    /// with more bytes.
    UnexpectedEof,
    BadHexDigit(u8),
    UnexpectedByte(u8),
    NumberOutOfRange,
}

#[derive(Debug, Clone, PartialEq)]
pub struct LexError {
    pub kind: LexErrorKind,
    /// Offset in the slice where the problem was found.
    pub at: usize,
}

impl fmt::Display for LexError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.kind {
            LexErrorKind::UnexpectedEof => write!(f, "input ended inside a token at {}", self.at),
            LexErrorKind::BadHexDigit(b) => write!(f, "byte 0x{b:02x} is not a hex digit at {}", self.at),
            LexErrorKind::UnexpectedByte(b) => write!(f, "unexpected byte 0x{b:02x} at {}", self.at),
            LexErrorKind::NumberOutOfRange => write!(f, "number too large at {}", self.at),
        }
    }
}

impl std::error::Error for LexError {}

/// White space: NUL, HT, LF, FF, CR, SP (ISO 32000-2 Table 1).
pub fn is_whitespace(b: u8) -> bool {
    matches!(b, 0x00 | 0x09 | 0x0A | 0x0C | 0x0D | 0x20)
}

/// Delimiters: ( ) < > [ ] { } / % (ISO 32000-2 Table 2).
pub fn is_delimiter(b: u8) -> bool {
    matches!(b, b'(' | b')' | b'<' | b'>' | b'[' | b']' | b'{' | b'}' | b'/' | b'%')
}

/// Anything that is neither white space nor a delimiter.
pub fn is_regular(b: u8) -> bool {
    !is_whitespace(b) && !is_delimiter(b)
}

fn hex_value(b: u8) -> Option<u8> {
    match b {
        b'0'..=b'9' => Some(b - b'0'),
        b'a'..=b'f' => Some(b - b'a' + 10),
        b'A'..=b'F' => Some(b - b'A' + 10),
        _ => None,
    }
}

pub struct Lexer<'a> {
    data: &'a [u8],
    pos: usize,
}

impl<'a> Lexer<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { data, pos: 0 }
    }

    /// Current offset into the slice.
    pub fn pos(&self) -> usize {
        self.pos
    }

    pub fn set_pos(&mut self, pos: usize) {
        self.pos = pos;
    }

    pub fn data(&self) -> &'a [u8] {
        self.data
    }

    fn err(&self, kind: LexErrorKind, at: usize) -> LexError {
        LexError { kind, at }
    }

    /// Skip white space and comments. A comment runs from `%` to the end of
    /// the line and counts as white space.
    pub fn skip_whitespace(&mut self) {
        while let Some(&b) = self.data.get(self.pos) {
            if is_whitespace(b) {
                self.pos += 1;
            } else if b == b'%' {
                while let Some(&c) = self.data.get(self.pos) {
                    if c == b'\r' || c == b'\n' {
                        break;
                    }
                    self.pos += 1;
                }
            } else {
                break;
            }
        }
    }

    /// Return the next token, or `None` at the end of the input.
    pub fn next_token(&mut self) -> Result<Option<Token>, LexError> {
        self.skip_whitespace();
        let Some(&b) = self.data.get(self.pos) else {
            return Ok(None);
        };
        let start = self.pos;
        let token = match b {
            b'[' => {
                self.pos += 1;
                Token::ArrayStart
            }
            b']' => {
                self.pos += 1;
                Token::ArrayEnd
            }
            b'<' if self.data.get(start + 1) == Some(&b'<') => {
                self.pos += 2;
                Token::DictStart
            }
            b'>' if self.data.get(start + 1) == Some(&b'>') => {
                self.pos += 2;
                Token::DictEnd
            }
            b'<' => Token::HexString(self.hex_string()?),
            b'(' => Token::LiteralString(self.literal_string()?),
            b'/' => Token::Name(self.name()),
            b'+' | b'-' | b'.' | b'0'..=b'9' => self.number()?,
            b')' | b'>' | b'{' | b'}' => {
                // A stray closing delimiter. Braces only matter inside
                // PostScript calculator functions, which this lexer does not
                // read. Report the byte and let the caller decide.
                return Err(self.err(LexErrorKind::UnexpectedByte(b), start));
            }
            _ => {
                let end = self.run_end(start);
                self.pos = end;
                Token::Keyword(self.data[start..end].to_vec())
            }
        };
        Ok(Some(token))
    }

    /// End of a run of regular characters starting at `start`.
    fn run_end(&self, start: usize) -> usize {
        let mut end = start;
        while end < self.data.len() && is_regular(self.data[end]) {
            end += 1;
        }
        end
    }

    /// Integers and reals: optional sign, digits, at most one period,
    /// no exponent. `+`, `-` and `.` never end a number by themselves.
    fn number(&mut self) -> Result<Token, LexError> {
        let start = self.pos;
        let end = self.run_end(start);
        let text = &self.data[start..end];
        self.pos = end;

        let body = match text.first() {
            Some(b'+') | Some(b'-') => &text[1..],
            _ => text,
        };
        let dots = body.iter().filter(|&&c| c == b'.').count();
        let digits_ok = !body.is_empty()
            && body.iter().all(|&c| c.is_ascii_digit() || c == b'.')
            && body.iter().any(|c| c.is_ascii_digit())
            && dots <= 1;

        if !digits_ok {
            // Something like `+` alone or `1.2.3`: not a number. Hand it on
            // as a keyword so the parser can report it in context.
            return Ok(Token::Keyword(text.to_vec()));
        }
        let s = std::str::from_utf8(text).expect("ASCII checked above");
        if dots == 0 {
            s.parse::<i64>()
                .map(Token::Integer)
                .map_err(|_| self.err(LexErrorKind::NumberOutOfRange, start))
        } else {
            // Rust's float parser accepts "4." and "-.002", and we have
            // already ruled out exponents, so this cannot fail. It can
            // overflow to infinity (over 309 digits), which PDF has no way
            // to write: treat that as out of range, like a huge integer.
            let x = s.parse::<f64>().expect("valid decimal");
            if x.is_finite() { Ok(Token::Real(x)) } else { Err(self.err(LexErrorKind::NumberOutOfRange, start)) }
        }
    }

    /// `( … )` with balanced parentheses, backslash escapes, line
    /// continuations, and end-of-line normalized to a single LF.
    fn literal_string(&mut self) -> Result<Vec<u8>, LexError> {
        let start = self.pos;
        self.pos += 1; // the opening '('
        let mut out = Vec::new();
        let mut depth = 1usize;
        loop {
            let Some(&b) = self.data.get(self.pos) else {
                return Err(self.err(LexErrorKind::UnexpectedEof, start));
            };
            self.pos += 1;
            match b {
                b'(' => {
                    depth += 1;
                    out.push(b);
                }
                b')' => {
                    depth -= 1;
                    if depth == 0 {
                        return Ok(out);
                    }
                    out.push(b);
                }
                b'\\' => self.escape(&mut out, start)?,
                b'\r' => {
                    // CR, LF or CR LF inside a string all become one LF.
                    if self.data.get(self.pos) == Some(&b'\n') {
                        self.pos += 1;
                    }
                    out.push(b'\n');
                }
                _ => out.push(b),
            }
        }
    }

    fn escape(&mut self, out: &mut Vec<u8>, start: usize) -> Result<(), LexError> {
        let Some(&c) = self.data.get(self.pos) else {
            return Err(self.err(LexErrorKind::UnexpectedEof, start));
        };
        self.pos += 1;
        match c {
            b'n' => out.push(b'\n'),
            b'r' => out.push(b'\r'),
            b't' => out.push(b'\t'),
            b'b' => out.push(0x08),
            b'f' => out.push(0x0C),
            b'(' | b')' | b'\\' => out.push(c),
            b'0'..=b'7' => {
                // One to three octal digits. Values above 255 keep only the
                // low byte; that choice is ours, matching common readers.
                let mut value: u32 = (c - b'0') as u32;
                for _ in 0..2 {
                    match self.data.get(self.pos) {
                        Some(&d @ b'0'..=b'7') => {
                            value = value * 8 + (d - b'0') as u32;
                            self.pos += 1;
                        }
                        _ => break,
                    }
                }
                out.push((value & 0xFF) as u8);
            }
            b'\r' => {
                // Line continuation: drop the backslash and the EOL.
                if self.data.get(self.pos) == Some(&b'\n') {
                    self.pos += 1;
                }
            }
            b'\n' => {}
            // Any other character: the backslash is ignored.
            _ => out.push(c),
        }
        Ok(())
    }

    /// `< … >`: pairs of hex digits, white space ignored, an odd final
    /// digit padded with 0.
    fn hex_string(&mut self) -> Result<Vec<u8>, LexError> {
        let start = self.pos;
        self.pos += 1; // the '<'
        let mut out = Vec::new();
        let mut high: Option<u8> = None;
        loop {
            let Some(&b) = self.data.get(self.pos) else {
                return Err(self.err(LexErrorKind::UnexpectedEof, start));
            };
            self.pos += 1;
            if b == b'>' {
                if let Some(h) = high {
                    out.push(h << 4);
                }
                return Ok(out);
            }
            if is_whitespace(b) {
                continue;
            }
            let v = hex_value(b).ok_or(self.err(LexErrorKind::BadHexDigit(b), self.pos - 1))?;
            match high.take() {
                None => high = Some(v),
                Some(h) => out.push((h << 4) | v),
            }
        }
    }

    /// `/Name`: regular characters after the slash, with `#xx` escapes.
    fn name(&mut self) -> Vec<u8> {
        let start = self.pos + 1; // skip '/'
        let end = self.run_end(start);
        self.pos = end;
        let raw = &self.data[start..end];
        let mut out = Vec::with_capacity(raw.len());
        let mut i = 0;
        while i < raw.len() {
            if raw[i] == b'#' && i + 2 < raw.len() {
                if let (Some(h), Some(l)) = (hex_value(raw[i + 1]), hex_value(raw[i + 2])) {
                    out.push((h << 4) | l);
                    i += 3;
                    continue;
                }
            }
            // A '#' not followed by two hex digits is kept as is. That is
            // our leniency choice; strict PDF 1.2+ writers never produce it.
            out.push(raw[i]);
            i += 1;
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn tokens(input: &[u8]) -> Vec<Token> {
        let mut lx = Lexer::new(input);
        let mut out = Vec::new();
        while let Some(t) = lx.next_token().unwrap() {
            out.push(t);
        }
        out
    }

    #[test]
    fn integers_from_the_spec() {
        use Token::Integer as I;
        assert_eq!(tokens(b"123 43445 +17 -98 0 00987"), vec![I(123), I(43445), I(17), I(-98), I(0), I(987)]);
    }

    #[test]
    fn reals_from_the_spec() {
        use Token::Real as R;
        assert_eq!(
            tokens(b"34.5 -3.62 +123.6 4. -.002 0.0 009.87"),
            vec![R(34.5), R(-3.62), R(123.6), R(4.0), R(-0.002), R(0.0), R(9.87)]
        );
    }

    #[test]
    fn numbers_need_white_space_between_them() {
        // "1-2" is one malformed run, not 1 and -2.
        assert_eq!(tokens(b"1-2"), vec![Token::Keyword(b"1-2".to_vec())]);
    }

    #[test]
    fn literal_strings() {
        let s = |b: &[u8]| Token::LiteralString(b.to_vec());
        assert_eq!(tokens(b"(balanced () ok)"), vec![s(b"balanced () ok")]);
        assert_eq!(tokens(b"(unbalanced \\()"), vec![s(b"unbalanced (")]);
        assert_eq!(tokens(b"(line \\\nbreak)"), vec![s(b"line break")]);
        assert_eq!(tokens(b"(line \\\r\nbreak)"), vec![s(b"line break")]);
        assert_eq!(tokens(b"(line \\nbreak)"), vec![s(b"line \nbreak")]);
        assert_eq!(tokens(b"(octal \\234 code)"), vec![s(b"octal \x9c code")]);
        assert_eq!(tokens(b"(a\r\nb\rc)"), vec![s(b"a\nb\nc")]);
        assert_eq!(tokens(b"(\\q)"), vec![s(b"q")]);
        assert_eq!(tokens(b"(\\0053)"), vec![s(b"\x053")]);
    }

    #[test]
    fn hex_strings() {
        let h = |b: &[u8]| Token::HexString(b.to_vec());
        assert_eq!(tokens(b"<48656c6c6F>"), vec![h(b"Hello")]);
        assert_eq!(tokens(b"<41424>"), vec![h(b"AB@")]);
        assert_eq!(tokens(b"<48 65\n6c>"), vec![h(b"Hel")]);
        assert!(Lexer::new(b"<4G>").next_token().is_err());
    }

    #[test]
    fn names_and_escapes() {
        let n = |b: &[u8]| Token::Name(b.to_vec());
        assert_eq!(tokens(b"/Type/Catalog"), vec![n(b"Type"), n(b"Catalog")]);
        assert_eq!(tokens(b"/A#20B"), vec![n(b"A B")]);
        assert_eq!(tokens(b"/Lime#20Green /paired#28#29"), vec![n(b"Lime Green"), n(b"paired()")]);
        assert_eq!(tokens(b"/"), vec![n(b"")]);
        assert_eq!(tokens(b"/bad#zz"), vec![n(b"bad#zz")]);
    }

    #[test]
    fn brackets_keywords_and_comments() {
        use Token::*;
        assert_eq!(
            tokens(b"<< /Kids [4 0 R] % a comment\n/Count 1 >> true null"),
            vec![
                DictStart,
                Name(b"Kids".to_vec()),
                ArrayStart,
                Integer(4),
                Integer(0),
                Keyword(b"R".to_vec()),
                ArrayEnd,
                Name(b"Count".to_vec()),
                Integer(1),
                DictEnd,
                Keyword(b"true".to_vec()),
                Keyword(b"null".to_vec()),
            ]
        );
    }

    #[test]
    fn unfinished_string_reports_eof() {
        let e = Lexer::new(b"(abc").next_token().unwrap_err();
        assert_eq!(e.kind, LexErrorKind::UnexpectedEof);
    }
}
