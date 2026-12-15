# Martite kernel grammar — review

Review of *Martite kernel grammar (working spec)*, status "G0+G1 approved 2026-12-14; G2–G6 stubs". Reviewed 2026-12-14.

- IDs: **L** = lexical fix (G1), **K** = keyword decision, **P** = point for the stub sections (G2–G5), **N** = naming.
- IDs like B1 or D2 refer to `Hematite-design-review.md`; "v2" is `Hematite-v2.md`. The session that drafted this grammar did not have either, so section 5 lists what carries over.
- I have not seen `freerun.mrt` or MARTITE.md; comments on them are limited to what this spec says.

---

## 1. Verdict

G0 and G1 are careful work and mostly right. The ground rules (grammar as test oracle, predictive productions, parse permissively and reject semantically, whole-identifier keyword lookup) are the correct ones for a hand-written parser with good diagnostics.

Nothing needs rethinking, but G1 has **three real defects** (L1–L3) and the spec is about to freeze with **four decisions unmade** that its own rule ("late reservation breaks published code") says must be made first (K1, K3, K4, P4). Fix those and G1 can stay approved.

---

## 2. What is right (keep)

- ASCII-only outside comments; form feed and vertical tab as errors; CRLF as one line break.
- Nesting block comments, with the unterminated error reported at the outermost `/*`.
- Line-only doc comments, with the block forms explicitly *not* reserved.
- `uN` lexed as identifiers and resolved as types later.
- `next` as ordinary member syntax, not a keyword.
- No octal, with a pointed error; leading-zero decimals are decimal.
- `=` never an expression operator.
- Width and fit checks in typecheck, not the lexer or parser.
- G3's lean towards required parentheses between operator families and non-associative comparisons.

---

## 3. G1 fixes (lexical)

### L1 — `LineComment` cannot end a file (defect)

`LineComment ::= '//' (any char except LF)* LF` requires a line feed. A comment on the last line of a file with no trailing newline does not match. The LF should not be part of the comment either; it is whitespace.

```
LineComment ::= '//' (any char except LF)*        // ends before LF or at EOF
```

### L2 — `Digit` and `HexDigit` are never defined (defect)

Add them, and state hex-digit case:

```
Digit    ::= '0'..'9'
HexDigit ::= Digit | 'a'..'f' | 'A'..'F'
```

Also state that the prefixes are lower-case only (`0X1F` and `0B1` are errors; see L3).

### L3 — a number followed directly by identifier characters (defect)

The spec special-cases `0o`. The same problem exists for `5abc`, `0b102`, `0xFG`, `5u`, `0X1F`, `1e3`, `8u8x`: by maximal munch each lexes as a literal followed by an identifier, and the parser then reports something unhelpful.

Generalise the `0o` rule the same way keywords are handled: lex `Digit IdentCont*` as **one** token, then classify it. If it is not a well-formed `IntLit`, report one error over the whole run ("invalid digit `2` in binary literal", "unknown literal suffix `abc`", "octal literals do not exist").

Two side benefits: the `0o` rule falls out for free, and adding an `i8`-style suffix for signed literals later is not a lexical change.

### L4 — `WidthSuffix` is too permissive

`WidthSuffix ::= 'u' DecLit` accepts `5u1_6` and `5u08`. Make it `'u' Digit+` and reject a leading zero, matching the `u[1-9][0-9]*` rule in G2.

### L5 — encoding edge cases to state

- **Byte-order mark.** A UTF-8 BOM at the start of a file is a non-ASCII byte outside a comment, so today it is an error at 1:1. Either skip a leading BOM (what Rust does) or give it its own message. Windows editors still write them.
- **Invalid UTF-8** anywhere, including inside comments, is an error.
- **Lone CR** is whitespace but not a line break. Say so, or line numbers will differ between implementations.
- **Other control characters** (U+0000–U+001F apart from the four, and U+007F) outside comments are "unexpected character" errors.
- **Spans** are byte offsets; display columns are the diagnostic renderer's job. This matters because comments may contain multi-byte characters.

### L6 — comment edge cases to state (and test)

- `/*/` opens a comment and does not close it: scanning resumes *after* the two-character opener.
- `//` inside a block comment has no effect; `/*` inside a line comment has no effect.
- `////` (four or more slashes): doc comment or ordinary? Rust says ordinary. Since the lexer tags doc comments now, decide now.
- `/**/` is an empty block comment.
- Doc-comment text excludes a trailing CR.

### L7 — rendering bug in the source markdown

In the printout, the last three G1.3 bullets (`///` and `//!` reserved; doc comments line-only; comments are token separators) appear inside footnote 1. The footnote definition is missing a blank line after it and has swallowed the rest of the list. The same missing-blank-line problem turned the "Open points for drafting" lists in G2–G5 into run-on paragraphs. Both are repaired in `Martite_kernel_grammar.md`.

