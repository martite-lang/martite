<!--
Transcribed from an iPhone scan of the printed design doc (Martite.pdf, 22 pages), 2026-12-15. The repeated page title on page 1 is omitted.
Content change since the printout, decided 2026-12-15:
  - Reset is opt-in per register (B1 in Martite_kernel_grammar.md; X1 in Martite-doc-consistency-notes.md). Touches §4.4, §4.6, §4.7, §5.2, §8, §12, §13.2, §16; adds open question §13.10. Includes the rule that the power-on promise is a target capability (§4.4, §12), the planned unreset-state lint (§4.4), and the §10.1 sketch changed from `init` to `reset`.
  - Shifts (X3 in Martite-doc-consistency-notes.md): §4.3 gains the three rules for the shift amount; §5.2 drops `Shl|Shr` from `Binop` and lowers constant shifts to `Slice`/`Concat`.
  - Licence decided: MIT OR Apache-2.0 (§13.12; §16 item 3 updated).
  - X2 and X6 in Martite-doc-consistency-notes.md: the binary is `martite` throughout, and the crates are `martite-*` with the command-line crate named `martite` (§6, §15); §8 and §12 gain the Verilog keyword guard and the name rules from K4.
  - Entity names must begin with an uppercase letter (C3 in the grammar spec): one bullet added to §4.6.
  - Silencing warnings: direction decided (§13.11, new Stage 6 item §10.8); the §4.4 lint points to it.
  - §9 board example (X5 in Martite-doc-consistency-notes.md): `active_low = true` added to the reset pin, and the top-wrapper reset synchronizer that §13.2 promises is now described in §9. Evidence: docs/research/register-reset-prior-art.md.
-->

# Martite — a Rust-flavored hardware description language

> *Martite (Fe₂O₃): rust, crystallized into something hard.*

A design document / working plan for a new HDL targeting FPGAs (first target: Xilinx 7-series / Zynq-7000), written to be reviewed, argued with, and revised.

---

## 1. Vision

Martite is a **standalone HDL** (not an embedded DSL, not HLS) that takes the good parts of Rust — the type discipline, the ownership idea, the `unsafe` culture, the tooling standards — and rebuilds them around hardware semantics:

- The body of a module is **a set of simultaneous equations**, not a sequence of steps. Everything exists at once; the clock is the only notion of time.
- **One semantics.** If it compiles, simulation and silicon agree. There is no "simulation language" vs "synthesizable subset" split.
- **The compiler proves structural properties**: exactly one driver per net, no width mismatches, no combinational loops, (later) no unblessed clock domain crossings, (later) pipeline latency alignment.
- **Escape hatches are explicit.** Anything the checker cannot prove lives in an `unsafe`-marked construct: greppable, reviewable, rare.
- **Verilog is an output format, never the semantic contract.** Semantics are defined against the Martite IR. Verilog emission is one backend among several (EDIF/DCP and open bitstream flows are others).

### What Martite is *not*

- Not HLS. The designer controls cycle-by-cycle structure; the compiler automates bookkeeping (width/driver/domain/latency checking), never invents timing.
- Not a simulation-first event-driven language. No sensitivity lists, no delta cycles, no `#10` delays, no X-propagation pseudo-semantics.
- Not (initially) an ASIC flow. FPGA first; 7-series first.

---

## 2. Design principles (carried over from Rust, reinterpreted)

| Rust concept | Martite reinterpretation |
|---|---|
| Ownership / one `&mut` | **One driver per net**, enforced statically |
| Lifetimes `'a` | **Clock domains** (erased type params constraining composition); later, pipeline stages |
| `unsafe` | Unverified constructs: raw CDC crossings, vendor primitive instantiation, intentional comb loops |
| Enums + `match` | FSM states with payload; exhaustiveness checking |
| Traits | Typed interface bundles with direction + protocol contracts (AXI, handshakes) |
| Const generics | Widths, depths, geometry as checked compile-time parameters |
| `Result` / `?` | Typed elaboration-time errors |
| Cargo / rustfmt / LSP | Package manager for IP cores, canonical formatter, IDE server |
| `const fn` phase split | **Elaboration phase vs circuit phase**, first-class and tracked by the type system |

Deleted concepts (meaningless or harmful in hardware): heap, pointers, `Box`, threads, `async`, `Drop`, runtime recursion, sequential-execution-as-default.

### The two-phase rule (decide on day one)

Every HDL is secretly two languages:

1. **Elaboration language** — runs on the workstation, builds the circuit: parameters, loops, conditionals over configuration.
2. **Circuit language** — describes what exists on the fabric.

Verilog blurs these (`generate` vs `always`) and the blur causes a whole category of confusion. In Martite the phase distinction is first-class: elaboration code looks like ordinary Rust-ish code; circuit contexts have circuit semantics; the type system tracks which phase every value belongs to. Retrofitting this is much harder than any syntax decision — it goes in the kernel.

---

## 3. Roadmap overview

