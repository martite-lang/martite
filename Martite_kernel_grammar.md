<!--
Transcribed from a photographed printout (Martite_kernel_grammar.pdf, 8 pages).
Two rendering glitches in the printout are repaired here:
  1. The "Open points for drafting" items in G2-G5 had run together into one paragraph; they are lists again.
  2. Three G1.3 bullets had been swallowed into footnote 1; they are back under G1.3.
Two content changes since the printout, both decided 2026-12-14 (IDs from Martite-grammar-review.md
and Hematite-design-review.md):
  - K1/K2, the keyword rule: touches G1.4, G1.5, G2, G4 and the decision log; edits are marked "(K1)".
  - B1, opt-in register reset: touches G1.4, G1.5, G4 and the decision log; edits are marked "(B1)".
Content changes decided 2026-12-15 (IDs from Martite-grammar-review.md):
  - L1, line-comment termination: touches G1.3 and the decision log; edits are marked "(L1)".
  - L2, Digit/HexDigit defined and lowercase-only prefixes: touches G1.6 and the decision log; edits are marked "(L2)".
  - L3, malformed literals lex as one token: touches G1.6 and the decision log; edits are marked "(L3)".
  - L4, width suffix tightened to 'u' NonZeroDigit Digit*: touches G1.6 and the decision log; edits are marked "(L4)".
  - U1, underscores must separate digits (decided in session 2026-12-15; no review ID): touches G1.6 and the decision log; edits are marked "(U1)".
  - L5, encoding edge cases (BOM skipped, invalid UTF-8, lone CR, control chars, byte spans): touches G1.1, G1.2 and the decision log; edits are marked "(L5)".
  - L6, comment edge cases and the exact doc boundary: touches G1.3 and the decision log; edits are marked "(L6)".
  - L8, lexer emits trivia, filtered before the parser: touches G0, G1.3 and the decision log; edits are marked "(L8)".
  - L9, habit tokens recognized then rejected, and the `<=`-assignment diagnostic: touches G1.7, G4 and the decision log; edits are marked "(L9)".
  - L10, literal values are arbitrary-precision integers: touches G1.6 and the decision log; edits are marked "(L10)".
  - U2, bit is an alias for u1 (decided in session 2026-12-15; no review ID): touches G2.2 and the decision log; edits are marked "(U2)".
  - G2, drafted from the stub 2026-12-15: Type ::= Ident (K1), built-ins resolved in the type namespace, equality iff identical, checker rules listed in G2.3.
  - U7, errors inside a token and the trailing backslash in a quoted run (decided in session 2026-12-15; no review ID): touches G1.1, G1.3, G1.7, G6.1 and the decision log; marked "(U7)".
  - U6, three lexer points found while drafting G6 (bare `_` token; `$ @ \ backtick` as habit tokens; `1.5` diagnostic; decided in session, no review ID): touches G1.4, G1.6, G1.7, G6 and the decision log; marked "(U6)".
  - G6 inventory drafted from the stub (token kinds, keyword table, scanning rules, open points); no new rules.
  - C6 second half, quoted runs: touches G1.1, G1.2, G1.7 and the decision log; marked "(C6)".
  - K3 closed (`break`, `continue`, `crate`, `Self`, `super` reserved) and U5 (habit keywords `async await dyn move mut ref static`; decided in session, no review ID): touch G1.5 and the decision log; marked "(K3)" / "(U5)".
  - X3, shifts (ID from Martite-doc-consistency-notes.md): touches G3 and the decision log; marked "(X3)".
  - C4 (exactly one reset port; widths read without overflow), C5 (the `<=` note corrected) and C7 (decision log put in date order): touch G1.6, G2.2, G2.3, G4 and the decision log; marked "(C4)" / "(C5)".
  - C3, user-declared type-level names start uppercase (ID from Martite-changes-review-2026-12-15.md; adopted in a different form from the one proposed there): touches G1.4, G2.2, G2.3, G5 and the decision log; marked "(C3)".
  - U4, warning control direction, and the first half of C6 (the `#` message): touches G1.7, G4 and the decision log; marked "(U4)" / "(C6)".
  - U3, planned lint for unreset state (decided in session 2026-12-15; no review ID): touches G4 and the decision log; marked "(U3)".
  - C1/C2, carriage returns (IDs from Martite-changes-review-2026-12-15.md): a line comment stops before CR or LF, and a bare CR is a lexical error. Touches G1.2, G1.3 and the decision log; edits are marked "(C1)" / "(C2)". Supersedes the lone-CR clause of L5 and the doc-text CR clause of L6.
-->

# Martite kernel grammar (working spec)

Status: **draft — G0+G1 approved 2026-12-14 (G1.4/G1.5 amended the same day, K1); G2 drafted 2026-12-15 (U2: bit ≡ u1); G6 inventory drafted 2026-12-15, not yet reviewed; G3-G5 and the G6 freeze pass are stubs.** Companion to MARTITE.md §4 (kernel semantics) and §16.2 (grammar freeze). Freeze criterion: `passthrough.mrt`, `blinky.mrt`, and `freerun.mrt` derive token-by-token from this grammar; tag v0.1; grammar changes after that are versioned events.

---

## G0. Notation & ground rules

Productions use a small EBNF dialect:

```
Name ::= ...          a production
'x'                   terminal text
A | B                 alternation
A?  A*  A+            optional / zero-or-more / one-or-more
( ... )               grouping
'a'..'z'              character range (token rules only)
```