### L8 — "comments already discarded" vs the formatter

G0 says whitespace and comments are discarded before parsing; the footnote mentions `mrt fmt`. A formatter needs comments. Have the lexer **emit** whitespace and comment tokens and put a filter between lexer and parser. "Discarded" then means "filtered", the formatter and a later lossless syntax tree read the unfiltered stream, and the lexer never needs rewriting (v2 §6).

### L9 — lex the tokens people will type by habit, then reject them well

In the spirit of the `0o` rule: recognise `~`, `&&`, `||`, `*`, `/`, `%`, `?`, `->`, `=>`, `..`, `#`, `'`, `"` as tokens the kernel parser rejects with a pointed message ("Martite has no `~`; bitwise NOT is `!`"). Otherwise `a && b` lexes as `a & & b` and the error is "expected expression, found `&`".

It also makes later adoption non-breaking at the token level.

One more diagnostic worth planning in G4: anyone from Verilog or VHDL will write `count <= count + 1;`. It lexes as a comparison. Detect a statement of that shape and say "`<=` is less-or-equal; write `count.next = ...`".

### L10 — literal magnitude

With a width cap of 2^16 bits, literal values need arbitrary precision. State that the lexer produces a big integer, not a `u64`/`u128`.

---

## 4. Keyword decisions to make before the freeze

### K1 — `bit`, `clock`, `reset` are keywords but `uN` are identifiers

This is inconsistent, and it has a user-visible cost: nobody can name a port `reset` or `clock`. `in reset: reset` is a very natural thing to write.

Options:

- **(a)** Make `bit`, `clock`, `reset` built-in type names resolved in type position, exactly like `uN`. Types and values are syntactically distinct positions (a type only follows `:`), so `in reset: reset` works. Kernel keywords drop to ten.
- **(b)** Keep them as keywords and accept `clk`/`rst` as the port names.

Interaction with B1: if registers gain an opt-in reset form (`reg x: T reset v;`, as v2 proposes), `reset` must be a keyword or a contextual word in that position. Under (a) it can be contextual, the same way `next` is.

I lean (a) for `bit` and `clock`, and contextual `reset`.

### K2 — say that types and values live in separate namespaces

Because `uN` are ordinary identifiers, the spec should state whether `sig u8: u4 = ...;` is legal. If types and values are separate namespaces (my recommendation, as in Rust), it is legal, and no reservation of `iN` is needed for signed types later. `i0`, `i1` are common signal names, so that matters. A lint for value names that look like type names is optional.

### K3 — reserved-word list: additions and one doubt

Planned features whose words are not reserved:

| Word | Needed for |
|---|---|
| `struct`, `type` | Aggregates and type aliases |
| `inout` | Top-level tri-state pins |
| `inst`, `extern` | Vendor primitives / black boxes (`unsafe inst ...` is in the design doc's own Stage 6) |
| `assert` | Simulation and formal assertions |
| `bool` | Keeps a distinct condition type possible (D5) |
| `break`, `continue` | Elaboration loops (`for`, `loop`, `while` are already reserved) |
| `super`, `Self`, `crate` | Module paths, alongside the reserved `mod`, `pub`, `use`, `self` |

One doubt: **`mem`**. The design doc's planned memory is the type `Mem<W, DEPTH>`, which needs no keyword, while `mem` is one of the most common signal names in existing HDL code. Consider dropping it from the reserved list.

### K4 — names reserved because of the *output* languages

`wire`, `module`, `output`, `assign`, `always`, `begin`, `end`, `logic`, `signal`, `process` are all legal Martite identifiers today and would be emitted verbatim into broken Verilog (or VHDL). This is finding B7, and the spec's own reasoning about late reservation applies to it in full.

Following "parse permissively, reject semantically", none of this belongs in the lexer. Record in G1.4 that **name resolution** rejects:

- Verilog, SystemVerilog and VHDL keywords.
- Two names in one scope that differ only by case.
- If VHDL output is ever wanted: names with a leading underscore, a trailing underscore, or a double underscore, none of which are legal VHDL basic identifiers. Note that the compiler's own `_mrt_n42` prefix is in this class, so a VHDL backend would need its own mangling for generated nets.

It has to be decided before v0.1 because it shrinks the set of legal programs.

---

## 5. Points for the stub sections

### P1 — G2 types

Fine as sketched. A documented implementation cap of 2^16 bits is sensible. Give `u0` and `u08` their own messages rather than "unknown type".

### P2 — G3 precedence, and the missing `&&` / `||`

I agree with the lean. The families need pinning down:

- **Same operator chains freely:** `a & b & c`, `a + b - c`.
- **Different operators need parentheses, even inside the bitwise family:** `a & b | c` is an error. This is the classic misreading.
- **Shifts and comparisons are non-associative.**
- **Comparison binds loosest** and takes any single-family expression as an operand without parentheses: `a + 1 == b`, `x & mask == 0` (parsed as `(x & mask) == 0`, the sensible reading, unlike C).

That leaves one problem. With `&` and `|` as the only way to combine conditions, every compound condition needs parentheses: `if (state == 3) & (count == 0)`. Without them, `state == 3 & count == 0` is a chained-comparison error. Users will write this in the first real design.

Recommendation: put `&&` and `||` in the kernel now, defined as **`bit`-only, non-short-circuit** AND/OR, binding below comparison. Hardware has no short-circuit, so they are plain gates; the type restriction also catches width mistakes that `&` would let through. The spec defers this to Stage 6, but it changes how every condition is written, so it is cheaper before the freeze.

### P3 — unary minus

`-` is in the token list; G3 does not say whether unary `-x` exists. For an unsigned-only kernel I would leave it out (`0 - x` is explicit) and give it a pointed error.

### P4 — brace concatenation

The struct-literal rule makes `{a, b, c}` parseable in the kernel. The cost arrives in Stage 6: a `match` arm body or statement block starting with `{` is then ambiguous three ways (block, concat, instance literal) and needs lookahead to the first `,` or `}`. A builtin `cat(a, b, c)` has no such cost (D2). After v0.1 this is a versioned breaking change, so decide now.

### P5 — postfix forms

- Allow index and slice on any postfix expression, not only names: `(a + b)[3]`.
- Record the rule for later: a const expression inside turbofish angle brackets that itself contains `>` or `>>` must be parenthesised or braced.
- Consider the offset-and-width slice `x[lo +: 8]` (D3). It needs no new token.

### P6 — G4 declarations

- **Register reset form (B1).** The stub has only `reg name: Type init Expr;`. If opt-in reset is adopted, the second form is `reg name: Type reset Expr;`.
- **Field shorthand** in instantiation (`Divider { clk, rst, tick_in: x }`): `port (':' Expr)?`.
- **Parse the left-hand side permissively** as a postfix expression and validate it afterwards; errors for `a[3] = ...` or `x.y.next = ...` are then semantic-quality.
- `init` expressions must be elaboration-time constants (semantic).

### P7 — G5 entities and files

- **One real argument for keeping `entity` + `impl` separate:** an `entity` with no `impl` is a natural spelling for an external module (vendor primitive, existing Verilog). If that is the plan, record it: in the kernel every entity has exactly one `impl`; "no `impl`" is reserved for `extern` later. If it is not the plan, the single-construct form in v2 §4.6 is less boilerplate (D1).
- **Do not tie multi-file to the package manager.** The package manager is a long way off; the UART milestone will want three files. "All files given to one `mrt` invocation share a namespace" needs no grammar and no imports.
- **Top-level selection** is unspecified: `--top Name`, or the one entity nobody instantiates.
- Semantic checks to list: duplicate entity names; an entity instantiating itself, directly or indirectly; `impl` without `entity`; `entity` with two `impl`s.

---

## 6. Carry-over from the earlier review

Decisions from `Hematite-design-review.md` / `Hematite-v2.md` that change this grammar if accepted:

| Finding | Effect here |
|---|---|
| B1 — power-on value vs opt-in reset | G4 register forms; K1 |
| D1 — one construct for entities | G5; removes `impl` from kernel keywords |
| D2 — `cat()` for concatenation | G3; removes the brace rule (P4) |
| D3 — offset+width slice | G3 |
| D4 — unsuffixed literals adopt sibling width | Already compatible: G1.6 leaves width to typecheck |
| D11 — field shorthand | G4 (P6) |
| G1 — minimal multi-file rule | G5 (P7) |
| B7 — name contract | K4 |

Commit the three earlier files into the repo (for example `docs/review/`) so the Claude Code session can read them.

---

## 7. Naming

- **Martite:** one search found no crate or project with that exact name. That is not exhaustive; check crates.io and GitHub directly before publishing.
- **`.mrt` extension:** already used by Stimulsoft Reports files. Unlikely to matter to an HDL audience, but editors may associate it.
- **`mrt` binary:** on Windows, `mrt.exe` is Microsoft's Malicious Software Removal Tool and sits in the system directory, which normally comes first on the path. As far as I know, typing `mrt` in a Windows shell would launch that instead. If Windows users matter, consider `martite` as the binary name, or verify this on a Windows machine.

---

## 8. Checklist

Fix in G1 (already approved; small amendments):

- [x] L1 `LineComment` ends at LF or EOF — **applied 2026-12-15** (G1.3 production amended; LF excluded from the comment token)
- [x] L2 define `Digit`, `HexDigit`; lower-case prefixes only — **applied 2026-12-15** (G1.6 productions added; prefix case rule stated)
- [x] L3 number + identifier characters is one malformed-literal token — **applied 2026-12-15** (G1.6 one-token-then-classify rule; `0o` bullet folded into it)
- [x] L4 `WidthSuffix ::= 'u' Digit+`, no leading zero — **applied 2026-12-15** (as `'u' NonZeroDigit Digit*`, matching G2's `u[1-9][0-9]*`)
- [x] L5 BOM, invalid UTF-8, lone CR, control characters, byte spans — **applied 2026-12-15** (leading BOM skipped, Rust-style; all five clauses stated in G1.1/G1.2). The lone-CR clause was superseded the same day: a bare CR is now a lexical error (C2 in `Martite-changes-review-2026-12-15.md`)
- [x] L6 comment edge cases and `////` — **applied 2026-12-15** (Rust's rule: exactly `///` is doc, `////`+ ordinary; `/*/`, `/**/`, inert openers stated). The trailing-CR clause was retired the same day: a line comment never contains a CR (C1 in `Martite-changes-review-2026-12-15.md`)
- [x] L7 repair footnote and stub-list formatting in the source — **done in the transcription** (recorded in the header of `Martite_kernel_grammar.md`); ticked 2026-12-15
- [x] L8 lexer emits trivia; filter before the parser — **applied 2026-12-15** (G0 ground rule amended; G1.3 separator bullet updated)
- [x] L9 pointed-error tokens; `<=`-as-assignment diagnostic — **applied 2026-12-15** (G1.7 habit-token list with canonical messages; G4 diagnostic note)
- [x] L10 big-integer literal values — **applied 2026-12-15** (G1.6: values are arbitrary-precision end-to-end; cap stays a G2 check-phase limit)

Decide before tagging v0.1:

- [x] K1 `bit`/`clock`/`reset`: **decided 2026-12-14** — built-in type names; hard keywords only where the parser dispatches; `init` and `next` positional
- [x] K2 separate type and value namespaces: **decided 2026-12-14** — yes
- [x] K3 reserved-word additions: **decided 2026-12-14** — `assert`, `extern`, `inout`, `inst`, `struct`, `type` added
- [x] K3 `mem`: **decided 2026-12-14** — stays reserved, provisionally; revisit with the Stage 6 memory design (this reverses the doubt raised in section 4, K3)
- [x] K3 remaining candidates: `break`, `continue`, `super`, `Self`, `crate` — **decided 2026-12-15: all five reserved**. (The seven remaining Rust keywords were reserved the same day as "habit keywords", U5 in the grammar spec.) `bool` in the type namespace: **settled 2026-12-15** by the uppercase rule for user-declared type-level names (C3 in the grammar spec's decision log), which reserves every lowercase type name
- [x] K4 output-language reserved names: **decided 2026-12-14** — Verilog (IEEE 1364-2005) keywords only, rejected in name resolution; `begin_keywords` guard in emitted files
- [x] K4 names differing only by case: **decided 2026-12-14** — rejected within a scope, in name resolution
- [x] P2 `&&`/`||` on `bit`: **decided 2026-12-14** — in the kernel now; `bit`-only, non-short-circuit, below comparison
- [ ] P2 precedence families for the other operators; parentheses when mixing `&&` and `||`; `&` vs `&&` style rule
- [ ] Add a freeze test program with a compound condition
- [ ] P3 unary minus
- [ ] P4 brace concat vs `cat()`
- [x] P6 register reset form: **decided 2026-12-14** — opt-in; `reg x: T init v;` / `reg x: T reset v;`
- [ ] P6 field shorthand in instantiation
- [x] `init`: **decided 2026-12-14** — positional word, not reserved; a start value (`init` or `reset`) is still required on every register
- [ ] P7 `entity`/`impl` rule; multi-file rule; top selection
- [x] N name: **decided 2026-12-14** — Martite kept unless a better name turns up; binary is `martite` on every platform; `.mrt` and `_mrt_` unchanged
- [x] N GitHub: the organisation is `martite-lang` and the repository is `martite-lang/martite` (the bare account name `martite` belongs to someone else, per `Martite-doc-consistency-notes.md` X7)
- [ ] N crates.io: the name `martite` was **checked and is free as of 2026-12-15** (registry lookup, index and search all return nothing); not yet claimed. Plan, decided 2026-12-15: claim it with the first release that contains a working lexer (Bryan)
- [x] N crate prefix: **decided 2026-12-15** — library crates `martite-*`; the command-line crate is plain `martite`