| Stage | Deliverable | Proves |
|---|---|---|
| 0 | Kernel semantics on paper (this doc, §4) | Every construct has exactly one meaning |
| 1 | **IR** (the real product, §5) | Netlist data model; backends become serializers |
| 2 | Frontend: parser → typed AST → elaboration → IR (§6) | Width/driver/loop checking works |
| 3 | **Simulator over the IR** (§7) | Millisecond test cycles, VCD waveforms, no board needed |
| 4 | Backend #1: structural-Verilog-as-serialization (§8) | Whole pipeline de-risked; works with Vivado *and* Yosys |
| 5 | Hardware bring-up: switch→LED, then counter blinky (§9) | Clocks, resets, constraints, real silicon |
| 6 | Language growth: enums/match, interfaces, clock domains, pipelines (§10) | Each feature driven by a design that hurts without it |
| 7 | Deeper backends: tech mapping → EDIF/DCP (RapidWright), openXC7 → bitstream (§11) | Independence from vendor synthesis, then from vendor tools |

MVP = stages 0–5. Achievable as a disciplined side project; real the whole way (writing `.mrt`, simulating, blinking silicon).

---

## 4. Stage 0 — the kernel language

Ruthless minimalism: every feature *not* in the kernel is a month saved. The kernel is the smallest language that is really Martite.

### 4.1 Kernel scope

**In:** entities (modules) with typed ports; combinational nets; registers with init values; unsigned integer types `u1..uN`; literals; a small expression set; `if/else` as a mux *expression*; bit slicing/concatenation; explicit width conversion; hierarchical instantiation; one implicit clock+reset domain per entity.

**Out (deliberately, until Stage 6+):** enums/match, traits/interfaces, multiple clock domains, memories/BRAM, parameters/generics, pipelines, signed arithmetic, tri-state, `unsafe` constructs, vendor primitive instantiation.

### 4.2 Types

- `bit` — alias for `u1`.
- `uN` — unsigned, N ≥ 1 (e.g. `u8`, `u27`). Width is part of the type.
- `clock`, `reset` — opaque port-only types. Cannot be operated on, sliced, or assigned; they can only be connected. This single rule kills the "gated clock by accident" class of bugs at the type level.
- **No implicit width changes, ever.** Conversions are explicit:
  - `x.zext::<16>()` — zero-extend to u16 (target must be wider)
  - `x.trunc::<8>()` — truncate to u8 (target must be narrower)

### 4.3 Kernel arithmetic rule (decided 2026-12-14 — see §13.1)

