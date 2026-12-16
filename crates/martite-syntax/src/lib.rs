//! Lexer and parser for the Martite hardware description language.
//!
//! The specification is `Martite_kernel_grammar.md` at the repository root:
//! section G1 defines the lexical structure, and section G6 lists every token
//! kind, the keyword table and the scanning rules in one place.

use std::{collections::HashMap, fmt};

use num_bigint::BigUint;

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
struct Span {
    start: u32,
    end: u32,
}

impl PartialEq<std::ops::Range<u32>> for Span {
    fn eq(&self, r: &std::ops::Range<u32>) -> bool {
        self.start == r.start && self.end == r.end
    }
}

/// Type of documentation
#[derive(Clone, Copy, Debug, PartialEq)]
enum DocTag {
    FileDoc, // begins with `//!`
    Ordinary,
    ItemDoc, // exactly `///`
}

struct LitInfo {
    value: BigUint,
    width: Option<u32>, // the `uN` suffix, if present
}

/// Full listing of the kinds of Tokens that exist
#[derive(Clone, Copy, Debug, PartialEq)]
enum TokenKind {
    BareCr,
    Eof,
    IntLit,
    LineComment(DocTag),
    Whitespace,
}

#[derive(Debug)]
struct Token {
    kind: TokenKind,
    span: Span,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum LexErrorKind {
    BareCarriageReturn,
    UnterminatedBlockComment,
}

impl fmt::Display for LexErrorKind {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        match self {
            Self::BareCarriageReturn => {
                f.write_str("bare carriage return; use LF or CRLF line endings")
            }
            Self::UnterminatedBlockComment => f.write_str("unterminated block comment"),
        }
    }
}

#[derive(Debug, Eq, PartialEq)]
struct LexError {
    kind: LexErrorKind,
    span: Span,
}

#[derive(Eq, Hash, PartialEq)]
pub struct TokenIdx(pub u32);

pub struct LexOutput {
    tokens: Vec<Token>,
    errors: Vec<LexError>,
    lit_map: HashMap<TokenIdx, LitInfo>,
}

impl LexOutput {
    fn new() -> Self {
        Self {
            tokens: Vec::new(),
            errors: Vec::new(),
            lit_map: HashMap::new(),
        }
    }

    fn push_error(&mut self, error: LexError) {
        self.errors.push(error);
    }

    /// Push Literal Information into the respective HashMap
    fn insert_lit(&mut self, idx: TokenIdx, info: LitInfo) {
        self.lit_map.insert(idx, info);
    }

    /// Push token into respective output vector, returning index of token
    fn push_token(&mut self, kind: TokenKind, span: Span) -> TokenIdx {
        let idx = TokenIdx(self.tokens.len() as u32);
        self.tokens.push(Token { kind, span });
        idx
    }
}

struct Lexer<'src> {
    src: &'src [u8],   // the entire input, BOM (if any) and all
    pos: usize,        // byte cursor: next unconsumed byte
    out: LexOutput,    // growing output of tokens + errors + Literals map
    cr_reported: bool, // the once-per-file bare-CR rule (J2)
}

impl<'src> Lexer<'src> {
    /// Peek at the next unread byte if exists
    fn peek(&self) -> Option<u8> {
        self.peek_at(0)
    }

    /// Peek at the byte `offset` positions past the cursor, if it exists
    fn peek_at(&self, offset: usize) -> Option<u8> {
        self.src.get(self.pos + offset).copied()
    }

    fn run(&mut self) {
        while let Some(b) = self.peek() {
            match b {
                b' ' | b'\t' | b'\n' | b'\r' => self.scan_whitespace(),
                //b'/' => self.scan_slash(), // line comment, block comment, or habit '/'
                _ => self.scan_operator_or_other(),
            }
        }
        self.out
            .push_token(TokenKind::Eof, self.span_from(self.pos));
    }

    /// helper function to generate the span for a respective Token
    fn span_from(&self, start: usize) -> Span {
        Span {
            start: start as u32,
            end: self.pos as u32,
        }
    }

    fn scan_operator_or_other(&mut self) {
        todo!()
    }

    fn scan_whitespace(&mut self) {
        let start = self.pos;
        while let Some(b) = self.peek() {
            match b {
                b' ' | b'\t' | b'\n' => {
                    self.pos += 1;
                }
                b'\r' => {
                    if self.peek_at(1) == Some(b'\n') {
                        self.pos += 2; // CRLF: whitespace valid, run continues
                    } else {
                        // bare CR: Some(non-LF) and None both land here
                        // push any Whitespace Token first
                        if self.pos > start {
                            self.out
                                .push_token(TokenKind::Whitespace, self.span_from(start));
                        }
                        // push Bare CR Token
                        let cr_start = self.pos;
                        self.pos += 1;
                        self.out
                            .push_token(TokenKind::BareCr, self.span_from(cr_start));
                        // push Error next if not already reported
                        if !self.cr_reported {
                            self.out.push_error(LexError {
                                kind: LexErrorKind::BareCarriageReturn,
                                span: self.span_from(cr_start),
                            });
                            self.cr_reported = true;
                        }
                        return;
                    }
                }
                _ => break,
            }
        }
        self.out
            .push_token(TokenKind::Whitespace, self.span_from(start));
    }
}

pub fn lex(src: &[u8]) -> LexOutput {
    // Skip over any Byte-order mark (BOM) if present at beginning of the file (U+FEFF)
    let start = if src.starts_with(&[0xEF, 0xBB, 0xBF]) {
        3
    } else {
        0
    };

    let mut lexer = Lexer {
        src,
        pos: start,
        out: LexOutput::new(),
        cr_reported: false,
    };
    lexer.run();
    lexer.out
}

