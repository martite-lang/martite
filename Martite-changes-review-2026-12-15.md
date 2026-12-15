# Review of the 2026-12-15 spec changes

Reviewed: the printed diff `Martite_Spec_Changes.pdf` (11 pages), which changes `Martite_kernel_grammar.md` and `Martite-grammar-review.md`. Reviewed 2026-12-15.

The diff has been applied to both files exactly as printed. Nothing below had been applied when this review was written; each item is a suggestion for you to accept or reject. C1–C7 were all accepted and applied later the same day (C3 in a different form; status notes under each). Nothing in this review is still open. IDs here use **C** so they do not collide with earlier ones.

## Verdict

The changes are good. All ten lexer findings (L1–L10) are applied the way they were meant, the two new decisions (U1 underscores, U2 `bit` ≡ `u1`) are coherent, and the drafted G2 is consistent with the keyword rule (K1/K2) and opt-in reset (B1). There are two real issues (C1, C2) and a few small ones.

## What changed, as I read it

- **Review checklist:** L1–L10 ticked with a note on how each was applied.
- **G0:** the lexer is lossless; whitespace and comments are trivia tokens filtered before the parser (L8).
- **G1.1 / G1.2:** leading BOM skipped; invalid UTF-8 is an error anywhere; spans are byte offsets; all other control characters are errors; lone CR is whitespace but not a line break (L5).
- **G1.3:** a line comment ends before the LF or at EOF (L1); exact doc-comment boundary and comment edge cases (L6).
- **G1.6:** productions rewritten so underscores must sit between digits (U1); `Digit`, `HexDigit`, `BinDigit`, `NonZeroDigit` defined (L2); a digit run with trailing identifier characters is one token, classified afterwards (L3); width suffix has no underscores and no leading zero (L4); literal values are arbitrary precision (L10).
- **G1.7:** "habit tokens" (`~ * / % ? -> => .. # ' "`) are lexed and then rejected by the parser with a specific message (L9).
- **G2:** promoted from stub to a drafted section: `Type ::= Ident`, built-in types, `bit` as an alias for `u1` (U2), and the rules the checker enforces.
- **G4:** a planned diagnostic for `name <= Expr ;`.
- **Decision log:** a planned "rationale register", plus thirteen entries dated 2026-12-15.

## Issues

### C1 — line comments in CRLF files (inconsistency)

The new production is `'//' (any char except LF)*`. In a CRLF file the comment therefore includes the trailing CR. But the new G1.3 bullet says "the token text is identical whether the line ends in LF, CRLF, or EOF", and the L1 log entry says the same. Both cannot be true.

**Suggested fix:** the comment ends before an LF, or before a CR that is immediately followed by LF. Then the claim holds, and "doc-comment text excludes a trailing CR" needs no special case because the CR was never in the token.

**Status: accepted and applied 2026-12-15, in a simpler form.** The production is `'//' (any char except CR or LF)*`: the comment stops before *any* CR, with no look-ahead for the LF. A CR that is not part of a CRLF pair is then caught by C2. See G1.3 and the C1/C2 decision-log entry.

### C2 — a lone CR can silently comment out the rest of a file (hazard)

G1.2 now says a lone CR is whitespace but not a line break. Combined with C1's production, nothing ends a `//` comment in a file that uses CR-only line endings: the first `//` swallows everything after it, with no error. The file compiles as if the remaining code were not there.

I suggested the adopted wording in L5; the stricter rule is better.

**Suggested fix:** a CR that is not followed by LF is a lexical error anywhere in the file ("bare carriage return; use LF or CRLF line endings"). This matches how form feed and vertical tab are already treated. The whitespace set becomes space, tab, LF, and CR only as part of CRLF.

**Status: accepted and applied 2026-12-15.** A bare CR is a lexical error anywhere in the file, block comments included, reported once per file. See G1.2 and the C1/C2 decision-log entry.

### C3 — reserve future built-in type names now (gap)

