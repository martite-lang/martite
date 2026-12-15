<!--
Transcribed from a photographed printout (Martite_kernel_grammar.pdf, 8 pages).
Two rendering glitches in the printout are repaired here:
  1. The "Open points for drafting" items in G2-G5 had run together into one paragraph; they are lists again.
  2. Three G1.3 bullets had been swallowed into footnote 1; they are back under G1.3.
Two content changes since the printout, both decided 2026-12-14 (IDs from Martite-grammar-review.md
and Hematite-design-review.md):
  - K1/K2, the keyword rule: touches G1.4, G1.5, G2, G4 and the decision log; edits are marked "(K1)".
  - B1, opt-in register reset: touches G1.4, G1.5, G4 and the decision log; edits are marked "(B1)".
-->

# Martite kernel grammar (working spec)

Status: **draft — G0+G1 approved 2026-12-14 (G1.4/G1.5 amended the same day, K1); G2-G6 stubs.** Companion to MARTITE.md §4 (kernel semantics) and §16.2 (grammar freeze). Freeze criterion: `passthrough.mrt`, `blinky.mrt`, and `freerun.mrt` derive token-by-token from this grammar; tag v0.1; grammar changes after that are versioned events.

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

- Token-level productions (G1) describe the lexer; all other productions consume the token stream (whitespace/comments already discarded).
- **This grammar is documentation and test oracle, not generator input.** The parser is handwritten recursive-descent (MARTITE.md §6). As a result every production is kept predictive with no left recursion, and any required lookahead is noted explicitly where it occurs.
- **Parse permissively, reject semantically.** Restrictions that the checker can diagnose with a better span/message than the parser (width validity, driver rules, phase rules) are *not* encoded in the grammar. Each section notes which constraints are prose ("checked later"), not productions.
- The lexer uses longest-match (maximal munch). Be aware the famous consequence: `>>` vs closing two generic arguments cannot happen in the kernel (no nested generics can occur); However this becomes possible later at Stage 6 and is recorded as a G3 note.

---

## G1. Lexical structure

### G1.1 Source encoding

Source files are UTF-8. Outside comments, only ASCII is significant; any non-ASCII byte outside a comment is a lexical error. (Future string literals, if any, will revisit this.)

Rationale: identifiers must survive verbatim into emitted Verilog, Xilinx Design Constraints (XDC), and Integrated Logic Analyzer (ILA) probe lists (MARTITE.md §12). Verilog identifiers are ASCII; staying ASCII end-to-end makes name preservation a non-event.

### G1.2 Whitespace

Whitespace is exactly four characters: space (U+0020, `' '`), horizontal tab (U+0009, `'\t'`), carriage return (U+000D, `'\r'`), and line feed (U+000A, `'\n'`). Separators only with no significance beyond token boundaries. No line-continuation character exists.

- Other control characters are **not** whitespace: form feed (U+000C) and vertical tab (U+000B) are lexical errors ("unexpected character"), never silently skipped.
- CRLF lexes as whitespace like any other; for spans and diagnostics a CRLF pair counts as **one** line break, so error line numbers agree across platforms.

### G1.3 Comments

```
LineComment  ::= '//' (any char except LF)* LF
BlockComment ::= '/*' ( any char | BlockComment )* '*/'     // nests
```

- Block comments **nest**[^1]: the lexer counts depth — each `/*` increments, each `*/` decrements, and the comment ends when depth returns to zero. `/* a /* b */ c */` is one comment. An unterminated block comment (EOF at depth > 0) is a lexical error reported at the **outermost** unclosed `/*` — where the runaway region began — not at EOF. (Implementation note: nesting is not a regular language; a regex-driven lexer such as `logos` needs a custom callback for the comment body.)
- `///` and `//!` lex as ordinary line comments in the kernel but are **reserved as doc comments** (`///` documents the item that follows; `//!` the enclosing file/module): the lexer tags them so future tooling can consume them without a lexical change.
- Doc comments are **line-only**: `/**` and `/*!` have no special meaning now or later — each is simply a nested block comment whose first character happens to be `*` or `!`. Recorded explicitly so the block forms are never reserved by folklore: one canonical doc syntax, and nothing for `martite fmt` to normalize between.
- Comments are token separators, exactly like whitespace: `a/* */b` is two tokens (`a`, `b`). The parser never sees comments; they survive only in spans.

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
  - Emitter consequence (belongs in MARTITE.md §8): each generated file opens with `` `begin_keywords "1364-2005" `` and closes with `` `end_keywords ``, so a tool that reads the file as SystemVerilog still accepts names such as `bit`. Tool support to be confirmed in the Stage 4 tests (Verilator, Icarus, Yosys, Vivado).
  - A future VHDL backend handles VHDL keyword collisions itself (mangling internal names); it has no existing users to break.
