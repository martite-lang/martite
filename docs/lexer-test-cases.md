# Lexer test cases

Inputs and the tokens they should produce, derived from `Martite_kernel_grammar.md` sections G1 and G6 as they stood on 2026-12-15. They are written in words, not as code, so they prescribe behaviour and leave the design of the lexer open. Where this file and the spec disagree, the spec wins — and the disagreement is worth reporting.

## How to read the cases

- **Notation for invisible characters:** `␊` is a line feed (byte 0A), `␍` is a carriage return (byte 0D), `␉` is a tab (byte 09). An ordinary space is written as a space.
- **Inputs end where they are shown to end.** There is no hidden trailing newline unless a `␊` is written.
- **Whitespace tokens are left out of the expected lists** unless the case is about whitespace. They are still there: every byte belongs to a token.
- **"Bytes" means bytes.** Offsets and lengths count bytes from the start of the file, starting at 0. A span "2–5" starts at byte 2 and ends just before byte 5.
- **Kind names are descriptive.** "Identifier", "keyword", "integer", "malformed literal" and so on follow the table in G6.1; your lexer may name them differently.
- **Case numbers** (A1, C17, …) are there so a test, a question or a review comment can point at one case.

---

## A. Whole-file checks

These apply to every input, including every other case in this file.

| # | Check | From |
|---|---|---|
| A1 | The first token starts at byte 0 (or byte 3, after a leading byte-order mark). Each token starts exactly where the previous one ended. The last token ends at the end of the file. | G0, G6.1 |
| A2 | Joining the text of all tokens, in order, gives back the file exactly (minus a leading byte-order mark). | G0 |
| A3 | No token is empty, except whatever marks the end of the file. | — |
| A4 | After filtering, the stream contains no whitespace and no comments. | G0 |
| A5 | The lexer finishes, without crashing, on any sequence of bytes at all: random bytes, an empty file, a file that is one enormous token. | G1.1 |
| A6 | No span ever starts or ends in the middle of a multi-byte character. | G1.1 |

### The three example programs

Each should lex with no errors.

| # | File | Size | Line comments | Tokens after filtering | Of which |
|---|---|---|---|---|---|
| A7 | `examples/passthrough.mrt` | 152 bytes | 1 | 22 | 4 keywords, 8 identifiers, 10 punctuation, no integers |
| A8 | `examples/blinky.mrt` | 235 bytes | 1 | 45 | 6 keywords, 16 identifiers, 3 integers, 20 punctuation |
| A9 | `examples/freerun.mrt` | 397 bytes | 4 | 40 | 5 keywords, 14 identifiers, 3 integers, 18 punctuation |

- **A7 in full.** After filtering, `passthrough.mrt` is exactly: `entity` `Top` `{` `in` `sw` `:` `u4` `,` `out` `led` `:` `u4` `,` `}` `impl` `Top` `{` `led` `=` `sw` `;` `}`. The keywords are `entity`, `in`, `out`, `impl`. `u4` is an identifier.
- **A7's comment.** The first line is one ordinary line comment, 74 bytes long. It contains `"hello, world"`; the quotes mean nothing inside a comment.
- **A8's identifiers.** `clock`, `reset`, `bit`, `u27` and `next` are identifiers, not keywords. That includes the second `reset`, in `reg count: u27 reset 0;`.
- **A8 and A9's integers** are `0`, `1u27` (value 1, width 27) and `26`.
- **A9's comments.** The four comment lines contain backticks, `<=`, `=` and `;`. All of it is comment text.

---

## B. Whitespace and line endings (G1.2)

| # | Input | Expected | Why |
|---|---|---|---|
| B1 | `a b` | identifier `a`, whitespace (1 byte), identifier `b` | Space separates tokens |
| B2 | `a␉b` | identifier, whitespace, identifier | Tab is whitespace |
| B3 | `a␊b` | identifier, whitespace, identifier; `b` is on line 2 | Line feed breaks the line |
| B4 | `a␍␊b` | `a` at 0–1, whitespace at 1–3, `b` at 3–4; `b` is on line 2, not line 3 | A CR LF pair is whitespace and counts as one line break |
| B5 | `a␍b` | identifier `a`, a bare-carriage-return error at byte 1, identifier `b` | A CR not followed by LF is an error, never whitespace |
| B6 | `a␍␍␊b` | `a`, bare-CR error at byte 1, whitespace at 2–4 (the CR LF pair), `b` | Only the first CR is bare |
| B7 | `a␍b␍c` | three identifiers and two bare CRs, but the error is reported once, at byte 1 | "Report once per file" |
| B8 | `a`, a form feed (byte 0C), `b` | identifier, unexpected-character error, identifier | Form feed is not whitespace. Same for vertical tab (byte 0B) |
| B9 | (an empty file) | no tokens, or only the end-of-file marker | — |
| B10 | ` ␊␉` | whitespace only | — |

