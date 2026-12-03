//! Chapter 4: build objects from tokens by recursive descent.
//!
//! The only tricky part is `4 0 R`: three tokens that make one object.
//! When the parser sees an integer, it peeks at the next two tokens before
//! deciding whether it has a number or a reference.

use crate::lexer::{LexError, LexErrorKind, Lexer, Token};
use crate::object::{Dictionary, Name, ObjRef, Object, PdfString, StringFormat};
use std::fmt;

/// How deeply arrays and dictionaries may nest. Our limit, chosen to stop
/// a hostile file from exhausting the stack (Chapter 24 returns to this).
pub const MAX_DEPTH: usize = crate::limits::OBJECT_NESTING;

#[derive(Debug, Clone, PartialEq)]
pub enum ParseError {
    Lex(LexError),
    /// Input ended before the object was complete. With more bytes, the
    /// caller may succeed.
    UnexpectedEof,
    Unexpected { found: String, at: usize },
    DictKeyNotName { at: usize },
    TooDeep { at: usize },
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseError::Lex(e) => write!(f, "{e}"),
            ParseError::UnexpectedEof => write!(f, "input ended inside an object"),
            ParseError::Unexpected { found, at } => write!(f, "unexpected {found} at {at}"),
            ParseError::DictKeyNotName { at } => write!(f, "dictionary key is not a name at {at}"),
            ParseError::TooDeep { at } => write!(f, "objects nested more than {MAX_DEPTH} deep at {at}"),
        }
    }
}

impl std::error::Error for ParseError {}

impl From<LexError> for ParseError {
    fn from(e: LexError) -> Self {
        if e.kind == LexErrorKind::UnexpectedEof {
            ParseError::UnexpectedEof
        } else {
            ParseError::Lex(e)
        }
    }
}

pub struct Parser<'a> {
    lexer: Lexer<'a>,
}

impl<'a> Parser<'a> {
    pub fn new(data: &'a [u8]) -> Self {
        Self { lexer: Lexer::new(data) }
    }

    pub fn lexer(&mut self) -> &mut Lexer<'a> {
        &mut self.lexer
    }

    pub fn pos(&self) -> usize {
        self.lexer.pos()
    }

    /// Next token, treating end of input as an error.
    fn token(&mut self) -> Result<(Token, usize), ParseError> {
        self.lexer.skip_whitespace();
        let at = self.lexer.pos();
        match self.lexer.next_token()? {
            Some(t) => Ok((t, at)),
            None => Err(ParseError::UnexpectedEof),
        }
    }

    /// Look at the next token without consuming it.
    fn peek(&mut self) -> Result<Option<Token>, ParseError> {
        let save = self.lexer.pos();
        let t = self.lexer.next_token();
        self.lexer.set_pos(save);
        Ok(t?)
    }

    /// Parse one complete object.
    pub fn parse_object(&mut self) -> Result<Object, ParseError> {
        self.object(0)
    }

    fn object(&mut self, depth: usize) -> Result<Object, ParseError> {
        let (tok, at) = self.token()?;
        if depth > MAX_DEPTH {
            return Err(ParseError::TooDeep { at });
        }
        Ok(match tok {
            Token::Integer(i) => self.integer_or_reference(i)?,
            Token::Real(x) => Object::Real(x),
            Token::LiteralString(b) => Object::String(PdfString { bytes: b, format: StringFormat::Literal }),
            Token::HexString(b) => Object::String(PdfString { bytes: b, format: StringFormat::Hex }),
            Token::Name(n) => Object::Name(Name(n)),
            Token::ArrayStart => self.array(depth)?,
            Token::DictStart => self.dictionary(depth)?,
            Token::Keyword(k) => match k.as_slice() {
                b"true" => Object::Boolean(true),
                b"false" => Object::Boolean(false),
                b"null" => Object::Null,
                _ => return Err(unexpected(&Token::Keyword(k), at)),
            },
            other => return Err(unexpected(&other, at)),
        })
    }

    /// `n` alone is an integer; `n g R` is a reference.
    fn integer_or_reference(&mut self, n: i64) -> Result<Object, ParseError> {
        let save = self.lexer.pos();
        if let (Ok(Some(Token::Integer(g))), true) = (self.lexer.next_token(), n > 0) {
            if let Ok(Some(Token::Keyword(k))) = self.lexer.next_token() {
                if k == b"R" && (0..=u16::MAX as i64).contains(&g) && n <= u32::MAX as i64 {
                    return Ok(Object::Reference(ObjRef::new(n as u32, g as u16)));
                }
            }
        }
        self.lexer.set_pos(save);
        Ok(Object::Integer(n))
    }

    fn array(&mut self, depth: usize) -> Result<Object, ParseError> {
        let mut items = Vec::new();
        loop {
            match self.peek()? {
                None => return Err(ParseError::UnexpectedEof),
                Some(Token::ArrayEnd) => {
                    self.token()?;
                    return Ok(Object::Array(items));
                }
                Some(_) => items.push(self.object(depth + 1)?),
            }
        }
    }

    fn dictionary(&mut self, depth: usize) -> Result<Object, ParseError> {
        let mut dict = Dictionary::new();
        loop {
            let (tok, at) = self.token()?;
            match tok {
                Token::DictEnd => return Ok(Object::Dictionary(dict)),
                Token::Name(key) => {
                    let value = self.object(depth + 1)?;
                    // Duplicate keys are not allowed; if one appears anyway,
                    // the later value wins. That choice is ours.
                    dict.insert(Name(key), value);
                }
                _ => return Err(ParseError::DictKeyNotName { at }),
            }
        }
    }
}