Binary arithmetic/logic requires **same-width operands**; result is the same width; `+`/`-` wrap mod 2^N (hardware's release mode — there is no panic). Comparison operators (`==`, `!=`, `<`, `<=`, `>`, `>=`) require same width, return `bit`.

- Intent is expressed by name, not by implicit width games (Stage 6): `a.addc(b) -> (uN, bit)`, widening `a.wadd(b) -> u(N+1)`, saturating `a.sadd(b)` — Martite's analog of Rust's `carrying_`/`checked_`/`saturating_` family.
- The simulator grows an opt-in overflow lint (`martite sim --trap-overflow`) flagging any wrap at a bare `+`/`-`: Rust's "overflow visible in debug" ethos as a diagnostic, never a semantic fork between sim and silicon.
- Shifts: `x << k` / `x >> k` keep `x`'s width, zero-fill; `k` is an elaboration-time constant in the kernel. Variable shifts are a Stage-6 feature (a barrel shifter should look like one).
  - The shift amount is a plain integer, not a signal (decided 2026-12-15): it belongs to the elaboration phase, like the bounds in `x[11:4]`, so it has no width. In the kernel it is an unsuffixed integer literal; `x << 3u8` is an error ("a shift amount is a constant, not a signal"), and so is a signal there ("variable shifts are not in the kernel").
  - Shifting by the operand's full width or more is a compile error: `x << 27` on a `u27` would clear every bit, which is a mistake, and with a constant amount it is always detectable. (Rust rejects `x << 8` on a `u8` the same way; Verilog silently yields zero.)
  - Shifting by zero is legal and does nothing.
- No `*` in the kernel. Multiplication lands later as widening `a.wmul(b) -> u(N+M)` first; a wrapping `*` operator only if real designs demand it.

Rationale: zero surprise, zero implicit extension; the accumulator idiom (`count.next = count + 1`) stays clean; types don't change shape under re-parenthesization; lossless subtraction would require signed types the kernel doesn't have. Precedent: Clash wraps `Unsigned n` by default with named growing ops; SpinalHDL's `+` is same-width with `+^` to expand. Grow-by-one (Amaranth-style) was considered and rejected — see §13.1.

### 4.4 Declarations and the one-driver rule

```
sig name: type = expr;        // combinational net, defined by its expression
reg name: type init expr;     // register; powers on at expr, never reset
reg name: type reset expr;    // register; powers on at expr and returns to it on reset
name.next = expr;             // the register's next-value equation (exactly once)
```

- A `sig` is *defined by construction* — there is no way to "assign" to it elsewhere. One driver per net falls out of the syntax.
- A `reg` has exactly one `.next` equation. Zero → compile error ("register never driven"); two → compile error ("second driver").
- All equations in an entity body are **simultaneous**. Order of statements is irrelevant to meaning. Reading `count` in any expression reads the *current* (registered) value; `count.next = ...` defines the value after the next clock edge.
- Reset semantics (kernel, decided — see §13.2): synchronous, active-high, and **opt-in per register**. A `reset`-form register returns to its declared value while the domain reset is asserted; an `init`-form register is never reset. Every register declares a value with one word or the other, and that value is its power-up state (bitstream INIT / GSR) — no X state exists in the language.
- **One value, two roles.** A register's power-on value and its reset value are always the same value: there is no way to declare them separately. (Tools disagree about which wins when the two differ, and some FPGA families require them to be equal — see `docs/research/register-reset-prior-art.md`.)
- The reset port is optional: an entity needs one only if it declares a `reset`-form register.
- **Planned lint — unreset state (decided 2026-12-15; U3 in the grammar spec).** In an entity that has a `reset` port, an `init`-form register with feedback — one whose next value depends on its own current value, such as a counter or a state machine — draws a warning: "`state` keeps state but is not reset; use `reset`". Rationale: with reset opt-in per register, choosing `init` for a state machine by mistake gives a design that is right at power-up and wrong after a warm reset, and Xilinx's own test (WP272) is that circuits with feedback are the ones that need a reset. It is a warning, never an error: a deliberately free-running register is legitimate, and a hard rule would reject real designs. It does not fire in an entity with no `reset` port (`freerun.mrt`). Working name `unreset_state`. Silencing follows §13.11: per build with `--allow unreset_state` in the kernel, per declaration with an attribute from Stage 6. Still to settle when the lint is built: how far "feedback" reaches (through other registers, through instances). The answer to §13.10 may tighten it.
- **The power-on promise is a target capability.** Holding a declared value from the moment of power-up depends on the chip. Xilinx 7-series loads every flip-flop's start value from the bitstream; some targets cannot (flash-based FPGAs whose flip-flops power up in an unknown state; ASICs, which have no bitstream). Every backend declares whether its target supplies power-on values (§12). If it does not, an `init`-form register is a **compile error for that target** — "this target has no power-on values; `count` must use `reset`" — never emitted Verilog whose initializer the target's tools would silently ignore. `reset`-form registers stay legal there: they hold their value from the first reset rather than from power-up, so the target's board contract must guarantee a reset at start-up. The language itself is unchanged; the same source builds for any target that does supply power-on values.

### 4.5 Expressions

```
literal:   0, 1, 0x3F, 0b1010_1100    (width inferred from context; must be unambiguous)
           5u8                        (explicitly typed literal)
ops:       ! & | ^   + -   == != < <= > >=   << >>
mux:       if cond { a } else { b }             // expression, both arms same type
slice:     x[4]       -> bit                    // constant indices in kernel
           x[11:4]    -> u8                     // [hi:lo], inclusive, like Verilog part-select
concat:    {a, b, c}  -> width = sum of widths  // a is MSBs
convert:   x.zext::<N>(), x.trunc::<N>()
```

### 4.6 Entities and instantiation

```
entity Name {
    in  clk: clock,
    in  rst: reset,
    in  foo: u8,
    out bar: u8,
}

impl Name {
    // sigs, regs, equations, instances
}
```

- Each entity has **one implicit clock domain** in the kernel: the `clock` port (there must be exactly one if the entity contains any `reg`) and an optional `reset` port (zero or one; required if the entity declares any `reset`-form register). All `reg`s in the entity clock on it. Multi-domain is a Stage-6 feature with checker support; it is *not* expressible in the kernel, so it cannot be expressed wrong.
- Entity names begin with an uppercase letter (`Blinky`, `Uart_rx`; not `uart_rx`). Every lowercase type name is reserved to the language, so future built-ins such as `iN`, `bool` or `usize` can never collide with a user's name (grammar spec G1.4, decision C3). The same rule will apply to user-defined types in Stage 6.
- Output ports are driven by equations in the body (`bar = expr;`) — same one-driver rule.
- Instantiation, named ports only (no positional):

```
let div = Divider { clk: clk, rst: rst, tick_in: count[26] };
sig slow: bit = div.tick_out;
```

### 4.7 The first three programs

`examples/passthrough.mrt` — proves the whole pipeline with zero clocks:

```
// Switch -> LED. Pure combinational. The "hello, world" of the toolchain.
entity Top {
    in  sw:  u4,
    out led: u4,
}

impl Top {
    led = sw;
}
```

`examples/blinky.mrt` — proves clocks, reset, registers:

```
// Counter blinky: LED toggles at ~1 Hz from a 100 MHz clock.
entity Blinky {
    in  clk: clock,
    in  rst: reset,
    out led: bit,
}

impl Blinky {
    reg count: u27 reset 0;
    count.next = count + 1u27;
    led = count[26];
}
```

`examples/freerun.mrt` — proves the optional-reset path (§4.4, §13.2):

```
// Free-running counter: no reset port. The register uses the `init` form:
// it powers up at its declared value (bitstream INIT / GSR) and is never
// reset. Exercises the resetless emission template (`reg r = INIT;` + bare
// `r <= next;`).
entity Freerun {
    in  clk: clock,
    out led: bit,
}

impl Freerun {
    reg count: u27 init 0;
    count.next = count + 1u27;
    led = count[26];
}
```

These three programs are the Stage 0–5 acceptance tests. When `blinky.mrt` goes from text → IR → simulation waveform → bitstream → blinking board, the MVP exists; `freerun.mrt` must blink identically with no reset wired at all.

---

## 5. Stage 1 — the IR (the actual product)

> *FIRRTL's lesson: Chisel-the-language is replaceable; FIRRTL-the-IR is the asset. Get the IR right and backends become serializers.*

### 5.1 Shape

A **hierarchical netlist**: one graph per entity + instances referencing other entities. Passes may flatten, but hierarchy (and names!) are preserved by default all the way to backends — names must survive into the ILA at 2 a.m.

Representation (Rust): arena of nodes per module, `NodeId` indices, no pointers. Every node carries: width, optional source name, source span (for errors and for name generation in backends).

### 5.2 Kernel node set

```
-- sources --
Input    { name, width }
Const    { width, value }

-- combinational --
Unop     { op: Not, a }
Binop    { op: And|Or|Xor|Add|Sub, a, b }            // a.width == b.width == width
Cmp      { op: Eq|Ne|Lt|Le|Gt|Ge, a, b }             // -> width 1
Mux      { sel, a, b }                               // sel: width 1
Slice    { a, hi, lo }                               // constant bounds
Concat   { parts: [NodeId] }

-- sequential --
Reg      { width, init, resets: bool, clk: DomainId, next: NodeId, name }   // resets: `reset`-form reg

-- structure --
Output   { name, driver: NodeId }
Instance { entity, port_map: {port -> NodeId}, outputs exposed as nodes }
```

Notes:

- `zext`/`trunc` lower to `Concat` with `Const` zeros / `Slice` — they are frontend-level, not IR-level, concepts.
- Constant shifts lower the same way (decided 2026-12-15): on a width-N operand, `x << k` is `Concat [ Slice { x, N-1-k, 0 }, Const { k, 0 } ]` and `x >> k` is `Concat [ Const { k, 0 }, Slice { x, N-1, k } ]`; a shift by zero is `x` itself. A constant shift is wiring, not logic, so the kernel IR has no shift node, and the simulator and backends never see one. A node for *variable* shifts is added with the feature in Stage 6; it will not share `Binop`'s same-width rule, because a shift amount is not the width of the value it shifts.
- `DomainId` exists in the IR from day one (even while the language only allows one domain per entity). The IR is ahead of the language here on purpose: Stage-6 multi-domain support must not require an IR redesign. A domain is (clock, optional synchronous reset): reset *style* is a domain property; whether a register takes part is the per-`Reg` `resets` flag (§13.2).
- Memories (`Mem` node with sync read/write ports) are specified when the language grows them (Stage 6) — but reserve the node now; BRAM inference from loose registers is exactly the vendor-synthesis guessing game we are trying to end.

### 5.3 Mandatory IR passes (kernel)

1. **Driver check** — every net/reg has exactly one driver (mostly enforced by construction; the pass is the backstop and produces good errors).
2. **Width check** — structural invariant validation on every node.
3. **Combinational loop check** — topological sort of the comb subgraph; any cycle is an error naming the nets in the cycle. (Later: `unsafe` opt-out for the rare intentional loop.)
4. **Dead node elimination** — with warnings for dead user-named nets ("`sig debug_x` drives nothing").

### 5.4 Textual IR form

Define a stable text format (`.mir`) from day one, like FIRRTL/MLIR: dumpable at every compiler stage, diffable in tests, hand-writable for backend unit tests. The golden-file test suite is `*.mrt` → `*.mir` snapshots.

---

## 6. Stage 2 — frontend / compiler architecture

Written in Rust. Workspace layout:

```
martite/
  crates/
    martite-syntax/        # lexer + hand-written recursive-descent parser -> AST
                           # (handwritten for error-message quality; logos for lexing ok)
    martite-ast/           # AST + spans
    martite-check/         # name resolution, type/width checking
    martite-elab/          # elaboration: AST -> IR (resolves instances; later: params, loops)
    martite-ir/            # IR types, passes, .mir text form
    martite-sim/           # IR interpreter, VCD writer
    martite-emit-verilog/  # structural Verilog serializer
    martite/               # `martite` binary: build | sim | emit | (later) synth, pnr
  examples/
    passthrough.mrt
    blinky.mrt
    freerun.mrt
  tests/
    golden/                # .mrt -> .mir and .mrt -> .v snapshot tests
```

Naming (decided 2026-12-14; grammar spec decision log): the binary is `martite` on every platform — on Windows, `mrt` resolves to Microsoft's `MRT.exe` in the system folder. The `.mrt` source extension and the `_mrt_` generated-net prefix are unchanged. **Crates (decided 2026-12-15):** library crates carry the prefix `martite-*` (the `mrt` name on crates.io belongs to another project), and the command-line crate is plain `martite`, so `cargo install martite` gives the `martite` command.

Pipeline: `lex → parse → resolve → typecheck → elaborate → IR passes → backend`.

**Error messages are a feature, not a chore.** Rust won adopters with diagnostics; an HDL has even more room to shine because the competition is Verilog tool errors. Every error carries a span, a plain-English sentence, and where possible a suggestion. Budget real time for this.

CLI sketch:

```
martite build top.mrt                          # check + emit IR
martite sim top.mrt --tb tb.mrt --vcd out.vcd
martite emit top.mrt -o out/top.v              # structural Verilog
martite emit top.mrt --xdc board.toml -o out/  # + generated constraints (§9)
```

---

## 7. Stage 3 — simulator (before any hardware)

An interpreter over the IR. Days of work at kernel scale; transforms development — every language experiment is testable in milliseconds without a board or Vivado.

- **Model:** two-phase per cycle. (1) settle combinational values in topological order (the loop check guarantees a valid order); (2) commit all register next-values atomically. No event queue, no delta cycles — the semantics *are* this simple, which is the point.
- **Stimulus:** start with a minimal harness — drive inputs per cycle from a Rust closure or a simple table; assert on outputs. A Martite-level testbench story comes later; do not block the MVP on it.
- **Output:** VCD dump of every named net → GTKWave/Surfer. Register and sig names pass through unmangled.
- **Acceptance:** blinky simulated for 2²⁷ cycles shows `led` toggling at the right period. (Also: make the simulator fast enough that this isn't painful — it's a graph interpreter; millions of cycles/sec is attainable.)

The simulator is also the **reference semantics**: backends are correct iff silicon behavior matches `martite sim`.

---

## 8. Stage 4 — backend #1: structural Verilog as a serialization

At the netlist level, a structural Verilog emitter and an EDIF emitter are the *same netlist* in two syntaxes. The Verilog one is human-readable, diffable, and accepted by Vivado, Yosys, Questa, and everything else on earth. It is ~200 lines of printer code and de-risks the entire pipeline.

**This carries none of the Verilog baggage** discussed in §1: the emitted subset is tiny, frozen, and unambiguous — a serialization of decisions the compiler already made. No behavioral code, no inference ambiguity:

```verilog
// emitted subset, in its entirety:
`begin_keywords "1364-2005"                // first line of every emitted file (keyword guard)
wire [N-1:0] name;
assign name = expr;                        // expr: ops over named wires only
reg [N-1:0] r = INIT;                      // initial value -> bitstream INIT (power-up)
always @(posedge clk) begin                // one per register
  if (rst) r <= INIT; else r <= next;      // `reset`-form reg: sync reset, matches kernel semantics
end                                        // `init`-form reg: just r <= next;
module instances (named port connections)
`end_keywords                              // last line of every emitted file
```

Rules:

- User names pass through verbatim; compiler-generated nets get a reserved prefix (`_mrt_n42`). Name-mangling policy is part of the backend contract (§12) because XDC and ILA probes key on names.
- Verbatim is safe because name resolution has already rejected the names that would break it (grammar spec G1.4, decision K4): a user-declared name that is a Verilog keyword (the IEEE 1364-2005 list) is an error, and so are two names in one scope that differ only by case. SystemVerilog-only and VHDL keywords (`bit`, `logic`, `signal`, …) remain legal names.
- Every emitted file opens with `` `begin_keywords "1364-2005" `` and closes with `` `end_keywords `` (K4), so a tool that reads the file as SystemVerilog still accepts names such as `bit` or `logic`. Tool support for the directive is to be confirmed in the Stage 4 tests (Verilator, Icarus, Yosys, Vivado).
- Emit one Verilog module per Martite entity (no flattening by default).
- Golden tests: `.mrt` → `.v` snapshots + (optional, CI) Yosys parse check.

EDIF/DCP comes later (§11) as a second serializer, once there is a compiler worth bypassing vendor synthesis *for*. Going EDIF-first costs inspectability during the exact phase where the bug is usually in our own compiler.

---

## 9. Stage 5 — hardware bring-up

**Board:** any 7-series board — Arty A7 (XC7A35T/100T) or a Zynq-7000 board (Zybo, PYNQ-Z2, ZC702). 7-series keeps both paths open: Vivado *and* the fully open flow (§11). Note on Zynq: the PL fabric is the same 7-series fabric; PS (ARM) integration is a later concern — bring-up uses PL-only designs with an external or PS-provided clock.

**Order:**

1. `passthrough.mrt` (switch → LED): proves frontend → IR → Verilog → Vivado → bitstream → board with zero clocking concerns.
2. `blinky.mrt`: proves clock, reset, registers, and timing constraints.

**Constraints:** Martite owns pin/clock declarations and *generates* the XDC, so names never desync. Board description is data, not code — a TOML file per board:

```toml
# boards/arty-a7-100t.toml
[clock.clk]
pin = "E3"
freq_mhz = 100.0
iostandard = "LVCMOS33"

[pins]
rst = { pin = "C2", iostandard = "LVCMOS33", active_low = true }    # board reset button: low when pressed
led = { pin = "H5", iostandard = "LVCMOS33" }
"sw[0]" = { pin = "A8",  iostandard = "LVCMOS33" }
"sw[1]" = { pin = "C11", iostandard = "LVCMOS33" }
```

`martite emit --xdc boards/arty-a7-100t.toml` emits `top.xdc` with `set_property PACKAGE_PIN` / `IOSTANDARD` lines and `create_clock` for each declared clock. A `build.tcl` for headless Vivado (`vivado -mode batch`) completes the scripted flow — no GUI in the loop, consistent with the scripted-flow methodology.

**Reset at the boundary (§13.2):** the kernel's reset is synchronous and active-high; a board's reset button is neither. The emitted top wrapper inverts any reset pin marked `active_low` and passes it through a two-flip-flop synchronizer before it reaches the design, so user entities only ever see a clean, synchronous, active-high reset. On the Arty A7 the red RESET button pulls pin C2 low when pressed (schematic rev E.2, sheet 5: 10 kΩ pull-up to 3.3 V, button to ground) — without `active_low` the design would sit in reset permanently.

**Acceptance:** LED blinks at the frequency the simulator predicted. Simulator and silicon agreeing on the *same source* is the MVP's thesis statement.

---

## 10. Stage 6 — language growth (each feature driven by a design that hurts without it)

Priority order, with forcing-function designs:

1. **Enums + `match`** (forcing function: UART RX/TX). FSM states as enums with payload; exhaustive `match` as mux trees. Adding a state breaks every unhandled match at compile time — the single biggest day-one expressiveness win over Verilog.

   ```
   enum RxState { Idle, Start, Data { n: u3 }, Stop }
   reg state: RxState reset RxState::Idle;
   state.next = match state { ... };    // exhaustive or compile error
   ```

2. **Parameters / const generics + elaboration loops** (forcing function: parameterized FIFO / shift register). `entity Fifo<const W: usize, const DEPTH: usize>`. This is where the two-phase rule (§2) gets exercised: loops and arithmetic at elaboration, unrolled into the IR.

3. **Memories** (forcing function: the FIFO again, done right). Explicit `Mem<W, DEPTH>` with declared ports (sync read, sync write) that maps predictably to BRAM/LUTRAM — no inference guessing.

4. **Typed interfaces (traits)** (forcing function: AXI4-Lite peripheral on Zynq PS). An interface bundles signals with directions *and* handshake obligations; `impl Axi4LiteSlave for MyPeriph` wires and checks all of it.

5. **Clock domains in the checker** (forcing function: async FIFO). Phase 1 (SpinalHDL-style): every reg belongs to a domain; cross-domain reads are an *elaboration error* unless through a blessed crossing primitive (`sync2ff`, `afifo`) or `unsafe { raw_crossing(x) }`. Phase 2 (Clash-style): domains as type parameters — `Sig<'clk100, u8>` — making crossings a *type* error. The IR already carries `DomainId` (§5.2), so this is frontend/checker work, not an IR redesign.

6. **Pipeline / latency tracking** (forcing function: a pipelined datapath, e.g. a small DSP kernel). Spade-style: declared pipelines with stages; the checker verifies converging paths are stage-aligned and can insert balancing registers on request. This is the research-adjacent feature — prototype behind a flag; the kernel must not depend on it.

7. **`unsafe` constructs**: raw crossings, vendor primitive instantiation (`unsafe inst IDELAYE2 { ... }` with a declared port signature), intentional combinational loops.

8. **Attributes, starting with lint control** (forcing function: the first design with a deliberately free-running register beside reset state). `#[allow(lint_name)]` and `#[expect(lint_name)]` on a declaration, so an exception sits on the line it applies to — greppable and reviewable, like `unsafe`. Direction decided in §13.11; position in this list not yet argued.

---

## 11. Stage 7 — deeper backends: past vendor synthesis, then past vendor tools

```
Martite source
  → typed elaboration (drivers, domains, latency checked)
  → Martite IR                      ← the semantic contract, not Verilog
  → backends:
      a) structural Verilog subset → Vivado synth+PnR   (day one; compatibility forever)
      b) tech-mapped EDIF / DCP    → Vivado PnR only    (bypass vendor synthesis)
      c) Yosys/nextpnr (openXC7)   → bitstream          (no vendor tools, 7-series)
```

- **(b) Tech mapping:** Martite maps IR → Xilinx primitives itself (LUT6, FDRE, CARRY4, RAMB36E1, DSP48E1), emits EDIF or drives **RapidWright** (AMD/Xilinx's open Java framework over DCPs) for programmatic netlist / placement work. Strategy: map *intent-critical* structures explicitly (memories, DSP cascades, CDC synchronizers — so they can't be "optimized" into bugs) and leave generic logic to whichever mapper does well.
- **(c) Full open flow:** 7-series is the one family where the bitstream is documented (**Project X-Ray**) with an open flow on top (**Yosys + nextpnr-xilinx / openXC7**). Real designs work (Linux-booting Zynq); honest caveats: approximate timing models and QoR behind Vivado on designs pushing the clock.
- Own place & route is the decade-scale boss fight and may never be needed — the open flow already exists. **FPGA Interchange Format** (CHIPS Alliance) is the standard to watch for exchanging placed-and-routed designs between open and vendor tools.
- Path (a) is kept forever: it's how vendor IP gets integrated, how Questa users simulate, and how a skeptical team adopts incrementally.

What cannot be bypassed regardless of backend: the silicon's proprietary timing models (any serious timing-driven flow needs them or approximations), and simulation — which Martite owns anyway (§7), as Clash and Amaranth both concluded.

---

## 12. Cross-cutting contracts

- **Name preservation policy** (part of every backend's contract): user names survive verbatim into Verilog/EDIF and therefore into Vivado netlists, XDC constraints, and ILA probe lists. Compiler-generated names use a reserved prefix. "Verbatim" rests on the frontend: names that are Verilog keywords, and names in one scope that differ only by case, are rejected in name resolution, and emitted Verilog carries a `` `begin_keywords "1364-2005" `` guard (§8; grammar spec G1.4, K4). Debuggability at 2 a.m. is a requirement, not a nice-to-have.
- **Power-on values:** every backend declares whether its target can supply register power-on values. Where it can, `init`- and `reset`-form registers hold their declared value from power-up. Where it cannot, the backend rejects `init`-form registers, requires a guaranteed start-up reset for `reset`-form ones, and never emits an initializer the target's tools would ignore (§4.4). A backend may not quietly weaken "simulation and silicon agree".
- **Determinism:** same source → byte-identical IR and backend output. Hash-stamp emitted artifacts with source + compiler version (the hardware-build-provenance habit; later: bake into a USR_ACCESS/version register convention).
- **Golden-file discipline:** every stage dumps text (`.mir`, `.v`, VCD); the test suite is snapshots + simulator-vs-expected traces. When backend (b)/(c) exist, equivalence checking (Yosys `equiv_*`, or sim-trace comparison) between backends on the same IR.
- **Versioning:** the IR text format is versioned independently of the language. Language experiments must not silently change IR meaning.

---

## 13. Open design questions (decide deliberately, record the decision)

1. **Arithmetic width rule — Decided (2026-12-14): same-width wrapping** (§4.3). Grow-by-one (Amaranth-style lossless) rejected: it taxes the accumulator idiom with ritual truncations, lets parenthesization change expression types, and needs signed types for lossless subtraction. The explicit-intent family (`addc`, `wadd`, `sadd`, `wmul`) plus the sim-side overflow lint carries the "overflow visible in debug" ethos instead.
2. **Reset semantics — Decided (2026-12-14), amended 2026-12-15: reset *style* is a domain property, never a per-reg type flavor; whether a register *takes part* in reset is declared per register.** Kernel: synchronous, active-high. `reg x: T init v;` powers on at `v` and is never reset; `reg x: T reset v;` powers on at `v` and returns to it while the domain reset is asserted. One value serves both roles — power-on and reset values can never differ. The reset port is optional per entity and required only when the entity declares a `reset`-form register (UltraFast style: reset only what needs it; bitstream INIT covers power-up). *Amendment note:* the 2026-12-14 text made reset per-entity — a reset port reset every register in the entity. That conflicted with the grammar spec's decision of the same day (B1) and is superseded by it: per-entity is too coarse for the UltraFast advice this item cites, and it could not survive memories, whose contents cannot be reset. Evidence: `docs/research/register-reset-prior-art.md`. Polarity is a board/pin fact handled at the boundary (TOML `active_low`, inverted in the emitted top). Async-assert domains, if ever needed, arrive with Stage-6 domain declarations as blessed constructs with synchronized release. The emitted top wrapper drops a 2FF synchronizer on the board reset pin (Stage-5 contract).
3. **Literal inference** — how much width inference for literals is allowed before it becomes implicit widening? Current stance: literals take width from context only when unambiguous; everything else is an error.
4. **Elaboration language power** — full interpreter for a Rust subset, or a deliberately small const-eval language? Tension: expressiveness vs keeping elaboration decidable and fast. (Chisel says "full Scala" and pays in stack traces; Verilog says "almost nothing" and pays in Python generator scripts.)
5. **Instance syntax / connection sugar** — named-only ports (kernel) vs `.clk(clk)`-style auto-connect-by-name sugar later. Sugar is adoption-friendly and bug-prone; decide with real designs in hand.
6. **Martite-level testbench story** — the simulator harness is Rust closures for the MVP; eventually testbenches want to be in-language (with phase-checked "testbench-only" constructs) or stay host-language (cocotb-style). Not an MVP blocker; is a 1.0 blocker.
7. **Memory semantics details** — read-during-write behavior must be *chosen and specified* per port mode, not inherited from whatever the BRAM does.
8. **Signed arithmetic** — `iN` types: when, and with what conversion rules.
9. **Name — Decided (2026-12-14): Martite.** Fe₂O₃, hematite pseudomorph after magnetite — the "rust, crystallized into something hard" identity survives verbatim. Working name was Hematite (crates.io collision). Runners-up verified free at decision time: wootz, akagane. Checked and taken: bloomery, siderite, heddle, sinter, tatara, stithy; ferrite collides with an async runtime crate; oxide with Oxide Computer.
10. **Start-up release — Open (raised 2026-12-15).** After configuration the FPGA releases its global set/reset (GSR), and that release is not synchronous to every clock in the design. Xilinx WP272: when a reset is released asynchronously to the clock "there is no way to guarantee that all flip-flops will be released on the same clock edge", and "The release of the Global Set/Reset (GSR) within the device is also a global reset". An `init`-form register with feedback (a counter, a state machine) could therefore start with some bits one cycle ahead of others — a gap in the §1 promise that simulation and silicon agree, in the first cycles after power-on. Invisible on `freerun.mrt`'s LED; not invisible on a one-hot state machine. Candidate answers, undecided: synchronize the start-up sequence to the user clock (WP272 says this is possible for one clock, but the sequence "cannot be synchronized to all clocks in one design"); have the emitted top wrapper hold a clock enable or generate a synchronous start-up reset; or require `reset`-form registers for state with feedback (the planned unreset-state lint in §4.4 already warns about these when a reset port exists). Belongs with the Stage-5 board contract.
11. **Silencing warnings — Decided (2026-12-15).** A warning is silenced where it fires, with a Rust-style attribute on the declaration: `#[allow(lint_name)]`, and preferably `#[expect(lint_name)]`, which itself warns once the lint stops firing, so stale exceptions surface. Attributes are **not in the kernel**; they arrive in Stage 6 (§10.8). The lexer already recognizes `#` as a habit token, so adding them later breaks nothing. Until then the only control is per build: an `--allow <lint>` flag, plus `--deny warnings` for CI — coarse, and acceptable only while programs are blinky-sized. **Magic comments are ruled out:** a comment never changes tool behavior (the `// synopsys …` habit Martite exists to leave behind). A `reason = "…"` field on the attribute is wanted for review but needs string literals, which the kernel lacks; decide it with attributes. This applies to every warning — the dead-net warning (§5.3) and the unreset-state lint (§4.4) alike. Lint names are snake_case identifiers.
12. **Licence — Decided (2026-12-15): `MIT OR Apache-2.0`**, the user's choice of either, for everything in the repository — the compiler, its tools, the documents, and the standard library when it exists. Reasons: it is the Rust ecosystem's norm and the licence of every likely dependency; Apache-2.0 supplies a patent grant in a patent-heavy field while MIT keeps the simple option open; and a permissive licence removes one obstacle for a team adopting incrementally (§11). One licence for everything matters most for the Stage 6 standard library, whose entities are compiled into users' designs. The README states that a user's own designs and generated output are theirs. Copyleft was considered and set aside: it would not reach in-house modification, and the guard against vendor dialects is the name and the public spec and test suite, not the licence. Contributions are accepted under the same dual licence (README).

---

## 14. Milestones & acceptance criteria

- **M1 (Stages 0–2):** `martite build examples/blinky.mrt` produces `.mir`; width/driver/loop errors have spans and readable messages.
- **M2 (Stage 3):** `martite sim` runs blinky; VCD opens in GTKWave; toggle period matches hand calculation.
- **M3 (Stage 4):** emitted `top.v` passes Yosys parse + Vivado synthesis with zero warnings in the emitted subset; golden `.v` snapshots in CI.
- **M4 (Stage 5):** Arty/Zynq board: passthrough works; blinky blinks at the simulated frequency; whole flow headless (`martite emit` + `vivado -mode batch -source build.tcl`).
- **M5 (Stage 6.1):** UART TX/RX written with enums + match; echoes at 115200 on the board; FSM state visible by name in simulation VCD.
- **M6 (Stage 6.5):** async FIFO crossing two PLL clocks; cross-domain read without a blessed primitive fails elaboration with a good error.
- **M7 (Stage 7):** blinky bitstream via openXC7 with no Vivado installed; same source, same behavior. (The thesis, demonstrated.)

---

## 15. Reference points (prior art to learn from / steal carefully)

- **Clash** (Haskell) — type-level clock domains done right; `Signal dom a`; `unsafeSynchronizer` as the escape hatch. The existence proof for §10.5 phase 2.
- **Bluespec BSV** — compiler-enforced CDC discipline, guarded atomic rules; twenty years of industrial "the checker catches it" evidence. Open source.
- **SpinalHDL** (Scala) — `ClockDomain` objects + elaboration-time CDC checks; the pragmatic 90% solution; best-in-class bus/interface library.
- **Spade** — Rust-inspired standalone HDL; pipelines with typed latency in the language. Closest in ambition; young.
- **Veryl** — Rust-flavored "better Verilog"; closest in spirit, deliberately conservative.
- **Amaranth** (Python) — clean semantics, built-in simulator, pleasant 7-series flow; the lowest-friction taste of HCL life.
- **Chisel/FIRRTL** — the IR-is-the-asset lesson; also the cautionary tale on CDC (domains not tracked on wires).
- **Filament** — timeline types for pipeline latency; research input to §10.6.
- **CIRCT** (LLVM) — MLIR dialects for hardware; candidate future IR target or interchange layer, worth tracking against `martite-ir`.
- **RapidWright / Project X-Ray / openXC7 / nextpnr-xilinx / FPGA Interchange Format** — the §11 toolchain.
- **Yosys** — open synthesis; CI parse/equivalence checker from M3 onward.

---

## 16. Immediate next actions

1. ~~Review/argue §4 kernel semantics — especially the arithmetic rule (§13.1) and reset semantics (§13.2).~~ Done: wrapping arithmetic with named intent ops (§4.3); sync active-high reset, with style a domain property and participation opt-in per register (§4.4, §13.2; amended 2026-12-15).
2. Freeze kernel grammar for `passthrough.mrt` + `blinky.mrt` + `freerun.mrt` exactly as written (or as amended) — they are the acceptance tests.
3. `cargo new` the workspace (§6 layout); implement lexer + parser + `.mir` dump for `passthrough.mrt`. Once the lexer works, publish a first pre-alpha release to claim the `martite` name on crates.io (checked free 2026-12-15). Licence: `MIT OR Apache-2.0` (§13.12).
4. Pick the bring-up board (affects `boards/*.toml` and nothing else).
5. ~~Decide the name (§13.9) before the repo is named.~~ Done: **Martite**.
