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

/// Type of habit
#[derive(Clone, Copy, Debug, PartialEq)]
enum HabitKind {
    Arrow,
    At,
    Backslash,
    Backtick,
    Dollar,
    DotDot,
    FatArrow,
    Hash,
    Percent,
    Question,
    Quote,
    Slash,
    Star,
    Tilde,
}

/// Keywords
#[derive(Clone, Copy, Debug, PartialEq)]
enum Keyword {
    // kernel
    Else,
    Entity,
    If,
    Impl,
    In,
    Let,
    Out,
    Reg,
    Sig,
    // reserved for later
    As,
    Assert,
    Break,
    Const,
    Continue,
    Crate,
    Domain,
    Enum,
    Extern,
    False,
    Fn,
    For,
    Inout,
    Inst,
    Loop,
    Match,
    Mem,
    Mod,
    Pub,
    Return,
    SelfValue,
    SelfType,
    Struct,
    Super,
    Trait,
    True,
    Type,
    Unsafe,
    Use,
    Where,
    While,
    // Habit keywords
    Async,
    Await,
    Dyn,
    Move,
    Mut,
    Ref,
    Static, // if you add anything after Static you MUST update ALL and its length!
}

impl Keyword {
    /// Every keyword, in the declaration order of the enum (G6.2: 9 kernel,
    /// 31 reserved for later, 7 habit keywords).
    const ALL: [Keyword; Keyword::Static as usize + 1] = [
        // kernel (9)
        Keyword::Else,
        Keyword::Entity,
        Keyword::If,
        Keyword::Impl,
        Keyword::In,
        Keyword::Let,
        Keyword::Out,
        Keyword::Reg,
        Keyword::Sig,
        // reserved for later (31)
        Keyword::As,
        Keyword::Assert,
        Keyword::Break,
        Keyword::Const,
        Keyword::Continue,
        Keyword::Crate,
        Keyword::Domain,
        Keyword::Enum,
        Keyword::Extern,
        Keyword::False,
        Keyword::Fn,
        Keyword::For,
        Keyword::Inout,
        Keyword::Inst,
        Keyword::Loop,
        Keyword::Match,
        Keyword::Mem,
        Keyword::Mod,
        Keyword::Pub,
        Keyword::Return,
        Keyword::SelfValue,
        Keyword::SelfType,
        Keyword::Struct,
        Keyword::Super,
        Keyword::Trait,
        Keyword::True,
        Keyword::Type,
        Keyword::Unsafe,
        Keyword::Use,
        Keyword::Where,
        Keyword::While,
        // habit keywords (7)
        Keyword::Async,
        Keyword::Await,
        Keyword::Dyn,
        Keyword::Move,
        Keyword::Mut,
        Keyword::Ref,
        Keyword::Static, // if you add anything after Static you MUST update the ALL length above!
    ];