fn unexpected(t: &Token, at: usize) -> ParseError {
    let found = match t {
        Token::Keyword(k) => format!("keyword `{}`", String::from_utf8_lossy(k)),
        Token::ArrayEnd => "`]`".into(),
        Token::DictEnd => "`>>`".into(),
        other => format!("{other:?}"),
    };
    ParseError::Unexpected { found, at }
}

/// Parse one object from a byte string. Handy in tests.
pub fn parse(bytes: &[u8]) -> Result<Object, ParseError> {
    Parser::new(bytes).parse_object()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn simple_values() {
        assert_eq!(parse(b"true").unwrap(), Object::Boolean(true));
        assert_eq!(parse(b"null").unwrap(), Object::Null);
        assert_eq!(parse(b"-7").unwrap(), Object::Integer(-7));
        assert_eq!(parse(b"/Pages").unwrap(), Object::Name(Name::new("Pages")));
    }

    #[test]
    fn reference_versus_integers() {
        assert_eq!(parse(b"3 0 R").unwrap(), Object::Reference(ObjRef::new(3, 0)));
        // In an array, "0 0 612 396" is four integers, not references.
        let a = parse(b"[0 0 612 396]").unwrap();
        assert_eq!(a, Object::Array(vec![0, 0, 612, 396].into_iter().map(Object::Integer).collect()));
        // Two references back to back.
        let b = parse(b"[5 0 R 6 0 R]").unwrap();
        assert_eq!(
            b,
            Object::Array(vec![Object::Reference(ObjRef::new(5, 0)), Object::Reference(ObjRef::new(6, 0))])
        );
    }

    #[test]
    fn nested_dictionary_from_the_example_file() {
        let src = b"<< /Type /Page /Parent 3 0 R /MediaBox [0 0 612 396]\n /Contents [5 0 R 6 0 R]\n /Resources << /Font << /F1 7 0 R >> >> >>";
        let obj = parse(src).unwrap();
        let d = obj.as_dict().unwrap();
        assert_eq!(d.type_name().as_deref(), Some("Page"));
        assert_eq!(d.get("Parent"), Some(&Object::Reference(ObjRef::new(3, 0))));
        let font = d.get("Resources").unwrap().as_dict().unwrap().get("Font").unwrap().as_dict().unwrap();
        assert_eq!(font.get("F1"), Some(&Object::Reference(ObjRef::new(7, 0))));
    }

    #[test]
    fn round_trip_through_display() {
        let src: &[u8] = b"<< /A [1 2.5 (x\\)) <ff00> /N#20M true null 9 0 R] /B << /C -3 >> >>";
        let once = parse(src).unwrap();
        let text = once.to_string();
        let twice = parse(text.as_bytes()).unwrap();
        assert_eq!(once, twice);
    }

    #[test]
    fn errors() {
        assert_eq!(parse(b"[1 2").unwrap_err(), ParseError::UnexpectedEof);
        assert!(matches!(parse(b"<< 1 2 >>").unwrap_err(), ParseError::DictKeyNotName { .. }));
        assert!(matches!(parse(b"]").unwrap_err(), ParseError::Unexpected { .. }));
        let deep = "[".repeat(MAX_DEPTH + 2);
        assert!(matches!(parse(deep.as_bytes()).unwrap_err(), ParseError::TooDeep { .. }));
    }
}