The message for B5 to B7 is "bare carriage return; use LF or CRLF line endings".

---

## C. Comments (G1.3)

### Line comments

| # | Input | Expected | Why |
|---|---|---|---|
| C1 | `// hello` | one line comment, 8 bytes, ending at the end of the file | A comment on the last line needs no newline |
| C2 | `// hello␊x` | line comment (8 bytes), whitespace, identifier `x` | The line feed is not part of the comment |
| C3 | `// hello␍␊x` | line comment (8 bytes, the same text as C2), whitespace (2 bytes), identifier `x` | The comment never contains the CR |
| C4 | `// a␍x` | line comment `// a` (4 bytes), bare-CR error, identifier `x` | A CR ends the comment; `x` is code, not comment |
| C5 | `//` | one empty line comment, 2 bytes | — |
| C6 | `x // c` | identifier, whitespace, line comment | — |
| C7 | `// /* not a block␊x` | line comment, whitespace, identifier `x` | `/*` inside a line comment means nothing |
| C8 | `// "quote␊x` | line comment, whitespace, identifier `x` | `"` inside a comment means nothing |
| C9 | `// café` | one line comment, 8 bytes (not 7) | `é` is two bytes; spans count bytes |

### Doc comments

Doc comments are still line comments; the lexer only tags them.

| # | Input | Tag | Why |
|---|---|---|---|
| C10 | `/// text` | item doc | Exactly three slashes |
| C11 | `///` | item doc | Exactly three slashes, with nothing after |
| C12 | `//// divider` | ordinary | A fourth slash makes it ordinary |
| C13 | `//! text` | file doc | — |
| C14 | `//!` | file doc | — |
| C15 | `//!! text` | file doc | `//!` followed by any text |
| C16 | `// text` | ordinary | — |

### Block comments

| # | Input | Expected | Why |
|---|---|---|---|
| C17 | `/* a */` | one block comment, 7 bytes | — |
| C18 | `/**/` | one empty block comment, 4 bytes | — |
| C19 | `/***/` | one block comment, 5 bytes | The middle `*` is body; the last two characters close |
| C20 | `/* a /* b */ c */` | one block comment, 17 bytes | Block comments nest |
| C21 | `/* a /* b */ c` | an unterminated-block-comment error reported at byte 0, running to the end of the file | Reported at the outermost opener, not at the end |
| C22 | `x /* a /* b` | identifier `x`, whitespace, unterminated-comment error reported at byte 2 | Outermost opener again |
| C23 | `/*/` | unterminated-comment error at byte 0 | The opener is consumed first; the last `/` is body, so nothing closes |
| C24 | `/*/ */` | one block comment, 6 bytes | Same opener rule; the final `*/` closes |
| C25 | `/*/*/` | unterminated-comment error at byte 0 | Opener, then a second opener, then `/` as body: depth 2 at the end |
| C26 | `/* // */ x` | block comment (8 bytes), whitespace, identifier `x` | `//` inside a block comment means nothing |
| C27 | `/* " */ x` | block comment, whitespace, identifier `x` | `"` inside a comment means nothing |
| C28 | `a/* */b` | identifier `a`, block comment, identifier `b` | A comment separates tokens |
| C29 | `/* */ */` | block comment (5 bytes), whitespace, then `*` and `/` as two habit tokens | Outside a comment, `*/` is not one token |
| C30 | `/** doc */` and `/*! doc */` | ordinary block comments | Doc comments are line-only |
| C31 | `/* one␍␊two */` | one block comment containing the CR LF; one line break inside it | — |
| C32 | `/* café */` | one block comment, 11 bytes (not 10) | Byte spans |
| C33 | `/* a␍b */` | one block comment, 9 bytes, and one bare-CR report pointing at byte 4 | The comment stays one token; the error is reported beside the tokens |

---

## D. Identifiers and keywords (G1.4, G1.5)