- Token-level productions (G1) describe the lexer; all other productions consume the token stream with whitespace/comments already **filtered out** (L8). The lexer itself is lossless: it emits whitespace and comment **trivia tokens** covering every byte of the file, and a filter between lexer and parser drops them. The parser story is unchanged; `martite fmt`, doc tooling, and any future lossless syntax tree consume the unfiltered stream — one lexer serves both, and the formatter never re-discovers comments from span gaps (rustfmt's lesson; rustc_lexer/rust-analyzer are the precedent).
- **This grammar is documentation and test oracle, not generator input.** The parser is handwritten recursive-descent (MARTITE.md §6). As a result every production is kept predictive with no left recursion, and any required lookahead is noted explicitly where it occurs.
- **Parse permissively, reject semantically.** Restrictions that the checker can diagnose with a better span/message than the parser (width validity, driver rules, phase rules) are *not* encoded in the grammar. Each section notes which constraints are prose ("checked later"), not productions.
- The lexer uses longest-match (maximal munch). Be aware the famous consequence: `>>` vs closing two generic arguments cannot happen in the kernel (no nested generics can occur); However this becomes possible later at Stage 6 and is recorded as a G3 note.

---

## G1. Lexical structure

### G1.1 Source encoding

Source files are UTF-8. Outside comments, only ASCII is significant; any non-ASCII byte outside a comment or a quoted run (G1.7) is a lexical error. (Future string literals, if any, will revisit this.)

Rationale: identifiers must survive verbatim into emitted Verilog, Xilinx Design Constraints (XDC), and Integrated Logic Analyzer (ILA) probe lists (MARTITE.md §12). Verilog identifiers are ASCII; staying ASCII end-to-end makes name preservation a non-event.

- **The lexer skips a leading BOM (L5).** A UTF-8 byte-order mark (`EF BB BF`, U+FEFF) at the very start of a file is decoded and discarded before lexing. Chosen deliberately (Rust's behavior, also GCC/Go): Windows tooling still writes BOMs, the mark carries no information in UTF-8, and the alternative is an "unexpected character" error at 1:1 pointing at an invisible character. Only the *leading* BOM is special — U+FEFF anywhere else is a plain non-ASCII error under the rule above. In a BOM'd file the first token begins at byte offset 3.
- **Invalid UTF-8 is a lexical error anywhere in the file, including inside comments (L5).** Comments may contain non-ASCII text, but it must be well-formed UTF-8. Inside a comment or a quoted run the surrounding token stays whole and the error is reported against the bad bytes (U7); elsewhere the bad bytes are an error token of their own (G6.1).
- **Spans are byte offsets (L5).** Display columns are the diagnostic renderer's job. This matters because comments can contain multi-byte characters — "column = bytes" and "column = characters" are different numbers there.

### G1.2 Whitespace

Whitespace is space (U+0020, `' '`), horizontal tab (U+0009, `'\t'`), line feed (U+000A, `'\n'`), and carriage return (U+000D, `'\r'`) **only as the first half of a CR LF pair** (C2). Separators only with no significance beyond token boundaries. No line-continuation character exists.

- Other control characters are **not** whitespace: form feed (U+000C) and vertical tab (U+000B) are lexical errors ("unexpected character"), never silently skipped. The same holds for every remaining control character — U+0000–U+001F apart from tab, LF and CR, and U+007F — outside comments (L5) and quoted runs (G1.7). CR has its own rule, below.
- CRLF lexes as whitespace like any other; for spans and diagnostics a CRLF pair counts as **one** line break, so error line numbers agree across platforms.
- **A bare CR is a lexical error anywhere in the file, including inside comments (C2).** A bare CR is a CR not immediately followed by LF; the message is "bare carriage return; use LF or CRLF line endings". Only LF and CRLF break lines, and no other use of CR exists. Rationale: many editors display a bare CR as a line break, so under the earlier rule (L5: whitespace, but not a line break) the first `//` in a file with CR-only line endings silently commented out everything after it while such an editor showed live code. Making it an error also removes a case where the compiler and an editor would count lines differently. `CR CR LF` — a file converted to Windows line endings twice — is an error at the first CR. (Implementation note: report the bare-CR error once per file, at the first occurrence; a CR-only file would otherwise produce one error per line.)

### G1.3 Comments

```
LineComment  ::= '//' (any char except CR or LF)*           // ends before the line ending or at EOF (L1, C1)
BlockComment ::= '/*' ( any char | BlockComment )* '*/'     // nests
```

- The terminating line break is **not** part of a line comment (L1, C1): the comment token ends before the first CR or LF — that is, before the whole line ending, whether LF or CRLF — and the line ending then lexes as ordinary whitespace (G1.2). A `//` comment on the last line of a file with no trailing newline is therefore legal — the comment ends at EOF. One production, no EOF special case, and the token text is identical whether the line ends in LF, CRLF, or EOF.
- A line comment never contains a CR (C1). A CR that is not the start of a CRLF pair still ends the comment, and is then the bare-CR error of G1.2 (C2) — so a CR can never stretch a comment over text that an editor shows on the next line.
- Inside a block comment a CRLF pair stays in the token text (the lexer is lossless, L8) and counts as one line break; a bare CR is the G1.2 error there too (C2). The comment **stays one token** (U7): the error is reported against the CR's byte, alongside the token stream, and the comment still ends at its matching `*/`. A comment is never split around a bad byte.

- Block comments **nest**[^1]: the lexer counts depth — each `/*` increments, each `*/` decrements, and the comment ends when depth returns to zero. `/* a /* b */ c */` is one comment. An unterminated block comment (EOF at depth > 0) is a lexical error reported at the **outermost** unclosed `/*` — where the runaway region began — not at EOF. (Implementation note: nesting is not a regular language; a regex-driven lexer such as `logos` needs a custom callback for the comment body.)
- `///` and `//!` lex as ordinary line comments in the kernel but are **reserved as doc comments** (`///` documents the item that follows; `//!` the enclosing file/module): the lexer tags them so future tooling can consume them without a lexical change.
- The doc boundary is exact (L6, Rust's rule): a line comment is an item doc comment iff it begins with exactly `///` — a fourth slash makes it ordinary, so divider lines (`//////…`) are never documentation. `//!` (any following text) is the file/module doc form. Doc-comment text needs no CR special case: a line comment never contains a CR (C1), so doc text is identical across platforms.
- Scanning edge cases (L6): `/*/` opens a block comment and does not close it — the lexer consumes the two-character opener and resumes *after* it, so that `/` is the first character of the body. `/**/` is an empty block comment — grammatically legal (a restriction would kill no bug and ban only one spelling of nothing). **Planned lint item:** flag empty comments ("empty comment — delete?"). `//` inside a block comment is inert text; `/*` inside a line comment is inert text.
- Doc comments are **line-only**: `/**` and `/*!` have no special meaning now or later — each is simply a nested block comment whose first character happens to be `*` or `!`. Recorded explicitly so the block forms are never reserved by folklore: one canonical doc syntax, and nothing for `martite fmt` to normalize between.
- Comments are token separators, exactly like whitespace: `a/* */b` is two tokens (`a`, `b`). The parser never sees comments — they are emitted as trivia and filtered before parsing (L8, G0); they survive in the unfiltered stream and in spans.

[^1]: Rust behavior, not C. C-family block comments do not nest — `/* a /* b */ c */` ends at the first `*/`, leaving `c */` as code. Nesting makes commenting-out a region containing block comments safe.

### G1.4 Identifiers

```
Ident      ::= IdentStart IdentCont*
IdentStart ::= 'a'..'z' | 'A'..'Z' | '_'
IdentCont  ::= IdentStart | '0'..'9'
```

- Keywords (G1.5) are excluded: a keyword is never an `Ident`.
- Identifiers beginning with `_mrt` are **reserved for the compiler** (generated-net prefix `_mrt_n42`, MARTITE.md §8). Using one is an error in user source — diagnosed in name resolution, not the lexer.
- **Target-reserved names (K4, decided 2026-12-14).** A user-declared name (entity, port, `sig`, `reg`, instance) that is a Verilog keyword is an error — diagnosed in name resolution, not the lexer, with a message that names the cause ("`wire` is a Verilog keyword; rename it"). Scope is **Verilog only for now**: the IEEE 1364-2005 keyword list, held in the compiler as a data table taken from the standard. SystemVerilog-only keywords (`bit`, `logic`, …) and VHDL keywords (`signal`, `next`, …) are **not** rejected, so `bit` and `next` remain legal signal names.
  - Emitter consequence (recorded in MARTITE.md §8): each generated file opens with `` `begin_keywords "1364-2005" `` and closes with `` `end_keywords ``, so a tool that reads the file as SystemVerilog still accepts names such as `bit`. Tool support to be confirmed in the Stage 4 tests (Verilator, Icarus, Yosys, Vivado).
  - A future VHDL backend handles VHDL keyword collisions itself (mangling internal names); it has no existing users to break.
- **Case-only collisions (K4, decided 2026-12-14).** Two names in the same scope that differ only by letter case are an error — diagnosed in name resolution, pointing at both declarations. Identifiers are ASCII, so the comparison is plain ASCII case-folding. The scopes are: (1) entity names across the compilation unit (`Top` vs `TOP`), and (2) the names declared inside one entity — ports, `sig`s, `reg`s and instances (`count` vs `Count`). Types and values are separate namespaces and are not compared with each other. Identifiers stay case-sensitive: `Count` alone is a legal name, and a name that differs only by case from a Verilog keyword (`Wire`) is legal.
- **User-declared type-level names start with an uppercase letter (C3, decided 2026-12-15).** An entity name — and, from Stage 6, the name of any user-defined type (enum, struct, alias) — must begin with `'A'..'Z'`. Anything else is an error, diagnosed in name resolution, not the lexer: "entity names start with an uppercase letter", with the capitalised name as the suggestion (`uart_rx` → `Uart_rx`). Only the first character is checked: `Uart_rx`, `UartRx` and `UART_RX` are all legal; `uart_rx` and `_Uart` are not. The purpose is reservation, not style: every built-in type name starts lowercase (`bit`, `clock`, `reset`, `uN`), so **every lowercase type name belongs to the language** and a future built-in (`iN`, `bool`, `usize`, …) can never collide with a user's name (G2.3). Value names — ports, `sig`s, `reg`s, instances — are unaffected and may be any case. **Planned lint/fmt item:** underscores versus CamelCase in these names is style, left to a later lint or `martite fmt`.
- A bare `_` is not an identifier (reserved for future wildcard/match). It lexes as its own token (U6): after reading a maximal identifier, a result that is exactly `_` is the underscore token, which the parser rejects ("`_` is reserved"). Adopting it later is then non-breaking, as with the habit tokens (G1.7). Only the single character is special: `_x` and `__` are ordinary identifiers.
- Built-in type names — `bit`, `clock`, `reset` and `uN` (`u1`, `u27`, …) — lex as ordinary identifiers; their recognition as types is name resolution's job (G2), so the lexer stays regular and errors like `u0` get a semantic-quality message. (K1: `bit`, `clock`, `reset` were kernel keywords before 2026-12-14.)
- **Types and values are separate namespaces** (K1). A type appears only in type position (after `:` in a declaration or port), so the parser always knows which namespace a name belongs to. `in reset: reset`, `in clock: clock` and `sig u8: u4 = ...;` are all legal.
- `next` and `init` are **not** keywords; they are positional words (K1). `count.next` is ordinary member syntax, and `init` / `reset` are recognised only in their one slot in a `reg` declaration (G4). Users may name a signal `next`, `init` or `reset`.

### G1.5 Keywords

**Rule (K1):** a word is a hard keyword only if the parser dispatches on it at the start of a construct. Every other word is a name resolved by its position.

Kernel keywords (reserved, never identifiers):

```
else   entity   if   impl   in   let   out   reg   sig
```

Not keywords, by the rule above:

| Kind | Words | Resolved by |
|---|---|---|
| Built-in type names | `bit`, `clock`, `reset`, `uN` | Name resolution, type namespace (G2) |
| Positional words | `next`; `init` and `reset` in a `reg` declaration | The parser, in one fixed slot each (G4) |

Keyword recognition is whole-identifier lookup: the lexer munches a maximal identifier (G1.4), then classifies it against the keyword table. So `register` is one identifier — never `reg` + `ister` — and no "whitespace required after keyword" rule needs to exist.

Reserved for the planned language (MARTITE.md §10) so claiming them later is not a breaking change:

```
as   assert   break   const   continue   crate   domain   enum   extern   false
fn   for   inout   inst   loop   match   mem   mod   pub   return
self   Self   struct   super   trait   true   type   unsafe   use   where
while
```

(K3, 2026-12-14: `assert`, `extern`, `inout`, `inst`, `struct`, `type` added. K3, 2026-12-15: `break`, `continue`, `crate`, `Self`, `super` added — the first two belong with the elaboration loops, the other three with module paths.)

`mem` is reserved **provisionally** (K3). It is needed only if memories become a third kind of declaration next to `sig` and `reg` (`mem ram: ...`). MARTITE.md §10 currently plans memories as a built-in type (`Mem<W, DEPTH>`), which needs no keyword; the two documents disagree and the memory design at Stage 6 settles it. If the built-in type wins, un-reserve `mem` in the same change — that breaks nothing.

**Habit keywords — reserved, then rejected (U5).** Seven more words are reserved although no Martite construct uses or plans them. They are the remaining Rust keywords, whose concepts Martite deletes on purpose (MARTITE.md §2):

```
async   await   dyn   move   mut   ref   static
```

They are keywords for the same reason the habit tokens (G1.7, L9) are tokens: so the parser can reject them with a message that names the habit, instead of a vague "expected `=`" after `let mut`. Canonical messages: "Martite has no `mut`; a `sig` is defined once and a `reg` changes only through `.next`" — "no `ref` or `move`; a signal is a wire and can be read anywhere" — "Martite has no `static`; a `sig` or `reg` already exists for the whole life of the circuit" — "no `async`/`await`; every equation in an entity already runs at once, every clock cycle" — "no `dyn`; the circuit is fixed at elaboration". Two side benefits: a Rust-trained reader never meets `async` or `mut` used as a signal name, and Rust syntax highlighting — all that exists for `.mrt` files at first — colours these words correctly. This is a third class beside kernel keywords and words reserved for the planned language; it does not weaken the keyword rule (K1), which governs words Martite *uses*. Cost: `ref`, `async` and `static` are plausible hardware names; write `ref_clk`, `is_async`, `static_cfg`. Not reserved: Rust's own reserved-for-the-future words (`abstract`, `box`, `final`, `virtual`, `yield`, …) — nobody types them by habit, so reserving them would only take names away.

Decision: reserve generously now. The cost of a reserved word is one renamed user signal today; the cost of un-reserving is zero; the cost of late reservation is breaking published code.

### G1.6 Integer literals

```
IntLit      ::= (BinLit | HexLit | DecLit) WidthSuffix?
DecLit      ::= Digit ('_'? Digit)*               // (U1)
HexLit      ::= '0x' HexDigit ('_'? HexDigit)*    // (U1)
BinLit      ::= '0b' BinDigit ('_'? BinDigit)*    // (U1)
BinDigit    ::= '0' | '1'                         // (U1)
WidthSuffix ::= 'u' NonZeroDigit Digit*           // immediately adjacent: 5u8, 0x3Fu8; no '_', no leading zero (L4)
Digit       ::= '0'..'9'                          // (L2)
NonZeroDigit ::= '1'..'9'                         // (L4)
HexDigit    ::= Digit | 'a'..'f' | 'A'..'F'       // (L2)
```

- **One token, then classify (L3).** At any digit, the lexer munches the maximal run `Digit IdentCont*` (digits, letters, underscores) as a **single token**, then classifies it — the same technique as keyword recognition (G1.5). A well-formed `IntLit` (width suffix included) is an integer literal; anything else is **one error spanning the whole run**, with a classified message: "invalid digit `2` in binary literal" (`0b102`), "invalid digit `G` in hex literal" (`0xFG`), "unknown literal suffix `abc`" (`5abc`), "missing width after `u`" (`5u`), "uppercase `0X`; write `0x`" (`0X1F`). A malformed literal therefore never splits into literal + identifier (`5abc` is never `5`, `abc`), and a later signed-literal suffix (`i8`) is a classification change, not a lexical one.
- The prefixes are **lowercase-only** (L2): `0X1F` and `0B1` are not literals. Hex *digits* accept both cases (`0x3F` = `0x3f`); only the `0x`/`0b` prefix is case-fixed. (Diagnostic quality for `0X1F` comes from L3's one-token rule.)
- Underscores are digit separators, ignored for value, and must **separate digits** (U1): each `_` sits between two digits of the same literal. Placement between digits is otherwise free — thousands `1_000_000`, bytes `0xDE_AD`, nibbles `0b1001_0101`, field boundaries `0b1_010_01u6`, even per-bit `0b1_0_0_1_0_1_0_1` — there is deliberately **no grouping-position rule** (bit-field annotation is non-uniform by nature). **Planned lint/fmt item (U1):** a `martite fmt`/lint pass may later suggest conventional regrouping for *decimal* literals (e.g. `1_0_000` → `10_000`); never for hex/binary, where grouping is annotation. Doubled (`1__000`), trailing (`1000_`), and prefix-adjacent (`0x_FF`) underscores are malformed literals, classified by L3 ("underscore must separate digits"). The productions now also structurally require ≥1 digit after a prefix, so underscores-only bodies (`0x___`) are malformed the same way.
- The width suffix is digits only (L4): no underscores, no leading zero — `5u1_6`, `5u08`, `5u0` are malformed literals (classified by L3: "no underscores in a width", "width may not have a leading zero", "width must be at least 1"). Matches G2's `u[1-9][0-9]*` type rule, so the suffix and the type system never disagree about what a width looks like. Underscores remain fine in the value digits: `1_000u16`. The suffix has no lexical upper bound: an over-long width is a well-formed literal that check rejects against the width cap, read without overflow (C4, G2.3).
- **No octal.** `0o17` is one malformed-literal token by the rule above (L3) and is rejected in classification with a pointed message ("octal literals do not exist; use hex or binary"), not silently a decimal 0 followed by an identifier.
- Leading-zero decimals (`007`) are legal and decimal — there is no C-style octal trap.
- Width rules are semantic (MARTITE.md §4.5, §13.3): the lexer/parser accept any literal; fit-in-width and unambiguous-context checks happen in typecheck with proper spans. Suffix mismatch (`300u8`) is a typecheck error, not a parse error.
- **Diagnostic to plan (U6): `1.5`.** The one-token rule catches `1e3` and `5abc`, but `1.5` lexes as integer literal, `.`, integer literal, and a generic parse error would not mention the real cause. When an integer literal is immediately followed by `.` and another integer literal, report "Martite has no floating-point literals". A parser diagnostic; the lexing is unchanged.
- **Literal values are arbitrary-precision (L10).** The lexer produces a literal's value as a big integer, exact at any length — never a fixed-width machine type. Real designs routinely carry constants wider than any machine integer (256-bit keys, hash constants), and the width cap (2^16 bits, a G2 implementation limit diagnosed in check) bounds the worst case. The AST, IR `Const`, simulator and backends inherit the exact value; fit-into-declared-width stays a typecheck question. (Rust implementation note: `num-bigint` or equivalent.)

### G1.7 Operators and punctuation

Full kernel token inventory (longest match applies):

```
arith/logic:   !  &  |  ^  +  -  <<  >>
logical:       &&  ||                              (P2, added 2026-12-14)
comparison:    ==  !=  <  <=  >  >=
structure:     (  )  [  ]  {  }  ,  ;  :  ::  .  =
```

Notes:

- `=` (equation) vs `==` (comparison) are distinct tokens; `=` appears only in equations/declarations (G4), never in expressions, so the Verilog `if (a = b)` bug class cannot parse.
- `::` exists for the conversion turbofish `x.zext::<16>()` (G3). `:` is both the type-ascription and slice separator; context disambiguates in the parser (different productions), not the lexer.
- `&&` and `||` are kernel tokens (P2, decided 2026-12-14; previously deferred to Stage 6). They are logical AND / OR on `bit` only — a wider operand is a typecheck error — and they are **not** short-circuit: in the circuit phase both operands are simply gates, lowering to the same IR nodes as `&` / `|`. By longest match, `a&&b` is `a`, `&&`, `b`. Whether `&&` / `||` short-circuit in elaboration-phase code is a Stage-6 question that this decision does not settle.
- No `*`, `/`, `%`, `?:` in the kernel *operator* set — they lex as habit tokens (below) and die in the parser with pointed messages.

**Habit tokens — recognized, then rejected (L9).** The lexer also recognizes tokens Martite does not (yet) use, so the parser can reject them with a message that names the habit instead of the lexer stuttering over "unexpected character" one character at a time:

```
~   *   /   %   ?   ->   =>   ..   #   '   $   @   \   `
```

Canonical messages: "Martite has no `~`; bitwise NOT is `!`" — "no `*` in the kernel; multiplication arrives later as widening `a.wmul(b)` (MARTITE.md §4.3)" — "no `/` or `%` in the kernel" — "no `?:`; the mux expression is `if c { a } else { b }`" — "no `->`/`=>` in the kernel" — "no ranges; a slice is `x[hi:lo]`" — "no attributes (`#`) in the kernel" (C6: attributes are planned, so the message must not read as a permanent no) — "Martite has no character literals" (`'`). The last four are Verilog habits (U6): "Martite has no `$` system tasks (`$display`, `$finish`)" — "no `@` event controls; a `reg` updates on its entity's clock, with no sensitivity list" — "no `\` in Martite: no escaped identifiers and no line continuation" — "no `` ` `` directives or macros". With these, every printable ASCII character starts some token, so "unexpected character" is left for non-ASCII and control characters. (Inside a quoted run a backslash belongs to the run, below.) Adopting any of these later is non-breaking at the token level: the token already exists, only the parser's answer changes.

**Quoted runs — one token, always rejected (C6).** A double quote does not lex as a single character. It begins a *quoted run*, which is one token:

```
QuotedRun ::= '"' ( '\' (any char except CR or LF)? | any char except '"', '\', CR or LF )* '"'?    // (U7)
```

- The run ends at the closing `"` on the same line. If the line (or the file) ends first, the run ends there, before the line ending, and is *unterminated*.
- A backslash skips the next character, so `"say \"hi\""` is one run. No other escape is interpreted. A backslash takes the next character whenever there is one on the line; a backslash that is the last character on the line is simply part of the run (U7), so `"abc\` at the end of a line is one unterminated run, not a run followed by a stray `\` token.
- **Nothing inside a run is interpreted.** `//` and `/*` are inert, so a quoted `"a // b"` or `"/* draft"` cannot open a comment that swallows the rest of the line or file; and non-ASCII text inside a run is not a separate error (it must still be valid UTF-8, G1.1). Conversely a `"` inside a comment is inert.
- The parser rejects every quoted run: "Martite has no string literals" — or, unterminated, "unterminated string; Martite has no string literals". One mistake, one error, in the right place.
- The single quote `'` is **not** part of this: it stays a one-character habit token, because MARTITE.md §10.5 plans domain names of the form `'clk100`.
- Adopting string literals later (the `reason = "…"` field on attributes wants them, MARTITE.md §13.11) is then non-breaking at the token level, like the other habit tokens.

---

## G2. Types

### G2.1 Production and the type namespace

```
Type ::= Ident          // (K1)
```

- A type is resolved in the **type namespace** (K1/K2). Type position (after ':' in a port or declaration) is syntactically unambiguous, so the parser always knows which namespace a name belongs to. Note: `in reset: reset` and `sig u8: u4 = ...;` are legal.

- Built-in type names: `bit`, `clock`, `reset`, and the width types of an `Ident` matching `u[1-9][0-9]*` (same width shape as the literal suffix, L4). Recognition happens in resolution, not in the lexer (G1.4).

### G2.2 Built-in types

- **`uN`**: unsigned, N ≥ 1. Width is part of the type. (width cap: G2.3)

- **`bit`**: an alias for `u1` (U2). One type, two names: a `u1` value connects to a `bit` port with no conversion, type equality treats them as identical, and every operation legal on `u1` is legal on `bit`. Diagnostics echo the spelling the source used; compiler-synthesized types print as `u1`. (A distinct condition type, if ever wanted, is the reserved `bool` question at Stage 6 (K3). This alias does not foreclose it.)

- **`clock`, `reset`**: opaque, port-only types (MARTITE.md §4.2). A value of either type cannot be operated on, sliced, compared, or assigned. They can only be connected (a port wired to a port, or into an instantiation). This single restriction kills the "gated clock by accident" bug class at the type level: there is no way to write logic on a clock. Port-only enforcement is a checker rule (G2.3). The G4 interactions are checker rules too: a `reg` of type `clock` or `reset` is rejected, an entity containing any `reg` must have exactly one `clock` port; an entity may have at most one `reset` port, and one that declares any `reset`-form register (B1) must have **exactly one** (C4) — with two, it would be ambiguous which one resets the register. Note `reset` is also a positional word in `reg` declarations (K1). The type name and the positional word are separate roles, and neither makes it a keyword (G1.4).

- Types are equal if and only if they are identical (same built-in, same width). No subtyping, no implicit conversion (MARTITE.md §4.3).
- `iN` is deliberately absent. `i0`, `i8` remain legal value names (K2), and no user-declared type or entity can be named `i8` because such names must start uppercase (C3, G1.4) — so signed types arrive later without breakage on either side.

### G2.3 Checked later, not grammar

- Width cap of 2^16 is an implementation limit diagnosed in check (L10).
- A width is read without overflow however many digits it has (C4) — saturating is enough. `u99999999999999999999` as a type, or `5u99999999999999999999` as a literal suffix, is reported against the cap ("width exceeds the 2^16-bit limit"); it never wraps into a small legal width and never crashes the compiler. L10 makes literal *values* arbitrary-precision; this is the same guarantee for the other number in the type system.
- `u0` is invalid, "width must be at least 1".
- `u08` is invalid, "width may not have a leading zero". (L4/L3)
- `clock`/`reset` are legal only in port positions, with the checker rejecting any other usage. The grammar allows them anywhere a Type is allowed.
- Every type name that begins with a lowercase letter belongs to the language; entity names and user-defined type names (Stage 6: enums, structs, aliases) must begin with an uppercase letter — a resolution error otherwise (C3, G1.4). This replaces the narrower rule that a user type "may not redefine a built-in type name" (K1): no list of reserved type names is needed, now or when built-ins are added.
- Open, not decided: which namespace entity names live in (lean: the type namespace, as a struct name is in Rust, so an entity and a later enum cannot share a name); and how uppercase built-ins planned for Stage 6 (`Mem`, `Sig`) avoid colliding with user names.

## G3. Expressions — STUB

Open points for drafting:

- Precedence/associativity: adopt Rust's table restricted to kernel ops (unary `!`; then `<< >>`; then `&`; then `^`; then `|`; then `+ -` — note Rust puts arithmetic *above* shifts; decide and freeze), or require parentheses between operator families (bitwise vs arith vs shift), which kills the Verilog precedence-trivia class entirely. Lean: required parens between families; comparisons non-associative.
- Shifts (X3, decided 2026-12-15): in `Expr << k` and `Expr >> k` the right operand is an elaboration-time integer, not a circuit value — kernel: an unsuffixed integer literal. Checked later, not grammar: a suffixed literal or a signal as the amount is an error; an amount equal to or greater than the left operand's width is an error; zero is legal. The result has the left operand's width, zero-filled (MARTITE.md §4.3). Constant shifts have no IR node — they lower to slice and concatenation (MARTITE.md §5.2). Precedence of the shift operators is still open, above.
- Logical operators (P2, decided 2026-12-14): `&&` binds looser than comparison and `||` looser than `&&`, so `state == 3 && count == 0` needs no parentheses. Operands must be `bit`. Still open: whether mixing `&&` and `||` in one expression requires parentheses (lean: yes, consistent with the family rule above), and a style rule or lint for `&` vs `&&` on `bit`, which mean the same.
- `if cond { a } else { b }` as mux expression; `else` mandatory; braces mandatory; `else if` chaining allowed.
- Concat `{a, b, c}` vs if-arm braces: brace-initial expressions are forbidden in condition position (Rust's struct-literal rule, same cure); parenthesize to use a concat as a condition.
- Slice `x[11:4]` and index `x[4]`: constant bounds in kernel; `hi >= lo` checked semantically.
- Conversions `x.zext::<N>()` / `x.trunc::<N>()`: method-call syntax with mandatory turbofish; N is a const expression (kernel: literal).
- Member access `inst.port` (instance outputs) and `reg.next` only as equation LHS — grammar unifies as postfix `. Ident`; roles split in G4.

## G4. Declarations & equations — STUB

Open points for drafting:

- `sig name: Type = Expr ;`
- Registers have two forms (B1, decided 2026-12-14 — reset is opt-in per register):
  - `reg name: Type init Expr ;` — powers on at `Expr`; no reset logic.
  - `reg name: Type reset Expr ;` — powers on at `Expr` **and** returns to it when the domain reset is asserted.
- `init` and `reset` in a `reg` declaration are positional words, not keywords (K1): after the `Type`, the parser expects an `Ident` whose text is `init` or `reset`. Nothing else can legally follow a type there, so there is no ambiguity. (`reset` is therefore both a built-in type name and a positional word; neither role makes it a keyword.)
- Checked later, not grammar: `Expr` is an elaboration-time constant; an entity that declares a `reset` register must have exactly one `reset` port, and no entity may have more than one (C4); a register of type `clock` or `reset` is rejected.
- The semantics behind the two forms are in MARTITE.md §4.4 and §13.2 (brought into line with B1 on 2026-12-15): every register holds its declared value at power-on, in the simulator, in emitted Verilog (declaration initializer) and on silicon — on targets that supply power-on values; a backend for a target that does not must reject `init`-form registers (MARTITE.md §4.4, §12). A register's power-on value and reset value are always the same value — the `reset` form has one `Expr` for both roles, and no form declares them separately.
- `name.next = Expr ;` — LHS restricted form, not general expression.
- Output equation `name = Expr ;`
- Instantiation `let name = EntityName { port: Expr, ... } ;` — named ports only; trailing comma allowed; duplicate port names are a resolution error (parse accepts).
- Statement order irrelevant (simultaneous equations) — semantic note, no grammar impact.
- Lint to plan (U3): in an entity that has a `reset` port, an `init`-form register with feedback (its next value depends on its own current value) warns "`name` keeps state but is not reset; use `reset`". A warning, never an error; semantic, no grammar impact. Details in MARTITE.md §4.4; silencing follows U4.
- Warning control (U4): no kernel syntax. Warnings are silenced per build (`--allow <lint>`); per-declaration `#[allow(…)]` / `#[expect(…)]` attributes are a Stage 6 addition, non-breaking because `#` is already a habit token (G1.7). Magic comments are ruled out. Details in MARTITE.md §13.11.
- Diagnostic to plan (L9): the statement shape `name <= Expr ;` is Verilog/VHDL assignment muscle memory. `<=` lexes as the comparison operator and the kernel has no expression statements, so the statement **fails to parse** at `<=` (C5). Detect this shape and report "`<=` is less-or-equal; write `name.next = Expr`".

## G5. Entities, impl blocks, source files — STUB

Open points for drafting:

- `entity Name { (PortDecl ',')* PortDecl? }` with `PortDecl ::= ('in' | 'out') Ident ':' Type` — trailing commas allowed.
- `Name` must begin with an uppercase letter (C3, G1.4) — a resolution check; the grammar accepts any `Ident`.
- `impl Name { Item* }`; every `impl` must name a declared entity (resolution check).
- Source file ::= (EntityDecl | ImplDecl)* — multiple entities per file; no imports/modules in the kernel (single-file compilation unit; the multi-file story arrives with the package manager, MARTITE.md §2).
- Entity/impl pairing in the same file required in kernel? (Lean: yes, adjacency convention; enforce in resolution, not grammar.)

## G6. Token & keyword inventory; freeze

Inventory drafted 2026-12-15 by consolidating G1 for the lexer implementer; not yet reviewed. It adds no rules — every line cites the section that decides it, and where this section and G1 disagree, G1 wins. The freeze pass (G6.5) is still a stub.

### G6.1 Token kinds

Every byte of a source file belongs to exactly one token (L8, G0) — apart from a leading byte-order mark, which is skipped before the first token (G1.1). The stream stays lossless for a broken file too. The lexer produces two things: the token stream and a list of error reports (U7). Most errors are tokens of their own (the Error rows below), each with a report. An error *inside* a comment or a quoted run — a bare CR in a block comment, invalid UTF-8 in either — leaves that token whole and adds a report pointing at the bad bytes. The two lists are separate for a second reason: the bare-CR report is issued once per file (G1.2), however many bare-CR tokens there are. Kind names here are descriptive, not a required API.

| Class | Kind | Text | Decided in |
|---|---|---|---|
| Trivia | Whitespace | a run of space, tab, LF, CR LF | G1.2 |
| Trivia | Line comment | `//` up to, not including, the line ending; tagged ordinary, item doc (exactly `///`), or file doc (`//!`) | G1.3 |
| Trivia | Block comment | `/*` … `*/`, nesting by depth | G1.3 |
| Name | Identifier | `IdentStart IdentCont*` that is not a keyword and not a bare `_` | G1.4 |
| Name | Keyword | one of the 47 words in G6.2 | G1.5 |
| Name | Underscore | a bare `_`; reserved, rejected by the parser | G1.4 (U6) |
| Literal | Integer literal | arbitrary-precision value plus optional width suffix | G1.6 |
| Operator | 16 tokens | `!  &  \|  ^  +  -  <<  >>  &&  \|\|  ==  !=  <  <=  >  >=` | G1.7 |
| Structure | 12 tokens | `(  )  [  ]  {  }  ,  ;  :  ::  .  =` | G1.7 |
| Habit | 14 tokens | `~  *  /  %  ?  ->  =>  ..  #  '  $  @  \`  and the backtick | G1.7 (L9, U6) |
| Habit | Quoted run | `"` … `"` on one line | G1.7 (C6) |
| Error | Malformed literal | a `Digit IdentCont*` run that is not a well-formed integer literal | G1.6 (L3) |
| Error | Unterminated block comment | from the outermost unclosed `/*` to end of file | G1.3 |
| Error | Bare carriage return | a CR not followed by LF | G1.2 (C2) |
| Error | Invalid UTF-8 | a byte sequence that is not well-formed UTF-8, anywhere | G1.1 (L5) |
| Error | Unexpected character | anything else: a non-ASCII character or a control character outside comments and quoted runs | G1.1, G1.2 |
| End | End of file | — | — |

The filter between lexer and parser drops the three trivia kinds (L8). The parser rejects the habit kinds with their canonical messages (G1.7).

Every printable ASCII character starts some token (U6), so "unexpected character" can only be a non-ASCII or control character.

### G6.2 Keyword table

Whole-identifier lookup, case-sensitive (`Self` and `self` are different words), applied after a maximal identifier has been read (G1.5). 47 words in three classes:

```
kernel (9):                 else  entity  if  impl  in  let  out  reg  sig

reserved for later (31):    as  assert  break  const  continue  crate  domain  enum  extern  false
                            fn  for  inout  inst  loop  match  mem  mod  pub  return
                            self  Self  struct  super  trait  true  type  unsafe  use  where
                            while

habit keywords (7):         async  await  dyn  move  mut  ref  static
```

Not keywords — these lex as identifiers (G1.4, G1.5):

- Built-in type names `bit`, `clock`, `reset`, `uN`: recognized in name resolution, in type position (G2).
- Positional words `next`, `init`, `reset`: recognized by the parser in one slot each (G4).
- Names the checker rejects later: `_mrt…` (compiler-reserved), Verilog keywords used as user names (K4), entity names that do not start uppercase (C3).

A bare `_` is reserved and is not an identifier; it is the underscore token (G1.4, U6).

### G6.3 Scanning rules, in one place

1. **File start.** A leading UTF-8 byte-order mark is skipped; the first token then begins at byte offset 3 (G1.1).
2. **Longest match** decides every multi-character token (G0). The cases that matter: `//` and `/*` over `/`; `<<` and `<=` over `<`; `>>` and `>=` over `>`; `&&` over `&`; `||` over `|`; `==` and `=>` over `=`; `!=` over `!`; `->` over `-`; `::` over `:`; `..` over `.`.
3. **At a digit:** read the maximal `Digit IdentCont*` run as one token, then classify it as an integer literal or a malformed literal (G1.6, L3).
4. **At a letter or `_`:** read the maximal identifier, then classify it: exactly `_` is the underscore token (G1.4); a word in G6.2 is a keyword (G1.5); anything else is an identifier.
5. **At `"`:** read a quoted run to the closing quote or the end of the line; nothing inside is interpreted (G1.7).
6. **At `/*`:** count nesting depth; inside, `//` is inert. **At `//`:** read to the line ending; inside, `/*` and `"` are inert (G1.3).
7. **Line endings:** LF and CR LF each count as one line break; a bare CR is an error, reported once per file (G1.2).
8. **Spans** are byte offsets into the file; line and column for display are the diagnostic renderer's job (G1.1).

### G6.4 Points settled while consolidating (U6, decided 2026-12-15)

Writing this inventory turned up three gaps in G1. All three are decided and recorded where they belong:

- **A bare `_` is its own token**, rejected by the parser (G1.4).
- **`$`, `@`, `\` and the backtick are habit tokens** with messages aimed at Verilog habits (G1.7). Before this they were the only printable ASCII characters that started no token.
- **`1.5` gets a planned diagnostic**, "Martite has no floating-point literals" (G1.6).

### G6.5 Freeze pass — STUB

- Hand-derivation of the three acceptance programs, token by token, from this grammar — plus the small extra program with a compound condition (P2).
- Then the v0.1 tag is recorded here and §16.2 checked off in MARTITE.md.

---

## Decision log

Planned (documentation): a **rationale register** — a section or companion document giving every decision ID used in this spec (K*, L*, P*, B*, D*, N, U*) a stable anchor and a short descriptive exploration of the *why*, so any "(K1)"-style marker in the grammar text can become a link for a reader asking "why is it this way?". Grammar text keeps the bare ID markers either way; they become linkable once anchors exist. Until then, an ID resolves to its entry in `Martite-grammar-review.md` (or the Hematite reviews) and to its dated entry below.

- 2026-12-14 (G1): ASCII-only source outside comments; nesting block comments; `///`,`//!` reserved as doc comments; `uN` lexes as Ident; `next` contextual (member, not keyword); generous future-keyword reservation; no octal literals; `_mrt*` identifiers reserved to the compiler; `=` never an expression operator.
- 2026-12-14 (G1 review): FF/VT are lexical errors, not whitespace; CRLF counts as one line break in diagnostics; comments are token separators; keywords classified by whole-identifier lookup.
- 2026-12-14 (G1.3): block-comment nesting is by depth count; an unterminated comment is reported at the outermost unclosed `/*`; doc comments are line-only (`///`, `//!`) — `/**` and `/*!` are ordinary block comments, never doc syntax. Keyword lists alphabetized (G1.5).
- 2026-12-14: G1 review complete — all eight flagged decisions approved (ASCII-only source; generous keyword reservation; no octal; `uN` as identifier; `next` contextual; nesting block comments + line-only doc comments; `_mrt*` reserved to the compiler; `=` never in expressions).
- 2026-12-14 (G1.4/G1.5, K1): keyword rule adopted — a word is a hard keyword only if the parser dispatches on it at the start of a construct. Kernel keywords are now `else entity if impl in let out reg sig`. `bit`, `clock`, `reset` become built-in type names resolved like `uN`; `init` joins `next` as a positional word; types and values are separate namespaces. The reserved-for-later list is unchanged and still to be reviewed against the same rule.
- 2026-12-14 (G4, B1): reset is opt-in per register. `reg name: Type init Expr ;` is power-on only; `reg name: Type reset Expr ;` is power-on plus domain reset. `reset` is a positional word in that slot. MARTITE.md §4.4 and the acceptance programs need updating to match.
- 2026-12-14 (G1.5, K3): reserved-for-later list gains `assert`, `extern`, `inout`, `inst`, `struct`, `type` — each starts a planned construct, so each fits the dispatch rule. `mem` stays reserved, provisionally: kept if memories become a declaration form, released if they become a built-in type (decided with the Stage 6 memory design). Not yet considered: `break`, `continue`, `super`, `Self`, `crate`, and reserving `bool` in the type namespace.
- 2026-12-14 (G1.4, K4): user-declared names that are Verilog keywords (IEEE 1364-2005 list) are rejected in name resolution. Verilog only for now — SystemVerilog and VHDL keywords stay legal, protected by a `` `begin_keywords "1364-2005" `` guard in emitted files.
- 2026-12-14 (G1.4, K4): two names in the same scope that differ only by case are rejected in name resolution (entity names across the compilation unit; declared names within an entity). Keeps a VHDL backend and case-insensitive filesystems safe later.
- 2026-12-14 (G1.7/G3, P2): `&&` and `||` added to the kernel — `bit`-only, non-short-circuit, binding below comparison (`||` below `&&`). None of the three acceptance programs uses them, so the freeze pass needs a small extra test program with a compound condition.
- 2026-12-14 (naming): the name **Martite** is confirmed; GitHub and crates.io names to be claimed. The name stands unless a better one turns up before publication. The binary is `martite` on **every platform** — `mrt` on Windows resolves to Microsoft's `MRT.exe` in the system folder, and one command name keeps scripts, CI and documentation identical everywhere. This spec uses `martite` as the command name throughout (`martite fmt`). The `.mrt` source extension and the `_mrt_` generated-net prefix are unchanged. Still open, and belonging in MARTITE.md §6: the crate prefix (`martite-*` proposed, since the `mrt` crate name is taken).
- 2026-12-14 (G1.5/G4): `init` confirmed as a positional word, not reserved. Every register must still declare a start value with `init` or `reset`; "required in the declaration" and "reserved as a name" are separate rules. Accepted costs: word-list highlighters cannot tell the two uses apart, and giving `init` a construct-starting role later would be a breaking change.
- 2026-12-15 (G1.3, L1): the `LineComment` production no longer requires (or contains) the terminating LF — the comment ends before the LF or at EOF, and the LF lexes as whitespace. Fixes the defect that a line comment on an unterminated last line could not lex; keeps comment token text uniform across LF/CRLF/EOF endings and keeps comment spans off the next line.
- 2026-12-15 (G1.6, L2): `Digit` and `HexDigit` defined (they were used but undefined). Hex digits accept both letter cases; the `0x`/`0b` prefixes are lowercase-only — `0X1F`/`0B1` are errors, with the pointed message arriving via L3's one-token rule.
- 2026-12-15 (G1.6, L3): a maximal `Digit IdentCont*` run lexes as one token and is then classified — well-formed `IntLit` or a single malformed-literal error over the whole run ("invalid digit `2` in binary literal", "unknown literal suffix `abc`", …). Kills the literal-splits-into-literal-plus-identifier class (`5abc`, `0b102`, `0xFG`, `5u`, `1e3`); the `0o` octal rule becomes ordinary classification; a future `i8` suffix is not a lexical change.
- 2026-12-15 (G1.6, L4): `WidthSuffix ::= 'u' NonZeroDigit Digit*` — no underscores, no leading zero — matching G2's `u[1-9][0-9]*` type rule. `5u08`/`5u1_6`/`5u0` are malformed literals with classified messages (L3). Underscores remain legal in value digits.
- 2026-12-15 (G1.1/G1.2, L5): encoding edge cases pinned down. The lexer **skips a leading UTF-8 BOM** (deliberate, Rust-style; recorded here so the choice is not forgotten — rejecting would error at 1:1 on an invisible character); U+FEFF elsewhere stays an error. Invalid UTF-8 anywhere, including comments, is a lexical error. A lone CR is whitespace but not a line break (only LF and CRLF break lines). All control characters other than the four whitespace ones are errors outside comments. Spans are byte offsets; display columns are the renderer's job.
- 2026-12-15 (G1.3, L6): comment edge cases stated — `/*/` opens without closing (scan resumes after the opener); `/**/` is an empty block comment; `//` in a block comment and `/*` in a line comment are inert. Doc boundary matches Rust: exactly `///` is an item doc comment (`////`+ is ordinary — divider lines are not documentation); `//!` is the file/module form; doc text excludes a trailing CR.
- 2026-12-15 (G1.3): `/**/` stays grammatically legal (banning it would kill no bug class and only outlaw one spelling of nothing); recorded as a planned lint — "empty comment — delete?".
- 2026-12-15 (G0/G1.3, L8): the lexer is lossless — whitespace and comments are emitted as trivia tokens and filtered out between lexer and parser ("discarded" → "filtered"). The parser sees the same stream as before; `martite fmt`, doc tooling, and a future lossless syntax tree read the unfiltered stream. Precedent: rustc_lexer + rust-analyzer; counter-example: rustfmt's span-gap comment recovery.
- 2026-12-15 (G1.7/G4, L9): habit tokens `~ * / % ? -> => .. # ' "` are recognized by the lexer and rejected by the parser with pointed messages naming the habit; adopting any later is non-breaking at the token level. Planned G4 diagnostic: the statement shape `name <= Expr ;` (Verilog/VHDL assignment muscle memory, which parses as a comparison) reports "`<=` is less-or-equal; write `name.next = Expr`".
- 2026-12-15 (G1.6, L10): literal values are arbitrary-precision integers end-to-end (lexer → AST → IR `Const` → simulator/backends); no fixed-width machine type appears in the literal pipeline. Driven by routine >128-bit constants (crypto keys, hash constants); bounded by the G2 width cap (2^16 bits, an implementation limit diagnosed in check).
- 2026-12-15 (G1.6, U1): underscores in literal values must separate digits — each `_` between two digits. Doubled (`1__000`), trailing (`1000_`), and prefix-adjacent (`0x_FF`, previously blessed as an example) underscores are malformed literals, classified by L3. Placement between digits stays free: per-bit, nibble, and field-boundary grouping are all legal; a grouping-position rule was considered and rejected (bit-field annotation is intentionally non-uniform; decimal regrouping style belongs to `martite fmt`/lints). The rewritten productions structurally require ≥1 digit after a prefix, retiring the prose "must contain ≥1 digit" notes.
- 2026-12-15 (G2.2, U2): `bit` is a pure alias for `u1` — one type, two names; no conversion between them, identical in type equality; matches MARTITE.md §4.2. P2's `bit`-only rule for `&&`/`||` therefore means width-1-only. Diagnostics echo the source spelling; compiler-synthesized types print as `u1`. The reserved-`bool` question (K3, Stage 6) remains open and is not foreclosed by this alias.
- 2026-12-15 (G2): section drafted from the stub — `Type ::= Ident` (K1) with built-ins (`bit`, `clock`, `reset`, `u[1-9][0-9]*`) resolved in the type namespace; types equal iff identical, no subtyping or implicit conversion; `clock`/`reset` opaque and port-only (connect-only, rejected elsewhere by the checker); width cap, `u0`/`u08` messages, port-only enforcement, and built-in redefinition listed as check-phase rules in G2.3. `iN` recorded as deliberately absent and non-breaking to add later (K2).
- 2026-12-15 (G1.2/G1.3, C1/C2): carriage returns pinned down (IDs from `Martite-changes-review-2026-12-15.md`). **C1:** `LineComment` now stops before the first CR or LF, so a line comment never contains a CR. L1's production stopped only at LF, which left the CR of a CRLF ending inside the token and contradicted L1's own claim that comment text is identical across LF/CRLF/EOF endings; the claim is now true. L6's "doc text excludes a trailing CR" special case is retired — there is no CR to exclude. **C2:** a bare CR (one not immediately followed by LF) is a **lexical error anywhere in the file**, block comments included — "bare carriage return; use LF or CRLF line endings", reported once per file. CR is whitespace only as half of a CRLF pair. This supersedes L5's "a lone CR is whitespace but not a line break", under which the first `//` in a CR-only file silently commented out the rest of the file while many editors showed live code. Precedent, tested 2026-12-15: rustc (which has the L5 rule) compiles such a file with no diagnostic and drops the code; GCC and Python treat a lone CR as a line break. Treating a lone CR as a third line ending was considered and rejected: equally safe, but permanent support for an ending no current tool writes.
- 2026-12-15 (G4, B1 confirmed; X1 in `Martite-doc-consistency-notes.md`): MARTITE.md recorded a conflicting reset decision dated 2026-12-14 — reset per *entity* (a `reset` port reset every register; `init` was both the power-on and the reset value). Resolved in favour of this spec's per-register form, which is unchanged: `init` is power-on only, `reset` is power-on plus domain reset. The two principles are reconciled as: reset *style* (synchronous, active-high) is a property of the domain; whether a register *takes part* is declared per register. Added as an explicit rule: power-on and reset values can never differ. MARTITE.md §4.4, §4.6, §4.7 (`blinky.mrt` now uses `reset 0`), §5.2, §8, §13.2 and §16 updated to match, and the start-up release hazard recorded there as open question §13.10. Also added to MARTITE.md §4.4 and §12: the power-on promise is a target capability — a backend whose target cannot supply power-on values rejects `init`-form registers as a compile error for that target, and requires a guaranteed start-up reset for `reset`-form ones; the language is unchanged. Considered and rejected: per-entity (too coarse for the vendor advice MARTITE.md itself cites; cannot survive memories) and per-register opt-out, Amaranth-style (adding a reset port would silently change every existing register). Evidence: `docs/research/register-reset-prior-art.md`.
- 2026-12-15 (G1.5, K3): `mem` stays provisionally reserved — reaffirmed after a survey of how thirteen HDLs and IRs express memories (`docs/research/memories-prior-art.md`). No grammar change. The survey leans toward memories as built-in entities, which would need no keyword, but un-reserving later is free and reserving later is breaking. The shape of a memory, and how read/write collisions square with "no X state", are Stage 6 questions.
- 2026-12-15 (G4, U3): planned lint for unreset state — in an entity with a `reset` port, an `init`-form register with feedback (a counter, a state machine) draws a warning suggesting `reset`. Chosen over doing nothing (per-register opt-in makes the mistake possible: right at power-up, wrong after a warm reset) and over a hard rule (which would reject deliberately free-running registers). Does not fire without a `reset` port, so `freerun.mrt` is unaffected. The reach of "feedback" and the way to silence the lint are left for when it is built. The Stage 6 sketch in MARTITE.md §10.1 now declares its state register with `reset`.
- 2026-12-15 (G1.7/G4, U4; C6 first half): how warnings are silenced. Direction: Rust-style attributes on the declaration — `#[allow(lint_name)]`, preferably `#[expect(lint_name)]` — arriving in Stage 6, not in the kernel; no grammar change now, and none of it is breaking later because `#`, `[`, `]`, `(`, `)` are already tokens. In the kernel the only control is per build (`--allow <lint>`, `--deny warnings`). Magic comments are ruled out: a comment never changes tool behaviour. A `reason = "…"` field waits for string literals. Consequence applied now: the canonical parser message for `#` changes from "no attributes (`#`)" to "no attributes (`#`) in the kernel" (the first half of C6 in `Martite-changes-review-2026-12-15.md`; its second half, lexing a quoted string as one error token, is still open). Recorded in MARTITE.md §13.11 and §10.8.
- 2026-12-15 (G1.4/G2.3/G5, C3): entity names, and user-defined type names when they arrive, must begin with an uppercase letter — an error in name resolution otherwise. Every lowercase type name is thereby reserved to the language, so `iN`, `bool`, `usize` (already used in MARTITE.md §10.2) and any later built-in can be added without breaking user code. Only the first character is checked (`Uart_rx` is legal); CamelCase versus underscores is left to a later lint or `martite fmt`. Adopted in place of C3's proposal to reserve a list (`u[0-9]+`, `i[0-9]+`, `bool`): a list protects only the names someone thought of, and C3's premise that the kernel has no user-declared names of this kind overlooked entities — `entity bool { }` was legal. Also rejected: Rust's approach of letting user types shadow built-ins (checked with rustc 1.100: `struct i8 { v: u16 }` compiles with a style warning), because a width type must mean what it says. This settles the `bool` half of the open K3 item; `break`, `continue`, `super`, `Self`, `crate` remain open. Still open: which namespace entity names live in, and uppercase built-ins (`Mem`, `Sig`). All example entities in both documents already comply.
- 2026-12-15 (G1.6/G2.2/G2.3/G4, C4/C5/C7): three small fixes from `Martite-changes-review-2026-12-15.md`. **C4:** an entity may have at most one `reset` port and needs exactly one if it declares a `reset`-form register (matching MARTITE.md §4.6); and a width, in a type or a literal suffix, is read without overflow and reported against the 2^16-bit cap however many digits it has. **C5:** the G4 note on `name <= Expr ;` said the statement "parses as a comparison expression"; the kernel has no expression statements, so it fails to parse at `<=` — the note and the planned diagnostic are unchanged otherwise (the L9 entry above keeps its original wording). **C7:** this log is now in date order — the 2026-12-14 `init` entry moved up to its day, and the entries added on 2026-12-15 after the G2 draft put in the order they were decided.
- 2026-12-15 (G3, X3): shifts settled. The amount in `x << k` / `x >> k` is an elaboration-time integer with no width (kernel: an unsuffixed literal; a suffixed literal or a signal there is an error); an amount ≥ the operand's width is a compile error (as in Rust — rustc rejects `x << 8` on a `u8`; Verilog would silently give zero); zero is legal. In the IR, `Shl`/`Shr` leave the kernel `Binop` list, where the same-width rule described a variable shift the kernel does not have; constant shifts lower in the frontend to `Slice`/`Concat`, like `zext`/`trunc`. A variable-shift node arrives with the feature in Stage 6. MARTITE.md §4.3 and §5.2 updated. Shift precedence remains part of the open G3 precedence question.
- 2026-12-15 (G1.5, K3 closed; U5): the reserved-word list is complete for the freeze. **K3:** `break`, `continue`, `crate`, `Self`, `super` join the words reserved for the planned language — `break`/`continue` with the already-reserved elaboration loops, the others with the already-reserved module-path words. This closes K3. **U5:** a third class, *habit keywords* — `async`, `await`, `dyn`, `move`, `mut`, `ref`, `static` — reserved although Martite deletes their concepts, so that the parser can reject them with pointed messages ("Martite has no `mut`; …"), by analogy with the habit tokens (L9). With these, every Rust strict keyword is either used, reserved for later, or a habit keyword; Rust's reserved-for-the-future words are deliberately left free. Accepted cost: `ref`, `async` and `static` are no longer available as signal names. Noted for Stage 6, not decided: wrapping existing Verilog modules will meet port names that are Martite keywords (`in` and `out` are common), which needs an escape such as Rust's raw identifiers (`r#in`).
- 2026-12-15 (G1.7, C6 second half): a double quote begins a *quoted run* — one token up to the closing `"` on the same line, or to the end of the line if there is none; a backslash skips the next character; nothing inside is interpreted. The parser rejects the token with "Martite has no string literals". Replaces `"` as a single-character habit token (L9), under which the text between two quotes was lexed as code: `"a // b"` opened a line comment that swallowed the closing quote, `"/* draft"` opened a block comment that could swallow the rest of the file, and non-ASCII text inside quotes produced extra lexical errors. `'` is unchanged — it stays a single token for the planned `'clk100` domain names. G1.1 and G1.2 now exempt quoted runs, as they exempt comments. This completes C6.
- 2026-12-15 (G6): token and keyword inventory drafted from the stub for the lexer implementer — a consolidation of G1 that adds no rules. Sixteen token kinds; 47 keywords in three classes (9 kernel, 31 reserved, 7 habit); the scanning rules gathered in one list. Three small gaps surfaced and are listed in G6.4, undecided: the token kind of a bare `_`; the four ASCII characters that start no token (`$`, `@`, `\`, backtick — all Verilog habits); and a diagnostic for `1.5`. The freeze pass remains a stub.
- 2026-12-15 (G1.4/G1.6/G1.7/G6, U6): the three gaps found while drafting G6 are settled. A bare `_` lexes as its own underscore token, rejected by the parser, so adopting it as a wildcard later is non-breaking. `$`, `@`, `\` and the backtick become habit tokens with messages aimed at Verilog habits (system tasks, event controls, escaped identifiers and line continuation, directives) — L9 had covered only Rust and C habits; every printable ASCII character now starts some token. And the shape integer-literal `.` integer-literal (`1.5`) gets a planned parser diagnostic, "Martite has no floating-point literals". The inventory now has seventeen token kinds and fourteen single habit tokens. With this, nothing in G1 or G6.1–G6.4 is open; the lexer can be written against them.
- 2026-12-15 (G1.1/G1.3/G1.7/G6.1, U7): two gaps found while writing lexer test cases (`docs/lexer-test-cases.md`). **Errors inside a token:** a bare CR in a block comment, or invalid UTF-8 in a comment or quoted run, leaves that token whole; the error is reported against the bad bytes in a list of error reports that the lexer produces beside the token stream. Rejected: splitting the comment around the bad byte, which would yield a comment that is not a comment. **Trailing backslash:** in a quoted run, a backslash that is the last character on the line is part of the run. The production written earlier the same day stopped the run before it, leaving a stray `\` token and two errors for one mistake. Also corrected in G6.1: a leading byte-order mark belongs to no token.
- 2026-12-15 (naming): crate names decided. Library crates are prefixed `martite-*` (`martite-syntax`, `martite-ir`, …); the command-line crate is plain `martite`, so `cargo install martite` yields the `martite` binary. Closes the crate-prefix question left open in the 2026-12-14 naming entry. MARTITE.md §6 and §15 updated, along with every `mrt build`/`sim`/`emit` command there (X2 in `Martite-doc-consistency-notes.md`). Unchanged: the `.mrt` extension and the `_mrt_` generated-net prefix. Still to do: claim `martite` on GitHub and crates.io — a prefix gives no protection there, since crates.io has no namespaces.
- 2026-12-15 (licence): the project is licensed `MIT OR Apache-2.0`. `LICENSE-MIT`, `LICENSE-APACHE` and a README section added; reasoning in MARTITE.md §13.12. Also decided: the `martite` name on crates.io (checked free this day) is claimed with the first release that contains a working lexer.