G2.2 says `iN` can arrive later without breakage because `i8` stays a legal *value* name. That is true for values. It is not true for types once user-defined types exist: a user enum named `i8` or `bool` would break when the built-in arrives.

**Suggested fix:** widen the last G2.3 rule. A user-defined type may not use a built-in type name *or a reserved type name*: anything of the shape `u[0-9]+` or `i[0-9]+`, and `bool`. It costs nothing today, since the kernel has no user-defined types.

**Status: resolved 2026-12-15, in a different form.** Adopted instead: entity names and user-defined type names must begin with an uppercase letter, which reserves every lowercase type name to the language without a list. Two points in the suggestion above did not hold: the kernel does have user-declared names of this kind (entities — `entity bool { }` was legal), and the list missed `usize`, which MARTITE.md §10.2 already uses. See G1.4, G2.3 and the C3 decision-log entry.

### C4 — two small gaps in G2

- **How many reset ports.** G2.2 says a `reset`-form register "requires a `reset` port". With two `reset` ports it would be ambiguous which one resets the register. Say "exactly one", as the clock rule does.
- **Width digits can overflow.** L10 makes literal *values* arbitrary precision, but a width is also a number: `u99999999999999999999` as a type, or `5u99999999999999999999` as a suffix. State that the width is parsed without overflow (saturating is enough) and then reported against the 2^16 cap.

**Status: both accepted and applied 2026-12-15** (G2.2, G2.3, G1.6, G4).

### C5 — wording in the G4 diagnostic note

The note says `name <= Expr ;` "parses as a comparison expression". The kernel has no expression statements, so it does not parse at all; it fails at `<=`. As written, an implementer could conclude that expression statements exist.

**Suggested wording:** "`<=` lexes as the comparison operator, so the statement fails to parse. Detect this shape and report …".

**Status: accepted and applied 2026-12-15** (G4).

### C6 — two points on the habit tokens

- **Attributes.** The canonical message is "no attributes (`#`)". Attribute syntax is planned, so "not in the kernel" would match the neighbouring messages and not read as a permanent no. **Status: accepted and applied 2026-12-15** — the message is now "no attributes (`#`) in the kernel", decided together with the direction for silencing warnings (U4 in the grammar spec's decision log).
- **Quotes.** With `"` as a single-character token, `"hello world"` produces several tokens and likely several errors, and any non-ASCII character inside adds a lexical error of its own. Consider lexing from a quote to the matching quote on the same line as one error token, so the user sees one message. **Status: accepted and applied 2026-12-15** — a double-quoted run is one token (G1.7), which also stops `//` or `/*` inside quotes from opening a comment. The single quote is unchanged.

### C7 — decision log order (cosmetic)

The thirteen 2026-12-15 entries sit above the last 2026-12-14 entry (`init` confirmed as a positional word). Move that entry up so the log is chronological.

**Status: applied 2026-12-15.** The entries added later that day were also put in the order they were decided.

## Things I checked and found fine

- **U1 (underscores between digits).** Stricter than Rust, which allows `0x_FF` and a trailing underscore. The rule is simple to state and the productions now enforce "at least one digit" structurally, which is cleaner than the old prose note.
- **U2 (`bit` is `u1`).** Consistent with `&&` / `||` being width-1-only, and it leaves a distinct `bool` open.
- **L3 one-token rule.** It does not disturb valid code: `x[11:4]`, `1+2` and `x.zext::<16>()` all lex as before.
- **Habit tokens and longest match.** `->`, `=>` and `..` cannot change the tokenisation of any valid kernel program, because none of those character pairs can occur adjacent in one.
- **Hunk arithmetic.** After applying the diff, the grammar file has 296 lines, which is what the diff's own line numbers imply, and every hunk starts on the line the diff says it should.

## Note on fidelity

The diff was re-keyed from photographs of a wrapped printout. Wording should be exact. Column alignment inside code blocks (the spaces before trailing `//` comments) is my best reconstruction and may differ by a few spaces from the original.