| # | Input | Expected | Why |
|---|---|---|---|
| D1 | `count` | identifier | — |
| D2 | `_x`, `__`, `x1`, `a_b_c`, `X` | each one identifier | — |
| D3 | `_` | the underscore token, not an identifier | A bare `_` is reserved |
| D4 | `_ _` | two underscore tokens (with whitespace between) | — |
| D5 | `reg` | keyword | — |
| D6 | `register` | one identifier | The whole word is read first, then looked up |
| D7 | `Reg`, `REG` | identifiers | Lookup is case-sensitive |
| D8 | `self` and `Self` | both keywords | Both are in the table |
| D9 | `SELF` | identifier | — |
| D10 | each of the 47 words in G6.2 | a keyword, in its class | Loop over the table |
| D11 | `bit`, `clock`, `reset`, `u8`, `u27`, `next`, `init` | identifiers | Deliberately not keywords |
| D12 | `mut`, `async`, `await`, `dyn`, `move`, `ref`, `static` | habit keywords | — |
| D13 | `abstract`, `yield`, `box`, `final` | identifiers | Rust's reserved-for-later words are not reserved here |
| D14 | `if_`, `else9`, `entityx`, `inx`, `iffy` | identifiers | A keyword followed by more letters is not a keyword |
| D15 | `_mrt_n42`, `wire`, `module`, `uart_rx` | identifiers | The lexer accepts them; name resolution rejects them later |
| D16 | `a.next` | identifier `a`, `.`, identifier `next` | — |
| D17 | `café` | identifier `caf`, then an unexpected-character error over the two bytes of `é` | Identifiers are ASCII |

---

## E. Integer literals (G1.6)

### Well-formed

| # | Input | Value | Width |
|---|---|---|---|
| E1 | `0` | 0 | none |
| E2 | `007` | 7 | none (decimal; there is no octal) |
| E3 | `1_000_000` | 1000000 | none |
| E4 | `1_0_0` | 100 | none (any placement between digits is legal) |
| E5 | `0x3F` and `0x3f` | 63 | none |
| E6 | `0xDE_AD` | 57005 | none |
| E7 | `0xdeadBEEF` | 3735928559 | none |
| E8 | `0b1010_1100` | 172 | none |
| E9 | `0b1_0_0_1_0_1_0_1` | 149 | none |
| E10 | `5u8` | 5 | 8 |
| E11 | `0x3Fu8` | 63 | 8 |
| E12 | `1_000u16` | 1000 | 16 |
| E13 | `0b1_010_01u6` | 41 | 6 |
| E14 | `1u27` | 1 | 27 |
| E15 | `300u8` | 300 | 8 (well-formed here; the type checker rejects it later) |
| E16 | `340282366920938463463374607431768211456` | exactly 2 to the power 128 | none |
| E17 | `0x1_0000_0000_0000_0000_0000_0000_0000_0000` | the same value as E16 | none |
| E18 | `5u99999999999999999999` | 5 | well-formed here; the width must be read without overflow, and the checker rejects it later |

E16 and E17 are one more than the largest 128-bit unsigned value. They check that values are exact at any size.

### Around literals

| # | Input | Expected | Why |
|---|---|---|---|
| E19 | `-5` | `-`, integer 5 | There are no negative literals |
| E20 | `1+2` | integer, `+`, integer | — |
| E21 | `x[11:4]` | `x`, `[`, integer 11, `:`, integer 4, `]` | — |
| E22 | `1.5` | integer 1, `.`, integer 5 | The lexing is plain; the parser gives the floating-point message |
| E23 | `1..5` | integer 1, `..`, integer 5 | — |
| E24 | `_1000` | one identifier | It starts with an underscore, not a digit |

### Malformed

Each of these is **one** malformed-literal token covering the whole run. It is never a literal followed by an identifier.

| # | Input | Message |
|---|---|---|
| E25 | `5abc` | unknown literal suffix `abc` |
| E26 | `0b102` | invalid digit `2` in binary literal |
| E27 | `0xFG` | invalid digit `G` in hex literal |
| E28 | `5u` | missing width after `u` |
| E29 | `0X1F` | uppercase `0X`; write `0x` |
| E30 | `0B1` | the same idea for `0B` |
| E31 | `0o17` | octal literals do not exist; use hex or binary |
| E32 | `1e3` | unknown literal suffix |
| E33 | `8u8x` | unknown literal suffix |
| E34 | `1__000` | underscore must separate digits |
| E35 | `1000_` | underscore must separate digits |
| E36 | `0x_FF` | underscore must separate digits |
| E37 | `0x___`, `0x`, `0b` | no digits after the prefix |
| E38 | `1_u8` and `0x1F_u8` | underscore must separate digits |
| E39 | `5u0` | width must be at least 1 |
| E40 | `5u08` | width may not have a leading zero |
| E41 | `5u1_6` | no underscores in a width |