- **Case-only collisions (K4, decided 2026-12-14).** Two names in the same scope that differ only by letter case are an error — diagnosed in name resolution, pointing at both declarations. Identifiers are ASCII, so the comparison is plain ASCII case-folding. The scopes are: (1) entity names across the compilation unit (`Top` vs `top`), and (2) the names declared inside one entity — ports, `sig`s, `reg`s and instances (`count` vs `Count`). Types and values are separate namespaces and are not compared with each other. Identifiers stay case-sensitive: `Count` alone is a legal name, and a name that differs only by case from a Verilog keyword (`Wire`) is legal.
- A bare `_` is not an identifier (reserved for future wildcard/match).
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
as   assert   const   domain   enum   extern   false   fn   for   inout
inst   loop   match   mem   mod   pub   return   self   struct   trait
true   type   unsafe   use   where   while
```

(K3, 2026-12-14: `assert`, `extern`, `inout`, `inst`, `struct`, `type` added.)

`mem` is reserved **provisionally** (K3). It is needed only if memories become a third kind of declaration next to `sig` and `reg` (`mem ram: ...`). MARTITE.md §10 currently plans memories as a built-in type (`Mem<W, DEPTH>`), which needs no keyword; the two documents disagree and the memory design at Stage 6 settles it. If the built-in type wins, un-reserve `mem` in the same change — that breaks nothing.

Decision: reserve generously now. The cost of a reserved word is one renamed user signal today; the cost of un-reserving is zero; the cost of late reservation is breaking published code.

### G1.6 Integer literals

```
IntLit      ::= (BinLit | HexLit | DecLit) WidthSuffix?
DecLit      ::= Digit (Digit | '_')*
HexLit      ::= '0x' (HexDigit | '_')*          // must contain ≥1 HexDigit
BinLit      ::= '0b' ('0' | '1' | '_')*         // must contain ≥1 of 0/1
WidthSuffix ::= 'u' DecLit                      // immediately adjacent: 5u8, 0x3Fu8
```

- Underscores are digit separators, ignored for value; `0x_FF`, `1_000` fine; a literal of only underscores after the prefix is an error.
- **No octal.** `0o` is a lexical error with a pointed message ("octal literals do not exist; use hex or binary"), not silently a decimal 0 followed by an identifier.
- Leading-zero decimals (`007`) are legal and decimal — there is no C-style octal trap.
- Width rules are semantic (MARTITE.md §4.5, §13.3): the lexer/parser accept any literal; fit-in-width and unambiguous-context checks happen in typecheck with proper spans. Suffix mismatch (`300u8`) is a typecheck error, not a parse error.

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
- No `*`, `/`, `%`, `?:` in the kernel token set.

---

## G2. Types — STUB

Open points for drafting:

- `Type ::= Ident` (K1). The built-in type names are resolved in the type namespace: `bit`, `clock`, `reset`, and `UIntType`, an `Ident` matching `u[1-9][0-9]*`. (Was `'bit' | 'clock' | 'reset' | UIntType` with the first three as keywords.)
- User-defined types (Stage 6: enums, structs) may not redefine a built-in type name — resolution error (K1).
- Width cap as implementation limit (suggest 2^16) diagnosed in check.
- `clock`/`reset` legal only in port positions — grammar allows them anywhere a Type is allowed; the checker rejects (better message).

## G3. Expressions — STUB

Open points for drafting:

- Precedence/associativity: adopt Rust's table restricted to kernel ops (unary `!`; then `<< >>`; then `&`; then `^`; then `|`; then `+ -` — note Rust puts arithmetic *above* shifts; decide and freeze), or require parentheses between operator families (bitwise vs arith vs shift), which kills the Verilog precedence-trivia class entirely. Lean: required parens between families; comparisons non-associative.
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
- Checked later, not grammar: `Expr` is an elaboration-time constant; an entity that declares a `reset` register must have a `reset` port; a register of type `clock` or `reset` is rejected.
- The semantics behind the two forms belong in MARTITE.md §4.4, which still describes `init` as "the reset value" and needs updating: every register holds its declared value at power-on, in the simulator, in emitted Verilog (declaration initializer) and on silicon.
- `name.next = Expr ;` — LHS restricted form, not general expression.
- Output equation `name = Expr ;`
- Instantiation `let name = EntityName { port: Expr, ... } ;` — named ports only; trailing comma allowed; duplicate port names are a resolution error (parse accepts).
- Statement order irrelevant (simultaneous equations) — semantic note, no grammar impact.

## G5. Entities, impl blocks, source files — STUB

Open points for drafting:

- `entity Name { (PortDecl ',')* PortDecl? }` with `PortDecl ::= ('in' | 'out') Ident ':' Type` — trailing commas allowed.
- `impl Name { Item* }`; every `impl` must name a declared entity (resolution check).
- Source file ::= (EntityDecl | ImplDecl)* — multiple entities per file; no imports/modules in the kernel (single-file compilation unit; the multi-file story arrives with the package manager, MARTITE.md §2).
- Entity/impl pairing in the same file required in kernel? (Lean: yes, adjacency convention; enforce in resolution, not grammar.)

## G6. Token & keyword inventory; freeze — STUB

- Consolidated inventory auto-derivable from G1; re-list for the lexer implementer.
- Freeze pass: hand-derivation of the three acceptance programs; then v0.1 tag recorded here and §16.2 checked off in MARTITE.md.

---

## Decision log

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