    /// Check if word identifier is a keyword
    fn lookup(word: &[u8]) -> Option<Keyword> {
        match word {
            // kernel (9)
            b"else" => Some(Keyword::Else),
            b"entity" => Some(Keyword::Entity),
            b"if" => Some(Keyword::If),
            b"impl" => Some(Keyword::Impl),
            b"in" => Some(Keyword::In),
            b"let" => Some(Keyword::Let),
            b"out" => Some(Keyword::Out),
            b"reg" => Some(Keyword::Reg),
            b"sig" => Some(Keyword::Sig),
            // reserved for later (31)
            b"as" => Some(Keyword::As),
            b"assert" => Some(Keyword::Assert),
            b"break" => Some(Keyword::Break),
            b"const" => Some(Keyword::Const),
            b"continue" => Some(Keyword::Continue),
            b"crate" => Some(Keyword::Crate),
            b"domain" => Some(Keyword::Domain),
            b"enum" => Some(Keyword::Enum),
            b"extern" => Some(Keyword::Extern),
            b"false" => Some(Keyword::False),
            b"fn" => Some(Keyword::Fn),
            b"for" => Some(Keyword::For),
            b"inout" => Some(Keyword::Inout),
            b"inst" => Some(Keyword::Inst),
            b"loop" => Some(Keyword::Loop),
            b"match" => Some(Keyword::Match),
            b"mem" => Some(Keyword::Mem),
            b"mod" => Some(Keyword::Mod),
            b"pub" => Some(Keyword::Pub),
            b"return" => Some(Keyword::Return),
            b"self" => Some(Keyword::SelfValue),
            b"Self" => Some(Keyword::SelfType),
            b"struct" => Some(Keyword::Struct),
            b"super" => Some(Keyword::Super),
            b"trait" => Some(Keyword::Trait),
            b"true" => Some(Keyword::True),
            b"type" => Some(Keyword::Type),
            b"unsafe" => Some(Keyword::Unsafe),
            b"use" => Some(Keyword::Use),
            b"where" => Some(Keyword::Where),
            b"while" => Some(Keyword::While),
            // habit keywords (7)
            b"async" => Some(Keyword::Async),
            b"await" => Some(Keyword::Await),
            b"dyn" => Some(Keyword::Dyn),
            b"move" => Some(Keyword::Move),
            b"mut" => Some(Keyword::Mut),
            b"ref" => Some(Keyword::Ref),
            b"static" => Some(Keyword::Static),
            // Otherwise
            _ => None,
        }
    }

    fn text(self) -> &'static str {
        match self {
            Keyword::As => "as",
            Keyword::Assert => "assert",
            Keyword::Async => "async",
            Keyword::Await => "await",
            Keyword::Break => "break",
            Keyword::Const => "const",
            Keyword::Continue => "continue",
            Keyword::Crate => "crate",
            Keyword::Domain => "domain",
            Keyword::Dyn => "dyn",
            Keyword::Else => "else",
            Keyword::Entity => "entity",
            Keyword::Enum => "enum",
            Keyword::Extern => "extern",
            Keyword::False => "false",
            Keyword::Fn => "fn",
            Keyword::For => "for",
            Keyword::If => "if",
            Keyword::Impl => "impl",
            Keyword::In => "in",
            Keyword::Inout => "inout",
            Keyword::Inst => "inst",
            Keyword::Let => "let",
            Keyword::Loop => "loop",
            Keyword::Match => "match",
            Keyword::Mem => "mem",
            Keyword::Mod => "mod",
            Keyword::Move => "move",
            Keyword::Mut => "mut",
            Keyword::Out => "out",
            Keyword::Pub => "pub",
            Keyword::Ref => "ref",
            Keyword::Reg => "reg",
            Keyword::Return => "return",
            Keyword::SelfValue => "self",
            Keyword::SelfType => "Self",
            Keyword::Sig => "sig",
            Keyword::Static => "static",
            Keyword::Struct => "struct",
            Keyword::Super => "super",
            Keyword::Trait => "trait",
            Keyword::True => "true",
            Keyword::Type => "type",
            Keyword::Unsafe => "unsafe",
            Keyword::Use => "use",
            Keyword::Where => "where",
            Keyword::While => "while",
        }
    }
}

struct LitInfo {
    value: BigUint,
    width: Option<u32>, // the `uN` suffix, if present
}

/// Full listing of the kinds of Tokens that exist
#[derive(Clone, Copy, Debug, PartialEq)]
enum TokenKind {
    BareCr,
    BlockComment,
    Eof,
    Habit(HabitKind),
    Identifier,
    IntLit,
    Keyword(Keyword),
    LineComment(DocTag),
    Underscore,
    UnterminatedBlockComment,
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