| # | Input | Expected | Why |
|---|---|---|---|
| E42 | `5abc def` | malformed literal `5abc`, whitespace, identifier `def` | Lexing carries on normally after an error |

---

## F. Operators and longest match (G1.7)

The lexer always takes the longest token that matches. Operands are identifiers unless shown otherwise.

- **F1.** `a&b` is `a`, `&`, `b`.
- **F2.** `a&&b` is `a`, `&&`, `b`.
- **F3.** `a&&&b` is `a`, `&&`, `&`, `b`.
- **F4.** `a|b` is `a`, `|`, `b`. `a||b` is `a`, `||`, `b`. `a|||b` is `a`, `||`, `|`, `b`.
- **F5.** `a=b` is `a`, `=`, `b`. `a==b` is `a`, `==`, `b`. `a===b` is `a`, `==`, `=`, `b`.
- **F6.** `!a` is `!`, `a`. `!!a` is `!`, `!`, `a`. `a!=b` is `a`, `!=`, `b`. `a!==b` is `a`, `!=`, `=`, `b`.
- **F7.** `a<b`, `a<=b`, `a<<b` each have one operator. `a<<=b` is `a`, `<<`, `=`, `b`. `a<<<b` is `a`, `<<`, `<`, `b`.
- **F8.** `a>b`, `a>=b`, `a>>b` each have one operator. `a>>=b` is `a`, `>>`, `=`, `b`. `a>>>b` is `a`, `>>`, `>`, `b`.
- **F9.** `a<=>b` is `a`, `<=`, `>`, `b`.
- **F10.** `a=>b` is `a`, the habit token `=>`, `b`. `a==>b` is `a`, `==`, `>`, `b`. `a=<b` is `a`, `=`, `<`, `b`.
- **F11.** `a->b` is `a`, the habit token `->`, `b`. `a-->b` is `a`, `-`, `->`, `b`. `a<-b` is `a`, `<`, `-`, `b`.
- **F12.** `a:b` is `a`, `:`, `b`. `a::b` is `a`, `::`, `b`. `a:::b` is `a`, `::`, `:`, `b`.
- **F13.** `a.b` is `a`, `.`, `b`. `a..b` is `a`, the habit token `..`, `b`. `a...b` is `a`, `..`, `.`, `b`. `a..=b` is `a`, `..`, `=`, `b`.
- **F14.** `a+-b` is `a`, `+`, `-`, `b`. `a=-b` is `a`, `=`, `-`, `b`. `a^b` is `a`, `^`, `b`.
- **F15.** `a/b` is `a`, the habit token `/`, `b`. `a / / b` has two `/` tokens.
- **F16.** `a//b` is `a` followed by the line comment `//b`. `a/*b*/c` is `a`, a block comment, `c`.
- **F17.** `x.zext::<16>()` is nine tokens: `x`, `.`, `zext`, `::`, `<`, integer 16, `>`, `(`, `)`.
- **F18.** `count.next = count + 1u27;` is eight tokens: `count`, `.`, `next`, `=`, `count`, `+`, integer (1, width 27), `;`.
- **F19.** `{a, b, c}` is seven tokens: `{`, `a`, `,`, `b`, `,`, `c`, `}`.
- **F20.** Each of `(`, `)`, `[`, `]`, `{`, `}`, `,`, `;`, `:`, `.`, `=` on its own is one structure token.

---

## G. Habit tokens (G1.7)

Tokens Martite does not use. The lexer recognises them so the parser can reject them with a helpful message. None of these is a lexical error.

