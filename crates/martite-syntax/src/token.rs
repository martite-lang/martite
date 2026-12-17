//! Tokens and their kinds (G6.1).

use num_bigint::BigUint;

use crate::{keyword::Keyword, span::Span};

/// Type of documentation
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum DocTag {
    FileDoc, // begins with `//!`
    Ordinary,
    ItemDoc, // exactly `///`
}

/// Type of habit
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum HabitKind {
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
    Quote, // ' not double-quote
    Slash,
    Star,
    Tilde,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub(crate) struct LitInfo {
    pub(crate) value: BigUint,
    pub(crate) width: Option<u32>, // the `uN` suffix, if present
}

/// Full listing of the kinds of Tokens that exist
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(crate) enum TokenKind {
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

#[derive(Clone, Copy, Debug)]
pub(crate) struct Token {
    pub(crate) kind: TokenKind,
    pub(crate) span: Span,
}

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
pub struct TokenIdx(pub u32);
