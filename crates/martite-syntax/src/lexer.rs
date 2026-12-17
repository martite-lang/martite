//! The lexer: turns source bytes into tokens and error reports (G1, G6.3).

use std::{collections::HashMap, fmt};

use crate::{
    keyword::Keyword,
    span::Span,
    token::{DocTag, HabitKind, LitInfo, Token, TokenIdx, TokenKind},
};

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

    /// Report a bare CR, subject to the once-per-file rule (J2)
    fn report_bare_cr(&mut self, cr_start: usize) {
        // bare CR
        if !self.cr_reported {
            self.out.push_error(LexError {
                kind: LexErrorKind::BareCarriageReturn,
                span: self.span_from(cr_start),
            });
            self.cr_reported = true;
        }
    }

    fn run(&mut self) {
        while let Some(b) = self.peek() {
            match b {
                b' ' | b'\t' | b'\n' | b'\r' => self.scan_whitespace(),
                b'/' => self.scan_slash(), // line comment, block comment, or habit '/'
                b'a'..=b'z' | b'A'..=b'Z' | b'_' => self.scan_ident(),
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

    fn scan_ident(&mut self) {
        let start = self.pos;
        self.pos += 1;

        while let Some(b) = self.peek() {
            match b {
                b'a'..=b'z' | b'A'..=b'Z' | b'_' | b'0'..=b'9' => {
                    self.pos += 1;
                }
                _ => {
                    break;
                }
            }
        }

        let word = &self.src[start..self.pos];
        let kind = match word {
            b"_" => TokenKind::Underscore,
            _ => Keyword::lookup(word).map_or(TokenKind::Identifier, TokenKind::Keyword),
        };
        self.out.push_token(kind, self.span_from(start));
    }

    fn scan_operator_or_other(&mut self) {
        todo!()
    }

    fn scan_slash(&mut self) {
        match self.peek_at(1) {
            Some(b'*') => self.scan_block_comment(),
            Some(b'/') => self.scan_line_comment(),
            _ => {
                // habit token '/'
                let start = self.pos;
                self.pos += 1;
                self.out
                    .push_token(TokenKind::Habit(HabitKind::Slash), self.span_from(start));
            }
        }
    }

    fn scan_block_comment(&mut self) {
        let start = self.pos;
        self.pos += 2;
        let mut depth: usize = 1;

        while let Some(b) = self.peek() {
            match b {
                b'/' if self.peek_at(1) == Some(b'*') => {
                    // block comment start
                    depth += 1;
                    self.pos += 2;
                }
                b'*' if self.peek_at(1) == Some(b'/') => {
                    // block comment end
                    depth -= 1;
                    self.pos += 2;
                    if depth == 0 {
                        self.out
                            .push_token(TokenKind::BlockComment, self.span_from(start));
                        return;
                    }
                }
                b'\r' if self.peek_at(1) == Some(b'\n') => self.pos += 2, // CRLF
                b'\r' => {
                    // bare CR, advance pos and report once
                    let cr_start = self.pos;
                    self.pos += 1;
                    self.report_bare_cr(cr_start);
                }
                _ => self.pos += 1,
            }
        }
        // if reached here, block comment did not terminate correctly
        self.out
            .push_token(TokenKind::UnterminatedBlockComment, self.span_from(start));
        self.out.push_error(LexError {
            kind: LexErrorKind::UnterminatedBlockComment,
            span: self.span_from(start),
        });
    }

    fn scan_line_comment(&mut self) {
        let start = self.pos;

        // classify type
        let doc_tag = match self.peek_at(2) {
            Some(b'!') => {
                self.pos += 3;
                DocTag::FileDoc
            }
            Some(b'/') if self.peek_at(3) != Some(b'/') => {
                self.pos += 3;
                DocTag::ItemDoc
            }
            _ => {
                self.pos += 2;
                DocTag::Ordinary
            }
        };

        // scan in comment until next character is None, \n or \r
        while let Some(b) = self.peek() {
            if matches!(b, b'\r' | b'\n') {
                break;
            }
            self.pos += 1;
        }
        self.out
            .push_token(TokenKind::LineComment(doc_tag), self.span_from(start));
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
                        self.report_bare_cr(cr_start);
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
mod tests;