| # | Input | Expected |
|---|---|---|
| G1 | `~a` | habit token `~`, identifier |
| G2 | `a * b` | identifier, habit token `*`, identifier |
| G3 | `a % b` | identifier, habit token `%`, identifier |
| G4 | `c ? a : b` | identifier, habit token `?`, identifier, `:`, identifier |
| G5 | `#[allow(x)]` | seven tokens: habit token `#`, `[`, identifier `allow`, `(`, identifier `x`, `)`, `]` |
| G6 | `'a'` | habit token `'`, identifier `a`, habit token `'` |
| G7 | `'clk100` | habit token `'`, identifier `clk100` |
| G8 | `$display` | habit token `$`, identifier `display` |
| G9 | `a$b` | identifier, habit token `$`, identifier |
| G10 | `@(posedge clk)` | habit token `@`, `(`, identifier, identifier, `)` |
| G11 | a backtick followed by `define` | habit token (the backtick), identifier `define` |
| G12 | `\foo` | habit token `\`, identifier `foo` |

---

## H. Quoted runs (G1.7)

A double quote starts a quoted run: one token, with nothing inside it interpreted. The parser always rejects it; for the lexer it is an ordinary token.

| # | Input | Expected | Why |
|---|---|---|---|
| H1 | `"hello world"` | one quoted run, 13 bytes, terminated | — |
| H2 | `""` | one quoted run, 2 bytes | — |
| H3 | `"a // b" x` | quoted run (8 bytes), whitespace, identifier `x` | `//` inside a run means nothing |
| H4 | `"/* draft" x` | quoted run, whitespace, identifier `x` | `/*` inside a run means nothing |
| H5 | `"say \"hi\"" x` | one quoted run (12 bytes), whitespace, identifier `x` | A backslash skips the next character |
| H6 | `"a\\" x` | one quoted run (5 bytes), whitespace, identifier `x` | The first backslash skips the second; the quote then closes |
| H7 | `"abc␊x` | unterminated quoted run `"abc` (4 bytes), whitespace, identifier `x` | The run stops before the line ending |
| H8 | `"abc␍␊x` | unterminated quoted run (4 bytes), whitespace (2 bytes), identifier `x` | The same, with a Windows line ending |
| H9 | `"abc` | unterminated quoted run to the end of the file | — |
| H10 | `"café"` | one quoted run, 7 bytes, no other error | Non-ASCII text is allowed inside a run |
| H11 | `"a" "b"` | quoted run, whitespace, quoted run | — |
| H12 | `"a"b` | quoted run, identifier `b` | — |
| H13 | `"*/"` | one quoted run | `*/` inside a run means nothing |
| H14 | `"abc\␊x` | unterminated quoted run `"abc\` (5 bytes), whitespace, identifier `x`; no separate `\` token | A backslash at the end of the line is part of the run |

---

## I. Encoding (G1.1, G1.2)

| # | Input | Expected | Why |
|---|---|---|---|
| I1 | the three bytes EF BB BF, then `sig` | keyword `sig` at bytes 3–6; no token for the first three bytes | A leading byte-order mark is skipped |
| I2 | the three bytes EF BB BF and nothing else | no tokens | — |
| I3 | `a`, then EF BB BF, then `b` | identifier, unexpected-character error (3 bytes), identifier | The mark is only special at the very start |
| I4 | `é` | one unexpected-character error covering both bytes (C3 A9) | Non-ASCII outside a comment or quoted run |
| I5 | a four-byte character such as an emoji, outside a comment | one unexpected-character error covering all four bytes | Never split a character |
| I6 | the single byte FF | an invalid-UTF-8 error token, 1 byte | Outside a comment the bad bytes are their own token |
| I7 | `// `, then the byte FF | one line comment, 4 bytes, and one invalid-UTF-8 report pointing at byte 3 | Invalid UTF-8 is an error even inside a comment; the comment stays one token |
| I8 | the byte C3 followed by the end of the file | an invalid-UTF-8 error | A truncated character |
| I9 | a NUL byte (00), an escape (1B) or a delete (7F), outside a comment | an unexpected-character error | Control characters are not whitespace |
| I10 | `/* `, a form feed, ` */` | one block comment, no error | Control characters are allowed inside comments |
| I11 | `// café ☕` | one line comment, no error | Non-ASCII is allowed inside comments |

---

## J. Choices the spec leaves to the implementer

- **J1. How many tokens a run makes.** A stretch of several spaces may be one whitespace token or several, and several unexpected characters in a row may be one error or several. G6.1 describes whitespace as "a run". Either choice passes the whole-file checks; pick one and stay consistent.
- **J2. Bare carriage returns after the first.** "Reported once per file" means later ones produce no further report. They are still not whitespace (case B7).

Two questions that used to be listed here were decided on 2026-12-15 (U7 in the grammar spec) and are now ordinary cases: an error inside a token (C33, I7) and a quoted run ending in a backslash (H14).