// Unit testing
#[cfg(test)]
mod tests {
    //! Cases follow docs/lexer-test-cases.md (IDs like B10, I2).
    //! A1-A3 are enforced on every test via `assert_tiles` (see `lex_checked`);
    //! A5 is implicit in every terminating test; A4 awaits the trivia filter.

    use super::*;

    /// Helper to avoid writing test src twice
    fn lex_checked(src: &[u8]) -> LexOutput {
        let out = lex(src);
        assert_tiles(src, &out);
        out
    }

    /// Helper used to help prove every byte belongs to exactly one token
    fn assert_tiles(src: &[u8], out: &LexOutput) {
        let mut pos = if src.starts_with(&[0xEF, 0xBB, 0xBF]) {
            3
        } else {
            0
        };
        let (last, rest) = out
            .tokens
            .split_last()
            .expect("token stream is empty. Expected at least Eof");
        for (index, t) in rest.iter().enumerate() {
            assert_ne!(
                t.kind,
                TokenKind::Eof,
                "token {index}: Eof before the end of the stream: {t:?}"
            );
            assert!(t.span.start < t.span.end, "token {index} is empty: {t:?}");
            assert_eq!(
                t.span.start, pos,
                "token {index}: gap or overlap before {t:?}"
            );
            pos = t.span.end;
        }
        assert_eq!(last.kind, TokenKind::Eof, "last token {last:?} is not Eof");
        assert_eq!(last.span.start, pos, "gap or overlap before Eof");
        assert_eq!(
            last.span.start, last.span.end,
            "last token Eof is not empty"
        );
        assert_eq!(pos as usize, src.len(), "tokens do not reach EOF");
    }

    /// Helper used to compare whole streams instead of token by token
    fn token_kinds_spans(out: &LexOutput) -> Vec<(TokenKind, Span)> {
        out.tokens.iter().map(|t| (t.kind, t.span)).collect()
    }

    /// Helper used to compare whole streams instead of error by error
    fn error_kinds_spans(out: &LexOutput) -> Vec<(LexErrorKind, Span)> {
        out.errors.iter().map(|e| (e.kind, e.span)).collect()
    }

    /// Small constructor to eliminate noise
    fn span(start: u32, end: u32) -> Span {
        Span { start, end }
    }

    /// B9 exact: only end-of-file token
    #[test]
    fn empty_file_lexes_to_eof_only() {
        let out = lex_checked(b"");
        assert_eq!(token_kinds_spans(&out), vec![(TokenKind::Eof, span(0, 0))]);
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// I2 exact. Also A1 related
    #[test]
    fn bom() {
        let out = lex_checked(b"\xEF\xBB\xBF");
        assert_eq!(token_kinds_spans(&out), vec![(TokenKind::Eof, span(3, 3))]);
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// B1-adjacent: B1 proper needs identifiers
    #[test]
    fn whitespace_space_only() {
        let out = lex_checked(b" ");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Whitespace, span(0, 1)),
                (TokenKind::Eof, span(1, 1))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// B10 exact: space, LF, tab is one whitespace token
    #[test]
    fn whitespace_space_linefeed_tab() {
        let out = lex_checked(b" \n\t");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Whitespace, span(0, 3)),
                (TokenKind::Eof, span(3, 3))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// B5 reduced: full form 'a␍b' needs identifiers
    #[test]
    fn barecr() {
        let out = lex_checked(b"\r");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BareCr, span(0, 1)),
                (TokenKind::Eof, span(1, 1))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::BareCarriageReturn, span(0, 1))]
        );
        assert!(out.lit_map.is_empty());
    }

    /// B5 reduced + J2: report once per file, still emit token per BareCR
    #[test]
    fn double_barecr() {
        let out = lex_checked(b"\r\r");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BareCr, span(0, 1)),
                (TokenKind::BareCr, span(1, 2)),
                (TokenKind::Eof, span(2, 2))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::BareCarriageReturn, span(0, 1))]
        );
        assert!(out.lit_map.is_empty());
    }

    /// A3/B5-flavoured: bare CR splits the run; no empty whitespace token
    #[test]
    fn leading_barecr() {
        let out = lex_checked(b"\r ");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BareCr, span(0, 1)),
                (TokenKind::Whitespace, span(1, 2)),
                (TokenKind::Eof, span(2, 2))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::BareCarriageReturn, span(0, 1))]
        );
        assert!(out.lit_map.is_empty());
    }

    /// A3/B5-flavoured: bare CR splits the run; no empty whitespace token
    #[test]
    fn trailing_barecr() {
        let out = lex_checked(b" \r");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Whitespace, span(0, 1)),
                (TokenKind::BareCr, span(1, 2)),
                (TokenKind::Eof, span(2, 2))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::BareCarriageReturn, span(1, 2))]
        );
        assert!(out.lit_map.is_empty());
    }

    /// B4 reduced: CLRF is whitespace, one token. full B4 also checks line-counting claim
    #[test]
    fn crlf() {
        let out = lex_checked(b"\r\n");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Whitespace, span(0, 2)),
                (TokenKind::Eof, span(2, 2))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// B6 reduced: covers "CR CR LF" error, full B6 needs identifiers
    #[test]
    fn crcrlf() {
        let out = lex_checked(b"\r\r\n");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BareCr, span(0, 1)),
                (TokenKind::Whitespace, span(1, 3)),
                (TokenKind::Eof, span(3, 3))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::BareCarriageReturn, span(0, 1))]
        );
        assert!(out.lit_map.is_empty());
    }
}