    /// B1-exact
    #[test]
    fn identifiers_with_space() {
        let out = lex_checked(b"a b");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Identifier, span(0, 1)),
                (TokenKind::Whitespace, span(1, 2)),
                (TokenKind::Identifier, span(2, 3)),
                (TokenKind::Eof, span(3, 3))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// B2-exact
    #[test]
    fn identifiers_with_tab() {
        let out = lex_checked(b"a\tb");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Identifier, span(0, 1)),
                (TokenKind::Whitespace, span(1, 2)),
                (TokenKind::Identifier, span(2, 3)),
                (TokenKind::Eof, span(3, 3))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// B3-exact
    #[test]
    fn identifiers_with_lf() {
        let out = lex_checked(b"a\nb");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Identifier, span(0, 1)),
                (TokenKind::Whitespace, span(1, 2)),
                (TokenKind::Identifier, span(2, 3)),
                (TokenKind::Eof, span(3, 3))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// B4-exact
    #[test]
    fn identifiers_with_crlf() {
        let out = lex_checked(b"a\r\nb");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Identifier, span(0, 1)),
                (TokenKind::Whitespace, span(1, 3)),
                (TokenKind::Identifier, span(3, 4)),
                (TokenKind::Eof, span(4, 4))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// B5 exact
    #[test]
    fn identifiers_with_barecr() {
        let out = lex_checked(b"a\rb");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Identifier, span(0, 1)),
                (TokenKind::BareCr, span(1, 2)),
                (TokenKind::Identifier, span(2, 3)),
                (TokenKind::Eof, span(3, 3))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::BareCarriageReturn, span(1, 2))]
        );
        assert!(out.lit_map.is_empty());
    }

    /// B6 exact
    #[test]
    fn identifiers_barecr_crlf() {
        let out = lex_checked(b"a\r\r\nb");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Identifier, span(0, 1)),
                (TokenKind::BareCr, span(1, 2)),
                (TokenKind::Whitespace, span(2, 4)),
                (TokenKind::Identifier, span(4, 5)),
                (TokenKind::Eof, span(5, 5))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::BareCarriageReturn, span(1, 2))]
        );
        assert!(out.lit_map.is_empty());
    }

    /// B7 exact
    #[test]
    fn identifiers_two_barecr() {
        let out = lex_checked(b"a\rb\rc");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Identifier, span(0, 1)),
                (TokenKind::BareCr, span(1, 2)),
                (TokenKind::Identifier, span(2, 3)),
                (TokenKind::BareCr, span(3, 4)),
                (TokenKind::Identifier, span(4, 5)),
                (TokenKind::Eof, span(5, 5))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::BareCarriageReturn, span(1, 2))]
        );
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

    /// C1 exact
    #[test]
    fn line_comment() {
        let out = lex_checked(b"// hello");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::Ordinary), span(0, 8)),
                (TokenKind::Eof, span(8, 8))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C2 exact
    #[test]
    fn line_comment_lf_identifier() {
        let out = lex_checked(b"// hello\nx");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::Ordinary), span(0, 8)),
                (TokenKind::Whitespace, span(8, 9)),
                (TokenKind::Identifier, span(9, 10)),
                (TokenKind::Eof, span(10, 10))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C3 exact
    #[test]
    fn line_comment_crlf_identifier() {
        let out = lex_checked(b"// hello\r\nx");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::Ordinary), span(0, 8)),
                (TokenKind::Whitespace, span(8, 10)),
                (TokenKind::Identifier, span(10, 11)),
                (TokenKind::Eof, span(11, 11))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C4 exact
    #[test]
    fn line_comment_barecr_identifier() {
        let out = lex_checked(b"// a\rx");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::Ordinary), span(0, 4)),
                (TokenKind::BareCr, span(4, 5)),
                (TokenKind::Identifier, span(5, 6)),
                (TokenKind::Eof, span(6, 6))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::BareCarriageReturn, span(4, 5))]
        );
        assert!(out.lit_map.is_empty());
    }

    /// C5 exact
    #[test]
    fn line_comment_empty() {
        let out = lex_checked(b"//");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::Ordinary), span(0, 2)),
                (TokenKind::Eof, span(2, 2))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C10 exact
    #[test]
    fn line_comment_itemdoc() {
        let out = lex_checked(b"/// text");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::ItemDoc), span(0, 8)),
                (TokenKind::Eof, span(8, 8))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C11 exact
    #[test]
    fn line_comment_itemdoc_empty() {
        let out = lex_checked(b"///");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::ItemDoc), span(0, 3)),
                (TokenKind::Eof, span(3, 3))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C12 exact
    #[test]
    fn line_comment_four_slashes() {
        let out = lex_checked(b"//// divider");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::Ordinary), span(0, 12)),
                (TokenKind::Eof, span(12, 12))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C13 exact
    #[test]
    fn line_comment_filedoc() {
        let out = lex_checked(b"//! text");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::FileDoc), span(0, 8)),
                (TokenKind::Eof, span(8, 8))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C14 exact
    #[test]
    fn line_comment_filedoc_empty() {
        let out = lex_checked(b"//!");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::FileDoc), span(0, 3)),
                (TokenKind::Eof, span(3, 3))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C15 exact
    #[test]
    fn line_comment_filedoc_bangbang() {
        let out = lex_checked(b"//!! text");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::FileDoc), span(0, 9)),
                (TokenKind::Eof, span(9, 9))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C16 exact
    #[test]
    fn line_comment_ordinary() {
        let out = lex_checked(b"// text");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::LineComment(DocTag::Ordinary), span(0, 7)),
                (TokenKind::Eof, span(7, 7))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C17 exact
    #[test]
    fn block_comment() {
        let out = lex_checked(b"/* a */");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BlockComment, span(0, 7)),
                (TokenKind::Eof, span(7, 7))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C18 exact
    #[test]
    fn empty_block_comment() {
        let out = lex_checked(b"/**/");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BlockComment, span(0, 4)),
                (TokenKind::Eof, span(4, 4))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C19 exact
    #[test]
    fn block_comment_of_asterisk() {
        let out = lex_checked(b"/***/");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BlockComment, span(0, 5)),
                (TokenKind::Eof, span(5, 5))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C20 exact
    #[test]
    fn nested_block_comment() {
        let out = lex_checked(b"/* a /* b */ c */");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BlockComment, span(0, 17)),
                (TokenKind::Eof, span(17, 17))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C21 exact
    #[test]
    fn unterminated_block_comment() {
        let out = lex_checked(b"/* a /* b */ c");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::UnterminatedBlockComment, span(0, 14)),
                (TokenKind::Eof, span(14, 14))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::UnterminatedBlockComment, span(0, 14))]
        );
        assert!(out.lit_map.is_empty());
    }

    /// C31 exact
    #[test]
    fn block_comment_with_crlf() {
        let out = lex_checked(b"/* one\r\ntwo */");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BlockComment, span(0, 14)),
                (TokenKind::Eof, span(14, 14))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C32 exact
    #[test]
    fn block_comment_with_nonascii() {
        let out = lex_checked("/* café */".as_bytes());
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BlockComment, span(0, 11)),
                (TokenKind::Eof, span(11, 11))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// C33 exact
    #[test]
    fn block_comment_with_barecr() {
        let out = lex_checked(b"/* a\rb */");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::BlockComment, span(0, 9)),
                (TokenKind::Eof, span(9, 9))
            ]
        );
        assert_eq!(
            error_kinds_spans(&out),
            vec![(LexErrorKind::BareCarriageReturn, span(4, 5))]
        );
        assert!(out.lit_map.is_empty());
    }

    /// D2
    #[test]
    fn identifiers() {
        for src in [&b"_x"[..], b"__", b"x1", b"a_b_c", b"X"] {
            let out = lex_checked(src);
            assert_eq!(
                token_kinds_spans(&out),
                vec![
                    (TokenKind::Identifier, span(0, src.len() as u32)),
                    (TokenKind::Eof, span(src.len() as u32, src.len() as u32))
                ],
                "input: {}",
                String::from_utf8_lossy(src),
            );
            assert!(out.errors.is_empty());
            assert!(out.lit_map.is_empty());
        }
    }

    /// D3 exact
    #[test]
    fn underscore() {
        let out = lex_checked(b"_");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Underscore, span(0, 1)),
                (TokenKind::Eof, span(1, 1))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// D4 exact
    #[test]
    fn underscores_with_space() {
        let out = lex_checked(b"_ _");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Underscore, span(0, 1)),
                (TokenKind::Whitespace, span(1, 2)),
                (TokenKind::Underscore, span(2, 3)),
                (TokenKind::Eof, span(3, 3))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }

    /// D10
    ///
    /// The code Keyword set is exactly the 47 words of G6.2.
    /// Set equality needs both directions, hence two loops
    ///
    /// The first loop walks the code's keywords and checks each against the spec
    ///
    /// The second loop walks the spec's words and checks each lexes as a keyword.
    #[test]
    fn keyword_table_check() {
        // Typed in from G6.2, not derived from the code, so the test has an
        // independent source. Laid out row for row so the two can be
        // compared by eye.
        #[rustfmt::skip]
        const SPEC_WORDS: [&str; 47] = [
            // kernel (9)
            "else", "entity", "if", "impl", "in", "let", "out", "reg", "sig",
            // reserved for later (31)
            "as", "assert", "break", "const", "continue", "crate", "domain", "enum", "extern", "false",
            "fn", "for", "inout", "inst", "loop", "match", "mem", "mod", "pub", "return",
            "self", "Self", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
            "while",
            // habit keywords (7)
            "async", "await", "dyn", "move", "mut", "ref", "static",
        ];

        // Same count on both sides: catches a word added to the spec list but not to ALL.
        assert_eq!(SPEC_WORDS.len(), Keyword::ALL.len());

        for (index, kw) in Keyword::ALL.into_iter().enumerate() {
            // Code -> spec: ALL[i] is spelled as the i-th word of G6.2, so the
            // code has the same words in the same order as the spec.
            assert_eq!(
                kw.text(),
                SPEC_WORDS[index],
                "Keyword::ALL[{index}] is not word {index} of G6.2"
            );
            // ALL[i] is the i-th enum variant. This rules out a duplicated or skipped
            // entry in ALL, which the compiler does not check.
            assert_eq!(
                kw as usize, index,
                "Keyword::ALL[{index}] is {kw:?}, out of declaration order"
            );
            // `text` and `lookup` agree: a keyword's spelling looks up to the same keyword.
            let src = kw.text().as_bytes();
            let len = src.len() as u32;
            assert_eq!(
                Keyword::lookup(src),
                Some(kw),
                "keyword {:?} / {:?} does not round-trip",
                kw,
                kw.text(),
            );
            // The spelling goes through the real lexer and comes out as one keyword
            // token covering the whole word.
            let out = lex_checked(src);
            assert_eq!(
                token_kinds_spans(&out),
                vec![
                    (TokenKind::Keyword(kw), span(0, len)),
                    (TokenKind::Eof, span(len, len))
                ],
                "input: {kw:?}"
            );
            assert!(out.errors.is_empty());
            assert!(out.lit_map.is_empty());
        }

        // Spec -> code: every spec word lexes as a keyword...
        for word in SPEC_WORDS {
            let src = word.as_bytes();
            let out = lex_checked(src);
            let TokenKind::Keyword(k) = out.tokens[0].kind else {
                panic!("{word:?} did not lex as a keyword: {:?}", out.tokens[0]);
            };
            // ...and as the keyword with exactly that spelling, not some other keyword.
            assert_eq!(k.text(), word);
            assert!(out.errors.is_empty());
            assert!(out.lit_map.is_empty());
        }
    }

    /// F15
    #[test]
    fn habit_token_slash() {
        let out = lex_checked(b"a/b");
        assert_eq!(
            token_kinds_spans(&out),
            vec![
                (TokenKind::Identifier, span(0, 1)),
                (TokenKind::Habit(HabitKind::Slash), span(1, 2)),
                (TokenKind::Identifier, span(2, 3)),
                (TokenKind::Eof, span(3, 3))
            ]
        );
        assert!(out.errors.is_empty());
        assert!(out.lit_map.is_empty());
    }
}
