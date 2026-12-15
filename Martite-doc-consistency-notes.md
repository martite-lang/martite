# MARTITE.md vs the grammar spec — consistency notes

Written 2026-12-15, after transcribing MARTITE.md from the scan. Compares it with `Martite_kernel_grammar.md` (as of the 2026-12-15 changes). Nothing here has been applied to either file. IDs use **X** (cross-document).

The two documents were edited in different sessions on the same days, and they now disagree in a few places. X1 is the one that matters; the rest are small.

## X1 — the reset model (conflict)

Both documents record a reset decision dated 2026-12-14, and the decisions differ.

| | MARTITE.md | Grammar spec |
|---|---|---|
| Who opts in to reset | The **entity**: a `reset` port is optional; if present, every register in the entity is reset | The **register**: `reg x: T init v;` is never reset, `reg x: T reset v;` is (decision B1) |
| Keyword | `init` only; it is "both the power-up and the reset value" | `init` or `reset`, as positional words |
| Stated principle | "reset style is a domain property, not a per-reg attribute" (§5.2, §13.2) | "reset is opt-in per register" (G4, decision log) |

Today's G2 draft in the grammar spec follows the per-register model ("a `reset`-form register (B1) requires a `reset` port"), so the grammar side is internally consistent. MARTITE.md is the document that has not caught up — or the decision needs reopening.

**Status: resolved 2026-12-15 — per-register stands.** MARTITE.md was updated with the edits listed below, plus an explicit rule that power-on and reset values can never differ and a new open question (§13.10, start-up release). The grammar spec's decision log has the entry; the evidence is in `docs/research/register-reset-prior-art.md`. The Stage 6 sketch in §10.1 was changed from `init` to `reset` the same day, and a lint for unreset state is planned (§4.4).

**The two can be reconciled** with one sentence: reset *style* (synchronous or asynchronous, polarity) is a property of the domain; whether a given register *takes part* in reset is declared per register. That keeps MARTITE.md's principle and the grammar's syntax.

**Why I would keep the per-register form:** the common case is one entity holding both control state that needs reset (an FSM) and data-path registers that should not have it. Under the per-entity rule the only way to mix them is to split the entity in two.

**If per-register stands, MARTITE.md needs these edits:**

- §4.4 code block: the comment "init is the reset value", and add the `reset` form.
- §4.4 reset bullet: "`init` is mandatory and is both the power-up and the reset value".
- §4.6 first bullet: the `reset` port is required exactly when the entity declares a `reset` register.
- §4.7 `blinky.mrt`: as written, `reg count: u27 init 0;` would no longer be reset, leaving `rst` unused. It becomes `reg count: u27 reset 0;`.
- §4.7 `freerun.mrt`: unchanged in code; the comment can say it uses the `init` form.
- §5.2: the `Reg` node needs a "takes part in reset" flag, and the note "not a per-reg attribute" needs rewording.
- §8: the emitted-subset comment "resetless reg: just `r <= next;`" is chosen per register, not per entity.
- §13.2 and §16.1: reword to match.

**If per-entity stands instead,** the grammar spec's G1.4, G1.5, G2.2, G4 and decision-log entries for B1 need reverting, and `reset` stops being a positional word.

## X2 — command and crate names

MARTITE.md uses `mrt` as the binary and `mrt-*` as the crate prefix (§4.3, §6, §7, §9, §14). The grammar spec's decision log records the binary as `martite` on every platform, with `martite-*` proposed for crates because the `mrt` crate name is taken. MARTITE.md §6 is where that decision belongs.

**Status: applied 2026-12-15.** Every `mrt build` / `mrt sim` / `mrt emit` in MARTITE.md is now `martite …`, and §6 records the naming decision. The crate prefix was decided the same day: library crates are `martite-*` and the command-line crate is plain `martite`; the §6 layout and §15 are updated.

## X3 — shifts

§4.3 now says a shift amount is an elaboration-time constant in the kernel. §5.2 still lists `Shl|Shr` inside `Binop` with the rule `a.width == b.width == width`, which describes a variable shift by a same-width amount. With constant shifts, neither is needed in the kernel IR: lower them to `Slice`/`Concat` in the frontend, as `zext`/`trunc` already are, and reserve a separate shift node for Stage 6. The grammar's G3 should also say the right-hand side of a shift is a constant expression.

**Status: resolved 2026-12-15.** `Shl`/`Shr` are removed from the kernel `Binop` list and constant shifts lower to `Slice`/`Concat` in the frontend (§5.2). The shift amount is a width-less elaboration-time integer, an amount at or above the operand's width is a compile error, and zero is legal (§4.3; grammar spec G3).

## X4 — literal widths

The §4.3 rationale writes the accumulator idiom as `count + 1`. Both `blinky.mrt` and `freerun.mrt` write `count + 1u27`, and §13.3 (literal inference) is still open. Both spellings lex and parse identically, so the grammar freeze is unaffected, but the acceptance programs should show whichever form the type checker will accept as idiomatic.

## X5 — board file example

§13.2 says polarity is handled with a TOML `active_low` key and that the emitted top wrapper puts a two-flop synchronizer on the reset pin. The §9 example still shows `rst = { pin = "C2", iostandard = "LVCMOS33" }` with no `active_low`, and §9 does not mention the wrapper. As far as I know the Arty reset button is active-low, so the example as printed would hold the design in reset. Check the schematic and update the example.

**Status: confirmed and fixed 2026-12-15.** The Arty A7 schematic (rev E.2, sheet 5) shows the reset net pulled up to 3.3 V through 10 kΩ, with the red button connecting it to ground; it reaches the FPGA on pin C2. The button is active-low. The §9 example now has `active_low = true`, and §9 describes the top wrapper's inversion and two-flip-flop synchronizer.

## X6 — keyword guard and name contract

The grammar spec (K4) says each generated Verilog file opens with a `` `begin_keywords "1364-2005" `` directive, and that this belongs in MARTITE.md §8. It is not there yet. §8 and §12 also still say all user names survive verbatim, which predates the Verilog-keyword and case-collision rules.

**Status: applied 2026-12-15.** §8 shows the `begin_keywords` / `end_keywords` lines in the emitted subset and states both name rules; §12's name-preservation contract points to them.

## X7 — the runner-up names

§13.9 lists `bloomery` as "checked and taken". My web search on 2026-12-14 found no crate of that name, and I suggested it as a second choice. A direct check is more reliable than a web search, so treat `bloomery` as taken and disregard that suggestion.

Worth adding to §13.9: the GitHub name `martite` is held by a personal account, so the organisation is `martite-lang`.

## X8 — `.mir` (cosmetic)

The IR text format is now `.mir`. rustc already uses "MIR" for its mid-level IR, so the name will collide in conversation and search with Rust readers. No action needed unless it bothers you.

## Already consistent (no action)

- `bit` as an alias for `u1` (§4.2 and U2).
- Power-on value emitted as a declaration initializer (§8 and B1's first half).
- Same-width wrapping arithmetic, with Clash cited correctly this time (§4.3, §13.1).
- Opaque, port-only `clock` and `reset` (§4.2 and G2.2).
- `freerun.mrt` as the third acceptance program (§4.7, §6, §16 and the grammar's freeze criterion).
