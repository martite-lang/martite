# Writing the lexer: where to start

Notes from 2026-12-15, for picking the work up again. The lexer is being written by hand, as a learning exercise, against the grammar spec. Nothing here is a rule: the spec is `Martite_kernel_grammar.md`, and where these notes and the spec disagree, the spec wins.

## What exists

- **Workspace:** `Cargo.toml` at the repository root; Rust 2024 edition; version `0.0.1`.
- **`crates/martite-syntax/`:** the library crate where the lexer goes. `src/lib.rs` is empty apart from a comment.
- **`crates/martite/`:** the command-line crate. `src/main.rs` prints a version line.
- **`examples/`:** `passthrough.mrt`, `blinky.mrt`, `freerun.mrt` — real input to run the lexer on.
- **`docs/lexer-test-cases.md`:** inputs and the tokens they should produce, in words.

The command-line crate does not depend on the lexer crate yet. When it needs to, uncomment the marked lines in the root `Cargo.toml` and in `crates/martite/Cargo.toml`.

## What to read, in order

1. **G6.3** — the scanning rules, eight of them, in one list. This is the shape of the main loop.
2. **G6.1** — the table of token kinds the lexer must be able to produce.
3. **G6.2** — the keyword table: 47 words in three classes.
4. **G1.1 to G1.7** — the detail and the reasons. Read each subsection when you reach that part of the lexer:
   - G1.1 encoding, byte-order mark, byte spans
   - G1.2 whitespace and line endings
   - G1.3 comments
   - G1.4 identifiers
   - G1.5 keywords
   - G1.6 integer literals
   - G1.7 operators, habit tokens, quoted runs

## Things worth deciding before writing much code

- **How a token is represented.** At minimum a kind and a byte span (start and end offsets into the file). The spec says spans are byte offsets, not characters or columns.
- **Where errors go.** The spec (G6.1) says the lexer produces two things: the tokens, and a separate list of error reports. Some errors are a whole token (a malformed literal, an unexpected character). Others happen inside a token that stays whole (a bare carriage return inside a block comment), and only the report shows them. And the bare-carriage-return error is reported only once per file. Decide how your tokens and reports relate before the first error case.
- **What the lexer hands back.** All tokens at once, or one at a time on request. Either works; the spec does not care.
- **How the literal's value is stored.** The spec requires exact values of any size, so a `u64` or `u128` is not enough. That means either a big-integer crate or keeping the digits and converting later.

## Traps already known

- **`passthrough.mrt` contains one.** Its first comment has `"hello, world"` in it. Inside a comment a quote means nothing, so that line is one comment token.
- **Keywords are found by reading the whole word first.** `register` is one identifier, never `reg` followed by `ister`.
- **A number is read as one whole run first, then judged.** `5abc` is one malformed literal, never `5` followed by `abc`.
- **`_1000` is an identifier**, because it starts with an underscore. `1000_` is a malformed literal.
- **Block comments nest**, and `/*/` opens a comment without closing it.
- **A line comment stops before the line ending.** The carriage return and line feed are never part of it.
- **`"` starts a quoted run; `'` does not.** A single quote is a token on its own.

## A good first test, before any token is right

Every byte of the file belongs to exactly one token (after a leading byte-order mark, if there is one). So for any input at all:

- the first token starts where the file starts, and each token starts where the previous one ended;
- the last token ends at the end of the file;
- joining the text of all the tokens gives back the file exactly.

A lexer can pass this with every kind wrong, and it catches skipped and double-counted bytes early. The test-case file lists it with the other whole-file checks.

## A sensible order of work

1. Whitespace, identifiers, and the single-character structure tokens. Enough to lex `passthrough.mrt` apart from its comment.
2. Line comments. Now `passthrough.mrt` lexes fully.
3. Keywords.
4. Two-character operators and longest match.
5. Integer literals: decimal first, then prefixes, underscores, width suffixes, and the malformed cases.
6. Block comments with nesting.
7. Habit tokens and quoted runs.
8. The error cases: carriage returns, non-ASCII, control characters, invalid UTF-8, the byte-order mark.

## Getting it reviewed

When there is something to look at, it will be graded against G1, G6 and the cases in `docs/lexer-test-cases.md`, with feedback on what to work on. The feedback will say what is wrong and why, without supplying a corrected version.

## Before the first release

- A working lexer is the trigger for claiming the `martite` name on crates.io (checked free on 2026-12-15).
- Publishing needs a crates.io account (sign in with GitHub, verify an email address).
- Both crates would be published together, since the command depends on the library.
