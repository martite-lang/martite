//! Lexer and parser for the Martite hardware description language.
//!
//! The specification is `Martite_kernel_grammar.md` at the repository root:
//! section G1 defines the lexical structure, and section G6 lists every token
//! kind, the keyword table and the scanning rules in one place.

mod keyword;
mod lexer;
mod span;
mod token;

pub use lexer::{LexErrorKind, LexOutput, lex};
pub use token::TokenIdx;
